//! Greeting module: everything about greetings, and nothing else.
//!
//! Layers, from the inside out:
//! - `domain`: what a greeting is.
//! - `application`: what can be done with greetings (use cases) and who
//!   provides the data.
//! - `api`: how the outside world reaches the application layer over HTTP.

pub mod api;
pub mod application;
pub mod domain;
