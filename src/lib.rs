pub use olybase_core;
#[cfg(feature = "security")]
pub use olybase_security;
#[cfg(feature = "storage")]
pub use olybase_storage;
#[cfg(feature = "web")]
pub use olybase_web;
#[cfg(feature = "ws")]
pub use olybase_ws;

// autogen is for development not release
#[cfg(all(
    not(debug_assertions),
    any(feature = "tls-autogen", feature = "jwt-autogen")
))]
compile_error!(
    "SECURITY ERROR: `tls-autogen` and `jwt-autogen` cannot be enabled in release builds!"
);