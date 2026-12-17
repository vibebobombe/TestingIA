//! Greeting entity and related domain types.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a greeting.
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
pub struct GreetingId(Uuid);

impl GreetingId {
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

impl Default for GreetingId {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Uuid> for GreetingId {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl std::fmt::Display for GreetingId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A greeting message template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Greeting {
    /// Unique identifier for this greeting.
    pub id: GreetingId,
    /// The greeting text (e.g., "Hello", "Good morning").
    pub text: String,
}

impl Greeting {
    /// Create a new greeting with the given text.
    pub fn new(text: String) -> Self {
        Self {
            id: GreetingId::new(),
            text,
        }
    }

    /// Create a greeting with a specific ID (used for deserialization).
    pub fn with_id(id: GreetingId, text: String) -> Self {
        Self { id, text }
    }

    /// Create a greeting with a specific ID and text (used for seeding).
    pub fn with_text(text: String) -> Self {
        Self {
            id: GreetingId::new(),
            text,
        }
    }
}
