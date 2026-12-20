use http::StatusCode;
use serde::Serialize;
use time::OffsetDateTime;

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status { Success, Error }

#[derive(Serialize)]
pub struct ApiResponse<T = ()> {
    pub status: Status,
    pub status_code: u16,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(message: &str, data: Option<T>) -> Self {
        Self {
            status: Status::Success,
            status_code: StatusCode::OK.as_u16(),
            timestamp: OffsetDateTime::now_utc(),
            data,
            message: Some(message.to_string()),
        }
    }

    pub fn success_with_code(message: &str, data: Option<T>, code: StatusCode) -> Self {
        Self {
            status: Status::Success,
            status_code: code.as_u16(),
            timestamp: OffsetDateTime::now_utc(),
            data,
            message: Some(message.to_string()),
        }
    }
}

impl<T> ApiResponse<T> {
    pub fn error(code: StatusCode, message: &str) -> Self {
        Self {
            status: Status::Error,
            status_code: code.as_u16(),
            timestamp: OffsetDateTime::now_utc(),
            data: None,
            message: Some(message.to_string()),
        }
    }

    pub fn bad_request(message: &str) -> Self {
        Self::error(StatusCode::BAD_REQUEST, message)
    }

    pub fn unauthorized(message: &str) -> Self {
        Self::error(StatusCode::UNAUTHORIZED, message)
    }

    pub fn forbidden(message: &str) -> Self {
        Self::error(StatusCode::FORBIDDEN, message)
    }

    pub fn not_found(message: &str) -> Self {
        Self::error(StatusCode::NOT_FOUND, message)
    }

    pub fn conflict(message: &str) -> Self {
        Self::error(StatusCode::CONFLICT, message)
    }

    pub fn unprocessable(message: &str) -> Self {
        Self::error(StatusCode::UNPROCESSABLE_ENTITY, message)
    }

    pub fn too_many_requests(message: &str) -> Self {
        Self::error(StatusCode::TOO_MANY_REQUESTS, message)
    }

    pub fn internal_server_error(message: &str) -> Self {
        Self::error(StatusCode::INTERNAL_SERVER_ERROR, message)
    }

    pub fn bad_gateway(message: &str) -> Self {
        Self::error(StatusCode::BAD_GATEWAY, message)
    }
}

// --- framework adapters ---

#[cfg(feature = "axum")]
mod axum_impl {
    use axum::Json;
    use axum::response::{IntoResponse, Response};
    use http::StatusCode;
    use serde::Serialize;
    use super::ApiResponse;

    impl<T: Serialize> IntoResponse for ApiResponse<T> {
        fn into_response(self) -> Response {
            let status =
                StatusCode::from_u16(self.status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

            (status, Json(self)).into_response()
        }
    }
}

// todo add ohmami support
// #[cfg(feature = "ohkami")]
// mod ohkami_impl {
//
// }