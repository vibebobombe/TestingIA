//! Domain layer of the World module.
//!
//! Pure business model: no web framework, no storage, no infrastructure.

use std::fmt;

/// Identifier of a world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorldId(u64);

impl WorldId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn value(&self) -> u64 {
        self.0
    }
}

impl fmt::Display for WorldId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A world is the second half of the displayed message, e.g. "World".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    id: WorldId,
    name: String,
}

/// Domain rule violations for worlds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldError {
    /// A world name must be non-empty and reasonably short.
    InvalidName(String),
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorldError::InvalidName(reason) => write!(f, "invalid world name: {reason}"),
        }
    }
}

impl World {
    /// Maximum accepted length for a world name.
    pub const MAX_NAME_LENGTH: usize = 64;

    pub fn new(id: WorldId, name: impl Into<String>) -> Result<Self, WorldError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(WorldError::InvalidName(
                "world name must not be empty".to_string(),
            ));
        }
        if name.len() > Self::MAX_NAME_LENGTH {
            return Err(WorldError::InvalidName(format!(
                "world name must be at most {} characters",
                Self::MAX_NAME_LENGTH
            )));
        }
        Ok(Self { id, name })
    }

    pub fn id(&self) -> WorldId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_normal_world() {
        let world = World::new(WorldId::new(1), "World");
        assert_eq!(world.unwrap().name(), "World");
    }

    #[test]
    fn rejects_an_empty_world() {
        let world = World::new(WorldId::new(1), "   ");
        assert!(matches!(world, Err(WorldError::InvalidName(_))));
    }
}
