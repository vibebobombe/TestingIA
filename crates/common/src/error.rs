//! Error types shared across the application.

use thiserror::Error;

/// Application-wide error type.
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Module error: {0}")]
    ModuleError(String),
}

/// Result type alias using the application error.
pub type AppResult<T> = Result<T, AppError>;
