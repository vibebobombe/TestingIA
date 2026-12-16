//! Mock implementation of the world use cases, backed by the in-memory
//! persistence layer.

use std::sync::Arc;

use crate::world::application::{WorldRepository, WorldService, WorldServiceError};
use crate::world::domain::{World, WorldId};

/// Fully working mock: delegates to the in-memory repository, so all use
/// cases work end to end for as long as the application runs.
pub struct InMemoryWorldService {
    repository: Arc<dyn WorldRepository>,
}

impl InMemoryWorldService {
    pub fn new(repository: Arc<dyn WorldRepository>) -> Self {
        Self { repository }
    }
}

impl WorldService for InMemoryWorldService {
    fn list_worlds(&self) -> Result<Vec<World>, WorldServiceError> {
        Ok(self.repository.find_all())
    }

    fn add_world(&self, name: &str) -> Result<World, WorldServiceError> {
        Ok(self.repository.save(name)?)
    }

    fn get_world(&self, id: WorldId) -> Result<World, WorldServiceError> {
        self.repository
            .find_all()
            .into_iter()
            .find(|world| world.id() == id)
            .ok_or(WorldServiceError::NotFound)
    }
}
