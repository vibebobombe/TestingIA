//! Application service for world use cases.

use crate::domain::{World, WorldId};
use common::AppResult;

/// Service interface for world operations.
pub trait WorldService: Send + Sync {
    fn list_all(&self) -> AppResult<Vec<World>>;
    fn get_by_id(&self, id: WorldId) -> AppResult<World>;
    fn create(&self, name: String) -> AppResult<World>;
    fn delete(&self, id: WorldId) -> AppResult<()>;
}

/// Factory trait for creating WorldService implementations.
pub trait WorldServiceFactory {
    fn create_service(&self) -> Box<dyn WorldService>;
}
