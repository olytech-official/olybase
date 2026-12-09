#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr};
    use std::time::Duration;
    use cookie::SameSite;
    use time::OffsetDateTime;
    use crate::tokens::refresh;
    use crate::tokens::refresh::{IssuedRefreshToken, RefreshError, RefreshTokenRecord, RefreshTokenService, COOKIE_NAME};

    const HOUR: Duration = Duration::from_secs(60 * 60);
    const COOKIE_PATH: &str = refresh::DEFAULT_COOKIE_PATH;
    const USER_ID: u16 = 69; // haha, funny number

    fn service() -> RefreshTokenService {
        RefreshTokenService::new(HOUR, COOKIE_PATH.to_string())
    }

    fn issue() -> IssuedRefreshToken<u16> {
        service().issue(USER_ID, None, None).unwrap()
    }

    fn rotate(
        existing: &RefreshTokenRecord<u16>,
        is_already_used: bool,
    ) -> Result<IssuedRefreshToken<u16>, RefreshError> {
        service().rotate(existing, is_already_used, None, None)
    }

    #[test]
    fn refresh_creation() {
        let agent = Some("firefox".to_string());
        let ip = Some(IpAddr::V4(Ipv4Addr::LOCALHOST));

        let before = OffsetDateTime::now_utc();
        let issued = service().issue(USER_ID, agent.clone(), ip).unwrap();
        let after = OffsetDateTime::now_utc();

        let record = &issued.record;
        assert_eq!(record.user_id, USER_ID);
        assert_eq!(record.user_agent, agent);
        assert_eq!(record.ip_address, ip);
        assert_eq!(record.parent_id, None);
        assert_eq!(record.revoked_at, None);
        assert!(record.expires_at >= before + time::Duration::hours(1));
        assert!(record.expires_at <= after + time::Duration::hours(1));
    }

    #[test]
    fn length_alphanumeric_hash() {
        let first = issue();
        let second = issue();

        assert_eq!(first.plaintext_token.len(), 32);
        assert!(first.plaintext_token.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_eq!(
            first.record.token_hash,
            RefreshTokenService::hash_token(&first.plaintext_token)
        );
        assert_ne!(first.plaintext_token, second.plaintext_token);
        assert_ne!(first.record.family_id, second.record.family_id);
    }

    #[test]
    fn refresh_rotate_family() {
        let old = issue();

        let new = rotate(&old.record, false).unwrap();

        assert_eq!(new.record.user_id, old.record.user_id);
        assert_eq!(new.record.family_id, old.record.family_id);
        assert_eq!(new.record.parent_id, Some(old.record.id));
        assert_ne!(new.record.id, old.record.id);
        assert_ne!(new.plaintext_token, old.plaintext_token);
        assert_eq!(
            new.record.token_hash,
            RefreshTokenService::hash_token(&new.plaintext_token)
        );
    }

    #[test]
    fn reused_token() {
        let old = issue();

        let result = rotate(&old.record, true);

        assert!(matches!(result, Err(RefreshError::ReuseDetected)));
    }

    #[test]
    fn reused_token_also_revoked() {
        let mut old = issue();
        old.record.revoked_at = Some(OffsetDateTime::now_utc());

        let result = rotate(&old.record, true);

        assert!(matches!(result, Err(RefreshError::ReuseDetected)));
    }

    #[test]
    fn rejects_revoked_token() {
        let mut old = issue();
        old.record.revoked_at = Some(OffsetDateTime::now_utc());

        let result = rotate(&old.record, false);

        assert!(matches!(result, Err(RefreshError::Revoked)));
    }

    #[test]
    fn rejects_expired_token() {
        let mut old = issue();
        old.record.expires_at = OffsetDateTime::now_utc() - time::Duration::seconds(1);

        let result = rotate(&old.record, false);

        assert!(matches!(result, Err(RefreshError::Expired)));
    }

    #[test]
    fn private_cookie() {
        let issued = issue();

        let cookie = service().create_cookie(&issued);

        assert_eq!(cookie.name(), COOKIE_NAME);
        assert_eq!(cookie.value(), issued.plaintext_token);
        assert_eq!(cookie.path(), Some(COOKIE_PATH));
        assert_eq!(cookie.http_only(), Some(true));
        assert_eq!(cookie.secure(), Some(true));
        assert_eq!(cookie.same_site(), Some(SameSite::Strict));
        assert_eq!(
            cookie.expires_datetime().unwrap().unix_timestamp(),
            issued.record.expires_at.unix_timestamp()
        );
    }

    #[test]
    fn logout_cookie() {
        let cookie = service().create_logout_cookie();

        assert_eq!(cookie.name(), COOKIE_NAME);
        assert_eq!(cookie.value(), "");
        assert_eq!(cookie.path(), Some(COOKIE_PATH));
        assert_eq!(cookie.http_only(), Some(true));
        assert_eq!(cookie.secure(), Some(true));
        assert_eq!(cookie.same_site(), Some(SameSite::Strict));
        assert_eq!(cookie.max_age(), Some(time::Duration::ZERO));
        assert!(cookie.expires_datetime().unwrap() < OffsetDateTime::now_utc());
    }
}