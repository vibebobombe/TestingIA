//! Domain layer: what a world is, and the rules it must obey.
//!
//! This layer depends on nothing — no web framework, no storage, no
//! serialization. It is the innermost layer; every other layer may use it.

/// A world is the second part of the displayed message, for example
/// "World" in "Hello, World!".
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    pub id: u32,
    pub name: String,
}

/// Reasons for which a world can be invalid.
#[derive(Debug)]
pub enum WorldError {
    EmptyName,
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorldError::EmptyName => write!(f, "A world cannot be empty"),
        }
    }
}

impl World {
    /// Creates a world, enforcing the domain rule: a world has a name.
    /// Surrounding whitespace is not part of the name.
    pub fn new(id: u32, name: &str) -> Result<Self, WorldError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(WorldError::EmptyName);
        }
        Ok(World {
            id,
            name: name.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_meaningful_name() {
        let world = World::new(1, "World").expect("meaningful name is valid");
        assert_eq!(world.id, 1);
        assert_eq!(world.name, "World");
    }

    #[test]
    fn trims_surrounding_whitespace() {
        let world = World::new(1, "  World  ").expect("name is valid after trimming");
        assert_eq!(world.name, "World");
    }

    #[test]
    fn rejects_empty_name() {
        assert!(matches!(World::new(1, ""), Err(WorldError::EmptyName)));
    }

    #[test]
    fn rejects_whitespace_only_name() {
        assert!(matches!(World::new(1, "   "), Err(WorldError::EmptyName)));
    }
}
