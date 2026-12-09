pub mod tokens;
pub mod extractors;
pub mod user;
pub mod tests;
pub mod cookie;

// autogen should not be enabled in release
#[cfg(all(not(debug_assertions), feature = "jwt-autogen"))]
compile_error!("SECURITY ERROR: `jwt-autogen` cannot be enabled in release builds!");