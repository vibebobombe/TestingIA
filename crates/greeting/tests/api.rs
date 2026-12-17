//! Integration tests of the Greeting module's HTTP API.
//!
//! They exercise the module the way the outside world does: through its
//! public API only — the router built over the service interface.

use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

fn app() -> Router {
    greeting::api::router(Arc::new(
        greeting::application::InMemoryGreetingService::new(),
    ))
}

async fn body_json(response: axum::response::Response) -> Value {
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    serde_json::from_slice(&bytes).expect("JSON body")
}

#[tokio::test]
async fn lists_the_seeded_greetings() {
    let response = app()
        .oneshot(Request::get("/greetings").body(Body::empty()).expect("request"))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let greetings = body_json(response).await;
    assert_eq!(greetings.as_array().expect("array").len(), 3);
    assert_eq!(greetings[0]["text"], "Hello");
}

#[tokio::test]
async fn adds_a_greeting_and_assigns_the_next_id() {
    let response = app()
        .oneshot(
            Request::post("/greetings")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"text": "Good evening"}"#))
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::CREATED);
    let greeting = body_json(response).await;
    assert_eq!(greeting["id"], 4);
    assert_eq!(greeting["text"], "Good evening");
}

#[tokio::test]
async fn rejects_an_empty_greeting() {
    let response = app()
        .oneshot(
            Request::post("/greetings")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"text": "   "}"#))
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    assert_eq!(bytes, "A greeting cannot be empty");
}

#[tokio::test]
async fn added_greetings_show_up_in_the_list() {
    let app = app();
    app.clone()
        .oneshot(
            Request::post("/greetings")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"text": "Howdy"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    let response = app
        .oneshot(Request::get("/greetings").body(Body::empty()).expect("request"))
        .await
        .expect("response");

    let greetings = body_json(response).await;
    assert_eq!(greetings.as_array().expect("array").len(), 4);
    assert_eq!(greetings[3]["text"], "Howdy");
}
