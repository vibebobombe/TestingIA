//! HTTP API for the greeting module.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
    routing::{delete, get, post},
    Router,
};
use serde::{Deserialize, Serialize};

use crate::application::GreetingService;
use crate::domain::Greeting;

/// Request body for creating a new greeting.
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateGreetingRequest {
    pub text: String,
}

/// Response body for a greeting.
#[derive(Debug, Serialize)]
pub struct GreetingResponse {
    pub id: String,
    pub text: String,
}

impl From<Greeting> for GreetingResponse {
    fn from(greeting: Greeting) -> Self {
        Self {
            id: greeting.id.to_uuid().to_string(),
            text: greeting.text,
        }
    }
}

/// Create a router for the greeting API.
///
/// The service is injected via state.
pub fn create_router<S>(service: S) -> Router
where
    S: GreetingService + 'static + Send + Sync + Clone,
{
    Router::new()
        .route("/greetings", get(list_greetings::<S>))
        .route("/greetings/{id}", get(get_greeting::<S>))
        .route("/greetings", post(create_greeting::<S>))
        .route("/greetings/{id}", delete(delete_greeting::<S>))
        .with_state(service)
}

/// GET /greetings - List all greetings.
async fn list_greetings<S>(
    State(service): State<S>,
) -> Result<Json<Vec<GreetingResponse>>, (StatusCode, String)>
where
    S: GreetingService,
{
    let greetings = service
        .list_all()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let responses: Vec<GreetingResponse> = greetings.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

/// GET /greetings/{id} - Get a greeting by ID.
async fn get_greeting<S>(
    Path(id): Path<String>,
    State(service): State<S>,
) -> Result<Json<GreetingResponse>, (StatusCode, String)>
where
    S: GreetingService,
{
    let greeting_id = uuid::Uuid::parse_str(&id)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid ID: {}", e)))?;

    let greeting = service
        .get_by_id(greeting_id.into())
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    Ok(Json(greeting.into()))
}

/// POST /greetings - Create a new greeting.
async fn create_greeting<S>(
    State(service): State<S>,
    Json(request): Json<CreateGreetingRequest>,
) -> Result<(StatusCode, Json<GreetingResponse>), (StatusCode, String)>
where
    S: GreetingService,
{
    if request.text.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Text cannot be empty".to_string(),
        ));
    }

    let greeting = service
        .create(request.text)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(greeting.into())))
}

/// DELETE /greetings/{id} - Delete a greeting.
async fn delete_greeting<S>(
    Path(id): Path<String>,
    State(service): State<S>,
) -> Result<StatusCode, (StatusCode, String)>
where
    S: GreetingService,
{
    let greeting_id = uuid::Uuid::parse_str(&id)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid ID: {}", e)))?;

    service
        .delete(greeting_id.into())
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
