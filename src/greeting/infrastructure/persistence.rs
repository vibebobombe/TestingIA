//! Persistence layer of the Greeting module.
//!
//! Current state: a mocked, in-memory implementation of the
//! [`GreetingRepository`] port, pre-seeded with a few entries. A real
//! (database-backed) implementation will replace it later.

use std::sync::{Arc, Mutex};

use crate::greeting::application::GreetingRepository;
use crate::greeting::domain::{Greeting, GreetingError, GreetingId};

/// In-memory greeting store. Data lives for as long as the application runs.
pub struct InMemoryGreetingRepository {
    entries: Mutex<Vec<Greeting>>,
}

impl InMemoryGreetingRepository {
    /// Creates a store pre-seeded with a few greetings.
    pub fn seeded() -> Self {
        let mut entries = Vec::new();
        for text in ["Hello", "Good morning", "Hi", "Greetings"] {
            let id = GreetingId::new((entries.len() + 1) as u64);
            entries.push(Greeting::new(id, text).expect("seed greeting must be valid"));
        }
        Self {
            entries: Mutex::new(entries),
        }
    }

    /// Wraps the store as the module's repository port.
    pub fn as_repository(self) -> Arc<dyn GreetingRepository> {
        Arc::new(self)
    }
}

impl GreetingRepository for InMemoryGreetingRepository {
    fn find_all(&self) -> Vec<Greeting> {
        self.entries.lock().expect("greeting store").clone()
    }

    fn save(&self, text: &str) -> Result<Greeting, GreetingError> {
        let mut entries = self.entries.lock().expect("greeting store");
        let next_id = entries
            .last()
            .map(|last| GreetingId::new(last.id().value() + 1))
            .unwrap_or_else(|| GreetingId::new(1));
        let greeting = Greeting::new(next_id, text)?;
        entries.push(greeting.clone());
        Ok(greeting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_four_greetings() {
        let repository = InMemoryGreetingRepository::seeded();
        assert_eq!(repository.find_all().len(), 4);
    }

    #[test]
    fn saved_greetings_become_available() {
        let repository = InMemoryGreetingRepository::seeded();
        repository.save("Howdy").unwrap();
        let texts: Vec<String> = repository
            .find_all()
            .iter()
            .map(|greeting| greeting.text().to_string())
            .collect();
        assert!(texts.contains(&"Howdy".to_string()));
    }
}
