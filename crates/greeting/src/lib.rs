//! Greeting module: everything about greetings, and nothing else.
//!
//! Layers, from the inside out (dependencies point inward only):
//! - `domain`: what a greeting is, and its rules. Depends on nothing.
//! - `application`: the use cases, behind the service interface, plus the
//!   port the module needs from persistence.
//! - `persistence`: stores greetings. Implements the application's port.
//! - `api`: the interface layer — how the outside world reaches the use
//!   cases over HTTP.

pub mod api;
pub mod application;
pub mod domain;
pub mod persistence;
