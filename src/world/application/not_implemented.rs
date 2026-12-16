//! Stub of the real world implementation: every use case reports that the
//! feature is not implemented yet.

use crate::world::application::{WorldService, WorldServiceError};
use crate::world::domain::{World, WorldId};

/// Real implementation stub. Not developed yet: each method clearly
/// indicates that real world persistence is not implemented and that the
/// in-memory mock should be used instead.
pub struct NotYetImplementedWorldService;

impl WorldService for NotYetImplementedWorldService {
    fn list_worlds(&self) -> Result<Vec<World>, WorldServiceError> {
        Err(WorldServiceError::NotImplemented)
    }

    fn add_world(&self, _name: &str) -> Result<World, WorldServiceError> {
        Err(WorldServiceError::NotImplemented)
    }

    fn get_world(&self, _id: WorldId) -> Result<World, WorldServiceError> {
        Err(WorldServiceError::NotImplemented)
    }
}
