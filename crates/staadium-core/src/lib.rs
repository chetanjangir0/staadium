//! Pure-Rust core for Staadium: domain types, error model, COM transport seam,
//! and safe `OpenSTAAD` API wrappers.

#![forbid(unsafe_code)]

pub mod client;
pub mod command;
pub mod error;
pub mod geometry;
mod helpers;
pub mod load;
#[cfg(any(test, feature = "mock"))]
pub mod mock;
pub mod output;
pub mod property;
pub mod support;
pub mod transport;
pub mod types;

pub use client::Staadium;
pub use command::Command;
pub use error::{Error, OpenStaadErrorKind, Result};
pub use geometry::Geometry;
pub use load::Load;
pub use output::Output;
pub use property::Property;
pub use support::Support;
pub use transport::{
    ArrayOutKind, ComObject, ComTransport, ComValue, InvokeArg, InvokeResult, ScalarOutKind,
};
pub use types::{
    AnalysisStatus, AnalysisStatusReport, AppVersion, BaseUnit, BeamId, BeamIncidence,
    BeamSectionProperties, BeamSectionPropertiesDetailed, BucklingAnalysisMethod,
    CableAnalysisMode, CoordinateSystem, DirectAnalysisOption, DirectAnalysisOptions,
    DisplacementTarget, EnvelopeDetails, EnvelopeId, EnvelopeType, Force6, ForceUnit, GlobalAxis,
    GroupType, LengthUnit, LoadCaseId, LoadType, MatrixRebuildFrequency, MemberEnd,
    MemberEndForces, MemberLoadDirection, MinMaxExtrema, MomentDirection, NodeDisplacements,
    NodeId, NonlinearAnalysisOptions, NonlinearTargetDof, PlateId, PlateIncidence, Point3,
    PrintOption, ProfileSpecType, PropertyId, SectionCountry, ShearDirection, SupportId,
    SupportInfo, SupportReactions, SupportType,
};
