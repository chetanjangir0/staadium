//! Pure-Rust core for Staadium: domain types, error model, COM transport seam,
//! and safe `OpenSTAAD` API wrappers.

#![forbid(unsafe_code)]

pub mod client;
pub mod command;
pub mod design;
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
pub use design::Design;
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
    BeamSectionProperties, BeamSectionPropertiesDetailed, BrokenBeams, BucklingAnalysisMethod,
    CableAnalysisMode, CircularSurfaceRegion, Cis2MemberIncidence, Cis2NodeIncidence,
    Cis2PlateIncidence, Cis2SolidIncidence, CoordinateSystem, DesignBriefId, DesignCommand,
    DesignParameterValue, DirectAnalysisOption, DirectAnalysisOptions, DisplacementTarget,
    EntityKind, EnvelopeDetails, EnvelopeId, EnvelopeType, Force6, ForceUnit, FullJobInfo,
    GlobalAxis, GroupOptimizeBy, GroupType, GroupUpdateAction, HiddenEntityFilter, IntersectMethod,
    LengthUnit, LoadCaseId, LoadType, MatrixRebuildFrequency, MemberDesignParameter, MemberEnd,
    MemberEndForces, MemberLoadDirection, MeshingMethod, MinMaxExtrema, MomentDirection,
    NodeDisplacements, NodeId, NonlinearAnalysisOptions, NonlinearTargetDof, ParametricSurfaceId,
    ParametricSurfaceInfo, ParametricSurfaceInfoEx, ParametricSurfaceMeshData,
    ParametricSurfaceMeshInfo, ParametricSurfaceSpec, ParametricSurfaceType, PhysicalMemberId,
    PlateId, PlateIncidence, Point3, PrintOption, ProfileSpecType, PropertyId, SectionCountry,
    ShearDirection, ShortJobInfo, SolidId, SolidIncidence, SupportId, SupportInfo,
    SupportReactions, SupportType, SurfaceDensityLine, TranslationalRepeatOptions,
};
