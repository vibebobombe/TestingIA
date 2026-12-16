/// A greeting is the first part of the displayed message, for example
/// "Hello" in "Hello, World!".
///
/// The domain layer knows nothing about HTTP, JSON or persistence.
#[derive(Debug, Clone, PartialEq)]
pub struct Greeting {
    pub id: u32,
    pub text: String,
}
