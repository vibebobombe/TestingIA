//! Application layer of the Greeting module.
//!
//! Use cases live behind the [`GreetingService`] trait. The interface layer
//! (HTTP) and the persistence layer both depend on this layer, never the
//! other way around.

pub mod in_memory;
pub mod not_implemented;

use crate::greeting::domain::{Greeting, GreetingError, GreetingId};

/// Persistence port of the Greeting module, owned by the application layer
/// and implemented in the persistence layer.
pub trait GreetingRepository: Send + Sync {
    /// Returns every greeting currently stored.
    fn find_all(&self) -> Vec<Greeting>;

    /// Persists a greeting and returns its newly assigned identifier.
    fn save(&self, text: &str) -> Result<Greeting, GreetingError>;
}

/// Errors raised by the greeting use cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GreetingServiceError {
    NotFound,
    InvalidInput(String),
    /// The implementation is a stub: real persistence is not built yet.
    NotImplemented,
}

impl std::fmt::Display for GreetingServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GreetingServiceError::NotFound => write!(f, "greeting not found"),
            GreetingServiceError::InvalidInput(reason) => {
                write!(f, "invalid greeting input: {reason}")
            }
            GreetingServiceError::NotImplemented => write!(
                f,
                "real greeting persistence is not implemented yet; use the in-memory mock"
            ),
        }
    }
}

impl std::error::Error for GreetingServiceError {}

impl From<GreetingError> for GreetingServiceError {
    fn from(error: GreetingError) -> Self {
        GreetingServiceError::InvalidInput(error.to_string())
    }
}

/// Use cases of the Greeting module.
///
/// This is the service interface the composition root chooses an
/// implementation for: the in-memory mock or the real (not yet implemented)
/// implementation.
pub trait GreetingService: Send + Sync {
    /// Lists every greeting available in the application.
    fn list_greetings(&self) -> Result<Vec<Greeting>, GreetingServiceError>;

    /// Adds a new greeting. It immediately becomes available for browsing
    /// and selection.
    fn add_greeting(&self, text: &str) -> Result<Greeting, GreetingServiceError>;

    /// Returns the greeting with the given identifier.
    fn get_greeting(&self, id: GreetingId) -> Result<Greeting, GreetingServiceError>;
}
