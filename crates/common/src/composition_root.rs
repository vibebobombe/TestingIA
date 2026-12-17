//! Composition root trait for dependency injection.
//!
//! This trait defines the contract for building a module's infrastructure
//! including its service and persistence layer. The implementation is
//! provided in each module's composition root.

use crate::AppResult;

/// Trait for building a module's infrastructure.
///
/// The composition root (server) will implement this to wire together
/// the module's components.
pub trait CompositionRoot {
    /// The type of the service that exposes the module's application logic.
    type Service;

    /// The type of the persistence layer.
    type Persistence;

    /// Build the module's infrastructure.
    ///
    /// This is called once at application startup to create the module's
    /// service and persistence instances.
    fn build() -> AppResult<(Self::Service, Self::Persistence)>;
}
