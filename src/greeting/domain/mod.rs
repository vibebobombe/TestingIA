//! Domain layer of the Greeting module.
//!
//! Pure business model: no web framework, no storage, no infrastructure.

use std::fmt;

/// Identifier of a greeting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GreetingId(u64);

impl GreetingId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn value(&self) -> u64 {
        self.0
    }
}

impl fmt::Display for GreetingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A greeting is the first half of the displayed message, e.g. "Hello".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Greeting {
    id: GreetingId,
    text: String,
}

/// Domain rule violations for greetings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GreetingError {
    /// A greeting text must be non-empty and reasonably short.
    InvalidText(String),
}

impl fmt::Display for GreetingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GreetingError::InvalidText(reason) => write!(f, "invalid greeting text: {reason}"),
        }
    }
}

impl Greeting {
    /// Maximum accepted length for a greeting text.
    pub const MAX_TEXT_LENGTH: usize = 64;

    pub fn new(id: GreetingId, text: impl Into<String>) -> Result<Self, GreetingError> {
        let text = text.into().trim().to_string();
        if text.is_empty() {
            return Err(GreetingError::InvalidText(
                "greeting text must not be empty".to_string(),
            ));
        }
        if text.len() > Self::MAX_TEXT_LENGTH {
            return Err(GreetingError::InvalidText(format!(
                "greeting text must be at most {} characters",
                Self::MAX_TEXT_LENGTH
            )));
        }
        Ok(Self { id, text })
    }

    pub fn id(&self) -> GreetingId {
        self.id
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_normal_greeting() {
        let greeting = Greeting::new(GreetingId::new(1), "Hello");
        assert_eq!(greeting.unwrap().text(), "Hello");
    }

    #[test]
    fn rejects_an_empty_greeting() {
        let greeting = Greeting::new(GreetingId::new(1), "   ");
        assert!(matches!(greeting, Err(GreetingError::InvalidText(_))));
    }
}
