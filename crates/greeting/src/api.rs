//! Interface layer of the Greeting module: its HTTP API.
//!
//! This is the only place where the module touches HTTP: it translates
//! between JSON messages and the application layer's use cases.

use crate::application::{AddGreetingError, GreetingService};
use crate::domain::Greeting;
use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use std::sync::Arc;

/// Builds the module's routes. They are relative: the composition root mounts
/// them under `/api`.
pub fn router(service: Arc<dyn GreetingService>) -> Router {
    Router::new()
        .route("/greetings", get(list_greetings).post(add_greeting))
        .with_state(service)
}

#[derive(serde::Serialize)]
struct GreetingResponse {
    id: u32,
    text: String,
}

impl From<Greeting> for GreetingResponse {
    fn from(greeting: Greeting) -> Self {
        GreetingResponse {
            id: greeting.id,
            text: greeting.text,
        }
    }
}

#[derive(serde::Deserialize)]
struct AddGreetingRequest {
    text: String,
}

async fn list_greetings(
    State(service): State<Arc<dyn GreetingService>>,
) -> Json<Vec<GreetingResponse>> {
    let greetings = service
        .list_greetings()
        .into_iter()
        .map(GreetingResponse::from)
        .collect();
    Json(greetings)
}

async fn add_greeting(
    State(service): State<Arc<dyn GreetingService>>,
    Json(request): Json<AddGreetingRequest>,
) -> Result<(StatusCode, Json<GreetingResponse>), (StatusCode, String)> {
    match service.add_greeting(&request.text) {
        Ok(greeting) => Ok((StatusCode::CREATED, Json(greeting.into()))),
        Err(AddGreetingError::EmptyText) => Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            AddGreetingError::EmptyText.to_string(),
        )),
    }
}
