use std::net::IpAddr;
use std::time::Duration;
use cookie::{Cookie, CookieBuilder, SameSite};
use rand::distr::Alphanumeric;
use rand::RngExt;
use sha2::{Digest, Sha256};
use thiserror::Error;
use time::OffsetDateTime;
use uuid::Uuid;

pub const COOKIE_NAME: &str = "refresh-token";
pub(crate) const DEFAULT_COOKIE_PATH: &str = "/auth/fetch-auth";

#[derive(Debug, Error)]
pub enum RefreshError {
    #[error("Refresh token not found")]
    NotFound,

    #[error("Refresh token expired")]
    Expired,

    #[error("Refresh token revoked")]
    Revoked,

    /// Keep in mind that the whole family id should be rejected when this error occurs
    #[error("Refresh token reuse detected")]
    ReuseDetected,

    #[error("Refresh token TTL is out of range")]
    TimestampConversion,
}

pub struct RefreshTokenRecord<U> {
    pub id: Uuid,
    pub user_id: U,
    pub token_hash: [u8; 32],
    pub family_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub user_agent: Option<String>,
    pub ip_address: Option<IpAddr>,
    pub expires_at: OffsetDateTime,
    pub revoked_at: Option<OffsetDateTime>,
}

pub struct IssuedRefreshToken<U> {
    pub plaintext_token: String,
    pub record: RefreshTokenRecord<U>,
}

#[derive(Clone, Debug)]
pub struct RefreshTokenService {
    ttl: Duration,
    cookie_access_path: String,
}

impl Default for RefreshTokenService {
    /// Creates a new [`RefreshTokenService`] configured with: [`ttl`] = 14 days and [`cookie_access_path`] = "/auth/fetch-auth".
    fn default() -> Self {
        Self {
            ttl: Duration::from_hours(24 * 14),
            cookie_access_path: DEFAULT_COOKIE_PATH.to_string()
        }
    }
}

impl RefreshTokenService {
    pub fn new(ttl: Duration, cookie_access_path: String) -> Self {
        Self {
            ttl,
            cookie_access_path
        }
    }

    fn generate_token() -> String {
        rand::rng()
            .sample_iter(Alphanumeric)
            .take(32)
            .map(char::from)
            .collect()
    }

    pub fn hash_token(token: &str) -> [u8; 32] {
        Sha256::digest(token.as_bytes()).into()
    }

    pub fn issue<U: Clone>(
        &self,
        user_id: U,
        user_agent: Option<String>,
        ip_address: Option<IpAddr>,
    ) -> Result<IssuedRefreshToken<U>, RefreshError> {
        let plaintext_token = Self::generate_token();
        let token_hash = Self::hash_token(&plaintext_token);
        let expires_at = self.expiry_from(OffsetDateTime::now_utc())?;

        let record = RefreshTokenRecord {
            id: Uuid::now_v7(),
            user_id,
            token_hash,
            family_id: Uuid::now_v7(),
            parent_id: None,
            user_agent,
            ip_address,
            expires_at,
            revoked_at: None,
        };

        Ok(IssuedRefreshToken {
            plaintext_token,
            record,
        })
    }

    pub fn rotate<U: Clone>(
        &self,
        existing: &RefreshTokenRecord<U>,
        is_already_used: bool,
        user_agent: Option<String>,
        ip_address: Option<IpAddr>,
    ) -> Result<IssuedRefreshToken<U>, RefreshError> {
        if is_already_used {
            return Err(RefreshError::ReuseDetected);
        }

        if existing.revoked_at.is_some() {
            return Err(RefreshError::Revoked);
        }

        let now = OffsetDateTime::now_utc();
        if existing.expires_at < now {
            return Err(RefreshError::Expired);
        }

        let plaintext_token = Self::generate_token();
        let token_hash = Self::hash_token(&plaintext_token);
        let expires_at = self.expiry_from(now)?;

        let record = RefreshTokenRecord {
            id: Uuid::now_v7(),
            user_id: existing.user_id.clone(),
            token_hash,
            family_id: existing.family_id,
            parent_id: Some(existing.id),
            user_agent,
            ip_address,
            expires_at,
            revoked_at: None,
        };

        Ok(IssuedRefreshToken {
            plaintext_token,
            record
        })
    }

    pub fn create_cookie<U>(&self, token: &IssuedRefreshToken<U>) -> Cookie<'static> {
        self.base_cookie(token.plaintext_token.clone()).expires(token.record.expires_at).build()
    }

    pub fn create_logout_cookie(&self) -> Cookie<'static> {
        let mut cookie = self.base_cookie(String::new()).build();
        cookie.make_removal();
        cookie
    }

    fn base_cookie(&self, value: String) -> CookieBuilder<'static> {
        Cookie::build((COOKIE_NAME, value))
            .path(self.cookie_access_path.clone())
            .http_only(true)
            .secure(true)
            .same_site(SameSite::Strict)
    }

    fn expiry_from(&self, now: OffsetDateTime) -> Result<OffsetDateTime, RefreshError> {
        let ttl = time::Duration::try_from(self.ttl).map_err(|_| RefreshError::TimestampConversion)?;
        now.checked_add(ttl).ok_or(RefreshError::TimestampConversion)
    }
}