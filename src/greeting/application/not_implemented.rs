//! Stub of the real greeting implementation: every use case reports that the
//! feature is not implemented yet.

use crate::greeting::application::{GreetingService, GreetingServiceError};
use crate::greeting::domain::{Greeting, GreetingId};

/// Real implementation stub. Not developed yet: each method clearly
/// indicates that real greeting persistence is not implemented and that the
/// in-memory mock should be used instead.
pub struct NotYetImplementedGreetingService;

impl GreetingService for NotYetImplementedGreetingService {
    fn list_greetings(&self) -> Result<Vec<Greeting>, GreetingServiceError> {
        Err(GreetingServiceError::NotImplemented)
    }

    fn add_greeting(&self, _text: &str) -> Result<Greeting, GreetingServiceError> {
        Err(GreetingServiceError::NotImplemented)
    }

    fn get_greeting(&self, _id: GreetingId) -> Result<Greeting, GreetingServiceError> {
        Err(GreetingServiceError::NotImplemented)
    }
}
