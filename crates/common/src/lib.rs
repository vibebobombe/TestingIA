//! Common crate providing shared types and traits for the modular monolith.
//!
//! This crate contains:
//! - Shared error types
//! - Common traits for dependency injection (CompositionRoot)
//! - Utility types used across modules

pub mod error;
pub mod composition_root;

pub use error::*;
pub use composition_root::CompositionRoot;
