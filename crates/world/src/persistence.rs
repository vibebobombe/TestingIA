//! Persistence layer: where worlds are stored.
//!
//! It implements the `WorldRepository` port declared by the application
//! layer. Today only the working mock exists — an in-memory repository,
//! seeded with a few entries. A real implementation (database, files, ...)
//! will be added here later, without touching the other layers.

use crate::domain::World;
use std::sync::RwLock;

/// The working mock: worlds live in memory and remain available while the
/// application runs.
pub struct InMemoryWorldRepository {
    state: RwLock<WorldState>,
}

struct WorldState {
    next_id: u32,
    worlds: Vec<World>,
}

impl InMemoryWorldRepository {
    /// Creates the repository with a few pre-seeded worlds.
    pub fn new() -> Self {
        let seed = |id, name| World::new(id, name).expect("seed worlds are valid");
        Self::seeded(vec![
            seed(1, "World"),
            seed(2, "Universe"),
            seed(3, "Rustaceans"),
        ])
    }

    /// Creates the repository holding exactly the given worlds.
    pub fn seeded(worlds: Vec<World>) -> Self {
        let next_id = worlds.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        Self { state: RwLock::new(WorldState { next_id, worlds }) }
    }
}

impl Default for InMemoryWorldRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::application::WorldRepository for InMemoryWorldRepository {
    fn all(&self) -> Vec<World> {
        self.state.read().expect("world state").worlds.clone()
    }

    fn save(&self, world: World) {
        self.state.write().expect("world state").worlds.push(world);
    }

    fn next_id(&self) -> u32 {
        let mut state = self.state.write().expect("world state");
        let id = state.next_id;
        state.next_id += 1;
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::WorldRepository as _;

    #[test]
    fn seeds_three_worlds() {
        let repository = InMemoryWorldRepository::new();
        assert_eq!(repository.all().len(), 3);
        assert_eq!(repository.next_id(), 4);
    }

    #[test]
    fn continues_id_numbering_after_the_seeds() {
        let repository = InMemoryWorldRepository::seeded(vec![
            World::new(42, "World").expect("valid"),
        ]);
        assert_eq!(repository.next_id(), 43);
    }

    #[test]
    fn saves_and_returns_stored_worlds() {
        let repository = InMemoryWorldRepository::new();
        let world = World::new(4, "Galaxy").expect("valid");
        repository.save(world.clone());
        assert!(repository.all().contains(&world));
    }
}
