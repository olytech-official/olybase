use std::net::SocketAddr;
use tokio::net::TcpListener;
use std::time::Duration;
use axum::{BoxError, Router};
use tokio::sync::watch;
use crate::layers::log::{log_info, log_warn};
#[cfg(feature = "tls")]
use crate::server::ServerOptions;

/// Serves plain HTTP until a shutdown signal, then gives open connections
/// `shutdown_timeout` to finish.
pub(crate) async fn serve_http(
    app: Router,
    addr: SocketAddr,
    shutdown_timeout: Duration,
) -> Result<(), BoxError> {
    let listener = TcpListener::bind(addr).await?;
    log_info!("Server running on http://{}", addr);

    // broadcast the shutdown signal to both the server and the timeout below
    let (tx, rx) = watch::channel(());
    tokio::spawn(async move {
        shutdown_signal().await;
        let _ = tx.send(());
    });

    let mut server_rx = rx.clone();
    let mut timeout_rx = rx;

    let axum_server = async move {
        axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
            .with_graceful_shutdown(async move {
                let _ = server_rx.changed().await;
            })
            .await
    };

    // axum waits for every open connection on shutdown; long-lived ones like
    // websockets would block forever without this timeout
    tokio::select! {
        result = axum_server => result?,
        () = async move {
            let _ = timeout_rx.changed().await;
            tokio::time::sleep(shutdown_timeout).await;
        } => {
            log_warn!(
                "Graceful shutdown timed out after {:?}, closing remaining connections",
                shutdown_timeout
            );
        }
    }

    log_info!("Server stopped");
    Ok(())
}

/// Serves HTTPS until a shutdown signal, then gives open connections
/// `options.shutdown_timeout` to finish.
#[cfg(feature = "tls")]
pub(crate) async fn serve_tls(
    options: &ServerOptions,
    app: Router,
    addr: SocketAddr,
) -> Result<(), BoxError> {
    use axum_server::tls_rustls::RustlsConfig;

    let tls_config = match (&options.tls_cert_path, &options.tls_key_path) {
        (Some(cert_path), Some(key_path)) => {
            RustlsConfig::from_pem_file(cert_path, key_path).await?
        }

        #[cfg(feature = "tls-autogen")]
        (None, None) => {
            log_warn!("No TLS certs provided. Generating a self-signed certificate for localhost.");

            let cert_key = rcgen::generate_simple_self_signed(vec!["localhost".to_string()])?;

            RustlsConfig::from_pem(
                cert_key.cert.pem().into_bytes(),
                cert_key.signing_key.serialize_pem().into_bytes(),
            )
                .await?
        }

        _ => {
            return Err("Missing TLS cert/key paths. Provide both, or enable 'tls-autogen'".into())
        }
    };

    let handle = axum_server::Handle::new();
    let shutdown_handle = handle.clone();
    let timeout = options.shutdown_timeout;

    tokio::spawn(async move {
        shutdown_signal().await;
        shutdown_handle.graceful_shutdown(Some(timeout));
    });

    log_info!("Server running on https://{}", addr);

    axum_server::bind_rustls(addr, tls_config)
        .handle(handle)
        .serve(app.into_make_service_with_connect_info::<SocketAddr>())
        .await?;

    log_info!("Server stopped");
    Ok(())
}

/// Resolves on Ctrl+C, or SIGTERM on Unix (what `docker stop` sends).
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{signal, SignalKind};

        match signal(SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    log_info!("Shutdown signal received");
}