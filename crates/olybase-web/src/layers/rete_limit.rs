use std::time::Duration;
use axum::{BoxError, Router};
use crate::server::ServerOptions;
use std::sync::Arc;
use tower_governor::governor::GovernorConfigBuilder;
use tower_governor::key_extractor::{PeerIpKeyExtractor, SmartIpKeyExtractor};
use tower_governor::GovernorLayer;

/// Wraps `app` in a per-IP token bucket configured from `options`.
pub(crate) fn apply_rate_limit(options: &ServerOptions, app: Router) -> Result<Router, BoxError> {
    // One token per `period_ns`. Nanoseconds rather than milliseconds so rates
    // above 1000/s aren't silently capped at 1000/s.
    let per_second = options.rate_limit_per_second.max(1);
    let period_ns = (1_000_000_000 / per_second).max(1);
    let burst = options.rate_limit_burst.max(1);

    // Each key extractor produces a different config type, so the setup is
    // shared through a macro rather than a function.
    macro_rules! governor_with {
        ($extractor:expr) => {{
            let config = GovernorConfigBuilder::default()
                .key_extractor($extractor)
                .per_nanosecond(period_ns)
                .burst_size(burst)
                .finish()
                .ok_or("Invalid rate limit configuration")?;
            let config = Arc::new(config);

            // governor keeps one entry per client and never prunes on its own
            let limiter = config.limiter().clone();
            tokio::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(60));
                loop {
                    interval.tick().await;
                    limiter.retain_recent();
                }
            });

            Ok(app.layer(GovernorLayer::new(config)))
        }};
    }

    if options.behind_proxy {
        governor_with!(SmartIpKeyExtractor)
    } else {
        governor_with!(PeerIpKeyExtractor)
    }
}