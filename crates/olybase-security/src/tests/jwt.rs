#[cfg(all(test, feature = "jwt-autogen"))]
mod tests {
    use std::fs;
    use std::time::Duration;
    use cookie::SameSite;
    use jsonwebtoken::{encode, EncodingKey, Header, Algorithm};
    use jsonwebtoken::errors::ErrorKind;
    use serde::{Deserialize, Serialize};
    use time::OffsetDateTime;
    use uuid::Uuid;
    use crate::tokens::jwt;
    use crate::tokens::jwt::{ClaimsData, JwtError, JwtService, COOKIE_NAME};

    const HOUR: Duration = Duration::from_secs(60 * 60);
    const USER_ID: u16 = 69; // haha, funny number

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Custom {
        role: String,
    }

    fn service() -> JwtService {
        JwtService::new(None, None, HOUR).unwrap()
    }

    fn claims() -> ClaimsData<Custom, u16> {
        ClaimsData {
            sub: USER_ID,
            custom: Custom { role: "admin".to_string() },
        }
    }

    /// A service loaded from key files, plus the private key so a test can sign its own tokens.
    fn service_from_files() -> (JwtService, EncodingKey) {
        let pair = rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519).unwrap();
        let private_pem = pair.serialize_pem();

        let dir = std::env::temp_dir().join(format!("jwt-test-{}", Uuid::now_v7()));
        fs::create_dir(&dir).unwrap();
        let private_path = dir.join("private.pem");
        let public_path = dir.join("public.pem");
        fs::write(&private_path, &private_pem).unwrap();
        fs::write(&public_path, pair.public_key_pem()).unwrap();

        let service = JwtService::new(
            Some(private_path.display().to_string()),
            Some(public_path.display().to_string()),
            HOUR,
        );
        fs::remove_dir_all(&dir).unwrap();

        let key = EncodingKey::from_ed_pem(private_pem.as_bytes()).unwrap();
        (service.unwrap(), key)
    }

    fn token_expiring_in(seconds: i64, key: &EncodingKey) -> String {
        #[derive(Serialize)]
        struct Raw {
            sub: u16,
            role: &'static str,
            iat: i64,
            exp: i64,
        }

        let now = OffsetDateTime::now_utc().unix_timestamp();
        let raw = Raw { sub: USER_ID, role: "admin", iat: now - 3600, exp: now + seconds };

        encode(&Header::new(Algorithm::EdDSA), &raw, key).unwrap()
    }

    #[test]
    fn verified_and_claims() {
        let service = service();
        let cookie = service.create(claims()).unwrap();

        let verified = service.verify::<Custom, u16>(cookie.value()).unwrap();

        assert_eq!(verified.sub, USER_ID);
        assert_eq!(verified.custom, claims().custom);
    }

    #[test]
    fn secure_cookie_and_ttl_expiring() {
        let before = OffsetDateTime::now_utc().unix_timestamp();
        let cookie = service().create(claims()).unwrap();
        let after = OffsetDateTime::now_utc().unix_timestamp();

        assert_eq!(cookie.name(), "jwt");
        assert_eq!(cookie.path(), Some("/"));
        assert_eq!(cookie.http_only(), Some(true));
        assert_eq!(cookie.secure(), Some(true));
        assert_eq!(cookie.same_site(), Some(SameSite::Lax));
        let expires = cookie.expires_datetime().unwrap().unix_timestamp();
        assert!((before + 3600..=after + 3600).contains(&expires));
    }

    #[test]
    fn token_expires_after_ttl() {
        #[derive(Deserialize)]
        struct Times {
            iat: u64,
            exp: u64,
        }
        let cookie = service().create(claims()).unwrap();

        let times = jsonwebtoken::dangerous::insecure_decode::<Times>(cookie.value())
            .unwrap()
            .claims;
        assert_eq!(times.exp - times.iat, 3600);
    }

    #[test]
    fn rejects_token_signed_with_another_key() {
        let cookie = service().create(claims()).unwrap();

        let result = service().verify::<Custom, u16>(cookie.value());

        assert!(matches!(
            result,
            Err(JwtError::Jwt(e)) if matches!(e.kind(), ErrorKind::InvalidSignature)
        ));
    }

    #[test]
    fn reject_expired_token() {
        let (service, key) = service_from_files();
        let token = token_expiring_in(-120, &key);

        let result = service.verify::<Custom, u16>(&token);

        assert!(matches!(
            result,
            Err(JwtError::Jwt(e)) if matches!(e.kind(), ErrorKind::ExpiredSignature)
        ));
    }

    #[test]
    fn accepts_a_valid_token_signed_with_the_key_from_the_files() {
        let (service, key) = service_from_files();
        let token = token_expiring_in(60, &key);

        assert!(service.verify::<Custom, u16>(&token).is_ok());
    }

    #[test]
    fn rejects_garbage() {
        assert!(service().verify::<Custom, u16>("not.a.token").is_err());
    }

    #[test]
    fn both_key_or_neither() {
        let only_private = JwtService::new(Some("private.pem".to_string()), None, HOUR);
        let only_public = JwtService::new(None, Some("public.pem".to_string()), HOUR);

        assert!(matches!(only_private, Err(JwtError::MissingKeyPaths)));
        assert!(matches!(only_public, Err(JwtError::MissingKeyPaths)));
    }

    #[test]
    fn missing_file_read_check() {
        let missing = "/does/not/exist.pem".to_string();

        let result = JwtService::new(Some(missing.clone()), Some(missing.clone()), HOUR);

        assert!(matches!(result, Err(JwtError::Io(path, _)) if path == missing));
    }

    #[test]
    fn logout_cookie() {
        let cookie = service().create_logout_cookie();

        assert_eq!(cookie.name(), COOKIE_NAME);
        assert_eq!(cookie.value(), "");
        assert_eq!(cookie.max_age(), Some(time::Duration::ZERO));
        assert_eq!(cookie.path(), Some(jwt::COOKIE_PATH));
        assert!(cookie.expires_datetime().unwrap() < OffsetDateTime::now_utc());
    }
}