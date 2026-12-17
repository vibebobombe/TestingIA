//! Interface layer of the World module: its HTTP API.
//!
//! This is the only place where the module touches HTTP: it translates
//! between JSON messages and the application layer's use cases.

use crate::application::{AddWorldError, WorldService};
use crate::domain::World;
use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use std::sync::Arc;

/// Builds the module's routes. They are relative: the composition root mounts
/// them under `/api`.
pub fn router(service: Arc<dyn WorldService>) -> Router {
    Router::new()
        .route("/worlds", get(list_worlds).post(add_world))
        .with_state(service)
}

#[derive(serde::Serialize)]
struct WorldResponse {
    id: u32,
    name: String,
}

impl From<World> for WorldResponse {
    fn from(world: World) -> Self {
        WorldResponse {
            id: world.id,
            name: world.name,
        }
    }
}

#[derive(serde::Deserialize)]
struct AddWorldRequest {
    name: String,
}

async fn list_worlds(
    State(service): State<Arc<dyn WorldService>>,
) -> Json<Vec<WorldResponse>> {
    let worlds = service
        .list_worlds()
        .into_iter()
        .map(WorldResponse::from)
        .collect();
    Json(worlds)
}

async fn add_world(
    State(service): State<Arc<dyn WorldService>>,
    Json(request): Json<AddWorldRequest>,
) -> Result<(StatusCode, Json<WorldResponse>), (StatusCode, String)> {
    match service.add_world(&request.name) {
        Ok(world) => Ok((StatusCode::CREATED, Json(world.into()))),
        Err(AddWorldError::EmptyName) => Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            AddWorldError::EmptyName.to_string(),
        )),
    }
}
