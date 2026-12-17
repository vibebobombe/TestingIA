//! Application service for greeting use cases.
//!
//! This layer contains the application logic and defines the service interface.
//! The interface is implemented by both the mock and real persistence layers.

use crate::domain::{Greeting, GreetingId};
use common::AppResult;

/// Service interface for greeting operations.
///
/// This trait defines the application logic for greetings.
/// Implementations are provided by the infrastructure layer.
pub trait GreetingService: Send + Sync {
    /// Get all greetings.
    fn list_all(&self) -> AppResult<Vec<Greeting>>;

    /// Get a greeting by ID.
    fn get_by_id(&self, id: GreetingId) -> AppResult<Greeting>;

    /// Create a new greeting.
    fn create(&self, text: String) -> AppResult<Greeting>;

    /// Delete a greeting by ID.
    fn delete(&self, id: GreetingId) -> AppResult<()>;
}

/// Factory trait for creating GreetingService implementations.
///
/// This is used in the composition root to choose between mock and real
/// implementations.
pub trait GreetingServiceFactory {
    /// Create a new GreetingService instance.
    fn create_service(&self) -> Box<dyn GreetingService>;
}
