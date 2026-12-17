//! Integration tests of the World module's HTTP API.
//!
//! They exercise the module the way the outside world does: through its
//! public API only — the router built over the service interface.

use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

fn app() -> Router {
    world::api::router(Arc::new(world::application::InMemoryWorldService::new()))
}

async fn body_json(response: axum::response::Response) -> Value {
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    serde_json::from_slice(&bytes).expect("JSON body")
}

#[tokio::test]
async fn lists_the_seeded_worlds() {
    let response = app()
        .oneshot(Request::get("/worlds").body(Body::empty()).expect("request"))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let worlds = body_json(response).await;
    assert_eq!(worlds.as_array().expect("array").len(), 3);
    assert_eq!(worlds[0]["name"], "World");
}

#[tokio::test]
async fn adds_a_world_and_assigns_the_next_id() {
    let response = app()
        .oneshot(
            Request::post("/worlds")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"name": "Solar System"}"#))
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::CREATED);
    let world = body_json(response).await;
    assert_eq!(world["id"], 4);
    assert_eq!(world["name"], "Solar System");
}

#[tokio::test]
async fn rejects_an_empty_world() {
    let response = app()
        .oneshot(
            Request::post("/worlds")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"name": "   "}"#))
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    assert_eq!(bytes, "A world cannot be empty");
}

#[tokio::test]
async fn added_worlds_show_up_in_the_list() {
    let app = app();
    app
        .clone()
        .oneshot(
            Request::post("/worlds")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"name": "Galaxy"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    let response = app
        .oneshot(Request::get("/worlds").body(Body::empty()).expect("request"))
        .await
        .expect("response");

    let worlds = body_json(response).await;
    assert_eq!(worlds.as_array().expect("array").len(), 4);
    assert_eq!(worlds[3]["name"], "Galaxy");
}
