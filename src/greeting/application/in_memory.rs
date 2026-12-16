//! Mock implementation of the greeting use cases, backed by the in-memory
//! persistence layer.

use std::sync::Arc;

use crate::greeting::application::{
    GreetingRepository, GreetingService, GreetingServiceError,
};
use crate::greeting::domain::{Greeting, GreetingId};

/// Fully working mock: delegates to the in-memory repository, so all use
/// cases work end to end for as long as the application runs.
pub struct InMemoryGreetingService {
    repository: Arc<dyn GreetingRepository>,
}

impl InMemoryGreetingService {
    pub fn new(repository: Arc<dyn GreetingRepository>) -> Self {
        Self { repository }
    }
}

impl GreetingService for InMemoryGreetingService {
    fn list_greetings(&self) -> Result<Vec<Greeting>, GreetingServiceError> {
        Ok(self.repository.find_all())
    }

    fn add_greeting(&self, text: &str) -> Result<Greeting, GreetingServiceError> {
        Ok(self.repository.save(text)?)
    }

    fn get_greeting(&self, id: GreetingId) -> Result<Greeting, GreetingServiceError> {
        self.repository
            .find_all()
            .into_iter()
            .find(|greeting| greeting.id() == id)
            .ok_or(GreetingServiceError::NotFound)
    }
}
