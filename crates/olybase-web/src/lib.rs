pub mod server;
pub mod extractors;
mod layers;
pub mod router;

pub use router::Router;
pub use router::axum::AxumRouter;

pub use axum::BoxError;

#[cfg(feature = "tracing")]
pub fn init_tracing(default_filter: &str) -> Result<(), BoxError> {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(default_filter));

    tracing_subscriber::fmt().with_env_filter(filter).try_init()
}

// autogen should not be enabled in release
#[cfg(all(not(debug_assertions), feature = "tls-autogen"))]
compile_error!("SECURITY ERROR: `tls-autogen` cannot be enabled in release builds!");