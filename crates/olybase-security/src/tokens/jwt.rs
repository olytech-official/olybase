use std::fs;
use std::time::Duration;
use cookie::{Cookie, CookieBuilder, SameSite};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;
use crate::cookies::secure_cookie;

pub const COOKIE_NAME: &str = "jwt";
pub(crate) const COOKIE_PATH: &str = "/";

#[derive(Debug, Error)]
pub enum JwtError {
    #[error("Failed to read key file at '{0}': {1}")]
    Io(String, std::io::Error),

    #[error("JWT error: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),

    #[error("Invalid timestamp conversion for cookie expiration")]
    TimestampConversion,

    #[error("JWT private and public key paths must both be provided when autogen is disabled")]
    MissingKeyPaths,

    #[error("Failed to auto-generate keypair: {0}")]
    AutogenFailed(String),
}

pub struct ClaimsData<T, S> {
    pub sub: S,
    pub custom: T,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims<T, S> {
    pub sub: S,
    pub iat: i64,
    pub exp: i64,
    #[serde(flatten)]
    pub custom: T,
}

#[derive(Clone)]
pub struct JwtService {
    ttl: Duration,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    validation: Validation,
}

impl JwtService {
    pub fn new(
        jwt_private_key_path: Option<String>,
        jwt_public_key_path: Option<String>,
        ttl: Duration,
    ) -> Result<Self, JwtError> {
        let (private_pem, public_pem) = match (
            &jwt_private_key_path,
            &jwt_public_key_path,
        ) {
            (Some(priv_path), Some(pub_path)) => {
                let priv_pem = fs::read_to_string(priv_path)
                    .map_err(|e| JwtError::Io(priv_path.clone(), e))?;
                let pub_pem = fs::read_to_string(pub_path)
                    .map_err(|e| JwtError::Io(pub_path.clone(), e))?;
                (priv_pem, pub_pem)
            }

            #[cfg(feature = "jwt-autogen")]
            (None, None) => {
                let key_pair = rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519)
                    .map_err(|e| JwtError::AutogenFailed(e.to_string()))?;

                (key_pair.serialize_pem(), key_pair.public_key_pem())
            }

            _ => return Err(JwtError::MissingKeyPaths),
        };

        let encoding_key = EncodingKey::from_ed_pem(private_pem.as_bytes())?;
        let decoding_key = DecodingKey::from_ed_pem(public_pem.as_bytes())?;
        let validation = Validation::new(Algorithm::EdDSA);

        Ok(Self {
            ttl,
            encoding_key,
            decoding_key,
            validation,
        })
    }

    pub fn create<T: Serialize, S: Serialize>(&self, claims_data: ClaimsData<T, S>) -> Result<Cookie<'static>, JwtError> {
        let now = OffsetDateTime::now_utc();
        let ttl = time::Duration::try_from(self.ttl).map_err(|_| JwtError::TimestampConversion)?;
        let exp = now.checked_add(ttl).ok_or(JwtError::TimestampConversion)?;

        let claims = Claims {
            sub: claims_data.sub,
            iat: now.unix_timestamp(),
            exp: exp.unix_timestamp(),
            custom: claims_data.custom,
        };

        let header = Header::new(Algorithm::EdDSA);
        let token = encode(&header, &claims, &self.encoding_key)?;

        Ok(Self::base_cookie(token).expires(exp).build())
    }

    pub fn verify<T: DeserializeOwned, S: DeserializeOwned>(&self, token: &str) -> Result<ClaimsData<T, S>, JwtError> {
        let token_data = decode::<Claims<T, S>>(token, &self.decoding_key, &self.validation)?;

        Ok(ClaimsData {
            sub: token_data.claims.sub,
            custom: token_data.claims.custom,
        })
    }

    pub fn create_logout_cookie(&self) -> Cookie<'static> {
        let mut cookie = Self::base_cookie(String::new()).build();
        cookie.make_removal();
        cookie
    }

    fn base_cookie(value: String) -> CookieBuilder<'static> {
        secure_cookie(COOKIE_NAME, value, COOKIE_PATH.to_string(), SameSite::Lax)
    }
}

#[cfg(all(test, feature = "jwt-autogen"))]
mod tests;