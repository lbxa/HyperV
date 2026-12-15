use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::protocol::ProtocolError;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: ApiProblem,
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct ApiProblem {
    pub code: String,
    pub message: String,
}

pub(super) struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }
}

impl From<ProtocolError> for ApiError {
    fn from(error: ProtocolError) -> Self {
        match error {
            ProtocolError::Validation(message) => {
                Self::new(StatusCode::UNPROCESSABLE_ENTITY, "INVALID_REQUEST", message)
            }
            ProtocolError::NotFound(message) => {
                Self::new(StatusCode::NOT_FOUND, "NOT_FOUND", message)
            }
            ProtocolError::Forbidden(message) => {
                Self::new(StatusCode::FORBIDDEN, "FORBIDDEN", message)
            }
            ProtocolError::Conflict(message) => {
                Self::new(StatusCode::CONFLICT, "CONFLICT", message)
            }
            ProtocolError::Rejected(_) => Self::new(
                StatusCode::CONFLICT,
                "ACTION_REJECTED",
                "The contract rejected this action. Check the episode phase and assigned role.",
            ),
            ProtocolError::Unavailable(_) => Self::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "CHAIN_UNAVAILABLE",
                "The chain service is temporarily unavailable. Inspect and reconcile the existing operation before retrying.",
            ),
            ProtocolError::Internal(_) => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "The request could not be completed.",
            ),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut response = (
            self.status,
            Json(ErrorResponse {
                error: ApiProblem {
                    code: self.code.into(),
                    message: self.message,
                },
            }),
        )
            .into_response();
        if self.status == StatusCode::UNAUTHORIZED {
            response.headers_mut().insert(
                header::WWW_AUTHENTICATE,
                axum::http::HeaderValue::from_static("Bearer"),
            );
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_domain_failures_without_leaking_infrastructure_details() {
        let cases = [
            (
                ProtocolError::Validation("invalid bond".into()),
                StatusCode::UNPROCESSABLE_ENTITY,
                "INVALID_REQUEST",
            ),
            (
                ProtocolError::NotFound("episode".into()),
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
            ),
            (
                ProtocolError::Forbidden("wrong role".into()),
                StatusCode::FORBIDDEN,
                "FORBIDDEN",
            ),
            (
                ProtocolError::Conflict("duplicate".into()),
                StatusCode::CONFLICT,
                "CONFLICT",
            ),
            (
                ProtocolError::Rejected("late vote".into()),
                StatusCode::CONFLICT,
                "ACTION_REJECTED",
            ),
            (
                ProtocolError::Unavailable("https://user:password@private.rpc".into()),
                StatusCode::SERVICE_UNAVAILABLE,
                "CHAIN_UNAVAILABLE",
            ),
            (
                ProtocolError::Internal("secret internal data".into()),
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
            ),
        ];
        for (error, status, code) in cases {
            let response = ApiError::from(error);
            assert_eq!(response.status, status);
            assert_eq!(response.code, code);
            assert!(!response.message.contains("password"));
            assert!(!response.message.contains("secret"));
        }
    }
}
