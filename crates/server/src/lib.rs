//! Server library - Composition root for the modular monolith.
//!
//! This module contains the composition root that wires together:
//! - The greeting module
//! - The world module
//! - The shared infrastructure

use axum::Router;
use greeting::interface::greeting_router::create_router as greeting_router;
use greeting::infrastructure::{GreetingServiceImpl, MockGreetingRepository};
use world::interface::world_router::create_router as world_router;
use world::infrastructure::{WorldServiceImpl, MockWorldRepository};

/// Composition root that builds the application's infrastructure.
///
/// This is the single place where all modules are wired together.
/// It decides which persistence implementations to use (mock or stub).
pub struct ServerCompositionRoot;

impl ServerCompositionRoot {
    /// Build the application's router.
    ///
    /// This configures both modules with their chosen persistence layer.
    pub fn build_router() -> Router {
        // Greeting module with mock persistence
        let (greeting_service, _greeting_persistence) =
            Self::build_greeting_module();

        // World module with mock persistence
        let (world_service, _world_persistence) = Self::build_world_module();

        // Combine both module routers
        let api_router = greeting_router(greeting_service)
            .merge(world_router(world_service));

        Router::new()
            .nest("/api", api_router)
    }

    /// Build the greeting module's infrastructure.
    ///
    /// The switch point for choosing between mock and real implementations.
    fn build_greeting_module() -> (
        GreetingServiceImpl<MockGreetingRepository>,
        MockGreetingRepository,
    ) {
        // Switch point: Change MOCK to STUB to use the real implementation stub
        //
        // To use real persistence in the future:
        // 1. Implement StubGreetingRepository with real storage
        // 2. Change this to use StubGreetingRepository::new()
        let persistence = MockGreetingRepository::new();
        let service = GreetingServiceImpl::new(persistence.clone());
        (service, persistence)
    }

    /// Build the world module's infrastructure.
    fn build_world_module() -> (
        WorldServiceImpl<MockWorldRepository>,
        MockWorldRepository,
    ) {
        // Switch point: Same pattern as greeting module
        let persistence = MockWorldRepository::new();
        let service = WorldServiceImpl::new(persistence.clone());
        (service, persistence)
    }
}
