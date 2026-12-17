//! World service implementation adapting the repository.

use crate::application::WorldService;
use crate::domain::{World, WorldId};
use crate::infrastructure::repository::WorldRepository;
use common::AppResult;

/// Service implementation that adapts a repository.
#[derive(Clone)]
pub struct WorldServiceImpl<R: WorldRepository + Send + Sync> {
    repository: R,
}

impl<R: WorldRepository + Send + Sync> WorldServiceImpl<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: WorldRepository + Send + Sync> WorldService for WorldServiceImpl<R> {
    fn list_all(&self) -> AppResult<Vec<World>> {
        self.repository.list_all()
    }

    fn get_by_id(&self, id: WorldId) -> AppResult<World> {
        self.repository.get_by_id(id)
    }

    fn create(&self, name: String) -> AppResult<World> {
        let world = World::new(name);
        self.repository.create(world)
    }

    fn delete(&self, id: WorldId) -> AppResult<()> {
        self.repository.delete(id)
    }
}
