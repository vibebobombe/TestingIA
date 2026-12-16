/// A world is the second part of the displayed message, for example
/// "World" in "Hello, World!".
///
/// The domain layer knows nothing about HTTP, JSON or persistence.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    pub id: u32,
    pub name: String,
}
