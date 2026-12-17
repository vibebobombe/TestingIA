//! World repository implementations

use std::sync::{Arc, RwLock};

use common::AppResult;

use crate::domain::world::{World, WorldId};

/// World repository trait - defines the persistence interface
pub trait WorldRepository: Send + Sync {
    fn list_all(&self) -> AppResult<Vec<World>>;
    fn get_by_id(&self, id: WorldId) -> AppResult<World>;
    fn create(&self, world: World) -> AppResult<World>;
    fn delete(&self, id: WorldId) -> AppResult<()>;
}

/// In-memory mock implementation with seeded data
#[derive(Clone)]
pub struct MockWorldRepository {
    worlds: Arc<RwLock<Vec<World>>>,
}

impl MockWorldRepository {
    pub fn new() -> Self {
        let worlds = vec![
            World::new("World".to_string()),
            World::new("Universe".to_string()),
            World::new("Galaxy".to_string()),
            World::new("Earth".to_string()),
        ];
        MockWorldRepository {
            worlds: Arc::new(RwLock::new(worlds)),
        }
    }
}

impl Default for MockWorldRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldRepository for MockWorldRepository {
    fn list_all(&self) -> AppResult<Vec<World>> {
        Ok(self
            .worlds
            .read()
            .map(|w| w.clone())
            .map_err(|e| common::AppError::Internal(e.to_string()))?)
    }

    fn get_by_id(&self, id: WorldId) -> AppResult<World> {
        self.worlds
            .read()
            .map(|w| {
                w.iter()
                    .find(|world| world.id == id)
                    .cloned()
                    .ok_or(common::AppError::NotFound(format!(
                        "World with id {} not found",
                        id
                    )))
            })
            .map_err(|e| common::AppError::Internal(e.to_string()))?
    }

    fn create(&self, world: World) -> AppResult<World> {
        Ok(self
            .worlds
            .write()
            .map(|mut w| {
                w.push(world.clone());
                world
            })
            .map_err(|e| common::AppError::Internal(e.to_string()))?)
    }

    fn delete(&self, id: WorldId) -> AppResult<()> {
        let mut worlds = self
            .worlds
            .write()
            .map_err(|e| common::AppError::Internal(e.to_string()))?;

        let pos = worlds
            .iter()
            .position(|w| w.id == id)
            .ok_or(common::AppError::NotFound(format!(
                "World with id {} not found",
                id
            )))?;

        worlds.remove(pos);
        Ok(())
    }
}

/// Stub implementation for features not yet implemented
pub struct StubWorldRepository;

impl StubWorldRepository {
    pub fn new() -> Self {
        StubWorldRepository
    }
}

impl Default for StubWorldRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldRepository for StubWorldRepository {
    fn list_all(&self) -> AppResult<Vec<World>> {
        Err(common::AppError::Internal(
            "Stub: World repository not implemented".to_string(),
        ))
    }

    fn get_by_id(&self, _id: WorldId) -> AppResult<World> {
        Err(common::AppError::Internal(
            "Stub: World repository not implemented".to_string(),
        ))
    }

    fn create(&self, _world: World) -> AppResult<World> {
        Err(common::AppError::Internal(
            "Stub: World repository not implemented".to_string(),
        ))
    }

    fn delete(&self, _id: WorldId) -> AppResult<()> {
        Err(common::AppError::Internal(
            "Stub: World repository not implemented".to_string(),
        ))
    }
}
