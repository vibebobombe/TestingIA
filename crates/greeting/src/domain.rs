//! Domain layer: what a greeting is, and the rules it must obey.
//!
//! This layer depends on nothing — no web framework, no storage, no
//! serialization. It is the innermost layer; every other layer may use it.

/// A greeting is the first part of the displayed message, for example
/// "Hello" in "Hello, World!".
#[derive(Debug, Clone, PartialEq)]
pub struct Greeting {
    pub id: u32,
    pub text: String,
}

/// Reasons for which a greeting can be invalid.
#[derive(Debug)]
pub enum GreetingError {
    EmptyText,
}

impl std::fmt::Display for GreetingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GreetingError::EmptyText => write!(f, "A greeting cannot be empty"),
        }
    }
}

impl Greeting {
    /// Creates a greeting, enforcing the domain rule: a greeting has text.
    /// Surrounding whitespace is not part of the text.
    pub fn new(id: u32, text: &str) -> Result<Self, GreetingError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(GreetingError::EmptyText);
        }
        Ok(Greeting {
            id,
            text: text.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_meaningful_text() {
        let greeting = Greeting::new(1, "Hello").expect("meaningful text is valid");
        assert_eq!(greeting.id, 1);
        assert_eq!(greeting.text, "Hello");
    }

    #[test]
    fn trims_surrounding_whitespace() {
        let greeting = Greeting::new(1, "  Hello  ").expect("text is valid after trimming");
        assert_eq!(greeting.text, "Hello");
    }

    #[test]
    fn rejects_empty_text() {
        assert!(matches!(Greeting::new(1, ""), Err(GreetingError::EmptyText)));
    }

    #[test]
    fn rejects_whitespace_only_text() {
        assert!(matches!(Greeting::new(1, "   "), Err(GreetingError::EmptyText)));
    }
}
