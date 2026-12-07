use std::net::{SocketAddr};
use std::time::Duration;
use tokio::net::lookup_host;
use axum::http::{HeaderName, HeaderValue, Method};
use axum::http::header::{InvalidHeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use axum::{BoxError, Router};
use axum::extract::DefaultBodyLimit;
use tower_http::cors::CorsLayer;
use crate::layers::http::{serve_http};
use crate::layers::REQUEST_ID_HEADER;

/// Options for [`Server`]. Start from [`ServerOptions::default`] and override fields.
#[derive(Clone)]
pub struct ServerOptions {
    /// Host name or IP address to bind to.
    pub host: String,
    /// Port to bind to.
    pub port: u16,

    /// Max body size in bytes
    pub max_body_bytes: usize,

    /// How long open connections get to finish on shutdown.
    pub shutdown_timeout: Duration,

    /// Requests per second each client may sustain.
    #[cfg(feature = "rate-limit")]
    pub rate_limit_per_second: u64,
    /// Requests a client may make in a burst before being throttled.
    #[cfg(feature = "rate-limit")]
    pub rate_limit_burst: u32,
    /// Key clients by `X-Forwarded-For` / `X-Real-IP` / `Forwarded` instead of the peer address.
    /// Only enable this when a proxy you control overwrites those headers.
    #[cfg(feature = "rate-limit")]
    pub behind_proxy: bool,

    /// Serve HTTPS instead of plain HTTP.
    #[cfg(feature = "tls")]
    pub use_https: bool,
    #[cfg(feature = "tls")]
    /// Path to the PEM certificate chain.
    pub tls_cert_path: Option<String>,
    /// Path to the PEM private key.
    #[cfg(feature = "tls")]
    pub tls_key_path: Option<String>,
}

impl Default for ServerOptions {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            // 2 MiB
            max_body_bytes: 2 * 1024 * 1024,
            shutdown_timeout: Duration::from_secs(30),

            #[cfg(feature = "rate-limit")]
            rate_limit_per_second: 10,
            #[cfg(feature = "rate-limit")]
            rate_limit_burst: 30,
            #[cfg(feature = "rate-limit")]
            behind_proxy: false,

            #[cfg(feature = "tls")]
            use_https: false,
            #[cfg(feature = "tls")]
            tls_cert_path: None,
            #[cfg(feature = "tls")]
            tls_key_path: None,
        }
    }
}

/// An HTTP(S) server built from a [`Router`] plus the configured middleware.
#[derive(Clone)]
pub struct Server {
    /// The options this server was created with.
    pub options: ServerOptions,
    cors_layer: Option<CorsLayer>,
    router: Option<Router>,
}

impl Server {
    /// Creates a server with no router or CORS configured yet.
    #[must_use]
    pub fn new(options: ServerOptions) -> Self {
        Server {
            options,
            cors_layer: None,
            router: None,
        }
    }

    /// Enables CORS for a single origin, with credentials allowed.
    pub fn with_cors(mut self, origin: &str) -> Result<Self, InvalidHeaderValue> {
        let origin = origin.parse::<HeaderValue>()?;

        let cors = CorsLayer::new()
            .allow_origin(origin)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_credentials(true)
            .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE])
            .expose_headers([HeaderName::from_static(REQUEST_ID_HEADER)])
            .max_age(Duration::from_secs(3600));

        self.cors_layer = Some(cors);
        Ok(self)
    }

    /// Sets the router to serve, binding it to `state`.
    #[must_use]
    pub fn with_router<T>(
        mut self,
        router: Router<T>,
        state: T,
    ) -> Self where
        T: Send + Sync + Clone + 'static,
    {
        self.router = Some(router.with_state(state));
        self
    }
    
    /// Builds the final `Router` with all the configured middleware. Call this if you want to serve
    /// the router manually instead of using `.start_server()`.
    pub fn into_router(mut self) -> Result<Router, BoxError> {
        let router = self
            .router
            .take()
            .ok_or("Router not initialized. Did you call .with_router(router, state)?")?;

        self.apply_layers(router)
    }

    /// Binds and serves until Ctrl+C or SIGTERM, then shuts down gracefully.
    pub async fn start_server(mut self) -> Result<(), BoxError> {
        let addr = self.resolve_addr().await?;
        let options = self.options.clone();
        
        let app = Self {
            options,
            cors_layer: self.cors_layer.take(),
            router: self.router.take(),
        }
        .into_router()?;

        #[cfg(feature = "tls")]
        if self.options.use_https {
            return crate::layers::http::serve_tls(&self.options, app, addr).await;
        }

        serve_http(app, addr, self.options.shutdown_timeout).await
    }

    /// Wraps the router in middleware. Each `.layer()` wraps the previous ones,
    /// so the last layer added sees the request first.
    fn apply_layers(&mut self, router: Router) -> Result<Router, BoxError> {
        let mut app = router.layer(DefaultBodyLimit::max(self.options.max_body_bytes));

        #[cfg(feature = "compression")]
        {
            app = app.layer(tower_http::compression::CompressionLayer::new());
        }

        #[cfg(feature = "rate-limit")]
        {
            app = crate::layers::rete_limit::apply_rate_limit(&self.options, app)?;
        }

        // outside the rate limiter, so 429s still carry CORS headers
        if let Some(cors) = self.cors_layer.take() {
            app = app.layer(cors);
        }

        // outermost, so every request is traced, including rejected ones
        #[cfg(feature = "tracing")]
        {
            app = crate::layers::trace::apply_tracing(app);
        }

        Ok(app)
    }

    async fn resolve_addr(&self) -> Result<SocketAddr, BoxError> {
        lookup_host((self.options.host.as_str(), self.options.port))
            .await?
            .next()
            .ok_or_else(|| format!("Could not resolve {}:{}", self.options.host, self.options.port).into())
    }
}