//! Application layer of the World module.
//!
//! Use cases live behind the [`WorldService`] trait. The interface layer
//! (HTTP) and the persistence layer both depend on this layer, never the
//! other way around.

pub mod in_memory;
pub mod not_implemented;

use crate::world::domain::{World, WorldError, WorldId};

/// Persistence port of the World module, owned by the application layer
/// and implemented in the persistence layer.
pub trait WorldRepository: Send + Sync {
    /// Returns every world currently stored.
    fn find_all(&self) -> Vec<World>;

    /// Persists a world and returns its newly assigned identifier.
    fn save(&self, name: &str) -> Result<World, WorldError>;
}

/// Errors raised by the world use cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldServiceError {
    NotFound,
    InvalidInput(String),
    /// The implementation is a stub: real persistence is not built yet.
    NotImplemented,
}

impl std::fmt::Display for WorldServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorldServiceError::NotFound => write!(f, "world not found"),
            WorldServiceError::InvalidInput(reason) => {
                write!(f, "invalid world input: {reason}")
            }
            WorldServiceError::NotImplemented => write!(
                f,
                "real world persistence is not implemented yet; use the in-memory mock"
            ),
        }
    }
}

impl std::error::Error for WorldServiceError {}

impl From<WorldError> for WorldServiceError {
    fn from(error: WorldError) -> Self {
        WorldServiceError::InvalidInput(error.to_string())
    }
}

/// Use cases of the World module.
///
/// This is the service interface the composition root chooses an
/// implementation for: the in-memory mock or the real (not yet implemented)
/// implementation.
pub trait WorldService: Send + Sync {
    /// Lists every world available in the application.
    fn list_worlds(&self) -> Result<Vec<World>, WorldServiceError>;

    /// Adds a new world. It immediately becomes available for browsing
    /// and selection.
    fn add_world(&self, name: &str) -> Result<World, WorldServiceError>;

    /// Returns the world with the given identifier.
    fn get_world(&self, id: WorldId) -> Result<World, WorldServiceError>;
}
