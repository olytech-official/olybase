use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

/// Service for hashing and verifying passwords using the Argon2 algorithm.
///
/// By default, this service uses [`Argon2::default()`], which configures
/// **Argon2 v19** with OWASP-recommended baseline parameters.
#[derive(Debug, Clone)]
pub struct PasswordService {
    argon2: Argon2<'static>,
}

impl Default for PasswordService {
    /// Creates a new [`PasswordService`] configured with [`Argon2::default()`].
    fn default() -> Self {
        Self {
            argon2: Argon2::default(),
        }
    }
}

impl PasswordService {
    /// Creates a new [`PasswordService`] with a custom [`Argon2`] configuration.
    ///
    /// Use this constructor if you need to override the default memory, iteration or parallelism parameters
    pub fn new(argon2: Argon2<'static>) -> Self {
        Self {
            argon2,
        }
    }

    /// Hashes a plaintext password into a PHC-formatted string.
    ///
    /// A cryptographically random salt is generated automatically for each call.
    /// The returned string embeds the algorithm version, cost parameters, salt,
    /// and hash digest, making it self-contained for database storage.
    ///
    /// # Errors
    ///
    /// Returns an [`argon2::password_hash::Error`] if random salt generation
    /// fails or if the password exceeds the maximum allowed length.
    ///
    ///  # Performance
    ///
    /// Argon2 is intentionally CPU- and memory-intensive.
    pub fn hash(&self, password: impl AsRef<[u8]>) -> Result<String, argon2::password_hash::Error> {
        let hash = self.argon2
            .hash_password(password.as_ref())?
            .to_string();

        Ok(hash)
    }

    /// Verifies a plaintext password against a stored PHC-formatted hash string.
    ///
    /// The salt and cost parameters are parsed directly from `password_hash`,
    /// ensuring hashes created with older or different parameters still verify
    /// properly.
    ///
    /// Returns `false` if the password does not match or if `password_hash` is
    /// malformed.
    pub fn verify(&self, password: impl AsRef<[u8]>, password_hash: &str) -> bool {
        let Ok(parsed_hash) = PasswordHash::new(password_hash) else {
            return false;
        };

        self.argon2
            .verify_password(password.as_ref(), &parsed_hash)
            .is_ok()
    }
}