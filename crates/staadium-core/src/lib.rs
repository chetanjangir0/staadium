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
pub mod table;
pub mod transport;
pub mod types;
pub mod view;

pub use client::Staadium;
pub use command::Command;
pub use design::Design;
pub use error::{Error, OpenStaadErrorKind, Result};
pub use geometry::Geometry;
pub use load::Load;
pub use output::Output;
pub use property::Property;
pub use support::Support;
pub use table::Table;
pub use transport::{
    ArrayOutKind, ComObject, ComTransport, ComValue, InvokeArg, InvokeResult, ScalarOutKind,
};
pub use types::{
    AnalysisStatus, AnalysisStatusReport, AppVersion, Asce7BuildingClass, Asce7Code,
    Asce7StructureType, Asce7WallWindProfileSpec, Asce7WindDefinitionSpec, AsdStrengthType,
    AssignProfileType, AutoCombinationRepeatSpec, AutoRepeatNotionalOptions, AxisBounds3,
    BasePressure, BaseUnit, BeamAnnotationType, BeamAnnotationValue, BeamId, BeamIncidence,
    BeamInfluenceArea, BeamSectionProperties, BeamSectionPropertiesDetailed, BrokenBeams,
    BucklingAnalysisMethod, CableAnalysisMode, CableSpecKind, CableTensionEnd,
    CircularSurfaceRegion, Cis2MemberIncidence, Cis2NodeIncidence, Cis2PlateIncidence,
    Cis2SolidIncidence, CombinationLoadFactors, ConcreteMaterialSpec, ConnectedEntityKind,
    ControlDependentRigidType, CoordinateSystem, CutLineSpec, DesignBriefId, DesignCommand,
    DesignParameterValue, DesignResultDisplay, DiagramMode, DirectAnalysisOption,
    DirectAnalysisOptions, DirectAnalysisParamType, DisplacementTarget, ElasticFootingDetail,
    ElasticMatDetail, ElementConcLoad, ElementLoadInfo, ElementOffsetDirection, ElementOffsetSpec,
    ElementPressureSpec, ElementTrapezoidalPressureSpec, ElementTrapezoidalVaryDirection,
    EntityKind, EnvelopeDetails, EnvelopeId, EnvelopeType, FireProofingData,
    FireProofingSpecDetails, FireProofingSpecId, FireProofingType, FloorLoadDirection,
    FloorLoadRangeType, FloorLoadSpec, FloorLoadTarget, Force6, ForceUnit, FullJobInfo, GlobalAxis,
    GroupOptimizeBy, GroupType, GroupUpdateAction, HiddenEntityFilter, InclinedReference,
    InclinedSupportType, InterfaceMode, IntermediateDeflection, IntersectMethod, IsotropicMaterial,
    IsotropicMaterialAssigned, IsotropicMaterialEx, IsotropicMaterialExSpec, IsotropicMaterialSpec,
    IsotropicMaterialType, LengthUnit, LoadCaseId, LoadFactorPair, LoadItemKind, LoadListType,
    LoadType, MatInfluenceArea, MatSpringType, MaterialProperty, MaterialPropertyEx,
    MaterialWriteOutcome, MatrixRebuildFrequency, MaxBeamStresses, MemberAttribute,
    MemberConcentratedLoad, MemberConstants, MemberDesignParameter, MemberEnd, MemberEndForces,
    MemberLinearVaryingLoad, MemberLoadDirection, MemberLoadInfo, MemberReleaseSpec,
    MemberReleaseSpecEx, MemberSpecCode, MemberSpecId, MemberSteelDesignForces,
    MemberSteelDesignResults, MemberTrapezoidalLoad, MemberUniformLoad, MeshingMethod,
    MinMaxExtrema, MissingAttribute, ModalCombinationRule, ModalMassParticipation, MomentDirection,
    MultipleMemberSteelDesignResults, NodeAnnotationMode, NodeDisplacements, NodeId,
    NonlinearAnalysisOptions, NonlinearNodeDisplacements, NonlinearTargetDof, NotionalAxisOption,
    NotionalLoadDirection, NotionalLoadEntry, NotionalLoadItem, NotionalSourceLoad,
    Orthotropic2DMaterial, Orthotropic3DMaterial, ParametricSurfaceId, ParametricSurfaceInfo,
    ParametricSurfaceInfoEx, ParametricSurfaceMeshData, ParametricSurfaceMeshInfo,
    ParametricSurfaceSpec, ParametricSurfaceType, PhysicalMaterialSpec, PhysicalMemberId,
    PixelSize, PlateCenterForces, PlateCenterMoments, PlateCenterStressesAndMoments, PlateId,
    PlateIncidence, PlateMatDetail, PlateMatSubgrades, PlateNormalPrincipalStresses,
    PlatePointStresses, PlatePrincipalStressesAndAngles, PlateViewStressType,
    PlateVonMisesStresses, Point3, PrintOption, PrismaticGeneralSpec, ProfileSpecType, PropertyId,
    ReactionAnnotationMode, ReportId, ResponseSpectrumCode, ResponseSpectrumLoadData,
    ResponseSpectrumSpec, RgbColor, ScaleType, SectionCentroid, SectionCountry,
    SectionDisplacementExtrema, SectionPlane, SectionPropertyValuesEx, SeismicCode,
    SeismicMemberWeightCode, SeismicMemberWeightKind, SeismicMemberWeightSpec, SelectionViewTarget,
    ShearDirection, ShortJobInfo, SolidId, SolidIncidence, SolidNormalStresses,
    SolidPrincipalStresses, SolidShapeType, SolidShearStresses, SolidViewStressType, SpringAxes,
    SpringBehavior, StaticCheckResult, SteelMaterialSpec, SupportDirection, SupportId, SupportInfo,
    SupportInfoEx, SupportReactions, SupportType, SurfaceDensityLine, TableHorizontalAlignment,
    TableId, TableVerticalAlignment, TaperedISpec, TaperedTubeType, TimeHistoryDof,
    TimeHistoryMinMax, TimeHistoryResponseType, TimeHistoryStepInfo, TranslationalRepeatOptions,
    UptAngleSpec, UptBottomPlateSpec, UptChannelSpec, UptCompositeFlangeSpec, UptDoubleAngleSpec,
    UptGeneralSpec, UptISectionSpec, UptPipeSpec, UptPrismaticSpec, UptProfilePoint2D,
    UptProfilePointsCount, UptSectionPropertyValues, UptSectionType, UptTableId, UptTableType,
    UptTeeSpec, UptTubeSpec, UptWideFlangeCompositeSpec, UptWideFlangeSpec,
    UptWideFlangeUnequalSpec, ViewExportFormat, ViewLabel, ViewOpenOutcome, ViewSectionPage,
    ViewStressContour, ViewSubPage, ViewUnitKind, ViewWriteOutcome, WallAreaDirection,
    WindDirection, WindExposureCategory, WindIntensityPoint, WindLoadSpec, WindWallType, WindowId,
};
pub use view::View;
