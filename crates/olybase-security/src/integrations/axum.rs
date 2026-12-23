use std::ops::Deref;
use std::sync::Arc;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use olybase_core::response::ApiResponse;
use olybase_core::user::UserData;
use serde::de::DeserializeOwned;

use crate::guard::{TokenError, authenticate};
use crate::tokens::jwt::JwtService;

#[derive(Clone)]
pub struct AuthenticatedUser<T, ID>(pub UserData<T, ID>);

impl<T, ID> AuthenticatedUser<T, ID> {
    pub fn into_inner(self) -> UserData<T, ID> {
        self.0
    }
}

impl<T, ID> Deref for AuthenticatedUser<T, ID> {
    type Target = UserData<T, ID>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl IntoResponse for TokenError {
    fn into_response(self) -> Response {
        ApiResponse::<()>::unauthorized(&self.to_string()).into_response()
    }
}

impl<S, T, ID> FromRequestParts<S> for AuthenticatedUser<T, ID>
where
    S: Send + Sync,
    Arc<JwtService>: FromRef<S>,
    T: DeserializeOwned + Send + Sync + 'static,
    ID: DeserializeOwned + Send + Sync + 'static,
{
    type Rejection = TokenError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jwt_svc = Arc::<JwtService>::from_ref(state);

        authenticate(&jwt_svc, &parts.headers).map(AuthenticatedUser)
    }
}
