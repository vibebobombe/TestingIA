//! Interface layer of the Greeting module: HTTP API.
//!
//! The module owns its API: all greeting routes are mounted under
//! `/api/greetings`. Handlers only translate HTTP into use-case calls.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::greeting::application::{GreetingService, GreetingServiceError};
use crate::greeting::domain::Greeting;

/// HTTP state of the greeting module: the chosen use-case implementation.
#[derive(Clone)]
pub struct GreetingApiState {
    service: Arc<dyn GreetingService>,
}

impl GreetingApiState {
    pub fn new(service: Arc<dyn GreetingService>) -> Self {
        Self { service }
    }
}

#[derive(Serialize)]
struct GreetingResponse {
    id: u64,
    text: String,
}

impl From<&Greeting> for GreetingResponse {
    fn from(greeting: &Greeting) -> Self {
        Self {
            id: greeting.id().value(),
            text: greeting.text().to_string(),
        }
    }
}

#[derive(Deserialize)]
struct AddGreetingRequest {
    text: String,
}

/// Builds the greeting module's HTTP router.
pub fn router(state: GreetingApiState) -> Router {
    Router::new()
        .route("/api/greetings", get(list_greetings).post(add_greeting))
        .route("/api/greetings/:id", get(get_greeting))
        .with_state(state)
}

async fn list_greetings(
    State(state): State<GreetingApiState>,
) -> Result<Json<Vec<GreetingResponse>>, GreetingApiError> {
    let greetings = state.service.list_greetings()?;
    Ok(Json(
        greetings.iter().map(GreetingResponse::from).collect(),
    ))
}

async fn add_greeting(
    State(state): State<GreetingApiState>,
    Json(request): Json<AddGreetingRequest>,
) -> Result<(StatusCode, Json<GreetingResponse>), GreetingApiError> {
    let greeting = state.service.add_greeting(&request.text)?;
    Ok((
        StatusCode::CREATED,
        Json(GreetingResponse::from(&greeting)),
    ))
}

async fn get_greeting(
    State(state): State<GreetingApiState>,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> Result<Json<GreetingResponse>, GreetingApiError> {
    let greeting = state.service.get_greeting(crate::greeting::domain::GreetingId::new(id))?;
    Ok(Json(GreetingResponse::from(&greeting)))
}

/// Translates use-case errors into HTTP responses.
struct GreetingApiError(GreetingServiceError);

impl IntoResponse for GreetingApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self.0 {
            GreetingServiceError::NotFound => StatusCode::NOT_FOUND,
            GreetingServiceError::InvalidInput(_) => StatusCode::BAD_REQUEST,
            GreetingServiceError::NotImplemented => StatusCode::NOT_IMPLEMENTED,
        };
        (status, self.0.to_string()).into_response()
    }
}

impl From<GreetingServiceError> for GreetingApiError {
    fn from(error: GreetingServiceError) -> Self {
        Self(error)
    }
}
