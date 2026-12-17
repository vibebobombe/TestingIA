//! Infrastructure layer.

pub mod repository;
pub mod service;

pub use repository::{WorldRepository, MockWorldRepository, StubWorldRepository};
pub use service::WorldServiceImpl;
