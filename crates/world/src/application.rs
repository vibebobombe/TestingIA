//! Application layer of the World module.
//!
//! `WorldService` is the module's service interface (the "port"): it holds
//! the use cases. Two implementations are provided here:
//! - `InMemoryWorldService`: the working mock, holding worlds in memory.
//! - `RealWorldService`: the real implementation, not developed yet.
//!
//! The composition root chooses which one the application uses.

use crate::domain::World;
use std::sync::RwLock;

/// The use cases of the World module, independent from any technology.
pub trait WorldService: Send + Sync {
    /// Returns all worlds known to the module.
    fn list_worlds(&self) -> Vec<World>;

    /// Adds a new world and returns it with its assigned id.
    fn add_world(&self, name: &str) -> Result<World, AddWorldError>;
}

/// Reasons for which adding a world can fail.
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

/// The working mock: worlds live in memory, seeded with a few entries, and
/// remain available while the application runs.
pub struct InMemoryWorldService {
    state: RwLock<WorldState>,
}

struct WorldState {
    next_id: u32,
    worlds: Vec<World>,
}

impl InMemoryWorldService {
    /// Creates the service with a few pre-seeded worlds.
    pub fn new() -> Self {
        Self::seeded(vec![
            World { id: 1, name: String::from("World") },
            World { id: 2, name: String::from("Universe") },
            World { id: 3, name: String::from("Rustaceans") },
        ])
    }

    /// Creates the service holding exactly the given worlds.
    pub fn seeded(worlds: Vec<World>) -> Self {
        let next_id = worlds.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        Self { state: RwLock::new(WorldState { next_id, worlds }) }
    }
}

impl Default for InMemoryWorldService {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldService for InMemoryWorldService {
    fn list_worlds(&self) -> Vec<World> {
        self.state.read().expect("world state").worlds.clone()
    }

    fn add_world(&self, name: &str) -> Result<World, AddWorldError> {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(AddWorldError::EmptyName);
        }
        let mut state = self.state.write().expect("world state");
        let world = World { id: state.next_id, name };
        state.next_id += 1;
        state.worlds.push(world.clone());
        Ok(world)
    }
}

/// The real implementation, to be developed when real persistence lands.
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
