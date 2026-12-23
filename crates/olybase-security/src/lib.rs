pub mod cookies;
pub mod guard;
pub mod integrations;
pub mod tokens;

#[cfg(feature = "password-hasher")]
pub mod password;

pub use guard::TokenError;
pub use tokens::jwt::{ClaimsData, JwtError, JwtService};

#[cfg(feature = "refresh-token")]
pub use tokens::refresh::{RefreshError, RefreshTokenService};

#[cfg(feature = "password-hasher")]
pub use password::PasswordService;

#[cfg(feature = "axum")]
pub use integrations::axum::AuthenticatedUser;

// autogen should not be enabled in release
#[cfg(all(not(debug_assertions), feature = "jwt-autogen"))]
compile_error!("SECURITY ERROR: `jwt-autogen` cannot be enabled in release builds!");