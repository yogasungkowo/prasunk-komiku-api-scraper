use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Gagal mengambil data dari komiku.org: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Parameter tidak valid: {0}")]
    BadRequest(String),

    #[error("Data tidak ditemukan: {0}")]
    NotFound(String),

    #[error("Gagal mem-parsing data: {0}")]
    Parse(String),
}

#[derive(Serialize)]
struct ErrorBody {
    status: bool,
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (code, message) = match &self {
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::Http(err) => (StatusCode::BAD_GATEWAY, format!("Upstream error: {err}")),
            AppError::Parse(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
        };

        let body = Json(ErrorBody {
            status: false,
            error: message,
        });

        (code, body).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
