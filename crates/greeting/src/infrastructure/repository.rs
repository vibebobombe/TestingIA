//! Greeting repository implementations

use std::sync::{Arc, RwLock};

use common::AppResult;

use crate::domain::greeting::{Greeting, GreetingId};

// Define the trait in the infrastructure layer

/// Greeting repository trait - defines the persistence interface
pub trait GreetingRepository: Send + Sync {
    fn list_all(&self) -> AppResult<Vec<Greeting>>;
    fn get_by_id(&self, id: GreetingId) -> AppResult<Greeting>;
    fn create(&self, greeting: Greeting) -> AppResult<Greeting>;
    fn delete(&self, id: GreetingId) -> AppResult<()>;
}

/// In-memory mock implementation with seeded data
#[derive(Clone)]
pub struct MockGreetingRepository {
    greetings: Arc<RwLock<Vec<Greeting>>>,
}

impl MockGreetingRepository {
    pub fn new() -> Self {
        let greetings = vec![
            Greeting::new("Hello".to_string()),
            Greeting::new("Good morning".to_string()),
            Greeting::new("Good evening".to_string()),
            Greeting::new("Welcome".to_string()),
        ];
        MockGreetingRepository {
            greetings: Arc::new(RwLock::new(greetings)),
        }
    }
}

impl Default for MockGreetingRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl GreetingRepository for MockGreetingRepository {
    fn list_all(&self) -> AppResult<Vec<Greeting>> {
        Ok(self
            .greetings
            .read()
            .map(|g| g.clone())
            .map_err(|e| common::AppError::Internal(e.to_string()))?)
    }

    fn get_by_id(&self, id: GreetingId) -> AppResult<Greeting> {
        self.greetings
            .read()
            .map(|g| {
                g.iter()
                    .find(|greeting| greeting.id == id)
                    .cloned()
                    .ok_or(common::AppError::NotFound(format!(
                        "Greeting with id {} not found",
                        id
                    )))
            })
            .map_err(|e| common::AppError::Internal(e.to_string()))?
    }

    fn create(&self, greeting: Greeting) -> AppResult<Greeting> {
        Ok(self
            .greetings
            .write()
            .map(|mut g| {
                g.push(greeting.clone());
                greeting
            })
            .map_err(|e| common::AppError::Internal(e.to_string()))?)
    }

    fn delete(&self, id: GreetingId) -> AppResult<()> {
        let mut greetings = self
            .greetings
            .write()
            .map_err(|e| common::AppError::Internal(e.to_string()))?;

        let pos = greetings
            .iter()
            .position(|g| g.id == id)
            .ok_or(common::AppError::NotFound(format!(
                "Greeting with id {} not found",
                id
            )))?;

        greetings.remove(pos);
        Ok(())
    }
}

/// Stub implementation for features not yet implemented
pub struct StubGreetingRepository;

impl StubGreetingRepository {
    pub fn new() -> Self {
        StubGreetingRepository
    }
}

impl Default for StubGreetingRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl GreetingRepository for StubGreetingRepository {
    fn list_all(&self) -> AppResult<Vec<Greeting>> {
        Err(common::AppError::Internal(
            "Stub: Greeting repository not implemented".to_string(),
        ))
    }

    fn get_by_id(&self, _id: GreetingId) -> AppResult<Greeting> {
        Err(common::AppError::Internal(
            "Stub: Greeting repository not implemented".to_string(),
        ))
    }

    fn create(&self, _greeting: Greeting) -> AppResult<Greeting> {
        Err(common::AppError::Internal(
            "Stub: Greeting repository not implemented".to_string(),
        ))
    }

    fn delete(&self, _id: GreetingId) -> AppResult<()> {
        Err(common::AppError::Internal(
            "Stub: Greeting repository not implemented".to_string(),
        ))
    }
}
