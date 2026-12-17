//! Composition root of the application: the only place that knows both the
//! Greeting module and the World module.
//!
//! It wires the modules together — it mounts each module's API under `/api`,
//! chooses each module's service implementation, and serves the frontend and
//! the APIs from a single binary.

use std::path::Path;
use std::sync::Arc;
use tower_http::services::ServeDir;

/// Folder holding the built Angular frontend, served as static files. Can be
/// overridden with the `TESTINGIA_FRONTEND_FOLDER` environment variable.
const DEFAULT_FRONTEND_FOLDER: &str = "frontend/dist/shell/browser";

/// Port the application listens on. Can be overridden with the
/// `TESTINGIA_PORT` environment variable.
const DEFAULT_PORT: u16 = 8080;

#[tokio::main]
async fn main() {
    let frontend_folder = frontend_folder();
    ensure_frontend_exists(&frontend_folder);
    let port = port();

    let greeting_service = pick_greeting_service();
    let world_service = pick_world_service();

    let module_apis =
        greeting::api::router(greeting_service).merge(world::api::router(world_service));

    let app = axum::Router::new()
        .nest("/api", module_apis)
        .fallback_service(ServeDir::new(&frontend_folder));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .expect("could not bind the port");
    println!("TestingIA listening on http://localhost:{port}");
    axum::serve(listener, app)
        .with_graceful_shutdown(wait_for_shutdown_signal())
        .await
        .expect("server stopped unexpectedly");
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

fn frontend_folder() -> String {
    std::env::var("TESTINGIA_FRONTEND_FOLDER")
        .unwrap_or_else(|_| DEFAULT_FRONTEND_FOLDER.into())
}

fn port() -> u16 {
    std::env::var("TESTINGIA_PORT")
        .ok()
        .and_then(|port| port.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

/// Fails fast, with a clear message, when the frontend build is missing:
/// the API would work, but the application would look broken.
fn ensure_frontend_exists(frontend_folder: &str) {
    let index = Path::new(frontend_folder).join("index.html");
    if !index.is_file() {
        eprintln!(
            "No frontend build found at '{frontend_folder}' (missing index.html). \
             Run \"scripts/build.sh\" first, or set TESTINGIA_FRONTEND_FOLDER."
        );
        std::process::exit(1);
    }
}

async fn wait_for_shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("could not listen for the shutdown signal");
    println!("Shutting down");
}
