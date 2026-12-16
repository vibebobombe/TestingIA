//! Persistence layer of the World module.
//!
//! Current state: a mocked, in-memory implementation of the
//! [`WorldRepository`] port, pre-seeded with a few entries. A real
//! (database-backed) implementation will replace it later.

use std::sync::{Arc, Mutex};

use crate::world::application::WorldRepository;
use crate::world::domain::{World, WorldError, WorldId};

/// In-memory world store. Data lives for as long as the application runs.
pub struct InMemoryWorldRepository {
    entries: Mutex<Vec<World>>,
}

impl InMemoryWorldRepository {
    /// Creates a store pre-seeded with a few worlds.
    pub fn seeded() -> Self {
        let mut entries = Vec::new();
        for name in ["World", "Universe", "Galaxy", "Rustaceans"] {
            let id = WorldId::new((entries.len() + 1) as u64);
            entries.push(World::new(id, name).expect("seed world must be valid"));
        }
        Self {
            entries: Mutex::new(entries),
        }
    }

    /// Wraps the store as the module's repository port.
    pub fn as_repository(self) -> Arc<dyn WorldRepository> {
        Arc::new(self)
    }
}

impl WorldRepository for InMemoryWorldRepository {
    fn find_all(&self) -> Vec<World> {
        self.entries.lock().expect("world store").clone()
    }

    fn save(&self, name: &str) -> Result<World, WorldError> {
        let mut entries = self.entries.lock().expect("world store");
        let next_id = entries
            .last()
            .map(|last| WorldId::new(last.id().value() + 1))
            .unwrap_or_else(|| WorldId::new(1));
        let world = World::new(next_id, name)?;
        entries.push(world.clone());
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_four_worlds() {
        let repository = InMemoryWorldRepository::seeded();
        assert_eq!(repository.find_all().len(), 4);
    }

    #[test]
    fn saved_worlds_become_available() {
        let repository = InMemoryWorldRepository::seeded();
        repository.save("Solar System").unwrap();
        let names: Vec<String> = repository
            .find_all()
            .iter()
            .map(|world| world.name().to_string())
            .collect();
        assert!(names.contains(&"Solar System".to_string()));
    }
}
