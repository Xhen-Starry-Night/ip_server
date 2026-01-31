use axum::{http::StatusCode, response::IntoResponse};
use thiserror::Error;

// 自定义错误类型
#[derive(Error, Debug)]
pub enum AppError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("TOML serialization error: {0}")]
    TomlSerializationError(#[from] toml::ser::Error),

    #[error("TOML deserialization error: {0}")]
    TomlDeserializationError(#[from] toml::de::Error),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Executable path error")]
    ExecutablePathError,

    #[error("Unauthorized access")]
    Unauthorized,

    #[error("Device not found")]
    DeviceNotFound,

    #[error("Device expired")]
    DeviceExpired,
}

// 为 ConfigError 实现 From trait 以支持转换为 AppError
impl From<crate::config::ConfigError> for AppError {
    fn from(config_error: crate::config::ConfigError) -> Self {
        match config_error {
            crate::config::ConfigError::Io(e) => AppError::IoError(e),
            crate::config::ConfigError::TomlSerialization(e) => AppError::TomlSerializationError(e),
            crate::config::ConfigError::TomlDeserialization(e) => {
                AppError::TomlDeserializationError(e)
            }
            crate::config::ConfigError::ExecutablePath => AppError::ExecutablePathError,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized access"),
            AppError::DeviceNotFound => (StatusCode::NOT_FOUND, "Device not found"),
            AppError::DeviceExpired => (StatusCode::GONE, "Device expired"),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        (status, error_message).into_response()
    }
}
