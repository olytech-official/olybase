pub(crate) mod http;
pub(crate) mod log;
#[cfg(feature = "rate-limit")]
pub(crate) mod rete_limit;
#[cfg(feature = "tracing")]
pub(crate) mod trace;

/// Header carrying the per-request ID. Lives here, not in `trace`, because CORS
/// exposes it whether or not the `tracing` feature is on.
pub(crate) const REQUEST_ID_HEADER: &str = "x-request-id";