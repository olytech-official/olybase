//! Logging macros: `tracing` when the feature is enabled, stdout/stderr otherwise.
//!
//! These are crate-private on purpose. A `#[macro_export]` macro evaluates its
//! `#[cfg(feature = ...)]` against the *calling* crate's features, so exporting
//! them would pick the wrong branch for downstream users.

/// Logs through `tracing` when the feature is enabled, stdout otherwise.
macro_rules! log_info {
    ($($arg:tt)*) => {{
        #[cfg(feature = "tracing")]
        ::tracing::info!($($arg)*);
        #[cfg(not(feature = "tracing"))]
        println!("[INFO] {}", format!($($arg)*));
    }};
}

/// Logs through `tracing` when the feature is enabled, stderr otherwise.
macro_rules! log_warn {
    ($($arg:tt)*) => {{
        #[cfg(feature = "tracing")]
        ::tracing::warn!($($arg)*);
        #[cfg(not(feature = "tracing"))]
        eprintln!("[WARN] {}", format!($($arg)*));
    }};
}

pub(crate) use log_info;
pub(crate) use log_warn;