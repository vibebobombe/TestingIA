//! Greeting service implementation adapting the repository.

use crate::application::GreetingService;
use crate::domain::{Greeting, GreetingId};
use crate::infrastructure::repository::GreetingRepository;
use common::AppResult;

/// Service implementation that adapts a repository.
///
/// This bridges the repository (infrastructure layer) with the
/// service interface (application layer).
#[derive(Clone)]
pub struct GreetingServiceImpl<R: GreetingRepository + Send + Sync> {
    repository: R,
}

impl<R: GreetingRepository + Send + Sync> GreetingServiceImpl<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: GreetingRepository + Send + Sync> GreetingService for GreetingServiceImpl<R> {
    fn list_all(&self) -> AppResult<Vec<Greeting>> {
        self.repository.list_all()
    }

    fn get_by_id(&self, id: GreetingId) -> AppResult<Greeting> {
        self.repository.get_by_id(id)
    }

    fn create(&self, text: String) -> AppResult<Greeting> {
        let greeting = Greeting::new(text);
        self.repository.create(greeting)
    }

    fn delete(&self, id: GreetingId) -> AppResult<()> {
        self.repository.delete(id)
    }
}
