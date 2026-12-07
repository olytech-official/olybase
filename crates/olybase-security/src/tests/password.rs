#[cfg(all(test, feature = "password-hasher"))]
mod tests {
    use argon2::{Algorithm, Argon2, Params, Version};
    use crate::user::password::PasswordService;

    const PASSWORD: &'static str = "password";
    const PASSWORD_WRONG: &'static str = "passwordWrong";

    fn create_default() -> PasswordService {
        PasswordService::default()
    }

    /// Just some randomly chosen non default arguments (except Params was too lazy)
    fn create_custom() -> PasswordService {
        let argon2 = Argon2::new(Algorithm::Argon2d, Version::V0x10, Params::default());

        PasswordService::new(argon2)
    }

    #[test]
    fn test_password() {
        for service in [create_default(), create_custom()] {
            let hash = service.hash(PASSWORD).unwrap();

            assert!(service.verify(PASSWORD, &hash));
            assert!(!service.verify(PASSWORD_WRONG, &hash));
        }
    }
}