//! Domain value types shared across Staadium modules.

use std::fmt;

/// Strongly typed node identifier in a STAAD model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct NodeId(pub i32);

impl NodeId {
    /// Returns the raw integer node number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for NodeId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<NodeId> for i32 {
    fn from(value: NodeId) -> Self {
        value.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Strongly typed beam/member identifier in a STAAD model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BeamId(pub i32);

impl BeamId {
    /// Returns the raw integer beam number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for BeamId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<BeamId> for i32 {
    fn from(value: BeamId) -> Self {
        value.0
    }
}

impl fmt::Display for BeamId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 3D Cartesian coordinates `(x, y, z)` in the active STAAD base length unit.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Point3 {
    /// Global X coordinate.
    pub x: f64,
    /// Global Y coordinate.
    pub y: f64,
    /// Global Z coordinate.
    pub z: f64,
}

impl Point3 {
    /// Creates a new 3D coordinate triple.
    #[must_use]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

/// Start and end node connectivity for a STAAD beam/member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BeamIncidence {
    /// Start node (`Node A`).
    pub start: NodeId,
    /// End node (`Node B`).
    pub end: NodeId,
}

/// Base unit system reported by `OpenSTAAD`'s `GetBaseUnit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum BaseUnit {
    /// English base units (`in`, `kip`).
    English,
    /// Metric base units (`m`, `kN`).
    Metric,
}

/// `STAAD.Pro` application version quadruple (`major_a.major_b.minor.build`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AppVersion {
    /// First major version field.
    pub major_a: i32,
    /// Second major version field.
    pub major_b: i32,
    /// Minor version field.
    pub minor: i32,
    /// Build number.
    pub build: i32,
}

impl fmt::Display for AppVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}",
            self.major_a, self.major_b, self.minor, self.build
        )
    }
}

/// Strongly typed load case identifier (primary, combination, or reference load case).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct LoadCaseId(pub i32);

impl LoadCaseId {
    /// Returns the raw integer load case number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for LoadCaseId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<LoadCaseId> for i32 {
    fn from(value: LoadCaseId) -> Self {
        value.0
    }
}

impl fmt::Display for LoadCaseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Strongly typed load envelope identifier in a STAAD model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct EnvelopeId(pub i32);

impl EnvelopeId {
    /// Returns the raw integer load envelope number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for EnvelopeId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<EnvelopeId> for i32 {
    fn from(value: EnvelopeId) -> Self {
        value.0
    }
}

impl fmt::Display for EnvelopeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Load envelope classification returned by `GetLoadEnvelopeDetails`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum EnvelopeType {
    /// `0` — None / unspecified.
    None,
    /// `1` — Stress envelope.
    Stress,
    /// `2` — Serviceability envelope.
    Serviceability,
    /// `3` — Column envelope.
    Column,
    /// `4` — Connection envelope.
    Connection,
    /// `5` — Strength envelope.
    Strength,
    /// `6` — Temporary envelope.
    Temporary,
    /// Any unrecognized envelope type code.
    Unknown(i32),
}

impl EnvelopeType {
    /// Maps a raw `OpenSTAAD` integer envelope type code to [`EnvelopeType`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::None,
            1 => Self::Stress,
            2 => Self::Serviceability,
            3 => Self::Column,
            4 => Self::Connection,
            5 => Self::Strength,
            6 => Self::Temporary,
            other => Self::Unknown(other),
        }
    }
}

/// Metadata for a load envelope returned by `GetLoadEnvelopeDetails`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EnvelopeDetails {
    /// Envelope category (`Strength`, `Serviceability`, etc.).
    pub kind: EnvelopeType,
    /// Number of load cases referenced by this envelope.
    pub case_count: usize,
}

/// Primary load case category returned by `GetLoadType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum LoadType {
    /// `0` — Dead.
    Dead,
    /// `1` — Live.
    Live,
    /// `2` — Roof Live.
    RoofLive,
    /// `3` — Wind.
    Wind,
    /// `4` — Seismic-H.
    SeismicH,
    /// `5` — Seismic-V.
    SeismicV,
    /// `6` — Snow.
    Snow,
    /// `7` — Fluids.
    Fluids,
    /// `8` — Soil.
    Soil,
    /// `9` — Rain.
    Rain,
    /// `10` — Ponding.
    Ponding,
    /// `11` — Dust.
    Dust,
    /// `12` — Traffic.
    Traffic,
    /// `13` — Temperature.
    Temperature,
    /// `14` — Imperfection.
    Imperfection,
    /// `15` — Accidental.
    Accidental,
    /// `16` — Flood.
    Flood,
    /// `17` — Ice.
    Ice,
    /// `18` — Wind Ice.
    WindIce,
    /// `19` — Crane Hook.
    CraneHook,
    /// `20` — Mass.
    Mass,
    /// `21` — Gravity.
    Gravity,
    /// `22` — Push.
    Push,
    /// `23` — None.
    None,
    /// Any unrecognized primary load type code.
    Unknown(i32),
}

impl LoadType {
    /// Maps a raw `OpenSTAAD` integer load type code to [`LoadType`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Dead,
            1 => Self::Live,
            2 => Self::RoofLive,
            3 => Self::Wind,
            4 => Self::SeismicH,
            5 => Self::SeismicV,
            6 => Self::Snow,
            7 => Self::Fluids,
            8 => Self::Soil,
            9 => Self::Rain,
            10 => Self::Ponding,
            11 => Self::Dust,
            12 => Self::Traffic,
            13 => Self::Temperature,
            14 => Self::Imperfection,
            15 => Self::Accidental,
            16 => Self::Flood,
            17 => Self::Ice,
            18 => Self::WindIce,
            19 => Self::CraneHook,
            20 => Self::Mass,
            21 => Self::Gravity,
            22 => Self::Push,
            23 => Self::None,
            other => Self::Unknown(other),
        }
    }
}

/// Which end of a beam/member to query for displacements or end forces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MemberEnd {
    /// Start node end (`0`).
    Start,
    /// End node end (`1`).
    End,
}

impl MemberEnd {
    /// Converts to the `OpenSTAAD` integer code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Start => 0,
            Self::End => 1,
        }
    }
}

/// Coordinate system for member end force queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CoordinateSystem {
    /// Member local axes (`0`).
    Local,
    /// Model global axes (`1`).
    Global,
}

impl CoordinateSystem {
    /// Converts to the `OpenSTAAD` integer code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Local => 0,
            Self::Global => 1,
        }
    }
}

/// Local bending axis for [`crate::Output::min_max_bending_moment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MomentDirection {
    /// Local Y-axis bending (`"MY"`).
    My,
    /// Local Z-axis bending (`"MZ"`).
    Mz,
}

impl MomentDirection {
    /// Returns the `OpenSTAAD` axis string (`"MY"` or `"MZ"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::My => "MY",
            Self::Mz => "MZ",
        }
    }
}

/// Local shear axis for [`crate::Output::min_max_shear_force`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ShearDirection {
    /// Local Y-axis shear (`"FY"`).
    Fy,
    /// Local Z-axis shear (`"FZ"`).
    Fz,
}

impl ShearDirection {
    /// Returns the `OpenSTAAD` axis string (`"FY"` or `"FZ"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fy => "FY",
            Self::Fz => "FZ",
        }
    }
}

/// 6-DOF nodal displacements `(dx, dy, dz, rx, ry, rz)` in output units.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NodeDisplacements {
    /// Translation along global X.
    pub dx: f64,
    /// Translation along global Y.
    pub dy: f64,
    /// Translation along global Z.
    pub dz: f64,
    /// Rotation about global X.
    pub rx: f64,
    /// Rotation about global Y.
    pub ry: f64,
    /// Rotation about global Z.
    pub rz: f64,
}

/// 6-component force/moment vector `(fx, fy, fz, mx, my, mz)` in output units.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Force6 {
    /// Force component along X.
    pub fx: f64,
    /// Force component along Y.
    pub fy: f64,
    /// Force component along Z.
    pub fz: f64,
    /// Moment component about X.
    pub mx: f64,
    /// Moment component about Y.
    pub my: f64,
    /// Moment component about Z.
    pub mz: f64,
}

/// Global support reaction vector `[FX, FY, FZ, MX, MY, MZ]`.
pub type SupportReactions = Force6;

/// Member end force vector `[FX, FY, FZ, MX, MY, MZ]`.
pub type MemberEndForces = Force6;

/// Minimum/maximum force or moment values along a member and their positions.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MinMaxExtrema {
    /// Minimum value along the member.
    pub min: f64,
    /// Distance along the member where `min` occurs.
    pub min_position: f64,
    /// Maximum value along the member.
    pub max: f64,
    /// Distance along the member where `max` occurs.
    pub max_position: f64,
}

/// Input force unit reported by `GetInputUnitForForce`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ForceUnit {
    /// `"kip"` — Kilopound.
    Kilopound,
    /// `"lb"` — Pound.
    Pound,
    /// `"kg"` — Kilogram-force.
    Kilogram,
    /// `"mton"` — Metric ton-force.
    MetricTon,
    /// `"N"` — Newton.
    Newton,
    /// `"kN"` — Kilonewton.
    KiloNewton,
    /// `"mN"` — Meganewton.
    MegaNewton,
    /// `"dN"` — Decanewton.
    DecaNewton,
    /// Any other unit string returned by `OpenSTAAD`.
    Other(String),
}

impl ForceUnit {
    /// Maps an `OpenSTAAD` force unit symbol (e.g. `"kN"`, `"kip"`) to [`ForceUnit`].
    #[must_use]
    pub fn from_symbol(symbol: &str) -> Self {
        match symbol {
            "kip" => Self::Kilopound,
            "lb" => Self::Pound,
            "kg" => Self::Kilogram,
            "mton" => Self::MetricTon,
            "N" => Self::Newton,
            "kN" => Self::KiloNewton,
            "mN" => Self::MegaNewton,
            "dN" => Self::DecaNewton,
            other => Self::Other(other.to_string()),
        }
    }

    /// Converts to the `OpenSTAAD` integer force unit code (`0..=7`) for `NewSTAADFile`/`SetInputUnits`.
    #[must_use]
    pub const fn as_code(&self) -> Option<i32> {
        match self {
            Self::Kilopound => Some(0),
            Self::Pound => Some(1),
            Self::Kilogram => Some(2),
            Self::MetricTon => Some(3),
            Self::Newton => Some(4),
            Self::KiloNewton => Some(5),
            Self::MegaNewton => Some(6),
            Self::DecaNewton => Some(7),
            Self::Other(_) => None,
        }
    }
}

/// Input length unit reported by `GetInputUnitForLength`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum LengthUnit {
    /// `"in"` — Inch.
    Inch,
    /// `"ft"` — Foot.
    Foot,
    /// `"cm"` — Centimeter.
    Centimeter,
    /// `"m"` — Meter.
    Meter,
    /// `"mm"` — Millimeter.
    Millimeter,
    /// `"dm"` — Decimeter.
    Decimeter,
    /// `"km"` — Kilometer.
    Kilometer,
    /// Any other unit string returned by `OpenSTAAD`.
    Other(String),
}

impl LengthUnit {
    /// Maps an `OpenSTAAD` length unit symbol (e.g. `"m"`, `"ft"`) to [`LengthUnit`].
    #[must_use]
    pub fn from_symbol(symbol: &str) -> Self {
        match symbol {
            "in" => Self::Inch,
            "ft" => Self::Foot,
            "cm" => Self::Centimeter,
            "m" => Self::Meter,
            "mm" => Self::Millimeter,
            "dm" => Self::Decimeter,
            "km" => Self::Kilometer,
            other => Self::Other(other.to_string()),
        }
    }

    /// Converts to the `OpenSTAAD` integer length unit code (`0..=7`) for `NewSTAADFile`/`SetInputUnits`.
    #[must_use]
    pub const fn as_code(&self) -> Option<i32> {
        match self {
            Self::Inch => Some(0),
            Self::Foot => Some(1),
            Self::Centimeter => Some(3),
            Self::Meter => Some(4),
            Self::Millimeter => Some(5),
            Self::Decimeter => Some(6),
            Self::Kilometer => Some(7),
            Self::Other(_) => None,
        }
    }
}

/// Cross-section properties returned by `GetBeamProperty`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BeamSectionProperties {
    /// Width of the section.
    pub width: f64,
    /// Depth of the section.
    pub depth: f64,
    /// Cross-sectional area (`Ax`).
    pub area: f64,
    /// Shear area in local Y (`Ay`; zero if shear deformation is ignored).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`; zero if shear deformation is ignored).
    pub shear_area_z: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moment_of_inertia_z: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moment_of_inertia_y: f64,
    /// Torsional constant (`Ix` / `J`).
    pub torsional_constant: f64,
}

/// Extended cross-section properties returned by `GetBeamPropertyAll`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BeamSectionPropertiesDetailed {
    /// Base section properties.
    pub base: BeamSectionProperties,
    /// Thickness of top flange (`tf`).
    pub top_flange_thickness: f64,
    /// Thickness of web (`tw`).
    pub web_thickness: f64,
}

/// Support classification returned by `GetSupportType` / `GetSupportInformation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SupportType {
    /// `0` — No support.
    None,
    /// `1` — Pinned support.
    Pinned,
    /// `2` — Fixed support.
    Fixed,
    /// `3` — Fixed support with releases.
    FixedWithReleases,
    /// `4` — Enforced support.
    Enforced,
    /// `5` — Enforced support with releases.
    EnforcedWithReleases,
    /// `6` — Inclined support.
    Inclined,
    /// `7` — Footing foundation.
    Footing,
    /// `8` — Elastic mat foundation.
    ElasticMat,
    /// `9` — Plate mat foundation.
    PlateMat,
    /// `10` — Multi-linear spring support.
    MultiLinearSpring,
    /// `11` — Generated pinned support.
    GeneratedPinned,
    /// `12` — Generated fixed support.
    GeneratedFixed,
    /// `13` — Generated fixed support with releases.
    GeneratedFixedWithReleases,
    /// Any unrecognized support type code.
    Unknown(i32),
}

impl SupportType {
    /// Maps a raw `OpenSTAAD` support type code to [`SupportType`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::None,
            1 => Self::Pinned,
            2 => Self::Fixed,
            3 => Self::FixedWithReleases,
            4 => Self::Enforced,
            5 => Self::EnforcedWithReleases,
            6 => Self::Inclined,
            7 => Self::Footing,
            8 => Self::ElasticMat,
            9 => Self::PlateMat,
            10 => Self::MultiLinearSpring,
            11 => Self::GeneratedPinned,
            12 => Self::GeneratedFixed,
            13 => Self::GeneratedFixedWithReleases,
            other => Self::Unknown(other),
        }
    }
}

/// Nodal support release flags and spring stiffnesses returned by `GetSupportInformation`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SupportInfo {
    /// Support classification.
    pub kind: SupportType,
    /// 6-DOF release flags `[FX, FY, FZ, MX, MY, MZ]`.
    pub releases: [i32; 6],
    /// 6-DOF spring stiffness values `[KFX, KFY, KFZ, KMX, KMY, KMZ]`.
    pub springs: [f64; 6],
}

/// Strongly typed plate finite-element identifier in a STAAD model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PlateId(pub i32);

impl PlateId {
    /// Returns the raw integer plate number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for PlateId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<PlateId> for i32 {
    fn from(value: PlateId) -> Self {
        value.0
    }
}

impl fmt::Display for PlateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Corner node connectivity for a 3-node or 4-node STAAD plate element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlateIncidence {
    /// Corner node A.
    pub a: NodeId,
    /// Corner node B.
    pub b: NodeId,
    /// Corner node C.
    pub c: NodeId,
    /// Optional fourth corner node D (`None` for triangular plates).
    pub d: Option<NodeId>,
}

impl PlateIncidence {
    /// Constructs a 4-node quadrilateral plate incidence.
    #[must_use]
    pub fn quad(
        a: impl Into<NodeId>,
        b: impl Into<NodeId>,
        c: impl Into<NodeId>,
        d: impl Into<NodeId>,
    ) -> Self {
        Self {
            a: a.into(),
            b: b.into(),
            c: c.into(),
            d: Some(d.into()),
        }
    }

    /// Constructs a 3-node triangular plate incidence.
    #[must_use]
    pub fn triangle(a: impl Into<NodeId>, b: impl Into<NodeId>, c: impl Into<NodeId>) -> Self {
        Self {
            a: a.into(),
            b: b.into(),
            c: c.into(),
            d: None,
        }
    }
}

/// Strongly typed 3D solid finite-element identifier in a STAAD model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SolidId(pub i32);

impl SolidId {
    /// Returns the raw integer solid number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for SolidId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<SolidId> for i32 {
    fn from(value: SolidId) -> Self {
        value.0
    }
}

impl fmt::Display for SolidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Corner node connectivity for a 4- to 8-node STAAD solid element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SolidIncidence {
    /// Corner node A.
    pub a: NodeId,
    /// Corner node B.
    pub b: NodeId,
    /// Corner node C.
    pub c: NodeId,
    /// Corner node D.
    pub d: NodeId,
    /// Optional corner node E (`None` for 4-node tetrahedra).
    pub e: Option<NodeId>,
    /// Optional corner node F (`None` for 4- or 5-node solids).
    pub f: Option<NodeId>,
    /// Optional corner node G (`None` for 4- to 6-node solids).
    pub g: Option<NodeId>,
    /// Optional corner node H (`None` for 4- to 7-node solids).
    pub h: Option<NodeId>,
}

impl SolidIncidence {
    /// Constructs an 8-node hexahedral (brick) solid incidence.
    #[must_use]
    pub const fn hexahedron(nodes: [NodeId; 8]) -> Self {
        Self {
            a: nodes[0],
            b: nodes[1],
            c: nodes[2],
            d: nodes[3],
            e: Some(nodes[4]),
            f: Some(nodes[5]),
            g: Some(nodes[6]),
            h: Some(nodes[7]),
        }
    }

    /// Constructs a 6-node wedge/prism solid incidence (`g = None, h = None`).
    #[must_use]
    pub const fn prism(nodes: [NodeId; 6]) -> Self {
        Self {
            a: nodes[0],
            b: nodes[1],
            c: nodes[2],
            d: nodes[3],
            e: Some(nodes[4]),
            f: Some(nodes[5]),
            g: None,
            h: None,
        }
    }

    /// Constructs a 4-node tetrahedral solid incidence (`e..h = None`).
    #[must_use]
    pub const fn tetrahedron(nodes: [NodeId; 4]) -> Self {
        Self {
            a: nodes[0],
            b: nodes[1],
            c: nodes[2],
            d: nodes[3],
            e: None,
            f: None,
            g: None,
            h: None,
        }
    }
}

/// Analysis execution status returned by `GetAnalysisStatus` and `AnalyzeEx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum AnalysisStatus {
    /// `-2` — Invalid model path.
    InvalidModelPath,
    /// `-1` — Analysis terminated.
    Terminated,
    /// `0` — General analysis error.
    GeneralError,
    /// `1` — Analysis is currently in progress.
    InProgress,
    /// `2` — Analysis completed without errors or warnings.
    Completed,
    /// `3` — Analysis completed with warnings (no errors).
    CompletedWithWarnings,
    /// `4` — Analysis completed with errors.
    CompletedWithErrors,
    /// `5` — Analysis has not been performed.
    NotPerformed,
    /// Any unrecognized status code.
    Unknown(i32),
}

impl AnalysisStatus {
    /// Maps a raw `OpenSTAAD` analysis status integer to [`AnalysisStatus`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            -2 => Self::InvalidModelPath,
            -1 => Self::Terminated,
            0 => Self::GeneralError,
            1 => Self::InProgress,
            2 => Self::Completed,
            3 => Self::CompletedWithWarnings,
            4 => Self::CompletedWithErrors,
            5 => Self::NotPerformed,
            other => Self::Unknown(other),
        }
    }
}

/// Detailed analysis summary returned by `GetAnalysisStatus`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AnalysisStatusReport {
    /// Overall analysis status code.
    pub status: AnalysisStatus,
    /// Number of warnings generated during analysis.
    pub warnings: i32,
    /// Number of errors generated during analysis.
    pub errors: i32,
    /// CPU time taken for analysis in seconds.
    pub cpu_time_secs: f64,
}

/// Entity group category for `GetGroupCount` / `GetGroupNames`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GroupType {
    /// `1` — Node groups.
    Nodes,
    /// `2` — Member/beam groups.
    Members,
    /// `3` — Plate groups.
    Plates,
    /// `4` — Solid groups.
    Solids,
    /// `5` — Geometry groups (members, plates, and solids).
    Geometry,
    /// `6` — Floor groups.
    Floor,
}

impl GroupType {
    /// Converts to the `OpenSTAAD` integer code (`1..=6`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Nodes => 1,
            Self::Members => 2,
            Self::Plates => 3,
            Self::Solids => 4,
            Self::Geometry => 5,
            Self::Floor => 6,
        }
    }
}

/// Strongly typed support definition reference ID returned by `CreateSupport*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SupportId(pub i32);

impl SupportId {
    /// Returns the raw integer support definition ID.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for SupportId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<SupportId> for i32 {
    fn from(value: SupportId) -> Self {
        value.0
    }
}

impl fmt::Display for SupportId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Output print option passed to `Command::perform_analysis` and related commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PrintOption {
    /// `0` — No print.
    None,
    /// `1` — Print load data.
    LoadData,
    /// `2` — Print statics check.
    StaticsCheck,
    /// `3` — Print statics load.
    StaticsLoad,
    /// `4` — Print mode shapes.
    ModeShapes,
    /// `5` — Print both.
    Both,
    /// `6` — Print all.
    All,
}

impl PrintOption {
    /// Converts to the `OpenSTAAD` integer print option code (`0..=6`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::None => 0,
            Self::LoadData => 1,
            Self::StaticsCheck => 2,
            Self::StaticsLoad => 3,
            Self::ModeShapes => 4,
            Self::Both => 5,
            Self::All => 6,
        }
    }
}

/// Global axis index for `Load::add_self_weight` (`1 = X`, `2 = Y`, `3 = Z`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GlobalAxis {
    /// `1` — Global X.
    X,
    /// `2` — Global Y.
    Y,
    /// `3` — Global Z.
    Z,
}

impl GlobalAxis {
    /// Converts to the 1-based `OpenSTAAD` integer axis index (`1 = X`, `2 = Y`, `3 = Z`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::X => 1,
            Self::Y => 2,
            Self::Z => 3,
        }
    }

    /// Converts to the 0-based `OpenSTAAD` axis index (`0 = GX`, `1 = GY`, `2 = GZ`) used by `DoTranslationalRepeat`.
    #[must_use]
    pub const fn as_zero_based_code(self) -> i32 {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// Direction specifier for distributed member loads (`AddMemberUniformForce`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MemberLoadDirection {
    /// `1` — Local X.
    LocalX,
    /// `2` — Local Y.
    LocalY,
    /// `3` — Local Z.
    LocalZ,
    /// `4` — Global X.
    GlobalX,
    /// `5` — Global Y.
    GlobalY,
    /// `6` — Global Z.
    GlobalZ,
    /// `7` — Projected X.
    ProjectedX,
    /// `8` — Projected Y.
    ProjectedY,
    /// `9` — Projected Z.
    ProjectedZ,
}

impl MemberLoadDirection {
    /// Converts to the `OpenSTAAD` integer direction code (`1..=9`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::LocalX => 1,
            Self::LocalY => 2,
            Self::LocalZ => 3,
            Self::GlobalX => 4,
            Self::GlobalY => 5,
            Self::GlobalZ => 6,
            Self::ProjectedX => 7,
            Self::ProjectedY => 8,
            Self::ProjectedZ => 9,
        }
    }
}

/// Strongly typed section/thickness property definition ID returned by `Create*Property*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PropertyId(pub i32);

impl PropertyId {
    /// Returns the raw integer property ID.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for PropertyId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<PropertyId> for i32 {
    fn from(value: PropertyId) -> Self {
        value.0
    }
}

impl fmt::Display for PropertyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Country/database code passed to `Property::create_beam_property_from_table`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SectionCountry {
    /// `1` — American (AISC).
    American,
    /// `2` — Australian.
    Australian,
    /// `3` — British.
    British,
    /// `4` — Canadian.
    Canadian,
    /// `5` — Chinese.
    Chinese,
    /// `6` — Dutch.
    Dutch,
    /// `7` — European.
    European,
    /// `8` — French.
    French,
    /// `9` — German.
    German,
    /// `10` — Indian (IS).
    Indian,
    /// `11` — Japanese.
    Japanese,
    /// `12` — Russian.
    Russian,
    /// `13` — South African.
    SouthAfrican,
    /// `14` — Spanish.
    Spanish,
    /// Any other country/database code supported by `STAAD.Pro` (e.g. `15..=37`).
    Other(i32),
}

impl SectionCountry {
    /// Converts to the `OpenSTAAD` integer country/database code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::American => 1,
            Self::Australian => 2,
            Self::British => 3,
            Self::Canadian => 4,
            Self::Chinese => 5,
            Self::Dutch => 6,
            Self::European => 7,
            Self::French => 8,
            Self::German => 9,
            Self::Indian => 10,
            Self::Japanese => 11,
            Self::Russian => 12,
            Self::SouthAfrican => 13,
            Self::Spanish => 14,
            Self::Other(code) => code,
        }
    }
}

/// Profile specification type passed to `Property::create_beam_property_from_table`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ProfileSpecType {
    /// `0` — Standard (`ST`).
    Standard,
    /// `2` — Double profile (`D`).
    Double,
    /// `5` — Tee section cut from I-shape (`T`).
    Tee,
    /// Any other specification code.
    Other(i32),
}

impl ProfileSpecType {
    /// Converts to the `OpenSTAAD` integer specification code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Standard => 0,
            Self::Double => 2,
            Self::Tee => 5,
            Self::Other(code) => code,
        }
    }
}

/// Buckling analysis solver method passed to `Command::perform_buckling_analysis_ex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BucklingAnalysisMethod {
    /// `0` — Iterative buckling solver.
    Iterative,
    /// `1` — Eigenvalue buckling solver.
    Eigen,
}

impl BucklingAnalysisMethod {
    /// Converts to the `OpenSTAAD` integer method code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Iterative => 0,
            Self::Eigen => 1,
        }
    }
}

/// Mode passed to `Command::perform_cable_analysis_ex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CableAnalysisMode {
    /// Basic nonlinear cable analysis (`AdvancedCableAnalysis = 0`).
    Basic,
    /// Advanced nonlinear cable analysis (`AdvancedCableAnalysis = 1`).
    Advanced {
        /// Whether to use the full Newton-Raphson reformulated stiffness (`REFORM`).
        reform_stiffness: bool,
        /// Whether to include the geometric stiffness matrix (`KGEOM`).
        geometric_matrix: bool,
    },
}

/// Design method passed to `Command::perform_direct_analysis`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DirectAnalysisOption {
    /// `1` — AISC LRFD direct analysis.
    Lrfd,
    /// `2` — AISC ASD direct analysis.
    Asd,
}

impl DirectAnalysisOption {
    /// Converts to the `OpenSTAAD` integer option code (`1` or `2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Lrfd => 1,
            Self::Asd => 2,
        }
    }
}

/// Convergence and stiffness options for `Command::perform_direct_analysis`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DirectAnalysisOptions {
    /// Tau-b convergence tolerance (`TAUTOL`, default `0.01`).
    pub tau_tol: f64,
    /// Displacement/rotation tolerance (`DISPTOL`, default `0.01`).
    pub disp_tol: f64,
    /// Maximum direct analysis iterations (`ITERDIRECT`, default `1`).
    pub max_iterations: i32,
    /// P-Delta small-delta iterations (`PDiter`, default `15`).
    pub p_delta_iterations: i32,
    /// Whether to use `0.8 * Tau-b * EI` (`REDUCEDEI`, default `false`).
    pub reduced_ei: bool,
    /// Whether to iterate Tau-b (`TBITER`, default `false`).
    pub iterate_tau_b: bool,
}

impl Default for DirectAnalysisOptions {
    fn default() -> Self {
        Self {
            tau_tol: 0.01,
            disp_tol: 0.01,
            max_iterations: 1,
            p_delta_iterations: 15,
            reduced_ei: false,
            iterate_tau_b: false,
        }
    }
}

/// Matrix rebuild frequency passed to `Command::perform_nonlinear_analysis_ex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MatrixRebuildFrequency {
    /// `0` — Rebuild once per load step.
    PerLoadStep,
    /// `1` — Rebuild at every load step and iteration.
    PerIteration,
}

impl MatrixRebuildFrequency {
    /// Converts to the `OpenSTAAD` integer code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::PerLoadStep => 0,
            Self::PerIteration => 1,
        }
    }
}

/// Monitored global degree of freedom (`1..=6`) for nonlinear displacement-target analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NonlinearTargetDof {
    /// `1` — Global X translation.
    GlobalX,
    /// `2` — Global Y translation.
    GlobalY,
    /// `3` — Global Z translation.
    GlobalZ,
    /// `4` — Rotation about Global X.
    MomentX,
    /// `5` — Rotation about Global Y.
    MomentY,
    /// `6` — Rotation about Global Z.
    MomentZ,
}

impl NonlinearTargetDof {
    /// Converts to the `OpenSTAAD` 1-based DOF index (`1..=6`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::GlobalX => 1,
            Self::GlobalY => 2,
            Self::GlobalZ => 3,
            Self::MomentX => 4,
            Self::MomentY => 5,
            Self::MomentZ => 6,
        }
    }
}

/// Optional displacement limit target passed to `Command::perform_nonlinear_analysis_ex`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DisplacementTarget {
    /// Monitored joint ID (`JOINT_TARGET`).
    pub node: NodeId,
    /// Monitored global degree of freedom (`1..=6`).
    pub dof: NonlinearTargetDof,
    /// Target displacement value in active length units.
    pub value: f64,
}

/// Configuration for `Command::perform_nonlinear_analysis_ex`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NonlinearAnalysisOptions {
    /// Print detail level.
    pub print_option: PrintOption,
    /// Arc-length displacement limit (`0.0` disables displacement control).
    pub arclength: f64,
    /// Maximum equilibrium iterations per load step.
    pub max_iterations: i32,
    /// Convergence tolerance.
    pub tolerance: f64,
    /// Number of incremental load steps.
    pub steps: i32,
    /// Tangent stiffness rebuild frequency.
    pub rebuild: MatrixRebuildFrequency,
    /// Whether to include geometric stiffness in `K`.
    pub add_geometric_stiffness: bool,
    /// Optional monitored displacement target.
    pub disp_limit: Option<DisplacementTarget>,
}

impl Default for NonlinearAnalysisOptions {
    fn default() -> Self {
        Self {
            print_option: PrintOption::None,
            arclength: 0.0,
            max_iterations: 20,
            tolerance: 0.001,
            steps: 10,
            rebuild: MatrixRebuildFrequency::PerLoadStep,
            add_geometric_stiffness: false,
            disp_limit: None,
        }
    }
}

/// Strongly typed design brief reference ID returned by `Design::create_design_brief`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct DesignBriefId(pub i32);

impl DesignBriefId {
    /// Returns the raw integer design brief reference ID.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for DesignBriefId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<DesignBriefId> for i32 {
    fn from(value: DesignBriefId) -> Self {
        value.0
    }
}

impl fmt::Display for DesignBriefId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Specification option for steel `GROUP` design commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GroupOptimizeBy {
    /// `"0"` — None.
    None,
    /// `"1"` — Cross-sectional area (`Ax`).
    Ax,
    /// `"2"` — Section modulus about local Y (`Sy`).
    Sy,
    /// `"3"` — Section modulus about local Z (`Sz`).
    Sz,
}

impl GroupOptimizeBy {
    /// Returns the `OpenSTAAD` string code expected by `AssignDesignCommand` for `"GROUP"`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "0",
            Self::Ax => "1",
            Self::Sy => "2",
            Self::Sz => "3",
        }
    }
}

/// Design command assigned via `Design::assign_design_command`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DesignCommand<'a> {
    /// `"CHECK CODE"`
    CheckCode,
    /// `"FIXED GROUP"`
    FixedGroup,
    /// `"GROUP"` with optimization property selection (`"0"`..`"3"`).
    Group(GroupOptimizeBy),
    /// `"MEMBER TAKE OFF"`
    MemberTakeOff,
    /// `"SELECT"`
    Select,
    /// `"SELECT OPTIMIZED"`
    SelectOptimized,
    /// `"SELECT WELD"`
    SelectWeld,
    /// `"SELECT WELD TRUSS"`
    SelectWeldTruss,
    /// `"TAKE OFF"`
    TakeOff,
    /// `"DESIGN BEAM"` (concrete)
    DesignBeam,
    /// `"DESIGN COLUMN"` (concrete)
    DesignColumn,
    /// `"DESIGN SLAB/ELEMENT"` (concrete)
    DesignSlabElement,
    /// Custom command string pair `(command_name, command_value)`.
    Custom {
        /// Raw `OpenSTAAD` design command name.
        name: &'a str,
        /// Raw `OpenSTAAD` command value (use `""` when not applicable).
        value: &'a str,
    },
}

impl<'a> DesignCommand<'a> {
    /// Returns the `(command_name, command_value)` string pair passed to `AssignDesignCommand`.
    #[must_use]
    pub const fn as_parts(self) -> (&'a str, &'a str) {
        match self {
            Self::CheckCode => ("CHECK CODE", ""),
            Self::FixedGroup => ("FIXED GROUP", ""),
            Self::Group(opt) => ("GROUP", opt.as_str()),
            Self::MemberTakeOff => ("MEMBER TAKE OFF", ""),
            Self::Select => ("SELECT", ""),
            Self::SelectOptimized => ("SELECT OPTIMIZED", ""),
            Self::SelectWeld => ("SELECT WELD", ""),
            Self::SelectWeldTruss => ("SELECT WELD TRUSS", ""),
            Self::TakeOff => ("TAKE OFF", ""),
            Self::DesignBeam => ("DESIGN BEAM", ""),
            Self::DesignColumn => ("DESIGN COLUMN", ""),
            Self::DesignSlabElement => ("DESIGN SLAB/ELEMENT", ""),
            Self::Custom { name, value } => (name, value),
        }
    }
}

/// Scalar value reported for a member design parameter (`value` or `default`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DesignParameterValue {
    /// String value.
    Text(String),
    /// 32-bit integer value.
    Integer(i32),
    /// Floating-point value.
    Float(f64),
    /// Boolean flag value.
    Bool(bool),
}

/// One design parameter entry returned by `Design::member_design_parameters`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberDesignParameter {
    /// Parameter keyword reported by `StaadPro.MembSteelDgnParams` (e.g. `"FYLD"`).
    pub name: String,
    /// Assigned value for the member, if present.
    pub value: Option<DesignParameterValue>,
    /// Active unit string, if provided.
    pub unit: Option<String>,
    /// Human-readable description, if provided.
    pub description: Option<String>,
    /// Code default value, if provided.
    pub default: Option<DesignParameterValue>,
}

/// Summary job metadata retrieved/updated via `GetShortJobInfo` / `SetShortJobInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ShortJobInfo {
    /// Name of the project or job.
    pub job_name: String,
    /// Job identifier string.
    pub job_id: String,
    /// Job status string (e.g. `"In Progress"`).
    pub job_status: String,
}

/// Full 13-field project/job metadata retrieved/updated via `GetFullJobInfo` / `SetFullJobInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FullJobInfo {
    /// Job name.
    pub job_name: String,
    /// Client name.
    pub job_client: String,
    /// Engineer name.
    pub engineer_name: String,
    /// Engineer date string.
    pub engineer_date: String,
    /// Job number.
    pub job_number: String,
    /// Revision identifier.
    pub revision: String,
    /// Part name.
    pub part_name: String,
    /// Reference string.
    pub reference: String,
    /// Checker name.
    pub checker_name: String,
    /// Checker date string.
    pub checker_date: String,
    /// Approver name.
    pub approver_name: String,
    /// Approval date string.
    pub approval_date: String,
    /// Additional job comments.
    pub comments: String,
}

/// Model entity classification used by `SetPID`, `GetPID`, and `SetCheckForIdenticalEntity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EntityKind {
    /// `1` — Node.
    Node,
    /// `2` — Beam/member.
    Beam,
    /// `3` — Plate element.
    Plate,
    /// `4` — Solid element.
    Solid,
    /// `5` — Parametric surface.
    Surface,
}

impl EntityKind {
    /// Converts to the `OpenSTAAD` integer entity code (`1..=5`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Node => 1,
            Self::Beam => 2,
            Self::Plate => 3,
            Self::Solid => 4,
            Self::Surface => 5,
        }
    }
}

/// Group modification action passed to `Geometry::update_group`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GroupUpdateAction {
    /// `0` — Replace group entities with the supplied IDs.
    Replace,
    /// `1` — Remove the supplied IDs from the group.
    Remove,
    /// `2` — Add the supplied IDs to the group.
    Add,
}

impl GroupUpdateAction {
    /// Converts to the `OpenSTAAD` integer update action code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Replace => 0,
            Self::Remove => 1,
            Self::Add => 2,
        }
    }
}

/// Mode passed to `Geometry::intersect_beams`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IntersectMethod {
    /// `1` — Highlight intersecting beams only.
    Highlight,
    /// `2` — Split beams at intersections and return changed/added IDs.
    Intersect,
}

impl IntersectMethod {
    /// Converts to the `OpenSTAAD` integer intersection mode (`1` or `2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Highlight => 1,
            Self::Intersect => 2,
        }
    }
}

/// Hidden entity visibility filter used by `GetFlagForHiddenEntities` / `SetFlagForHiddenEntities`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum HiddenEntityFilter {
    /// `0` — Consider all entities (default).
    All,
    /// `1` — Ignore hidden entities.
    IgnoreHidden,
    /// `2` — Consider only hidden entities.
    OnlyHidden,
    /// Any unrecognized filter value.
    Unknown(i32),
}

impl HiddenEntityFilter {
    /// Converts to the `OpenSTAAD` integer flag code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::All => 0,
            Self::IgnoreHidden => 1,
            Self::OnlyHidden => 2,
            Self::Unknown(code) => code,
        }
    }

    /// Maps a raw `OpenSTAAD` hidden-entity flag integer to [`HiddenEntityFilter`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::All,
            1 => Self::IgnoreHidden,
            2 => Self::OnlyHidden,
            other => Self::Unknown(other),
        }
    }
}

/// Options for `Geometry::do_translational_repeat`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TranslationalRepeatOptions {
    /// Generate linking members between adjacent bays (`link_bays`).
    pub link_bays: bool,
    /// Skip linking members at the base elevation (`open_base`).
    pub open_base: bool,
    /// Global repeat axis (`X`, `Y`, or `Z`).
    pub axis: GlobalAxis,
    /// Bay spacing values along `axis` (1 to 100 entries).
    pub spacings: Vec<f64>,
    /// Optional starting beam ID for each newly generated bay (must match `spacings.len()`).
    pub bay_start_members: Option<Vec<BeamId>>,
    /// Copy geometry only (`true`) or include properties and loads (`false`).
    pub geometry_only: bool,
}

/// Result of `Geometry::break_beams_at_specific_nodes`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BrokenBeams {
    /// Existing beams that were broken at the specified nodes.
    pub broken: Vec<BeamId>,
    /// Newly created beam segments added after breaking.
    pub created: Vec<BeamId>,
}

/// CIS/2 node query result returned by `Geometry::node_incidence_cis2`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cis2NodeIncidence {
    /// CIS/2 unique string identifier assigned to the node.
    pub unique_id: String,
    /// Global node coordinates in base length units.
    pub coordinates: Point3,
}

/// CIS/2 beam/member query result returned by `Geometry::beam_incidence_cis2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cis2MemberIncidence {
    /// CIS/2 unique string identifier assigned to the member.
    pub unique_id: String,
    /// Start and end node connectivity.
    pub incidence: BeamIncidence,
}

/// CIS/2 plate query result returned by `Geometry::plate_incidence_cis2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cis2PlateIncidence {
    /// CIS/2 unique string identifier assigned to the plate.
    pub unique_id: String,
    /// Corner node connectivity.
    pub incidence: PlateIncidence,
}

/// CIS/2 solid query result returned by `Geometry::solid_incidence_cis2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cis2SolidIncidence {
    /// CIS/2 unique string identifier assigned to the solid.
    pub unique_id: String,
    /// Corner node connectivity.
    pub incidence: SolidIncidence,
}

/// Strongly typed physical member identifier in a STAAD model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PhysicalMemberId(pub i32);

impl PhysicalMemberId {
    /// Returns the raw integer physical member number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for PhysicalMemberId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<PhysicalMemberId> for i32 {
    fn from(value: PhysicalMemberId) -> Self {
        value.0
    }
}

impl fmt::Display for PhysicalMemberId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Strongly typed parametric surface identifier in a STAAD model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ParametricSurfaceId(pub i32);

impl ParametricSurfaceId {
    /// Returns the raw integer parametric surface number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for ParametricSurfaceId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<ParametricSurfaceId> for i32 {
    fn from(value: ParametricSurfaceId) -> Self {
        value.0
    }
}

impl fmt::Display for ParametricSurfaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Classification for a parametric surface (`0 = None`, `1 = Wall`, `2 = Slab`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ParametricSurfaceType {
    /// `0` — Unspecified / none.
    None,
    /// `1` — Wall parametric surface.
    Wall,
    /// `2` — Slab parametric surface.
    Slab,
    /// Any unrecognized surface type code.
    Unknown(i32),
}

impl ParametricSurfaceType {
    /// Converts to the `OpenSTAAD` integer parametric surface type code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Wall => 1,
            Self::Slab => 2,
            Self::Unknown(code) => code,
        }
    }

    /// Maps a raw `OpenSTAAD` parametric surface type integer to [`ParametricSurfaceType`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::None,
            1 => Self::Wall,
            2 => Self::Slab,
            other => Self::Unknown(other),
        }
    }
}

/// Parametric surface meshing method (`0 = Basic`, `1 = Advanced`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum MeshingMethod {
    /// `0` — Basic meshing.
    Basic,
    /// `1` — Advanced meshing.
    Advanced,
    /// Any unrecognized meshing method code.
    Unknown(i32),
}

impl MeshingMethod {
    /// Maps a raw `OpenSTAAD` meshing method integer to [`MeshingMethod`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Basic,
            1 => Self::Advanced,
            other => Self::Unknown(other),
        }
    }
}

/// Specification passed to `Geometry::define_parametric_surface`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParametricSurfaceSpec {
    /// Name of the parametric surface.
    pub name: String,
    /// Surface category (`None`, `Wall`, or `Slab`).
    pub surface_type: ParametricSurfaceType,
    /// Origin node defining the local surface coordinate system.
    pub origin_node: NodeId,
    /// Node defining the local X axis direction.
    pub x_vertex_node: NodeId,
    /// Node defining the local Y axis direction.
    pub y_vertex_node: NodeId,
    /// Ordered coplanar boundary vertex node IDs.
    pub vertices: Vec<NodeId>,
    /// Auto-generate boundary points and density objects (`true` / `false`).
    pub auto_generate: bool,
}

/// Density line definition passed to `Geometry::add_density_line_to_surface`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SurfaceDensityLine {
    /// Global start coordinate of the density line.
    pub start: Point3,
    /// Target mesh density weight at `start`.
    pub start_density: i32,
    /// Global end coordinate of the density line.
    pub end: Point3,
    /// Target mesh density weight at `end`.
    pub end_density: i32,
    /// Number of divisions along the density line.
    pub divisions: i32,
}

/// Circular region or opening definition passed to `Geometry::add_circular_region_to_surface`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CircularSurfaceRegion {
    /// Global center coordinate of the circular region.
    pub center: Point3,
    /// Circle radius in base length units.
    pub radius: f64,
    /// Number of boundary divisions around the circle.
    pub divisions: i32,
    /// Mesh density control inside/along the region.
    pub density: i32,
    /// `true` for a cutout/opening, `false` for a meshed region.
    pub is_opening: bool,
}

/// Basic metadata returned by `Geometry::parametric_surface_info`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParametricSurfaceInfo {
    /// Surface name.
    pub name: String,
    /// Surface classification text (e.g., `"Slab"`, `"Wall"`).
    pub surface_type: String,
    /// Number of boundary points.
    pub boundary_points: usize,
    /// Number of density points.
    pub density_points: usize,
    /// Number of openings.
    pub openings: usize,
    /// Number of sub-regions.
    pub regions: usize,
}

/// Extended metadata returned by `Geometry::parametric_surface_info_ex`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParametricSurfaceInfoEx {
    /// Surface name.
    pub name: String,
    /// Surface type code (`None`, `Wall`, `Slab`).
    pub surface_type: ParametricSurfaceType,
    /// Surface subtype string (e.g., `"FLOOR"`).
    pub sub_type: String,
    /// Number of vertices after meshing.
    pub vertex_count: usize,
    /// Target mesh element size in base length units.
    pub mesh_size: f64,
    /// Number of divisions along the boundary.
    pub divisions: usize,
    /// Active meshing method (`Basic` or `Advanced`).
    pub meshing_method: MeshingMethod,
    /// `true` for quadrilateral elements, `false` for triangular elements.
    pub is_quad: bool,
    /// Origin node defining local axes.
    pub origin_node: NodeId,
    /// Node defining local X axis.
    pub x_node: NodeId,
    /// Node toward positive local Y axis.
    pub y_node: NodeId,
    /// Count of circular openings.
    pub circular_openings: usize,
    /// Count of polygonal openings.
    pub polygonal_openings: usize,
    /// Count of circular regions.
    pub circular_regions: usize,
    /// Count of polygonal regions.
    pub polygonal_regions: usize,
    /// Count of density points.
    pub density_points: usize,
    /// Count of density lines.
    pub density_lines: usize,
}

/// Mesh node/element counts returned by `Geometry::parametric_surface_mesh_info`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParametricSurfaceMeshInfo {
    /// Number of nodes generated in the parametric mesh.
    pub node_count: usize,
    /// Number of plate elements generated in the parametric mesh.
    pub element_count: usize,
}

/// Generated mesh node and plate IDs returned by `Geometry::parametric_surface_mesh_data`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParametricSurfaceMeshData {
    /// Generated node IDs.
    pub nodes: Vec<NodeId>,
    /// Generated plate element IDs.
    pub elements: Vec<PlateId>,
}
