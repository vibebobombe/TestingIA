//! Interface layer of the World module: HTTP API.
//!
//! The module owns its API: all world routes are mounted under
//! `/api/worlds`. Handlers only translate HTTP into use-case calls.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::world::application::{WorldService, WorldServiceError};
use crate::world::domain::World;

/// HTTP state of the world module: the chosen use-case implementation.
#[derive(Clone)]
pub struct WorldApiState {
    service: Arc<dyn WorldService>,
}

impl WorldApiState {
    pub fn new(service: Arc<dyn WorldService>) -> Self {
        Self { service }
    }
}

#[derive(Serialize)]
struct WorldResponse {
    id: u64,
    name: String,
}

impl From<&World> for WorldResponse {
    fn from(world: &World) -> Self {
        Self {
            id: world.id().value(),
            name: world.name().to_string(),
        }
    }
}

#[derive(Deserialize)]
struct AddWorldRequest {
    name: String,
}

/// Builds the world module's HTTP router.
pub fn router(state: WorldApiState) -> Router {
    Router::new()
        .route("/api/worlds", get(list_worlds).post(add_world))
        .route("/api/worlds/:id", get(get_world))
        .with_state(state)
}

async fn list_worlds(
    State(state): State<WorldApiState>,
) -> Result<Json<Vec<WorldResponse>>, WorldApiError> {
    let worlds = state.service.list_worlds()?;
    Ok(Json(worlds.iter().map(WorldResponse::from).collect()))
}

async fn add_world(
    State(state): State<WorldApiState>,
    Json(request): Json<AddWorldRequest>,
) -> Result<(StatusCode, Json<WorldResponse>), WorldApiError> {
    let world = state.service.add_world(&request.name)?;
    Ok((StatusCode::CREATED, Json(WorldResponse::from(&world))))
}

async fn get_world(
    State(state): State<WorldApiState>,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> Result<Json<WorldResponse>, WorldApiError> {
    let world = state.service.get_world(crate::world::domain::WorldId::new(id))?;
    Ok(Json(WorldResponse::from(&world)))
}

/// Translates use-case errors into HTTP responses.
struct WorldApiError(WorldServiceError);

impl IntoResponse for WorldApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self.0 {
            WorldServiceError::NotFound => StatusCode::NOT_FOUND,
            WorldServiceError::InvalidInput(_) => StatusCode::BAD_REQUEST,
            WorldServiceError::NotImplemented => StatusCode::NOT_IMPLEMENTED,
        };
        (status, self.0.to_string()).into_response()
    }
}

impl From<WorldServiceError> for WorldApiError {
    fn from(error: WorldServiceError) -> Self {
        Self(error)
    }
}
