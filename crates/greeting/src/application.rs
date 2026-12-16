//! Application layer of the Greeting module.
//!
//! `GreetingService` is the module's service interface (the "port"): it holds
//! the use cases. Two implementations are provided here:
//! - `InMemoryGreetingService`: the working mock, holding greetings in memory.
//! - `RealGreetingService`: the real implementation, not developed yet.
//!
//! The composition root chooses which one the application uses.

use crate::domain::Greeting;
use std::sync::RwLock;

/// The use cases of the Greeting module, independent from any technology.
pub trait GreetingService: Send + Sync {
    /// Returns all greetings known to the module.
    fn list_greetings(&self) -> Vec<Greeting>;

    /// Adds a new greeting and returns it with its assigned id.
    fn add_greeting(&self, text: &str) -> Result<Greeting, AddGreetingError>;
}

/// Reasons for which adding a greeting can fail.
#[derive(Debug)]
pub enum AddGreetingError {
    EmptyText,
}

impl std::fmt::Display for AddGreetingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AddGreetingError::EmptyText => write!(f, "A greeting cannot be empty"),
        }
    }
}

/// The working mock: greetings live in memory, seeded with a few entries, and
/// remain available while the application runs.
pub struct InMemoryGreetingService {
    state: RwLock<GreetingState>,
}

struct GreetingState {
    next_id: u32,
    greetings: Vec<Greeting>,
}

impl InMemoryGreetingService {
    /// Creates the service with a few pre-seeded greetings.
    pub fn new() -> Self {
        Self::seeded(vec![
            Greeting { id: 1, text: String::from("Hello") },
            Greeting { id: 2, text: String::from("Good morning") },
            Greeting { id: 3, text: String::from("Hi") },
        ])
    }

    /// Creates the service holding exactly the given greetings.
    pub fn seeded(greetings: Vec<Greeting>) -> Self {
        let next_id = greetings.iter().map(|g| g.id).max().unwrap_or(0) + 1;
        Self { state: RwLock::new(GreetingState { next_id, greetings }) }
    }
}

impl Default for InMemoryGreetingService {
    fn default() -> Self {
        Self::new()
    }
}

impl GreetingService for InMemoryGreetingService {
    fn list_greetings(&self) -> Vec<Greeting> {
        self.state.read().expect("greeting state").greetings.clone()
    }

    fn add_greeting(&self, text: &str) -> Result<Greeting, AddGreetingError> {
        let text = text.trim().to_string();
        if text.is_empty() {
            return Err(AddGreetingError::EmptyText);
        }
        let mut state = self.state.write().expect("greeting state");
        let greeting = Greeting { id: state.next_id, text };
        state.next_id += 1;
        state.greetings.push(greeting.clone());
        Ok(greeting)
    }
}

/// The real implementation, to be developed when real persistence lands.
/// Every method makes it obvious that the feature is not implemented and that
/// the mock should be used instead.
pub struct RealGreetingService;

impl GreetingService for RealGreetingService {
    fn list_greetings(&self) -> Vec<Greeting> {
        unimplemented!(
            "Real persistence for greetings is not implemented yet; use InMemoryGreetingService"
        )
    }

    fn add_greeting(&self, _text: &str) -> Result<Greeting, AddGreetingError> {
        unimplemented!(
            "Real persistence for greetings is not implemented yet; use InMemoryGreetingService"
        )
    }
}
