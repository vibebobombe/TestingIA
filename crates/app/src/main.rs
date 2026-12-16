//! Composition root of the application: the only place that knows both the
//! Greeting module and the World module.
//!
//! It wires the modules together — it mounts each module's API under `/api`,
//! chooses each module's service implementation, and serves the frontend and
//! the APIs from a single binary.

use std::sync::Arc;
use tower_http::services::ServeDir;

/// Folder holding the built Angular frontend, served as static files.
const FRONTEND_FOLDER: &str = "frontend/dist/frontend/browser";

/// Port the application listens on.
const PORT: u16 = 8080;

#[tokio::main]
async fn main() {
    let greeting_service = pick_greeting_service();
    let world_service = pick_world_service();

    let module_apis = greeting::api::router(greeting_service)
        .merge(world::api::router(world_service));

    let app = axum::Router::new()
        .nest("/api", module_apis)
        .fallback_service(ServeDir::new(FRONTEND_FOLDER));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", PORT))
        .await
        .expect("could not bind the port");
    println!("TestingIA listening on http://localhost:{PORT}");
    axum::serve(listener, app).await.expect("server stopped unexpectedly");
}

/// Single switch point for the Greeting module: change one line here to move
/// from the mock to the real implementation.
fn pick_greeting_service() -> Arc<dyn greeting::application::GreetingService> {
    // Mock (current state). Later, replace with:
    // Arc::new(greeting::application::RealGreetingService)
    Arc::new(greeting::application::InMemoryGreetingService::new())
}

/// Single switch point for the World module: change one line here to move
/// from the mock to the real implementation.
fn pick_world_service() -> Arc<dyn world::application::WorldService> {
    // Mock (current state). Later, replace with:
    // Arc::new(world::application::RealWorldService)
    Arc::new(world::application::InMemoryWorldService::new())
}
