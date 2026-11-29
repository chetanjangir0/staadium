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
    AnalysisStatus, AnalysisStatusReport, AppVersion, Asce7BuildingClass, Asce7Code,
    Asce7StructureType, Asce7WallWindProfileSpec, Asce7WindDefinitionSpec, AsdStrengthType,
    AutoCombinationRepeatSpec, AutoRepeatNotionalOptions, AxisBounds3, BasePressure, BaseUnit,
    BeamId, BeamIncidence, BeamInfluenceArea, BeamSectionProperties, BeamSectionPropertiesDetailed,
    BrokenBeams, BucklingAnalysisMethod, CableAnalysisMode, CircularSurfaceRegion,
    Cis2MemberIncidence, Cis2NodeIncidence, Cis2PlateIncidence, Cis2SolidIncidence,
    CombinationLoadFactors, CoordinateSystem, CutLineSpec, DesignBriefId, DesignCommand,
    DesignParameterValue, DirectAnalysisOption, DirectAnalysisOptions, DirectAnalysisParamType,
    DisplacementTarget, ElementConcLoad, ElementLoadInfo, ElementPressureSpec,
    ElementTrapezoidalPressureSpec, ElementTrapezoidalVaryDirection, EntityKind, EnvelopeDetails,
    EnvelopeId, EnvelopeType, FloorLoadDirection, FloorLoadRangeType, FloorLoadSpec,
    FloorLoadTarget, Force6, ForceUnit, FullJobInfo, GlobalAxis, GroupOptimizeBy, GroupType,
    GroupUpdateAction, HiddenEntityFilter, IntermediateDeflection, IntersectMethod, LengthUnit,
    LoadCaseId, LoadFactorPair, LoadItemKind, LoadListType, LoadType, MatInfluenceArea,
    MatrixRebuildFrequency, MaxBeamStresses, MemberConcentratedLoad, MemberDesignParameter,
    MemberEnd, MemberEndForces, MemberLinearVaryingLoad, MemberLoadDirection, MemberLoadInfo,
    MemberSteelDesignForces, MemberSteelDesignResults, MemberTrapezoidalLoad, MemberUniformLoad,
    MeshingMethod, MinMaxExtrema, ModalCombinationRule, ModalMassParticipation, MomentDirection,
    MultipleMemberSteelDesignResults, NodeDisplacements, NodeId, NonlinearAnalysisOptions,
    NonlinearNodeDisplacements, NonlinearTargetDof, NotionalAxisOption, NotionalLoadDirection,
    NotionalLoadEntry, NotionalLoadItem, NotionalSourceLoad, ParametricSurfaceId,
    ParametricSurfaceInfo, ParametricSurfaceInfoEx, ParametricSurfaceMeshData,
    ParametricSurfaceMeshInfo, ParametricSurfaceSpec, ParametricSurfaceType, PhysicalMemberId,
    PlateCenterForces, PlateCenterMoments, PlateCenterStressesAndMoments, PlateId, PlateIncidence,
    PlateNormalPrincipalStresses, PlatePointStresses, PlatePrincipalStressesAndAngles,
    PlateVonMisesStresses, Point3, PrintOption, ProfileSpecType, PropertyId, ResponseSpectrumCode,
    ResponseSpectrumLoadData, ResponseSpectrumSpec, SectionCountry, SectionDisplacementExtrema,
    SeismicCode, SeismicMemberWeightCode, SeismicMemberWeightKind, SeismicMemberWeightSpec,
    ShearDirection, ShortJobInfo, SolidId, SolidIncidence, SolidNormalStresses,
    SolidPrincipalStresses, SolidShearStresses, StaticCheckResult, SupportId, SupportInfo,
    SupportReactions, SupportType, SurfaceDensityLine, TimeHistoryDof, TimeHistoryMinMax,
    TimeHistoryResponseType, TimeHistoryStepInfo, TranslationalRepeatOptions, WallAreaDirection,
    WindDirection, WindExposureCategory, WindIntensityPoint, WindLoadSpec, WindWallType,
};
