//! Persistence layer: where greetings are stored.
//!
//! It implements the `GreetingRepository` port declared by the application
//! layer. Today only the working mock exists — an in-memory repository,
//! seeded with a few entries. A real implementation (database, files, ...)
//! will be added here later, without touching the other layers.

use crate::domain::Greeting;
use std::sync::RwLock;

/// The working mock: greetings live in memory and remain available while the
/// application runs.
pub struct InMemoryGreetingRepository {
    state: RwLock<GreetingState>,
}

struct GreetingState {
    next_id: u32,
    greetings: Vec<Greeting>,
}

impl InMemoryGreetingRepository {
    /// Creates the repository with a few pre-seeded greetings.
    pub fn new() -> Self {
        let seed = |id, text| Greeting::new(id, text).expect("seed greetings are valid");
        Self::seeded(vec![
            seed(1, "Hello"),
            seed(2, "Good morning"),
            seed(3, "Hi"),
        ])
    }

    /// Creates the repository holding exactly the given greetings.
    pub fn seeded(greetings: Vec<Greeting>) -> Self {
        let next_id = greetings.iter().map(|g| g.id).max().unwrap_or(0) + 1;
        Self { state: RwLock::new(GreetingState { next_id, greetings }) }
    }
}

impl Default for InMemoryGreetingRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::application::GreetingRepository for InMemoryGreetingRepository {
    fn all(&self) -> Vec<Greeting> {
        self.state.read().expect("greeting state").greetings.clone()
    }

    fn save(&self, greeting: Greeting) {
        self.state.write().expect("greeting state").greetings.push(greeting);
    }

    fn next_id(&self) -> u32 {
        let mut state = self.state.write().expect("greeting state");
        let id = state.next_id;
        state.next_id += 1;
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::GreetingRepository as _;

    #[test]
    fn seeds_three_greetings() {
        let repository = InMemoryGreetingRepository::new();
        assert_eq!(repository.all().len(), 3);
        assert_eq!(repository.next_id(), 4);
    }

    #[test]
    fn continues_id_numbering_after_the_seeds() {
        let repository = InMemoryGreetingRepository::seeded(vec![
            Greeting::new(42, "Hello").expect("valid"),
        ]);
        assert_eq!(repository.next_id(), 43);
    }

    #[test]
    fn saves_and_returns_stored_greetings() {
        let repository = InMemoryGreetingRepository::new();
        let greeting = Greeting::new(4, "Howdy").expect("valid");
        repository.save(greeting.clone());
        assert!(repository.all().contains(&greeting));
    }
}
