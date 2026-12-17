//! World entity and related domain types.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a world.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
)]
#[serde(transparent)]
pub struct WorldId(Uuid);

impl WorldId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn to_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for WorldId {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Uuid> for WorldId {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl std::fmt::Display for WorldId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A world name/message component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct World {
    /// Unique identifier for this world.
    pub id: WorldId,
    /// The world name (e.g., "World", "Universe").
    pub name: String,
}

impl World {
    /// Create a new world with the given name.
    pub fn new(name: String) -> Self {
        Self {
            id: WorldId::new(),
            name,
        }
    }

    /// Create a world with a specific ID (used for deserialization).
    pub fn with_id(id: WorldId, name: String) -> Self {
        Self { id, name }
    }

    /// Create a world with a specific ID and name (used for seeding).
    pub fn with_text(name: String) -> Self {
        Self {
            id: WorldId::new(),
            name,
        }
    }
}
