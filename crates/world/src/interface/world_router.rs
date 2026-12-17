//! HTTP API for the world module.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
    routing::{delete, get, post},
    Router,
};
use serde::{Deserialize, Serialize};

use crate::application::WorldService;
use crate::domain::World;

/// Request body for creating a new world.
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateWorldRequest {
    pub name: String,
}

/// Response body for a world.
#[derive(Debug, Serialize)]
pub struct WorldResponse {
    pub id: String,
    pub name: String,
}

impl From<World> for WorldResponse {
    fn from(world: World) -> Self {
        Self {
            id: world.id.to_uuid().to_string(),
            name: world.name,
        }
    }
}

/// Create a router for the world API.
pub fn create_router<S>(service: S) -> Router
where
    S: WorldService + 'static + Send + Sync + Clone,
{
    Router::new()
        .route("/worlds", get(list_worlds::<S>))
        .route("/worlds/{id}", get(get_world::<S>))
        .route("/worlds", post(create_world::<S>))
        .route("/worlds/{id}", delete(delete_world::<S>))
        .with_state(service)
}

/// GET /worlds - List all worlds.
async fn list_worlds<S>(
    State(service): State<S>,
) -> Result<Json<Vec<WorldResponse>>, (StatusCode, String)>
where
    S: WorldService,
{
    let worlds = service
        .list_all()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let responses: Vec<WorldResponse> = worlds.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

/// GET /worlds/{id} - Get a world by ID.
async fn get_world<S>(
    Path(id): Path<String>,
    State(service): State<S>,
) -> Result<Json<WorldResponse>, (StatusCode, String)>
where
    S: WorldService,
{
    let world_id = uuid::Uuid::parse_str(&id)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid ID: {}", e)))?;

    let world = service
        .get_by_id(world_id.into())
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    Ok(Json(world.into()))
}

/// POST /worlds - Create a new world.
async fn create_world<S>(
    State(service): State<S>,
    Json(request): Json<CreateWorldRequest>,
) -> Result<(StatusCode, Json<WorldResponse>), (StatusCode, String)>
where
    S: WorldService,
{
    if request.name.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Name cannot be empty".to_string(),
        ));
    }

    let world = service
        .create(request.name)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(world.into())))
}

/// DELETE /worlds/{id} - Delete a world.
async fn delete_world<S>(
    Path(id): Path<String>,
    State(service): State<S>,
) -> Result<StatusCode, (StatusCode, String)>
where
    S: WorldService,
{
    let world_id = uuid::Uuid::parse_str(&id)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid ID: {}", e)))?;

    service
        .delete(world_id.into())
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
