//! Application layer: the use cases of the World module.
//!
//! `WorldService` is the module's service interface (the "port" the outside
//! world uses): it holds the use cases. Two implementations are provided, as
//! required by the current state of the project:
//! - `InMemoryWorldService`: the working mock, backed by the in-memory
//!   repository of the persistence layer.
//! - `RealWorldService`: the real implementation stub, not developed yet.
//!
//! The composition root chooses which one the application uses.
//!
//! This layer also declares `WorldRepository`, the port it needs from
//! persistence. The persistence layer implements it; the dependency points
//! inward (persistence depends on this interface, never the reverse).

use crate::domain::{World, WorldError};
use std::sync::Arc;

/// The use cases of the World module, independent from any technology.
pub trait WorldService: Send + Sync {
    /// Returns all worlds known to the module.
    fn list_worlds(&self) -> Vec<World>;

    /// Adds a new world and returns it with its assigned id.
    fn add_world(&self, name: &str) -> Result<World, AddWorldError>;
}

/// Reasons for which the add-world use case can fail.
#[derive(Debug)]
pub enum AddWorldError {
    EmptyName,
}

impl std::fmt::Display for AddWorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AddWorldError::EmptyName => write!(f, "A world cannot be empty"),
        }
    }
}

impl From<WorldError> for AddWorldError {
    fn from(_: WorldError) -> Self {
        AddWorldError::EmptyName
    }
}

/// What the use cases need from persistence. The application layer owns this
/// interface; implementations live in the persistence layer.
pub trait WorldRepository: Send + Sync {
    /// Returns all stored worlds.
    fn all(&self) -> Vec<World>;

    /// Stores a world.
    fn save(&self, world: World);

    /// Returns the id to give to the next world.
    fn next_id(&self) -> u32;
}

/// The working mock: worlds are held in memory by the persistence layer's
/// in-memory repository, seeded with a few entries, and remain available
/// while the application runs.
pub struct InMemoryWorldService {
    repository: Arc<dyn WorldRepository>,
}

impl InMemoryWorldService {
    /// Creates the service over its in-memory repository.
    pub fn new() -> Self {
        Self::with_repository(Arc::new(
            crate::persistence::InMemoryWorldRepository::new(),
        ))
    }

    /// Creates the service over the repository of your choice. This is how a
    /// real repository will be injected once persistence is implemented.
    pub fn with_repository(repository: Arc<dyn WorldRepository>) -> Self {
        Self { repository }
    }
}

impl Default for InMemoryWorldService {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldService for InMemoryWorldService {
    fn list_worlds(&self) -> Vec<World> {
        self.repository.all()
    }

    fn add_world(&self, name: &str) -> Result<World, AddWorldError> {
        let id = self.repository.next_id();
        let world = World::new(id, name)?;
        self.repository.save(world.clone());
        Ok(world)
    }
}

/// The real implementation stub, to be developed when real persistence lands.
/// Every method makes it obvious that the feature is not implemented and that
/// the mock should be used instead.
pub struct RealWorldService;

impl WorldService for RealWorldService {
    fn list_worlds(&self) -> Vec<World> {
        unimplemented!(
            "Real persistence for worlds is not implemented yet; use InMemoryWorldService"
        )
    }

    fn add_world(&self, _name: &str) -> Result<World, AddWorldError> {
        unimplemented!(
            "Real persistence for worlds is not implemented yet; use InMemoryWorldService"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::InMemoryWorldRepository;

    fn service_over(worlds: Vec<World>) -> InMemoryWorldService {
        InMemoryWorldService::with_repository(Arc::new(
            InMemoryWorldRepository::seeded(worlds),
        ))
    }

    #[test]
    fn lists_the_seeded_worlds() {
        let service = InMemoryWorldService::new();
        assert_eq!(service.list_worlds().len(), 3);
    }

    #[test]
    fn assigns_the_next_available_id() {
        let service = service_over(vec![World::new(7, "World").expect("valid")]);
        let added = service.add_world("Universe").expect("valid name");
        assert_eq!(added.id, 8);
    }

    #[test]
    fn keeps_added_worlds() {
        let service = InMemoryWorldService::new();
        let added = service.add_world("Galaxy").expect("valid name");
        let listed = service.list_worlds();
        assert!(listed.contains(&added));
        assert_eq!(listed.len(), 4);
    }

    #[test]
    fn rejects_empty_name() {
        let service = InMemoryWorldService::new();
        assert!(matches!(
            service.add_world("   "),
            Err(AddWorldError::EmptyName)
        ));
        assert_eq!(service.list_worlds().len(), 3);
    }
}
