use http::HeaderMap;
use crate::cookies::get_cookie;
use olybase_core::user::UserData;
use serde::de::DeserializeOwned;
use thiserror::Error;
use crate::JwtService;
use crate::tokens::jwt;

#[derive(Debug, Error)]
pub enum TokenError {
    #[error("Authentication token is missing")]
    Missing,

    #[error("Invalid or expired authentication token")]
    Invalid,
}

pub fn authenticate<T, ID>(
    jwt_svc: &JwtService,
    headers: &HeaderMap,
) -> Result<UserData<T, ID>, TokenError>
where
    T: DeserializeOwned,
    ID: DeserializeOwned,
{
    let cookie = get_cookie(headers, jwt::COOKIE_NAME).ok_or(TokenError::Missing)?;

    let claims = jwt_svc
        .verify::<T, ID>(cookie.value())
        .map_err(|_| TokenError::Invalid)?;

    Ok(UserData {
        id: claims.sub,
        custom: claims.custom,
    })
}