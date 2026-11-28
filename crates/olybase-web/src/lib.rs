pub mod server;
pub mod extractors;
pub mod layer;
mod layers;

pub use axum::BoxError;

// autogen should not be enabled in release
#[cfg(all(not(debug_assertions), feature = "tls-autogen"))]
compile_error!("SECURITY ERROR: `tls-autogen` cannot be enabled in release builds!");