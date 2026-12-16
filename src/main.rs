//! Composition root of the application.
//!
//! This is the only place aware of both business modules. It wires each
//! module's implementation choice, merges the modules' HTTP routers, and
//! serves the shared frontend.

mod greeting;
mod world;

use std::sync::Arc;

use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;

use crate::greeting::application::in_memory::InMemoryGreetingService;
use crate::greeting::application::not_implemented::NotYetImplementedGreetingService;
use crate::greeting::application::GreetingService;
use crate::greeting::infrastructure::http::{router as greeting_router, GreetingApiState};
use crate::greeting::infrastructure::persistence::InMemoryGreetingRepository;
use crate::world::application::in_memory::InMemoryWorldService;
use crate::world::application::not_implemented::NotYetImplementedWorldService;
use crate::world::application::WorldService;
use crate::world::infrastructure::http::{router as world_router, WorldApiState};
use crate::world::infrastructure::persistence::InMemoryWorldRepository;

/// Address the single deployable unit listens on.
const BIND_ADDRESS: &str = "127.0.0.1:8080";

// ============================================================================
// Implementation selection
//
// This is the single, clearly identified place where the application decides
// which implementation each module uses. Switching a module from the mock to
// the real implementation later is a one-line change here.
// ============================================================================

/// Mock: fully working, in-memory. Use this today.
fn choose_greeting_service() -> Arc<dyn GreetingService> {
    Arc::new(InMemoryGreetingService::new(
        InMemoryGreetingRepository::seeded().as_repository(),
    ))
}

/// Real implementation stub: not developed yet. Switch to it when real
/// greeting persistence exists by returning `Arc::new(
/// NotYetImplementedGreetingService)` (or its future real counterpart).
#[allow(dead_code)]
fn choose_greeting_service_real() -> Arc<dyn GreetingService> {
    Arc::new(NotYetImplementedGreetingService)
}

/// Mock: fully working, in-memory. Use this today.
fn choose_world_service() -> Arc<dyn WorldService> {
    Arc::new(InMemoryWorldService::new(
        InMemoryWorldRepository::seeded().as_repository(),
    ))
}

/// Real implementation stub: not developed yet. Switch to it when real
/// world persistence exists by returning `Arc::new(
/// NotYetImplementedWorldService)` (or its future real counterpart).
#[allow(dead_code)]
fn choose_world_service_real() -> Arc<dyn WorldService> {
    Arc::new(NotYetImplementedWorldService)
}

// ============================================================================
// Wiring
// ============================================================================

#[tokio::main]
async fn main() {
    let greeting_service = choose_greeting_service();
    let world_service = choose_world_service();

    let app = Router::new()
        .merge(greeting_router(GreetingApiState::new(greeting_service)))
        .merge(world_router(WorldApiState::new(world_service)))
        .route("/", get(index))
        .route("/styles.css", get(styles))
        .route("/app.js", get(app_js));

    let listener = tokio::net::TcpListener::bind(BIND_ADDRESS)
        .await
        .expect("bind address");
    println!("TestingIA running on http://{BIND_ADDRESS}");
    axum::serve(listener, app).await.expect("server error");
}

// Shared static frontend, embedded in the single binary.

async fn index() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        include_str!("../frontend/index.html"),
    )
}

async fn styles() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../frontend/styles.css"),
    )
}

async fn app_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../frontend/app.js"),
    )
}
