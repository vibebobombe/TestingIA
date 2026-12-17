//! Modular Monolith - Main entry point
//!
//! This is the composition root that starts the application.

use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use server::ServerCompositionRoot;

#[tokio::main]
async fn main() {
    // Enable info logging
    eprintln!("Starting Modular Monolith Demo...");

    // Build CORS middleware
    let cors = CorsLayer::new()
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_origin(Any);

    // Build the router with modules and static files
    let static_files = ServeDir::new("crates/server/public");

    let app = Router::new()
        .merge(ServerCompositionRoot::build_router())
        .nest_service("/", static_files)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 3000));
    eprintln!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
