//! Greeting module - handles greeting-related business logic.
//!
//! This module follows Clean Architecture with four layers:
//! - Domain: Entity definitions and domain rules
//! - Application: Use cases and application services
//! - Infrastructure: Persistence implementations (mock and stub)
//! - Interface: HTTP API exposure

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod interface;

// Re-export key types for external use
pub use domain::greeting::{Greeting, GreetingId};
pub use application::greeting_service::{GreetingService, GreetingServiceFactory};
pub use infrastructure::repository::GreetingRepository;
pub use interface::greeting_router::create_router;
