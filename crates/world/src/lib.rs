//! World module - handles world-related business logic.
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
pub use domain::world::{World, WorldId};
pub use application::world_service::{WorldService, WorldServiceFactory};
pub use infrastructure::repository::WorldRepository;
pub use interface::world_router::create_router;
