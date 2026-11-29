//! Pure-Rust core for Staadium: domain types, error model, COM transport seam,
//! and safe `OpenSTAAD` API wrappers.

#![forbid(unsafe_code)]

pub mod client;
pub mod error;
pub mod geometry;
mod helpers;
pub mod load;
#[cfg(any(test, feature = "mock"))]
pub mod mock;
pub mod transport;
pub mod types;

pub use client::Staadium;
pub use error::{Error, OpenStaadErrorKind, Result};
pub use geometry::Geometry;
pub use load::Load;
pub use transport::{
    ArrayOutKind, ComObject, ComTransport, ComValue, InvokeArg, InvokeResult, ScalarOutKind,
};
pub use types::{
    AppVersion, BaseUnit, BeamId, BeamIncidence, EnvelopeDetails, EnvelopeId, EnvelopeType,
    LoadCaseId, LoadType, NodeId, Point3,
};
