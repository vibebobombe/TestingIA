//! World module: everything about worlds, and nothing else.
//!
//! Layers, from the inside out:
//! - `domain`: what a world is.
//! - `application`: what can be done with worlds (use cases) and who
//!   provides the data.
//! - `api`: how the outside world reaches the application layer over HTTP.

pub mod api;
pub mod application;
pub mod domain;
