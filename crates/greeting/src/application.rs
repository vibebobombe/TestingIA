//! Application layer: the use cases of the Greeting module.
//!
//! `GreetingService` is the module's service interface (the "port" the
//! outside world uses): it holds the use cases. Two implementations are
//! provided, as required by the current state of the project:
//! - `InMemoryGreetingService`: the working mock, backed by the in-memory
//!   repository of the persistence layer.
//! - `RealGreetingService`: the real implementation stub, not developed yet.
//!
//! The composition root chooses which one the application uses.
//!
//! This layer also declares `GreetingRepository`, the port it needs from
//! persistence. The persistence layer implements it; the dependency points
//! inward (persistence depends on this interface, never the reverse).

use crate::domain::{Greeting, GreetingError};
use std::sync::Arc;

/// The use cases of the Greeting module, independent from any technology.
pub trait GreetingService: Send + Sync {
    /// Returns all greetings known to the module.
    fn list_greetings(&self) -> Vec<Greeting>;

    /// Adds a new greeting and returns it with its assigned id.
    fn add_greeting(&self, text: &str) -> Result<Greeting, AddGreetingError>;
}

/// Reasons for which the add-greeting use case can fail.
#[derive(Debug)]
pub enum AddGreetingError {
    EmptyText,
}

impl std::fmt::Display for AddGreetingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AddGreetingError::EmptyText => write!(f, "A greeting cannot be empty"),
        }
    }
}

impl From<GreetingError> for AddGreetingError {
    fn from(_: GreetingError) -> Self {
        AddGreetingError::EmptyText
    }
}

/// What the use cases need from persistence. The application layer owns this
/// interface; implementations live in the persistence layer.
pub trait GreetingRepository: Send + Sync {
    /// Returns all stored greetings.
    fn all(&self) -> Vec<Greeting>;

    /// Stores a greeting.
    fn save(&self, greeting: Greeting);

    /// Returns the id to give to the next greeting.
    fn next_id(&self) -> u32;
}

/// The working mock: greetings are held in memory by the persistence layer's
/// in-memory repository, seeded with a few entries, and remain available
/// while the application runs.
pub struct InMemoryGreetingService {
    repository: Arc<dyn GreetingRepository>,
}

impl InMemoryGreetingService {
    /// Creates the service over its in-memory repository.
    pub fn new() -> Self {
        Self::with_repository(Arc::new(
            crate::persistence::InMemoryGreetingRepository::new(),
        ))
    }

    /// Creates the service over the repository of your choice. This is how a
    /// real repository will be injected once persistence is implemented.
    pub fn with_repository(repository: Arc<dyn GreetingRepository>) -> Self {
        Self { repository }
    }
}

impl Default for InMemoryGreetingService {
    fn default() -> Self {
        Self::new()
    }
}

impl GreetingService for InMemoryGreetingService {
    fn list_greetings(&self) -> Vec<Greeting> {
        self.repository.all()
    }

    fn add_greeting(&self, text: &str) -> Result<Greeting, AddGreetingError> {
        let id = self.repository.next_id();
        let greeting = Greeting::new(id, text)?;
        self.repository.save(greeting.clone());
        Ok(greeting)
    }
}

/// The real implementation stub, to be developed when real persistence lands.
/// Every method makes it obvious that the feature is not implemented and that
/// the mock should be used instead.
pub struct RealGreetingService;

impl GreetingService for RealGreetingService {
    fn list_greetings(&self) -> Vec<Greeting> {
        unimplemented!(
            "Real persistence for greetings is not implemented yet; use InMemoryGreetingService"
        )
    }

    fn add_greeting(&self, _text: &str) -> Result<Greeting, AddGreetingError> {
        unimplemented!(
            "Real persistence for greetings is not implemented yet; use InMemoryGreetingService"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::InMemoryGreetingRepository;

    fn service_over(greetings: Vec<Greeting>) -> InMemoryGreetingService {
        InMemoryGreetingService::with_repository(Arc::new(
            InMemoryGreetingRepository::seeded(greetings),
        ))
    }

    #[test]
    fn lists_the_seeded_greetings() {
        let service = InMemoryGreetingService::new();
        assert_eq!(service.list_greetings().len(), 3);
    }

    #[test]
    fn assigns_the_next_available_id() {
        let service = service_over(vec![Greeting::new(7, "Hello").expect("valid")]);
        let added = service.add_greeting("Hi").expect("valid text");
        assert_eq!(added.id, 8);
    }

    #[test]
    fn keeps_added_greetings() {
        let service = InMemoryGreetingService::new();
        let added = service.add_greeting("Howdy").expect("valid text");
        let listed = service.list_greetings();
        assert!(listed.contains(&added));
        assert_eq!(listed.len(), 4);
    }

    #[test]
    fn rejects_empty_text() {
        let service = InMemoryGreetingService::new();
        assert!(matches!(
            service.add_greeting("   "),
            Err(AddGreetingError::EmptyText)
        ));
        assert_eq!(service.list_greetings().len(), 3);
    }
}
