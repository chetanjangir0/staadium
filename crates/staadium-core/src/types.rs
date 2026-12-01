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
    /// Converts to the `OpenSTAAD` integer envelope type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Stress => 1,
            Self::Serviceability => 2,
            Self::Column => 3,
            Self::Connection => 4,
            Self::Strength => 5,
            Self::Temporary => 6,
            Self::Unknown(code) => code,
        }
    }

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
    /// Converts to the `OpenSTAAD` integer primary load type code (`0..=23`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Dead => 0,
            Self::Live => 1,
            Self::RoofLive => 2,
            Self::Wind => 3,
            Self::SeismicH => 4,
            Self::SeismicV => 5,
            Self::Snow => 6,
            Self::Fluids => 7,
            Self::Soil => 8,
            Self::Rain => 9,
            Self::Ponding => 10,
            Self::Dust => 11,
            Self::Traffic => 12,
            Self::Temperature => 13,
            Self::Imperfection => 14,
            Self::Accidental => 15,
            Self::Flood => 16,
            Self::Ice => 17,
            Self::WindIce => 18,
            Self::CraneHook => 19,
            Self::Mass => 20,
            Self::Gravity => 21,
            Self::Push => 22,
            Self::None => 23,
            Self::Unknown(code) => code,
        }
    }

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
    /// `14` — Compression-only spring support.
    CompressionOnlySpring,
    /// `15` — Tension-only spring support.
    TensionOnlySpring,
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
            14 => Self::CompressionOnlySpring,
            15 => Self::TensionOnlySpring,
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

/// Extended nodal support details returned by `Support::support_information_ex`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SupportInfoEx {
    /// Support definition reference ID.
    pub support_id: SupportId,
    /// Support classification.
    pub kind: SupportType,
    /// 6-DOF release flags `[FX, FY, FZ, MX, MY, MZ]` (`1` = release, `0` = fixed, `-1` = spring).
    pub releases: [i32; 6],
    /// 6-DOF spring stiffness values `[KFX, KFY, KFZ, KMX, KMY, KMZ]`.
    pub springs: [f64; 6],
}

/// Inclined support classification passed to `Support::create_inclined_support`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InclinedSupportType {
    /// `1` — Inclined pinned support.
    Pinned,
    /// `2` — Inclined fixed support.
    Fixed,
    /// `3` — Inclined fixed-but support.
    FixedBut,
    /// `4` — Inclined enforced support.
    Enforced,
    /// `5` — Inclined enforced-but support.
    EnforcedBut,
}

impl InclinedSupportType {
    /// Converts to the `OpenSTAAD` integer inclined support type code (`1..=5`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Pinned => 1,
            Self::Fixed => 2,
            Self::FixedBut => 3,
            Self::Enforced => 4,
            Self::EnforcedBut => 5,
        }
    }
}

/// Reference point specification for `Support::create_inclined_support`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InclinedReference {
    /// `0` — Global offsets `(dx, dy, dz)` from the supported joint to the reference point.
    RelativeOffset(Point3),
    /// `1` — Global coordinates `(x, y, z)` of the reference point.
    GlobalPoint(Point3),
    /// `2` — Existing joint whose global coordinates define the reference point.
    Node(NodeId),
}

impl InclinedReference {
    /// Converts to `(ref_type, ref_node, [x, y, z])` for `CreateInclinedSupport`.
    #[must_use]
    pub const fn to_com_parts(self) -> (i32, i32, [f64; 3]) {
        match self {
            Self::RelativeOffset(pt) => (0, 0, [pt.x, pt.y, pt.z]),
            Self::GlobalPoint(pt) => (1, 0, [pt.x, pt.y, pt.z]),
            Self::Node(node) => (2, node.0, [0.0, 0.0, 0.0]),
        }
    }
}

/// Resistance direction for elastic mat, plate mat, and elastic footing supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SupportDirection {
    /// `0` — X direction.
    X,
    /// `1` — Y direction.
    Y,
    /// `2` — Z direction.
    Z,
    /// `3` — X-only direction.
    XOnly,
    /// `4` — Y-only direction.
    YOnly,
    /// `5` — Z-only direction.
    ZOnly,
    /// `6` — All directions (plate mat).
    All,
    /// Any unrecognized direction code.
    Unknown(i32),
}

impl SupportDirection {
    /// Maps a raw `OpenSTAAD` support direction code to [`SupportDirection`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::X,
            1 => Self::Y,
            2 => Self::Z,
            3 => Self::XOnly,
            4 => Self::YOnly,
            5 => Self::ZOnly,
            6 => Self::All,
            other => Self::Unknown(other),
        }
    }

    /// Converts to the raw `OpenSTAAD` integer direction code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
            Self::XOnly => 3,
            Self::YOnly => 4,
            Self::ZOnly => 5,
            Self::All => 6,
            Self::Unknown(code) => code,
        }
    }
}

/// Nonlinear spring behavior option for elastic mat and plate mat supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum MatSpringType {
    /// `0` — Linear / none.
    None,
    /// `1` — Compression-only spring.
    CompressionOnly,
    /// `2` — Multi-linear spring.
    MultiLinear,
    /// Any unrecognized spring type code.
    Unknown(i32),
}

impl MatSpringType {
    /// Maps a raw `OpenSTAAD` mat spring type code to [`MatSpringType`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::None,
            1 => Self::CompressionOnly,
            2 => Self::MultiLinear,
            other => Self::Unknown(other),
        }
    }

    /// Converts to the raw `OpenSTAAD` integer mat spring type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::None => 0,
            Self::CompressionOnly => 1,
            Self::MultiLinear => 2,
            Self::Unknown(code) => code,
        }
    }
}

/// Subgrade modulus specification for `Support::create_plate_mat`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlateMatSubgrades {
    /// Uniform subgrade modulus scalar.
    Uniform(f64),
    /// Directional subgrade moduli `[subgrade1, subgrade2, subgrade3]`.
    Directional([f64; 3]),
}

/// Details for an elastic mat support returned by `Support::elastic_mat_detail`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElasticMatDetail {
    /// Soil resistance direction.
    pub direction: SupportDirection,
    /// Subgrade modulus.
    pub subgrade: f64,
    /// Whether influence area printing is enabled.
    pub print_influence: bool,
    /// Nonlinear spring behavior type.
    pub spring_type: MatSpringType,
    /// Number of nodes assigned to this elastic mat.
    pub node_count: usize,
}

/// Details for a plate mat support returned by `Support::plate_mat_detail`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlateMatDetail {
    /// Soil resistance direction.
    pub direction: SupportDirection,
    /// Directional subgrade moduli `[subgrade1, subgrade2, subgrade3]`.
    pub subgrades: [f64; 3],
    /// Whether influence area printing is enabled.
    pub print_influence: bool,
    /// Nonlinear spring behavior type.
    pub spring_type: MatSpringType,
    /// Number of plates assigned to this plate mat.
    pub plate_count: usize,
}

/// Details for an elastic footing support returned by `Support::elastic_footing_detail`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElasticFootingDetail {
    /// Footing length.
    pub length: f64,
    /// Footing width.
    pub width: f64,
    /// Resistance direction.
    pub direction: SupportDirection,
    /// Soil subgrade modulus.
    pub subgrade: f64,
    /// Number of nodes assigned to this elastic footing.
    pub node_count: usize,
}

/// Translational spring direction flags `(fx, fy, fz)` for compression/tension-only springs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SpringAxes {
    /// Enable translational spring along global X (`KFX`).
    pub fx: bool,
    /// Enable translational spring along global Y (`KFY`).
    pub fy: bool,
    /// Enable translational spring along global Z (`KFZ`).
    pub fz: bool,
}

impl SpringAxes {
    /// Creates a [`SpringAxes`] mask for `(fx, fy, fz)`.
    #[must_use]
    pub const fn new(fx: bool, fy: bool, fz: bool) -> Self {
        Self { fx, fy, fz }
    }

    /// Converts to `[kfx, kfy, kfz]` integer flags (`0` or `1`).
    #[must_use]
    pub const fn as_flags(self) -> [i32; 3] {
        [self.fx as i32, self.fy as i32, self.fz as i32]
    }
}

/// Unilateral spring behavior mode for `Support::set_support_spring_behavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SpringBehavior {
    /// `0` — Compression-only spring behavior.
    CompressionOnly,
    /// `1` — Tension-only spring behavior.
    TensionOnly,
}

impl SpringBehavior {
    /// Converts to the `OpenSTAAD` integer spring behavior code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::CompressionOnly => 0,
            Self::TensionOnly => 1,
        }
    }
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

    /// Returns the uppercase axis string (`"X"`, `"Y"`, or `"Z"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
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

    /// Maps a raw `OpenSTAAD` integer direction code (`1..=9`) to [`MemberLoadDirection`].
    pub fn try_from_code(code: i32, operation: &'static str) -> crate::error::Result<Self> {
        match code {
            1 => Ok(Self::LocalX),
            2 => Ok(Self::LocalY),
            3 => Ok(Self::LocalZ),
            4 => Ok(Self::GlobalX),
            5 => Ok(Self::GlobalY),
            6 => Ok(Self::GlobalZ),
            7 => Ok(Self::ProjectedX),
            8 => Ok(Self::ProjectedY),
            9 => Ok(Self::ProjectedZ),
            other => Err(crate::error::Error::TypeMismatch {
                operation,
                expected: "member load direction code 1..=9",
                actual: other.to_string(),
            }),
        }
    }

    /// Maps a 0-based `OpenSTAAD` element direction code (`0..=8`) to [`MemberLoadDirection`].
    pub fn try_from_zero_based_code(
        code: i32,
        operation: &'static str,
    ) -> crate::error::Result<Self> {
        match code {
            0 => Ok(Self::LocalX),
            1 => Ok(Self::LocalY),
            2 => Ok(Self::LocalZ),
            3 => Ok(Self::GlobalX),
            4 => Ok(Self::GlobalY),
            5 => Ok(Self::GlobalZ),
            6 => Ok(Self::ProjectedX),
            7 => Ok(Self::ProjectedY),
            8 => Ok(Self::ProjectedZ),
            other => Err(crate::error::Error::TypeMismatch {
                operation,
                expected: "element load direction code 0..=8",
                actual: other.to_string(),
            }),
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

/// Profile specification type passed to `Property::create_*_property_from_table`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ProfileSpecType {
    /// `-1` — User-defined parameters (`DEFINE`, e.g. `PIPE` / `TUBE` dimensions).
    Define,
    /// `0` — Standard (`ST`).
    Standard,
    /// `1` — Single angle with reversed Y-Z axes (`RA`).
    ReverseAngle,
    /// `2` — Double profile (`D`).
    Double,
    /// `3` — Double angle with long legs back-to-back (`LD`).
    LongLegDoubleAngle,
    /// `4` — Double angle with short legs back-to-back (`SD`).
    ShortLegDoubleAngle,
    /// `5` — Tee section cut from I-shape (`T`).
    Tee,
    /// `6` — Composite section (`CM`).
    Composite,
    /// `7` — Top cover plate (`TC`).
    TopCoverPlate,
    /// `8` — Bottom cover plate (`BC`).
    BottomCoverPlate,
    /// `9` — Top and bottom cover plates (`TB`).
    TopBottomCoverPlate,
    /// `10` — Aluminum double profile (`BA`).
    AluminumDouble,
    /// `11` — Front-to-front channel (`FR`).
    FrontToFront,
    /// `12` — Double angle in star arrangement (`SA`).
    StarAngle,
    /// Any other specification code.
    Other(i32),
}

impl ProfileSpecType {
    /// Converts to the `OpenSTAAD` integer specification code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Define => -1,
            Self::Standard => 0,
            Self::ReverseAngle => 1,
            Self::Double => 2,
            Self::LongLegDoubleAngle => 3,
            Self::ShortLegDoubleAngle => 4,
            Self::Tee => 5,
            Self::Composite => 6,
            Self::TopCoverPlate => 7,
            Self::BottomCoverPlate => 8,
            Self::TopBottomCoverPlate => 9,
            Self::AluminumDouble => 10,
            Self::FrontToFront => 11,
            Self::StarAngle => 12,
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

/// Load list classification passed to `Load::create_load_list`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum LoadListType {
    /// `0` — Standard load list.
    LoadList,
    /// `1` — Load envelope list.
    LoadEnvelopeList,
    /// Any unrecognized load list type code.
    Unknown(i32),
}

impl LoadListType {
    /// Converts to the `OpenSTAAD` integer list type code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::LoadList => 0,
            Self::LoadEnvelopeList => 1,
            Self::Unknown(code) => code,
        }
    }
}

/// Allowable Stress Design (ASD) strength attribute passed to `Load::set_asd_load_attribute`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum AsdStrengthType {
    /// `0` — `STRENGTH_TYPE_NONE`.
    None,
    /// `1` — `NORMAL_ASD_WORKING_STRESS_FORCES_WITHOUT_P_DELTA`.
    NormalWorkingStressWithoutPDelta,
    /// `2` — `NORMAL_ASD_WORKING_STRESS_FORCES_WITH_P_DELTA`.
    NormalWorkingStressWithPDelta,
    /// `3` — `STRENGTH_TYPE_OF_FORCES_WITHOUT_P_DELTA`.
    StrengthWithoutPDelta,
    /// `4` — `STRENGTH_TYPE_OF_FORCES_WITH_P_DELTA`.
    StrengthWithPDelta,
    /// `5` — `COLUMN_ONLY_STRENGTH_TYPE_OF_FORCES_WITHOUT_P_DELTA`.
    ColumnOnlyWithoutPDelta,
    /// `6` — `COLUMN_ONLY_STRENGTH_TYPE_OF_FORCES_WITH_P_DELTA`.
    ColumnOnlyWithPDelta,
    /// Any unrecognized strength type code.
    Unknown(i32),
}

impl AsdStrengthType {
    /// Converts to the `OpenSTAAD` integer strength type code (`0..=6`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::None => 0,
            Self::NormalWorkingStressWithoutPDelta => 1,
            Self::NormalWorkingStressWithPDelta => 2,
            Self::StrengthWithoutPDelta => 3,
            Self::StrengthWithPDelta => 4,
            Self::ColumnOnlyWithoutPDelta => 5,
            Self::ColumnOnlyWithPDelta => 6,
            Self::Unknown(code) => code,
        }
    }
}

/// A load case and multiplication factor pair used in combinations, repeat loads, and reference loads.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LoadFactorPair {
    /// Referenced load case ID.
    pub load_case: LoadCaseId,
    /// Multiplication factor applied to `load_case`.
    pub factor: f64,
}

impl LoadFactorPair {
    /// Creates a new `(load_case, factor)` pair.
    #[must_use]
    pub fn new(load_case: impl Into<LoadCaseId>, factor: f64) -> Self {
        Self {
            load_case: load_case.into(),
            factor,
        }
    }
}

/// Load cases and multiplication factors returned by `Load::combination_load_factors`.
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CombinationLoadFactors {
    /// Individual load case and factor entries in the combination.
    pub pairs: Vec<LoadFactorPair>,
    /// Overall SRSS multiplication factor (trailing element returned by `OpenSTAAD` for SRSS combinations).
    pub srss_factor: Option<f64>,
}

/// Signed axis selection for notional load directions in [`AutoRepeatNotionalOptions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NotionalAxisOption {
    /// Do not generate notional loads along this axis.
    #[default]
    None,
    /// Generate notional load along `+` axis only.
    Positive,
    /// Generate notional load along `-` axis only.
    Negative,
    /// Generate notional loads along both `+` and `-` axis directions.
    Both,
}

impl NotionalAxisOption {
    /// Returns `(include_positive, include_negative)` boolean flags for COM.
    #[must_use]
    pub const fn as_flags(self) -> (bool, bool) {
        match self {
            Self::None => (false, false),
            Self::Positive => (true, false),
            Self::Negative => (false, true),
            Self::Both => (true, true),
        }
    }
}

/// Notional load generation options for [`AutoCombinationRepeatSpec`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AutoRepeatNotionalOptions {
    /// Notional load factor.
    pub factor: f64,
    /// Floor count when applying GB 50017 notional load factors (`None` disables GB 50017 mode).
    pub gb50017_floor_count: Option<i32>,
    /// Notional load directions along global X (`+X` / `-X`).
    pub x: NotionalAxisOption,
    /// Notional load directions along global Z (`+Z` / `-Z`).
    pub z: NotionalAxisOption,
}

/// Configuration for `Load::add_auto_combination_repeat`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AutoCombinationRepeatSpec {
    /// Load combination code name (from `Codes.ini`).
    pub code: String,
    /// Load combination category name (from the code's rule `.ini`).
    pub category: String,
    /// Load case IDs to include (empty considers all load cases in the model).
    pub load_cases: Vec<LoadCaseId>,
    /// Starting load case ID for generated repeat load cases.
    pub start_load_case: LoadCaseId,
    /// Number of generated repeat load cases (`varGeneratedLCS`).
    pub generated_count: i32,
    /// Whether to include reference loads.
    pub include_reference: bool,
    /// Optional notional load generation settings (`None` disables notional loads).
    pub notional: Option<AutoRepeatNotionalOptions>,
}

/// Classification of an individual load item returned by `GetLoadItemType` / `GetLoadTypeCount`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum LoadItemKind {
    /// `3110` — Nodal load (node).
    NodalLoad,
    /// `3120` — Nodal load (inclined).
    NodalInclinedLoad,
    /// `3210` — Uniform force on member.
    UniformForce,
    /// `3220` — Uniform moment on member.
    UniformMoment,
    /// `3230` — Concentrated force on member.
    ConcentratedForce,
    /// `3240` — Concentrated moment on member.
    ConcentratedMoment,
    /// `3250` — Linearly varying member load.
    LinearVarying,
    /// `3260` — Trapezoidal member load.
    Trapezoidal,
    /// `3261` — Hydrostatic member load.
    Hydrostatic,
    /// `3275` — Uniform force on physical member.
    PhysicalUniformForce,
    /// `3280` — Uniform moment on physical member.
    PhysicalUniformMoment,
    /// `3285` — Concentrated force on physical member.
    PhysicalConcentratedForce,
    /// `3290` — Concentrated moment on physical member.
    PhysicalConcentratedMoment,
    /// `3295` — Trapezoidal load on physical member.
    PhysicalTrapezoidal,
    /// `3310` — Full plate pressure load.
    PlatePressure,
    /// `3311` — Concentrated load on plate.
    PlateConcentratedLoad,
    /// `3312` — Partial plate pressure load (or region node load).
    PartialPlatePressure,
    /// `3320` — Trapezoidal plate load.
    PlateTrapezoidal,
    /// `3322` — Solid element load.
    SolidLoad,
    /// `3410` — Area load.
    AreaLoad,
    /// `3510` — Floor load (Y range).
    FloorLoadYRange,
    /// `3511` — Floor load (X range).
    FloorLoadXRange,
    /// `3520` — Floor load (Z range).
    FloorLoadZRange,
    /// `3530` — Floor load group.
    FloorLoadGroup,
    /// `3551` — One-way floor load (X range).
    OneWayFloorLoadXRange,
    /// `3552` — One-way floor load (Y range).
    OneWayFloorLoadYRange,
    /// `3553` — One-way floor load (Z range).
    OneWayFloorLoadZRange,
    /// `3554` — One-way floor load group.
    OneWayFloorLoadGroup,
    /// `3620` — Pre/post-stress load.
    PrePostStress,
    /// `3710` — Temperature load.
    Temperature,
    /// `3720` — Strain load.
    Strain,
    /// `3721` — Strain rate load.
    StrainRate,
    /// `3810` — Fixed-end load.
    FixedEnd,
    /// `3910` — Support displacement nodal load.
    SupportDisplacement,
    /// `4000` — Self-weight.
    SelfWeight,
    /// `4100` — Response spectrum load.
    SpectrumLoad,
    /// `4101` — Response spectrum data.
    SpectrumData,
    /// `4200` — Repeat load.
    RepeatLoad,
    /// `4201` — Repeat load data.
    RepeatLoadData,
    /// `4220` — Reference load.
    ReferenceLoad,
    /// `4222` — Notional load.
    NotionalLoad,
    /// `4223` — Notional load data.
    NotionalLoadData,
    /// `4400` — UBC seismic load.
    UbcLoad,
    /// `4405` — IBC seismic load.
    IbcLoad,
    /// `4410` — IS 1893 seismic load.
    Is1893Load,
    /// `4500` — AIJ seismic load.
    AijLoad,
    /// `4510` — Colombian NSR-98 seismic load.
    ColombianLoad,
    /// `4520` — CFE seismic load.
    CfeLoad,
    /// `4530` — RPA seismic load.
    RpaLoad,
    /// `4540` — NTC seismic load.
    NtcLoad,
    /// `4550` — NRC seismic load.
    NrcLoad,
    /// `4560` — NRC 2005 seismic load.
    NrcLoad2005,
    /// `4561` — NRC 2010 seismic load.
    NrcLoad2010,
    /// `4570` — Turkish seismic load.
    TurkishLoad,
    /// `4575` — GB 50011 seismic load.
    Gb50011Load,
    /// `4576` — Colombian NSR-2010 seismic load.
    Colombian2010Load,
    /// `4600` — Wind load.
    WindLoad,
    /// `4610` — Dynamic wind load.
    WindLoadDynamic,
    /// `4650` — Snow load.
    SnowLoad,
    /// `4651` — Snow load data.
    SnowLoadData,
    /// `4700` — Calculate natural frequency.
    CalculateNaturalFrequency,
    /// `4701` — Calculate Rayleigh frequency.
    CalculateRayleighFrequency,
    /// `4710` — Modal calculation requested.
    ModalCalculationRequested,
    /// `4820` — Time history load.
    TimeHistoryLoad,
    /// Any unrecognized `OpenSTAAD` load item code.
    Unknown(i32),
}

impl LoadItemKind {
    /// Converts to the `OpenSTAAD` integer load item type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::NodalLoad => 3110,
            Self::NodalInclinedLoad => 3120,
            Self::UniformForce => 3210,
            Self::UniformMoment => 3220,
            Self::ConcentratedForce => 3230,
            Self::ConcentratedMoment => 3240,
            Self::LinearVarying => 3250,
            Self::Trapezoidal => 3260,
            Self::Hydrostatic => 3261,
            Self::PhysicalUniformForce => 3275,
            Self::PhysicalUniformMoment => 3280,
            Self::PhysicalConcentratedForce => 3285,
            Self::PhysicalConcentratedMoment => 3290,
            Self::PhysicalTrapezoidal => 3295,
            Self::PlatePressure => 3310,
            Self::PlateConcentratedLoad => 3311,
            Self::PartialPlatePressure => 3312,
            Self::PlateTrapezoidal => 3320,
            Self::SolidLoad => 3322,
            Self::AreaLoad => 3410,
            Self::FloorLoadYRange => 3510,
            Self::FloorLoadXRange => 3511,
            Self::FloorLoadZRange => 3520,
            Self::FloorLoadGroup => 3530,
            Self::OneWayFloorLoadXRange => 3551,
            Self::OneWayFloorLoadYRange => 3552,
            Self::OneWayFloorLoadZRange => 3553,
            Self::OneWayFloorLoadGroup => 3554,
            Self::PrePostStress => 3620,
            Self::Temperature => 3710,
            Self::Strain => 3720,
            Self::StrainRate => 3721,
            Self::FixedEnd => 3810,
            Self::SupportDisplacement => 3910,
            Self::SelfWeight => 4000,
            Self::SpectrumLoad => 4100,
            Self::SpectrumData => 4101,
            Self::RepeatLoad => 4200,
            Self::RepeatLoadData => 4201,
            Self::ReferenceLoad => 4220,
            Self::NotionalLoad => 4222,
            Self::NotionalLoadData => 4223,
            Self::UbcLoad => 4400,
            Self::IbcLoad => 4405,
            Self::Is1893Load => 4410,
            Self::AijLoad => 4500,
            Self::ColombianLoad => 4510,
            Self::CfeLoad => 4520,
            Self::RpaLoad => 4530,
            Self::NtcLoad => 4540,
            Self::NrcLoad => 4550,
            Self::NrcLoad2005 => 4560,
            Self::NrcLoad2010 => 4561,
            Self::TurkishLoad => 4570,
            Self::Gb50011Load => 4575,
            Self::Colombian2010Load => 4576,
            Self::WindLoad => 4600,
            Self::WindLoadDynamic => 4610,
            Self::SnowLoad => 4650,
            Self::SnowLoadData => 4651,
            Self::CalculateNaturalFrequency => 4700,
            Self::CalculateRayleighFrequency => 4701,
            Self::ModalCalculationRequested => 4710,
            Self::TimeHistoryLoad => 4820,
            Self::Unknown(code) => code,
        }
    }

    /// Maps a raw `OpenSTAAD` load item type code to [`LoadItemKind`].
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            3110 => Self::NodalLoad,
            3120 => Self::NodalInclinedLoad,
            3210 => Self::UniformForce,
            3220 => Self::UniformMoment,
            3230 => Self::ConcentratedForce,
            3240 => Self::ConcentratedMoment,
            3250 => Self::LinearVarying,
            3260 => Self::Trapezoidal,
            3261 => Self::Hydrostatic,
            3275 => Self::PhysicalUniformForce,
            3280 => Self::PhysicalUniformMoment,
            3285 => Self::PhysicalConcentratedForce,
            3290 => Self::PhysicalConcentratedMoment,
            3295 => Self::PhysicalTrapezoidal,
            3310 => Self::PlatePressure,
            3311 => Self::PlateConcentratedLoad,
            3312 => Self::PartialPlatePressure,
            3320 => Self::PlateTrapezoidal,
            3322 => Self::SolidLoad,
            3410 => Self::AreaLoad,
            3510 => Self::FloorLoadYRange,
            3511 => Self::FloorLoadXRange,
            3520 => Self::FloorLoadZRange,
            3530 => Self::FloorLoadGroup,
            3551 => Self::OneWayFloorLoadXRange,
            3552 => Self::OneWayFloorLoadYRange,
            3553 => Self::OneWayFloorLoadZRange,
            3554 => Self::OneWayFloorLoadGroup,
            3620 => Self::PrePostStress,
            3710 => Self::Temperature,
            3720 => Self::Strain,
            3721 => Self::StrainRate,
            3810 => Self::FixedEnd,
            3910 => Self::SupportDisplacement,
            4000 => Self::SelfWeight,
            4100 => Self::SpectrumLoad,
            4101 => Self::SpectrumData,
            4200 => Self::RepeatLoad,
            4201 => Self::RepeatLoadData,
            4220 => Self::ReferenceLoad,
            4222 => Self::NotionalLoad,
            4223 => Self::NotionalLoadData,
            4400 => Self::UbcLoad,
            4405 => Self::IbcLoad,
            4410 => Self::Is1893Load,
            4500 => Self::AijLoad,
            4510 => Self::ColombianLoad,
            4520 => Self::CfeLoad,
            4530 => Self::RpaLoad,
            4540 => Self::NtcLoad,
            4550 => Self::NrcLoad,
            4560 => Self::NrcLoad2005,
            4561 => Self::NrcLoad2010,
            4570 => Self::TurkishLoad,
            4575 => Self::Gb50011Load,
            4576 => Self::Colombian2010Load,
            4600 => Self::WindLoad,
            4610 => Self::WindLoadDynamic,
            4650 => Self::SnowLoad,
            4651 => Self::SnowLoadData,
            4700 => Self::CalculateNaturalFrequency,
            4701 => Self::CalculateRayleighFrequency,
            4710 => Self::ModalCalculationRequested,
            4820 => Self::TimeHistoryLoad,
            other => Self::Unknown(other),
        }
    }
}

/// Member load details returned by `Load::member_load_info`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberLoadInfo {
    /// Load direction (`1..=9`).
    pub direction: MemberLoadDirection,
    /// Force/intensity parameters `[dW1, dW2, dW3]`.
    pub forces: [f64; 3],
    /// Distance parameters `[dD1, dD2, dD3]`.
    pub distances: [f64; 3],
}

/// Element load details returned by `Load::element_load_info`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElementLoadInfo {
    /// Load direction (`1..=9`).
    pub direction: MemberLoadDirection,
    /// Element pressure parameters `[dW1, dW2, dW3, dW4]`.
    pub pressures: [f64; 4],
    /// Local element load coordinates `[dX1, dY1, dX2, dY2]`.
    pub coordinates: [f64; 4],
}

/// Uniformly distributed force or moment load entry returned by `Load::udl_loads` and `Load::uni_moments`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberUniformLoad {
    /// Load direction (`1..=9`).
    pub direction: MemberLoadDirection,
    /// Uniform load magnitude (force/length or moment/length).
    pub magnitude: f64,
    /// Distance from start of member to start of load.
    pub d1: f64,
    /// Distance from start of member to end of load.
    pub d2: f64,
    /// Perpendicular distance from member shear center to loading plane.
    pub d3: f64,
}

/// Concentrated force or moment load entry returned by `Load::conc_forces` and `Load::conc_moments`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberConcentratedLoad {
    /// Load direction (`1..=6`).
    pub direction: MemberLoadDirection,
    /// Concentrated force or moment magnitude.
    pub magnitude: f64,
    /// Distance from start of member to load point.
    pub d1: f64,
    /// Perpendicular distance from member shear center to loading plane.
    pub d2: f64,
}

/// Linearly varying member load entry returned by `Load::linear_varying_loads`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberLinearVaryingLoad {
    /// Load direction (`1..=3`, local X, Y, or Z).
    pub direction: MemberLoadDirection,
    /// Load intensity at start of member.
    pub w1: f64,
    /// Load intensity at end of member.
    pub w2: f64,
    /// Load intensity at midpoint (for triangular load).
    pub w3: f64,
}

/// Trapezoidal member load entry returned by `Load::trap_loads`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberTrapezoidalLoad {
    /// Load direction (`1..=9`).
    pub direction: MemberLoadDirection,
    /// Load intensity at start of loaded span.
    pub w1: f64,
    /// Load intensity at end of loaded span.
    pub w2: f64,
    /// Distance from start of member to loading start point.
    pub d1: f64,
    /// Distance from start of member to loading stop point.
    pub d2: f64,
}

/// Plate element pressure specification and query entry (`AddElementPressure` / `GetElementPressureLoads`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElementPressureSpec {
    /// Load direction (`1..=9`).
    pub direction: MemberLoadDirection,
    /// Pressure (or concentrated force) magnitude.
    pub pressure: f64,
    /// Local top-left X coordinate (or concentrated X).
    pub x1: f64,
    /// Local top-left Y coordinate (or concentrated Y).
    pub y1: f64,
    /// Local bottom-right X coordinate (`0.0` for full-plate or concentrated).
    pub x2: f64,
    /// Local bottom-right Y coordinate (`0.0` for full-plate or concentrated).
    pub y2: f64,
}

/// Plate element concentrated load entry returned by `Load::element_conc_loads`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElementConcLoad {
    /// Load direction (`1..=9`).
    pub direction: MemberLoadDirection,
    /// Concentrated load magnitude.
    pub pressure: f64,
    /// Local X coordinate from plate center.
    pub x: f64,
    /// Local Y coordinate from plate center.
    pub y: f64,
}

/// Variation direction for `Load::add_element_trapezoidal_pressure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ElementTrapezoidalVaryDirection {
    /// `1` — Vary along local X.
    X,
    /// `2` — Vary along local Y.
    Y,
    /// `3` — Vary across corner joints (`JOINT`).
    Joint,
    /// Any unrecognized variation code.
    Unknown(i32),
}

impl ElementTrapezoidalVaryDirection {
    /// Converts to the `OpenSTAAD` integer code (`1..=3`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::X => 1,
            Self::Y => 2,
            Self::Joint => 3,
            Self::Unknown(code) => code,
        }
    }
}

/// Specification for `Load::add_element_trapezoidal_pressure`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElementTrapezoidalPressureSpec {
    /// Load direction (`3..=6` for `LocalZ`, `GlobalX`, `GlobalY`, `GlobalZ`).
    pub load_direction: MemberLoadDirection,
    /// Variation direction (`X`, `Y`, or `Joint`).
    pub vary_direction: ElementTrapezoidalVaryDirection,
    /// Pressure at start (or corner node 1 when `vary_direction` is `Joint`).
    pub start_pressure: f64,
    /// Pressure at end (or corner node 2 when `vary_direction` is `Joint`).
    pub end_pressure: f64,
    /// Pressure at corner node 3 (used only when `vary_direction` is `Joint`).
    pub pressure3: f64,
    /// Pressure at corner node 4 (used only when `vary_direction` is `Joint`).
    pub pressure4: f64,
}

/// Global 3D coordinate bounds `(x_min..=x_max, y_min..=y_max, z_min..=z_max)`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AxisBounds3 {
    /// Minimum global X coordinate.
    pub x_min: f64,
    /// Maximum global X coordinate.
    pub x_max: f64,
    /// Minimum global Y coordinate.
    pub y_min: f64,
    /// Maximum global Y coordinate.
    pub y_max: f64,
    /// Minimum global Z coordinate.
    pub z_min: f64,
    /// Maximum global Z coordinate.
    pub z_max: f64,
}

/// Range selection mode for `Load::add_member_floor_load_ex` and `Load::add_seismic_def_floor_weight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum FloorLoadRangeType {
    /// `0` — X-RANGE.
    XRange,
    /// `1` — Y-RANGE.
    YRange,
    /// `2` — Z-RANGE.
    ZRange,
    /// `3` — Floor group load.
    Group,
    /// Any unrecognized range type code.
    Unknown(i32),
}

impl FloorLoadRangeType {
    /// Converts to the `OpenSTAAD` integer code (`0..=3`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::XRange => 0,
            Self::YRange => 1,
            Self::ZRange => 2,
            Self::Group => 3,
            Self::Unknown(code) => code,
        }
    }
}

/// Global direction code (`0 = Global X`, `1 = Global Y`, `2 = Global Z`) for `AddMemberFloorLoadEx`,
/// `AddSeismicDefFloorWeight`, and `AddSeismicLoad`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum FloorLoadDirection {
    /// `0` — Global X.
    GlobalX,
    /// `1` — Global Y.
    GlobalY,
    /// `2` — Global Z.
    GlobalZ,
    /// Any unrecognized direction code.
    Unknown(i32),
}

impl FloorLoadDirection {
    /// Converts to the `OpenSTAAD` integer code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::GlobalX => 0,
            Self::GlobalY => 1,
            Self::GlobalZ => 2,
            Self::Unknown(code) => code,
        }
    }
}

/// Distribution / floor-group selector (`grpOrOneWay`) for floor loads and seismic floor weights.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FloorLoadTarget {
    /// Standard two-way floor load (`0`).
    #[default]
    TwoWay,
    /// One-way floor load (`"0"`).
    OneWay,
    /// Floor group name (`FLOOR` group).
    Group(String),
}

/// Specification for `Load::add_member_floor_load_ex` and `Load::add_seismic_def_floor_weight`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FloorLoadSpec {
    /// Coordinate range or group mode.
    pub range_type: FloorLoadRangeType,
    /// Global loading direction.
    pub direction: FloorLoadDirection,
    /// Pressure magnitude.
    pub pressure: f64,
    /// Two-way, one-way, or floor group target.
    pub target: FloorLoadTarget,
    /// Bounding box coordinates.
    pub bounds: AxisBounds3,
}

/// Beam influence area entry returned by `Load::influence_area`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BeamInfluenceArea {
    /// Beam identifier.
    pub beam: BeamId,
    /// Tributary influence area on `beam`.
    pub area: f64,
}

/// Intensity-height data point for `Load::add_wind_intensity`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WindIntensityPoint {
    /// Wind pressure intensity at `height`.
    pub intensity: f64,
    /// Height above ground/datum.
    pub height: f64,
}

/// Wind loading direction passed to `Load::add_wind_load`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum WindDirection {
    /// `1` — Global `+X`.
    GlobalX,
    /// `3` — Global `+Z`.
    GlobalZ,
    /// `4` — Global `-X`.
    GlobalNegX,
    /// `6` — Global `-Z`.
    GlobalNegZ,
    /// Any unrecognized wind direction code.
    Unknown(i32),
}

impl WindDirection {
    /// Converts to the `OpenSTAAD` integer wind direction code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::GlobalX => 1,
            Self::GlobalZ => 3,
            Self::GlobalNegX => 4,
            Self::GlobalNegZ => 6,
            Self::Unknown(code) => code,
        }
    }
}

/// Specification for `Load::add_wind_load`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WindLoadSpec {
    /// Wind definition type number ID.
    pub type_no: i32,
    /// Wind load direction (`GlobalX`, `GlobalZ`, `GlobalNegX`, `GlobalNegZ`).
    pub direction: WindDirection,
    /// Multiplying factor (negative values reverse load direction).
    pub factor: f64,
    /// `true` for open structure, `false` for closed structure.
    pub open_structure: bool,
    /// Global bounding box for wind load application.
    pub bounds: AxisBounds3,
}

/// ASCE 7 wind standard edition code for `AddWindDefinitionASCE7Parameters` and
/// `ComputeWallWindPressureProfile`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Asce7Code {
    /// `0` — ASCE 7-1995.
    Asce7_1995,
    /// `1` — ASCE 7-2002.
    Asce7_2002,
    /// `2` — ASCE 7-2010.
    Asce7_2010,
    /// `3` — ASCE 7-2016.
    Asce7_2016,
    /// Any unrecognized ASCE 7 code.
    Unknown(i32),
}

impl Asce7Code {
    /// Converts to the `OpenSTAAD` integer ASCE 7 code (`0..=3`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Asce7_1995 => 0,
            Self::Asce7_2002 => 1,
            Self::Asce7_2010 => 2,
            Self::Asce7_2016 => 3,
            Self::Unknown(code) => code,
        }
    }
}

/// Building risk / importance category for ASCE 7 wind definitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Asce7BuildingClass {
    /// `0` — Category I.
    CategoryI,
    /// `1` — Category II.
    CategoryII,
    /// `2` — Category III.
    CategoryIII,
    /// `3` — Category IV.
    CategoryIV,
    /// Any unrecognized building class code.
    Unknown(i32),
}

impl Asce7BuildingClass {
    /// Converts to the `OpenSTAAD` integer category code (`0..=3`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::CategoryI => 0,
            Self::CategoryII => 1,
            Self::CategoryIII => 2,
            Self::CategoryIV => 3,
            Self::Unknown(code) => code,
        }
    }
}

/// Structure classification for ASCE 7 wind definitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Asce7StructureType {
    /// `0` — Building structures.
    Building,
    /// `1` — Chimney, tank, and similar structures.
    Chimney,
    /// `2` — Solid signs.
    SolidSign,
    /// `3` — Open signs.
    OpenSign,
    /// `4` — Lattice framework.
    LatticeFramework,
    /// `5` — Trussed tower.
    TrussedTower,
    /// Any unrecognized structure type code.
    Unknown(i32),
}

impl Asce7StructureType {
    /// Converts to the `OpenSTAAD` integer structure type code (`0..=5`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Building => 0,
            Self::Chimney => 1,
            Self::SolidSign => 2,
            Self::OpenSign => 3,
            Self::LatticeFramework => 4,
            Self::TrussedTower => 5,
            Self::Unknown(code) => code,
        }
    }
}

/// Wind exposure category (`A`..`D`) for ASCE 7 wind definitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum WindExposureCategory {
    /// `0` — Exposure A.
    A,
    /// `1` — Exposure B.
    B,
    /// `2` — Exposure C.
    C,
    /// `3` — Exposure D.
    D,
    /// Any unrecognized exposure category code.
    Unknown(i32),
}

impl WindExposureCategory {
    /// Converts to the `OpenSTAAD` integer exposure code (`0..=3`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::A => 0,
            Self::B => 1,
            Self::C => 2,
            Self::D => 3,
            Self::Unknown(code) => code,
        }
    }
}

/// Building wall face for ASCE 7 wind pressure calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum WindWallType {
    /// `0` — Windward wall.
    Windward,
    /// `1` — Leeward wall.
    Leeward,
    /// `2` — Side wall.
    SideWall,
    /// Any unrecognized wall type code.
    Unknown(i32),
}

impl WindWallType {
    /// Converts to the `OpenSTAAD` integer wall type code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Windward => 0,
            Self::Leeward => 1,
            Self::SideWall => 2,
            Self::Unknown(code) => code,
        }
    }
}

/// Shared ASCE 7 terrain and building parameters used by
/// `Load::compute_wall_wind_pressure_profile` and `Load::compute_wall_wind_pressure_profile_asce7_2016`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Asce7WallWindProfileSpec {
    /// Basic wind speed.
    pub wind_speed: f64,
    /// Building risk/importance class.
    pub building_class: Asce7BuildingClass,
    /// Structure classification.
    pub structure_type: Asce7StructureType,
    /// Terrain exposure category.
    pub exposure: WindExposureCategory,
    /// `true` for speed-up over escarpments, `false` over hills.
    pub escarpment: bool,
    /// Unit codes for the 8 input quantities (`[speed_unit, ground_elev_unit, h_unit, lh_unit, x_unit, bldg_h_unit, bldg_l_unit, bldg_w_unit]`).
    pub units_data: [i32; 8],
    /// Escarpment geometry `[type, H, Lh, x]`.
    pub escarpment_data: [f64; 4],
    /// Building/structure geometry and dynamic properties (7 elements).
    pub building_data: [f64; 7],
    /// Target wall face (`Windward`, `Leeward`, or `SideWall`).
    pub wall_type: WindWallType,
}

/// Full ASCE 7 wind definition parameters for `Load::add_wind_definition_asce7`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Asce7WindDefinitionSpec {
    /// Wind definition type number ID.
    pub type_no: i32,
    /// ASCE 7 edition.
    pub code: Asce7Code,
    /// Ground elevation above sea level (required for `Asce7_2016`, `0.0` otherwise).
    pub height_above_sea_level: f64,
    /// `true` for flexible structure, `false` for rigid structure.
    pub is_flexible: bool,
    /// Common wind profile parameters.
    pub profile: Asce7WallWindProfileSpec,
    /// Per-factor user-override flags (`1` = user input, `0` = calculated) for `[Kz, Kzt, I, Kd, Ke, G, Cp, GCpi]`.
    pub factors_user_input: [i32; 8],
    /// Factor values `[Kz, Kzt, I, Kd, Ke, G, Cp, GCpi]`.
    pub factors: [f64; 8],
}

/// Seismic code identifier passed to `Load::add_seismic_definition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SeismicCode {
    /// `0` — UBC 1985.
    Ubc1985,
    /// `1` — UBC 1994.
    Ubc1994,
    /// `2` — UBC 1997.
    Ubc1997,
    /// `3` — Indian IS 1893-1984.
    Is1893_1984,
    /// `4` — Indian IS 1893-2002/2005.
    Is1893_2002,
    /// `5` — IBC 2000.
    Ibc2000,
    /// `6` — IBC 2003.
    Ibc2003,
    /// `7` — Colombian NSR-98.
    Nsr98,
    /// `8` — Japanese AIJ.
    Aij,
    /// `9` — Algerian RPA.
    Rpa,
    /// `10` — Mexican CFE-1993.
    Cfe1993,
    /// `11` — Mexican NTC-1987.
    Ntc1987,
    /// `12` — Indian IS 1893-2016.
    Is1893_2016,
    /// `13` — Indian IS 1893 (Part 4) 2015.
    Is1893Part4_2015,
    /// `14` — IBC 2006.
    Ibc2006,
    /// `15` — IBC 2012.
    Ibc2012,
    /// `16` — IBC 2015.
    Ibc2015,
    /// `17` — IBC 2018.
    Ibc2018,
    /// `18` — Canadian NRC-2005.
    Nrc2005,
    /// `19` — Canadian NRC-2010.
    Nrc2010,
    /// `20` — Canadian NRC-1995.
    Nrc1995,
    /// `21` — Colombian NSR-2010.
    Nsr2010,
    /// `22` — Chinese GB50011-2001.
    Gb50011_2001,
    /// `23` — Chinese GB50011-2010.
    Gb50011_2010,
    /// `24` — Turkish.
    Turkish,
    /// Any unrecognized seismic code.
    Unknown(i32),
}

impl SeismicCode {
    /// Converts to the `OpenSTAAD` integer seismic code (`0..=24`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Ubc1985 => 0,
            Self::Ubc1994 => 1,
            Self::Ubc1997 => 2,
            Self::Is1893_1984 => 3,
            Self::Is1893_2002 => 4,
            Self::Ibc2000 => 5,
            Self::Ibc2003 => 6,
            Self::Nsr98 => 7,
            Self::Aij => 8,
            Self::Rpa => 9,
            Self::Cfe1993 => 10,
            Self::Ntc1987 => 11,
            Self::Is1893_2016 => 12,
            Self::Is1893Part4_2015 => 13,
            Self::Ibc2006 => 14,
            Self::Ibc2012 => 15,
            Self::Ibc2015 => 16,
            Self::Ibc2018 => 17,
            Self::Nrc2005 => 18,
            Self::Nrc2010 => 19,
            Self::Nrc1995 => 20,
            Self::Nsr2010 => 21,
            Self::Gb50011_2001 => 22,
            Self::Gb50011_2010 => 23,
            Self::Turkish => 24,
            Self::Unknown(code) => code,
        }
    }
}

/// Seismic code selector used specifically by `Load::add_seismic_def_member_weight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SeismicMemberWeightCode {
    /// `0` — Auto-detect from active seismic definition.
    AutoDetect,
    /// `1` — Algerian RPA.
    Rpa,
    /// `2` — Canadian NRC-1995.
    Nrc1995,
    /// `3` — Canadian NRC-2005.
    Nrc2005,
    /// `4` — Canadian NRC-2010.
    Nrc2010,
    /// `5` — Canadian NRC-2020.
    Nrc2020,
    /// `6` — Chinese GB50011-2001.
    Gb50011_2001,
    /// `7` — Chinese GB50011-2010.
    Gb50011_2010,
    /// `8` — Colombian NSR-95.
    Nsr95,
    /// `9` — Colombian NSR-2010.
    Nsr2010,
    /// `10` — IBC 2000.
    Ibc2000,
    /// `11` — IBC 2003 / ASCE 7-02.
    Ibc2003,
    /// `12` — IBC 2006/2009 / ASCE 7-05.
    Ibc2006,
    /// `13` — IBC 2012 / ASCE 7-10.
    Ibc2012,
    /// `14` — IBC 2015 / ASCE 7-10.
    Ibc2015,
    /// `15` — IBC 2018 / ASCE 7-16.
    Ibc2018,
    /// `16` — Indian IS 1893-1984.
    Is1893_1984,
    /// `17` — Indian IS 1893-2002/2005.
    Is1893_2002,
    /// `18` — Indian IS 1893-2016.
    Is1893_2016,
    /// `19` — Indian IS 1893 (Part 4) 2015.
    Is1893Part4_2015,
    /// `20` — Japanese AIJ.
    Aij,
    /// `21` — Mexican CFE-1993.
    Cfe1993,
    /// `22` — Mexican NTC-1987.
    Ntc1987,
    /// `23` — Turkish.
    Turkish,
    /// `24` — UBC 1985.
    Ubc1985,
    /// `25` — UBC 1994.
    Ubc1994,
    /// `26` — UBC 1997.
    Ubc1997,
    /// Any unrecognized seismic weight code.
    Unknown(i32),
}

impl SeismicMemberWeightCode {
    /// Converts to the `OpenSTAAD` integer code (`0..=26`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::AutoDetect => 0,
            Self::Rpa => 1,
            Self::Nrc1995 => 2,
            Self::Nrc2005 => 3,
            Self::Nrc2010 => 4,
            Self::Nrc2020 => 5,
            Self::Gb50011_2001 => 6,
            Self::Gb50011_2010 => 7,
            Self::Nsr95 => 8,
            Self::Nsr2010 => 9,
            Self::Ibc2000 => 10,
            Self::Ibc2003 => 11,
            Self::Ibc2006 => 12,
            Self::Ibc2012 => 13,
            Self::Ibc2015 => 14,
            Self::Ibc2018 => 15,
            Self::Is1893_1984 => 16,
            Self::Is1893_2002 => 17,
            Self::Is1893_2016 => 18,
            Self::Is1893Part4_2015 => 19,
            Self::Aij => 20,
            Self::Cfe1993 => 21,
            Self::Ntc1987 => 22,
            Self::Turkish => 23,
            Self::Ubc1985 => 24,
            Self::Ubc1994 => 25,
            Self::Ubc1997 => 26,
            Self::Unknown(code) => code,
        }
    }
}

/// Distribution kind for `Load::add_seismic_def_member_weight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SeismicMemberWeightKind {
    /// `1` — Uniform member weight.
    Uniform,
    /// `2` — Concentrated member weight.
    Concentrated,
    /// Any unrecognized member weight kind code.
    Unknown(i32),
}

impl SeismicMemberWeightKind {
    /// Converts to the `OpenSTAAD` integer code (`1` or `2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Uniform => 1,
            Self::Concentrated => 2,
            Self::Unknown(code) => code,
        }
    }
}

/// Specification for `Load::add_seismic_def_member_weight`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SeismicMemberWeightSpec {
    /// Seismic code selector.
    pub seismic_code: SeismicMemberWeightCode,
    /// Uniform or concentrated weight.
    pub kind: SeismicMemberWeightKind,
    /// Weight magnitude.
    pub weight: f64,
    /// Start distance from member start node.
    pub start_dist: f64,
    /// End distance from member start node.
    pub end_dist: f64,
    /// Target member IDs.
    pub members: Vec<BeamId>,
}

/// Wall area direction (`"X"` or `"Z"`) for `Load::add_seismic_def_wall_area`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WallAreaDirection {
    /// `"X"` — Global X direction.
    X,
    /// `"Z"` — Global Z direction.
    Z,
}

impl WallAreaDirection {
    /// Returns the `OpenSTAAD` direction string (`"X"` or `"Z"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Z => "Z",
        }
    }
}

/// Direction code passed to `Load::add_notional_load`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum NotionalLoadDirection {
    /// `1` — X direction.
    X,
    /// `2` — Y direction.
    Y,
    /// `3` — Z direction.
    Z,
    /// `4` — `GlobalLoadDirection` X.
    GlobalX,
    /// `5` — `GlobalLoadDirection` Y.
    GlobalY,
    /// `6` — `GlobalLoadDirection` Z.
    GlobalZ,
    /// Any unrecognized notional direction code.
    Unknown(i32),
}

impl NotionalLoadDirection {
    /// Converts to the `OpenSTAAD` integer direction code (`1..=6`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::X => 1,
            Self::Y => 2,
            Self::Z => 3,
            Self::GlobalX => 4,
            Self::GlobalY => 5,
            Self::GlobalZ => 6,
            Self::Unknown(code) => code,
        }
    }
}

/// Single notional load contribution passed to `Load::add_notional_load`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NotionalLoadEntry {
    /// Source primary or reference load case ID.
    pub load_case: LoadCaseId,
    /// Multiplication factor.
    pub factor: f64,
    /// Notional load direction.
    pub direction: NotionalLoadDirection,
}

/// Source load reference returned by `Load::notional_load_by_index`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NotionalSourceLoad {
    /// Positive COM ID — primary load case.
    Primary(LoadCaseId),
    /// Negative COM ID — reference load case (stored as positive [`LoadCaseId`]).
    Reference(LoadCaseId),
}

/// Notional load item returned by `Load::notional_load_by_index`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NotionalLoadItem {
    /// Global direction (`X`, `Y`, or `Z`).
    pub direction: GlobalAxis,
    /// Source primary or reference load case.
    pub source: NotionalSourceLoad,
    /// Multiplication factor.
    pub factor: f64,
}

/// Direct analysis parameter kind (`FLEX = 0`, `AXIAL = 2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum DirectAnalysisParamType {
    /// `0` — Flexural stiffness factor (`FLEX`).
    Flex,
    /// `2` — Axial stiffness member list (`AXIAL`).
    Axial,
    /// Any unrecognized parameter type code.
    Unknown(i32),
}

impl DirectAnalysisParamType {
    /// Converts to the `OpenSTAAD` integer code (`0` or `2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Flex => 0,
            Self::Axial => 2,
            Self::Unknown(code) => code,
        }
    }
}

/// Response spectrum loading code passed to `Load::add_response_spectrum_load`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ResponseSpectrumCode {
    /// `0` — Generic or custom.
    Custom,
    /// `1` — IS:1893 Part 1 2002.
    Is1893Part1_2002,
    /// `2` — IS:1893 2016.
    Is1893_2016,
    /// `3` — IS:1893 Part 4 2015.
    Is1893Part4_2015,
    /// `4` — ENV 1998-1:1994.
    Eurocode8_1994,
    /// `5` — EN 1998-1:2004.
    Eurocode8_2004,
    /// `6` — IBC 2006.
    Ibc2006,
    /// `7` — IBC 2012.
    Ibc2012,
    /// `8` — IBC 2015.
    Ibc2015,
    /// `9` — IBC 2018.
    Ibc2018,
    /// `10` — `SNiP` II-7-81.
    SnipIi7_81,
    /// `11` — SP 14.13330.2011.
    Sp14_2011,
    /// `12` — Canadian NRC-2005.
    Nrc2005,
    /// `13` — Canadian NRC-2010.
    Nrc2010,
    /// `14` — GB 50011 2010.
    Gb50011_2010,
    /// `15` — Canadian NRC-2020.
    Nrc2020,
    /// Any unrecognized response spectrum code.
    Unknown(i32),
}

impl ResponseSpectrumCode {
    /// Converts to the `OpenSTAAD` integer code (`0..=15`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Custom => 0,
            Self::Is1893Part1_2002 => 1,
            Self::Is1893_2016 => 2,
            Self::Is1893Part4_2015 => 3,
            Self::Eurocode8_1994 => 4,
            Self::Eurocode8_2004 => 5,
            Self::Ibc2006 => 6,
            Self::Ibc2012 => 7,
            Self::Ibc2015 => 8,
            Self::Ibc2018 => 9,
            Self::SnipIi7_81 => 10,
            Self::Sp14_2011 => 11,
            Self::Nrc2005 => 12,
            Self::Nrc2010 => 13,
            Self::Gb50011_2010 => 14,
            Self::Nrc2020 => 15,
            Self::Unknown(code) => code,
        }
    }
}

/// Modal combination rule passed to `Load::add_response_spectrum_load`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ModalCombinationRule {
    /// `0` — SRSS.
    Srss,
    /// `1` — ABS.
    Abs,
    /// `2` — CQC.
    Cqc,
    /// `3` — ASCE.
    Asce,
    /// `4` — TEN.
    Ten,
    /// `5` — CSM.
    Csm,
    /// `6` — GRP.
    Grp,
    /// Any unrecognized modal combination code.
    Unknown(i32),
}

impl ModalCombinationRule {
    /// Converts to the `OpenSTAAD` integer modal combination code (`0..=6`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Srss => 0,
            Self::Abs => 1,
            Self::Cqc => 2,
            Self::Asce => 3,
            Self::Ten => 4,
            Self::Csm => 5,
            Self::Grp => 6,
            Self::Unknown(code) => code,
        }
    }
}

/// Specification for `Load::add_response_spectrum_load`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ResponseSpectrumSpec {
    /// Response spectrum loading code.
    pub code: ResponseSpectrumCode,
    /// Modal combination rule.
    pub combination: ModalCombinationRule,
    /// Primary parameter `(keyword, value)` pairs (Set 1).
    pub set1_params: Vec<(String, f64)>,
    /// Spectrum generation `(keyword, value)` pairs (Set 2, mutually exclusive with `spectral_pairs`).
    pub set2_params: Vec<(String, f64)>,
    /// Explicit `(period, acceleration)` spectrum data pairs (mutually exclusive with `set2_params`).
    pub spectral_pairs: Vec<(f64, f64)>,
}

/// Response spectrum load details returned by `Load::response_spectrum_load`.
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ResponseSpectrumLoadData {
    /// Parameter values in requested order (or full code order when no filter was passed).
    pub parameter_values: Vec<f64>,
    /// `(period, acceleration)` spectral data pairs.
    pub spectral_pairs: Vec<(f64, f64)>,
}

/// Nonlinear nodal displacement result returned by `Output::nl_node_displacements`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NonlinearNodeDisplacements {
    /// Load level factor at the queried nonlinear load step.
    pub load_level: f64,
    /// Global nodal displacements `(dx, dy, dz, rx, ry, rz)`.
    pub displacements: NodeDisplacements,
}

/// Statics check result returned by `Output::static_check_result`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StaticCheckResult {
    /// Sum of applied loads `[FX, FY, FZ, MX, MY, MZ]`.
    pub loads: Force6,
    /// Sum of support reactions `[FX, FY, FZ, MX, MY, MZ]`.
    pub reactions: Force6,
}

/// Elastic mat foundation influence area components for one node (`Output::mat_influence_areas`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatInfluenceArea {
    /// Influence area in the YZ plane.
    pub yz: f64,
    /// Influence area in the ZX plane.
    pub zx: f64,
    /// Influence area in the XY plane.
    pub xy: f64,
}

/// Base pressure components `(x, y, z)` at one node (`Output::base_pressures`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BasePressure {
    /// Base pressure along global X.
    pub x: f64,
    /// Base pressure along global Y.
    pub y: f64,
    /// Base pressure along global Z.
    pub z: f64,
}

/// Maximum section displacement and its position along a member (`Output::max_section_displacement`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SectionDisplacementExtrema {
    /// Maximum section displacement in the queried global axis direction.
    pub max_displacement: f64,
    /// Distance along the member from the start node where `max_displacement` occurs.
    pub position: f64,
}

/// Maximum compressive and tensile stresses and section corner indicators (`Output::max_beam_stresses`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaxBeamStresses {
    /// Maximum compressive stress on the beam.
    pub max_compressive_stress: f64,
    /// Section corner index (`1..=4`, or `0` for non-corner sections such as circular/pipe).
    pub compressive_corner: i32,
    /// Maximum tensile stress on the beam.
    pub max_tensile_stress: f64,
    /// Section corner index (`1..=4`, or `0` for non-corner sections such as circular/pipe).
    pub tensile_corner: i32,
}

/// Intermediate local Y and Z deflections at a member section (`Output::intermediate_deflection_at_distance`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IntermediateDeflection {
    /// Deflection in local Y.
    pub dy: f64,
    /// Deflection in local Z.
    pub dz: f64,
}

/// Plate center shear stresses, bending moments, and membrane stresses (`Output::plate_center_stresses_and_moments`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlateCenterStressesAndMoments {
    /// Shear stress on local X face in Z direction (`SQX`).
    pub sqx: f64,
    /// Shear stress on local Y face in Z direction (`SQY`).
    pub sqy: f64,
    /// Moment per unit width about local X face (`MX`).
    pub mx: f64,
    /// Moment per unit width about local Y face (`MY`).
    pub my: f64,
    /// Torsional moment per unit width in local X-Y plane (`MXY`).
    pub mxy: f64,
    /// Axial membrane stress in local X direction (`SX`).
    pub sx: f64,
    /// Axial membrane stress in local Y direction (`SY`).
    pub sy: f64,
    /// In-plane shear stress in local X-Y plane (`SXY`).
    pub sxy: f64,
}

/// Plate center normal principal stresses on top and bottom faces (`Output::plate_center_normal_principal_stresses`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlateNormalPrincipalStresses {
    /// Maximum in-plane principal stress on the top surface.
    pub top_max: f64,
    /// Minimum in-plane principal stress on the top surface.
    pub top_min: f64,
    /// Maximum in-plane principal stress on the bottom surface.
    pub bottom_max: f64,
    /// Minimum in-plane principal stress on the bottom surface.
    pub bottom_min: f64,
}

/// Plate center shear and membrane stress components (`Output::plate_center_forces`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlateCenterForces {
    /// Shear stress on local X face in Z direction (`SQX`).
    pub sqx: f64,
    /// Shear stress on local Y face in Z direction (`SQY`).
    pub sqy: f64,
    /// Axial membrane stress in local X direction (`SX`).
    pub sx: f64,
    /// Axial membrane stress in local Y direction (`SY`).
    pub sy: f64,
    /// In-plane shear stress in local X-Y plane (`SXY`).
    pub sxy: f64,
}

/// Plate center bending and torsional moments per unit width (`Output::plate_center_moments`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlateCenterMoments {
    /// Moment per unit width about local X face (`MX`).
    pub mx: f64,
    /// Moment per unit width about local Y face (`MY`).
    pub my: f64,
    /// Torsional moment per unit width in local X-Y plane (`MXY`).
    pub mxy: f64,
}

/// Plate center principal stresses, maximum shear stresses, and principal angles (`Output::plate_center_principal_stresses_and_angles`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlatePrincipalStressesAndAngles {
    /// Top-surface maximum in-plane principal stress.
    pub top_max_principal: f64,
    /// Top-surface minimum in-plane principal stress.
    pub top_min_principal: f64,
    /// Top-surface maximum in-plane shear stress.
    pub top_max_shear: f64,
    /// Bottom-surface maximum in-plane principal stress.
    pub bottom_max_principal: f64,
    /// Bottom-surface minimum in-plane principal stress.
    pub bottom_min_principal: f64,
    /// Bottom-surface maximum in-plane shear stress.
    pub bottom_max_shear: f64,
    /// Top-surface principal angle relative to local X axis.
    pub top_angle: f64,
    /// Bottom-surface principal angle relative to local X axis.
    pub bottom_angle: f64,
}

/// Plate center Von Mises stresses on top and bottom surfaces (`Output::plate_center_von_mises_stresses`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlateVonMisesStresses {
    /// Von Mises stress on the top surface.
    pub top: f64,
    /// Von Mises stress on the bottom surface.
    pub bottom: f64,
}

/// Complete 32-component plate stress state at a point (`Output::plate_stress_at_point`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlatePointStresses {
    /// Index 0 (`None`).
    pub none: f64,
    /// Index 1 (`MaxAbs`).
    pub max_abs: f64,
    /// Index 2 (`TopMax`).
    pub top_max: f64,
    /// Index 3 (`TopMin`).
    pub top_min: f64,
    /// Index 4 (`TopTauMax`).
    pub top_tau_max: f64,
    /// Index 5 (`BotMax`).
    pub bot_max: f64,
    /// Index 6 (`BotMin`).
    pub bot_min: f64,
    /// Index 7 (`BotTauMax`).
    pub bot_tau_max: f64,
    /// Index 8 (`MaxVM`).
    pub max_vm: f64,
    /// Index 9 (`VMTopMax`).
    pub vm_top_max: f64,
    /// Index 10 (`VMBotMax`).
    pub vm_bot_max: f64,
    /// Index 11 (`MaxTresca`).
    pub max_tresca: f64,
    /// Index 12 (`TopTresca`).
    pub top_tresca: f64,
    /// Index 13 (`BotTresca`).
    pub bot_tresca: f64,
    /// Index 14 (`FX`).
    pub fx: f64,
    /// Index 15 (`FY`).
    pub fy: f64,
    /// Index 16 (`FXY`).
    pub fxy: f64,
    /// Index 17 (`MX`).
    pub mx: f64,
    /// Index 18 (`MY`).
    pub my: f64,
    /// Index 19 (`MZ`).
    pub mz: f64,
    /// Index 20 (`QX`).
    pub qx: f64,
    /// Index 21 (`QY`).
    pub qy: f64,
    /// Index 22 (`Global`).
    pub global: f64,
    /// Index 23 (`GlobalMembraneStresses`).
    pub global_membrane_stresses: f64,
    /// Index 24 (`GlobalshearStresses`).
    pub global_shear_stresses: f64,
    /// Index 25 (`BasePres`).
    pub base_pres: f64,
    /// Index 26 (`CombXTop`).
    pub comb_x_top: f64,
    /// Index 27 (`CombYTop`).
    pub comb_y_top: f64,
    /// Index 28 (`CombXYTop`).
    pub comb_xy_top: f64,
    /// Index 29 (`CombXBot`).
    pub comb_x_bot: f64,
    /// Index 30 (`CombYBot`).
    pub comb_y_bot: f64,
    /// Index 31 (`CombXYBot`).
    pub comb_xy_bot: f64,
}

/// Cut-line definition for plate/surface resultant force queries.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CutLineSpec {
    /// Cut-line start coordinates `[x, y, z]`.
    pub start_point: Point3,
    /// Cut-line end coordinates `[x, y, z]`.
    pub end_point: Point3,
    /// Whether resultant forces are expressed in local cut-line (`Local`) or global (`Global`) axes.
    pub coordinate_system: CoordinateSystem,
    /// Node representing the origin point for building the surface axis system.
    pub origin_node: NodeId,
    /// Node representing the second point for building the surface axis system.
    pub second_node: NodeId,
    /// Node representing the third point for building the surface axis system.
    pub third_node: NodeId,
}

/// Solid normal stresses `[SXX, SYY, SZZ]` (`Output::solid_normal_stresses`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SolidNormalStresses {
    /// Normal stress along X (`SXX`).
    pub sxx: f64,
    /// Normal stress along Y (`SYY`).
    pub syy: f64,
    /// Normal stress along Z (`SZZ`).
    pub szz: f64,
}

/// Solid shear stresses `[SXY, SYZ, SZX]` (`Output::solid_shear_stresses`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SolidShearStresses {
    /// Shear stress in XY (`SXY`).
    pub sxy: f64,
    /// Shear stress in YZ (`SYZ`).
    pub syz: f64,
    /// Shear stress in ZX (`SZX`).
    pub szx: f64,
}

/// Solid principal stresses `[S1, S2, S3]` (`Output::solid_principal_stresses`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SolidPrincipalStresses {
    /// First principal stress (`S1`).
    pub s1: f64,
    /// Second principal stress (`S2`).
    pub s2: f64,
    /// Third principal stress (`S3`).
    pub s3: f64,
}

/// Modal mass participation factors along X, Y, and Z (`Output::modal_mass_participation_factors`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ModalMassParticipation {
    /// Participation factor in global X.
    pub x: f64,
    /// Participation factor in global Y.
    pub y: f64,
    /// Participation factor in global Z.
    pub z: f64,
}

/// Time-history integration step size and step count (`Output::time_history_integration_step_info`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TimeHistoryStepInfo {
    /// Integration time step in seconds.
    pub time_step: f64,
    /// Number of integration time steps computed.
    pub step_count: usize,
}

/// Degree of freedom code (`1..=6`) for time-history output queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimeHistoryDof {
    /// `1` — Translation/force along X (`Fx`).
    Fx,
    /// `2` — Translation/force along Y (`Fy`).
    Fy,
    /// `3` — Translation/force along Z (`Fz`).
    Fz,
    /// `4` — Rotation/moment about X (`Mx`).
    Mx,
    /// `5` — Rotation/moment about Y (`My`).
    My,
    /// `6` — Rotation/moment about Z (`Mz`).
    Mz,
}

impl TimeHistoryDof {
    /// Converts to the 1-based `OpenSTAAD` DOF code (`1..=6`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Fx => 1,
            Self::Fy => 2,
            Self::Fz => 3,
            Self::Mx => 4,
            Self::My => 5,
            Self::Mz => 6,
        }
    }
}

/// Response quantity selector (`0..=2`) for time-history output queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimeHistoryResponseType {
    /// `0` — Displacement response.
    Displacement,
    /// `1` — Velocity response.
    Velocity,
    /// `2` — Acceleration response.
    Acceleration,
}

impl TimeHistoryResponseType {
    /// Converts to the `OpenSTAAD` response type code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Displacement => 0,
            Self::Velocity => 1,
            Self::Acceleration => 2,
        }
    }
}

/// Minimum/maximum time-history response and occurrence times (`Output::time_history_response_min_max`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TimeHistoryMinMax {
    /// Maximum response value.
    pub max: f64,
    /// Time in seconds when `max` occurs.
    pub max_time: f64,
    /// Minimum response value.
    pub min: f64,
    /// Time in seconds when `min` occurs.
    pub min_time: f64,
}

/// Critical section design forces `[FX, MY, MZ]` returned by `Output::member_steel_design_results`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberSteelDesignForces {
    /// Axial force (`FX`).
    pub fx: f64,
    /// Minor/local Y bending moment (`MY`).
    pub my: f64,
    /// Major/local Z bending moment (`MZ`).
    pub mz: f64,
}

/// Comprehensive steel design output for a single member (`Output::member_steel_design_results`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberSteelDesignResults {
    /// Design code name.
    pub design_code: String,
    /// Design pass/fail status text.
    pub design_status: String,
    /// Governing utilization ratio.
    pub critical_ratio: f64,
    /// Allowable utilization ratio.
    pub allowable_ratio: f64,
    /// Governing load case ID.
    pub critical_load_case: LoadCaseId,
    /// Critical section location from member start in current base units.
    pub critical_section: f64,
    /// Governing design clause identifier.
    pub critical_clause: String,
    /// Assigned or selected steel section name.
    pub design_section: String,
    /// Critical section forces `(FX, MY, MZ)`.
    pub design_forces: MemberSteelDesignForces,
    /// Governing slenderness ratio `KL/r`.
    pub kl_by_r: f64,
}

/// Steel design output for a member under a specific parameter block (`Output::multiple_member_steel_design_results`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MultipleMemberSteelDesignResults {
    /// Design code name.
    pub design_code: String,
    /// Design pass/fail status text.
    pub design_status: String,
    /// Governing utilization ratio.
    pub critical_ratio: f64,
    /// Allowable utilization ratio.
    pub allowable_ratio: f64,
    /// Governing load case ID.
    pub critical_load_case: LoadCaseId,
    /// Governing design clause identifier.
    pub critical_clause: String,
    /// Assigned or selected steel section name.
    pub design_section: String,
}

/// Strongly typed member or element specification ID returned by `Create*Spec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct MemberSpecId(pub i32);

impl MemberSpecId {
    /// Returns the raw integer specification ID.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for MemberSpecId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<MemberSpecId> for i32 {
    fn from(value: MemberSpecId) -> Self {
        value.0
    }
}

impl fmt::Display for MemberSpecId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Strongly typed User Provided Table (UPT) reference ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct UptTableId(pub i32);

impl UptTableId {
    /// Returns the raw integer UPT table ID.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for UptTableId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<UptTableId> for i32 {
    fn from(value: UptTableId) -> Self {
        value.0
    }
}

impl fmt::Display for UptTableId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Strongly typed fire-proofing specification ID/index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct FireProofingSpecId(pub i32);

impl FireProofingSpecId {
    /// Returns the raw integer fire-proofing specification ID/index.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for FireProofingSpecId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<FireProofingSpecId> for i32 {
    fn from(value: FireProofingSpecId) -> Self {
        value.0
    }
}

impl fmt::Display for FireProofingSpecId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Solid shape type passed to `Property::create_beam_property_from_table_ex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SolidShapeType {
    /// `1` — Plate strip.
    PlateStrip,
    /// `2` — Solid rectangle.
    SolidRect,
    /// `3` — Solid round.
    SolidRound,
    /// `4` — Round bar.
    Round,
    /// `5` — Cable.
    Cable,
    /// Any other solid shape code.
    Other(i32),
}

impl SolidShapeType {
    /// Converts to the `OpenSTAAD` integer solid shape code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::PlateStrip => 1,
            Self::SolidRect => 2,
            Self::SolidRound => 3,
            Self::Round => 4,
            Self::Cable => 5,
            Self::Other(code) => code,
        }
    }
}

/// Tube cross-section shape passed to `Property::create_tapered_tube_property`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TaperedTubeType {
    /// `0` — Circular tube.
    Round,
    /// `1` — 16-sided (hexdecagonal) tube.
    Hexdecagonal,
    /// `2` — 12-sided (dodecagonal) tube.
    Dodecagonal,
    /// `3` — 8-sided (octagonal) tube.
    Octagonal,
    /// `4` — 6-sided (hexagonal) tube.
    Hexagonal,
    /// `5` — Square tube.
    Square,
}

impl TaperedTubeType {
    /// Converts to the `OpenSTAAD` integer tube type code (`0..=5`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Round => 0,
            Self::Hexdecagonal => 1,
            Self::Dodecagonal => 2,
            Self::Octagonal => 3,
            Self::Hexagonal => 4,
            Self::Square => 5,
        }
    }
}

/// Profile type passed to `Property::create_assign_profile_property`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AssignProfileType {
    /// `0` — Angle.
    Angle,
    /// `1` — Double angle.
    DoubleAngle,
    /// `2` — Beam.
    Beam,
    /// `3` — Column.
    Column,
    /// `4` — Channel.
    Channel,
}

impl AssignProfileType {
    /// Converts to the `OpenSTAAD` integer profile type code (`0..=4`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Angle => 0,
            Self::DoubleAngle => 1,
            Self::Beam => 2,
            Self::Column => 3,
            Self::Channel => 4,
        }
    }
}

/// General prismatic section definition passed to `Property::create_prismatic_general_property`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PrismaticGeneralSpec {
    /// Cross-sectional area (`Ax`).
    pub ax: f64,
    /// Shear area along local Y (`Ay`; `0.0` ignores shear deformation).
    pub ay: f64,
    /// Shear area along local Z (`Az`; `0.0` ignores shear deformation).
    pub az: f64,
    /// Torsional constant (`Ix`).
    pub ix: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub iy: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub iz: f64,
    /// Depth along local Y (`YD`).
    pub yd: f64,
    /// Depth along local Z (`ZD`).
    pub zd: f64,
    /// Stem depth (Tee) or top width (trapezoid) (`YB`).
    pub yb: f64,
    /// Stem width (Tee) or bottom width (trapezoid) (`ZB`).
    pub zb: f64,
}

impl PrismaticGeneralSpec {
    /// Packs the 10 properties in `OpenSTAAD` array order.
    #[must_use]
    pub const fn to_array(self) -> [f64; 10] {
        [
            self.ax, self.ay, self.az, self.ix, self.iy, self.iz, self.yd, self.zd, self.yb,
            self.zb,
        ]
    }
}

/// Tapered I-section dimensions passed to `Property::create_tapered_i_property`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TaperedISpec {
    /// `F1` — Depth of section at start node.
    pub start_depth: f64,
    /// `F2` — Thickness of web.
    pub web_thickness: f64,
    /// `F3` — Depth of section at end node.
    pub end_depth: f64,
    /// `F4` — Width of top flange.
    pub top_flange_width: f64,
    /// `F5` — Thickness of top flange.
    pub top_flange_thickness: f64,
    /// `F6` — Width of bottom flange (defaults to `top_flange_width` if omitted).
    pub bottom_flange_width: Option<f64>,
    /// `F7` — Thickness of bottom flange (defaults to `top_flange_thickness` if omitted).
    pub bottom_flange_thickness: Option<f64>,
}

impl TaperedISpec {
    /// Converts to the 7-element array required by `CreateTaperedIProperty`,
    /// defaulting `bottom_flange_width` to `top_flange_width` and
    /// `bottom_flange_thickness` to `top_flange_thickness`.
    #[must_use]
    pub fn to_vec(self) -> Vec<f64> {
        vec![
            self.start_depth,
            self.web_thickness,
            self.end_depth,
            self.top_flange_width,
            self.top_flange_thickness,
            self.bottom_flange_width.unwrap_or(self.top_flange_width),
            self.bottom_flange_thickness
                .unwrap_or(self.top_flange_thickness),
        ]
    }
}

/// Material/elastic constants assigned to a beam (`Property::beam_constants`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberConstants {
    /// Modulus of elasticity (`E`).
    pub elasticity: f64,
    /// Poisson's ratio.
    pub poisson: f64,
    /// Weight density.
    pub density: f64,
    /// Coefficient of thermal expansion (`alpha`).
    pub alpha: f64,
    /// Damping ratio.
    pub damping_ratio: f64,
}

/// Extended section property type code and parameter list (`GetSectionPropertyValuesEx` / `GetBeamSectionPropertyValuesEx`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SectionPropertyValuesEx {
    /// Section property type code (e.g. `610` for `BEAM ST`, `672` for `PRISMATIC RECT`).
    pub property_type: i32,
    /// Up to 24 property parameter values returned by `OpenSTAAD`.
    pub values: Vec<f64>,
}

/// Section centroid offsets along local Y and Z axes (`Property::centroid_location_for_section`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SectionCentroid {
    /// Offset along local Y axis.
    pub y_offset: f64,
    /// Offset along local Z axis.
    pub z_offset: f64,
}

/// User Provided Table (UPT) shape category passed to `CreateUPTTable` / `CreateUPTTableEx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum UptTableType {
    /// `1` — Wide flange (`scUserTableWideFlangeTitle`).
    WideFlange,
    /// `2` — Channel (`scUserTableChannelTitle`).
    Channel,
    /// `3` — Angle (`scUserTableAngleTitle`).
    Angle,
    /// `4` — Double angle (`scUserTableDoubleAngleTitle`).
    DoubleAngle,
    /// `5` — Tee (`scUserTableTeeTitle`).
    Tee,
    /// `6` — Pipe (`scUserTablePipeTitle`).
    Pipe,
    /// `7` — Tube (`scUserTableTubeTitle`).
    Tube,
    /// `8` — General (`scUserTableGeneralTitle`).
    General,
    /// `9` — I-section (`scUserTableIsectionTitle`).
    ISection,
    /// `10` — Prismatic (`scUserTablePrismaticTitle`).
    Prismatic,
    /// Any other UPT table type code.
    Other(i32),
}

impl UptTableType {
    /// Converts to the `OpenSTAAD` integer UPT table type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::WideFlange => 1,
            Self::Channel => 2,
            Self::Angle => 3,
            Self::DoubleAngle => 4,
            Self::Tee => 5,
            Self::Pipe => 6,
            Self::Tube => 7,
            Self::General => 8,
            Self::ISection => 9,
            Self::Prismatic => 10,
            Self::Other(code) => code,
        }
    }
}

/// User Provided Table (UPT) section type code returned by `GetUserProvidedTableSectionType` / `GetUserProvidedTableSectionProperties`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum UptSectionType {
    /// `412` — Wide flange.
    WideFlange,
    /// `422` — Channel.
    Channel,
    /// `432` — Angle.
    Angle,
    /// `442` — Double angle.
    DoubleAngle,
    /// `452` — Tee.
    Tee,
    /// `462` — Pipe.
    Pipe,
    /// `472` — Tube.
    Tube,
    /// `482` — General.
    General,
    /// `492` — I-section.
    ISection,
    /// `502` — Prismatic.
    Prismatic,
    /// Any other UPT section type code.
    Other(i32),
}

impl UptSectionType {
    /// Constructs a [`UptSectionType`] from an `OpenSTAAD` integer code.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            412 => Self::WideFlange,
            422 => Self::Channel,
            432 => Self::Angle,
            442 => Self::DoubleAngle,
            452 => Self::Tee,
            462 => Self::Pipe,
            472 => Self::Tube,
            482 => Self::General,
            492 => Self::ISection,
            502 => Self::Prismatic,
            other => Self::Other(other),
        }
    }

    /// Converts to the raw `OpenSTAAD` integer UPT section type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::WideFlange => 412,
            Self::Channel => 422,
            Self::Angle => 432,
            Self::DoubleAngle => 442,
            Self::Tee => 452,
            Self::Pipe => 462,
            Self::Tube => 472,
            Self::General => 482,
            Self::ISection => 492,
            Self::Prismatic => 502,
            Self::Other(code) => code,
        }
    }
}

/// Properties for a wide-flange UPT section (`Property::add_upt_property_wide_flange`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptWideFlangeSpec {
    /// Cross-sectional area (`Ax`).
    pub area: f64,
    /// Depth of section (`D`).
    pub depth: f64,
    /// Web thickness (`Tw`).
    pub web_thickness: f64,
    /// Top flange width (`Wf`).
    pub top_flange_width: f64,
    /// Top flange thickness (`Tf`).
    pub top_flange_thickness: f64,
    /// Torsional constant (`Ix`).
    pub torsional_constant: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moi_y: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moi_z: f64,
    /// Shear area in local Y (`Ay`; `0.0` ignores shear deformation).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`; `0.0` ignores shear deformation).
    pub shear_area_z: f64,
}

/// Properties for an unequal wide-flange UPT section (`Property::add_upt_property_wide_flange_unequal`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptWideFlangeUnequalSpec {
    /// Cross-sectional area (`Ax`).
    pub ax: f64,
    /// Depth of section (`D`).
    pub d: f64,
    /// Thickness of web (`Tw`).
    pub tw: f64,
    /// Width of top flange (`Wf`).
    pub wf: f64,
    /// Thickness of top flange (`Tf`).
    pub tf: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub iz: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub iy: f64,
    /// Torsional constant (`Ix`).
    pub ix: f64,
    /// Shear area in local Y (`Ay`).
    pub ay: f64,
    /// Shear area in local Z (`Az`).
    pub az: f64,
    /// Width of bottom flange (`Wf1`).
    pub wf1: f64,
    /// Thickness of bottom flange (`Tf1`).
    pub tf1: f64,
}

impl UptWideFlangeUnequalSpec {
    /// Packs the 12 values in `OpenSTAAD` parameter array order.
    #[must_use]
    pub const fn to_array(self) -> [f64; 12] {
        [
            self.ax, self.d, self.tw, self.wf, self.tf, self.iz, self.iy, self.ix, self.ay,
            self.az, self.wf1, self.tf1,
        ]
    }
}

/// Additional composite concrete slab flange for [`UptWideFlangeCompositeSpec`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptCompositeFlangeSpec {
    /// Width of composite slab to the right of web centerline (`CFR`).
    pub cfr: f64,
    /// Width of composite slab to the left of web centerline (`CFL`).
    pub cfl: f64,
    /// Thickness of composite slab (`CFT`).
    pub cft: f64,
    /// Modular ratio of concrete in composite slab (`MR`).
    pub mr: f64,
}

/// Additional bottom steel flange plate for [`UptWideFlangeCompositeSpec`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptBottomPlateSpec {
    /// Width of bottom plate to the right of web centerline (`BPR`).
    pub bpr: f64,
    /// Width of bottom plate to the left of web centerline (`BPL`).
    pub bpl: f64,
    /// Thickness of bottom plate (`BPT`).
    pub bpt: f64,
}

/// Properties for a composite wide-flange UPT section (`Property::add_upt_property_wide_flange_composite`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptWideFlangeCompositeSpec {
    /// Base 12 unequal wide-flange parameters.
    pub base: UptWideFlangeUnequalSpec,
    /// Optional 4 composite slab parameters (`CFR, CFL, CFT, MR`).
    pub composite_flange: Option<UptCompositeFlangeSpec>,
    /// Optional 3 bottom plate parameters (`BPR, BPL, BPT`).
    pub bottom_plate: Option<UptBottomPlateSpec>,
}

impl UptWideFlangeCompositeSpec {
    /// Packs the 12, 16, or 19 parameters expected by `AddUPTPropertyWIDEFLANGECOMPOSITE`.
    #[must_use]
    pub fn to_vec(self) -> Vec<f64> {
        let mut out = self.base.to_array().to_vec();
        if let Some(cf) = self.composite_flange {
            out.extend_from_slice(&[cf.cfr, cf.cfl, cf.cft, cf.mr]);
        } else if self.bottom_plate.is_some() {
            out.extend_from_slice(&[0.0, 0.0, 0.0, 0.0]);
        }
        if let Some(bp) = self.bottom_plate {
            out.extend_from_slice(&[bp.bpr, bp.bpl, bp.bpt]);
        }
        out
    }
}

/// Properties for a channel UPT section (`Property::add_upt_property_channel`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptChannelSpec {
    /// Cross-sectional area (`Ax`).
    pub area: f64,
    /// Depth of section (`D`).
    pub depth: f64,
    /// Web thickness (`Tw`).
    pub web_thickness: f64,
    /// Flange width (`Wf`).
    pub flange_width: f64,
    /// Flange thickness (`Tf`).
    pub flange_thickness: f64,
    /// Torsional constant (`Ix`).
    pub torsional_constant: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moi_y: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moi_z: f64,
    /// Centroid distance `Cz`.
    pub cz: f64,
    /// Shear area in local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`).
    pub shear_area_z: f64,
}

/// Properties for an angle UPT section (`Property::add_upt_property_angle`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptAngleSpec {
    /// Depth of angle (`D`).
    pub depth: f64,
    /// Width of angle (`Wf`).
    pub width: f64,
    /// Flange thickness (`Tf`).
    pub flange_thickness: f64,
    /// Radius of gyration about principal axis (`R`).
    pub gyration_radius: f64,
    /// Shear area in local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`).
    pub shear_area_z: f64,
}

/// Properties for a double-angle UPT section (`Property::add_upt_property_double_angle`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptDoubleAngleSpec {
    /// Depth of angle (`D`).
    pub depth: f64,
    /// Width of angle (`Wf`).
    pub width: f64,
    /// Flange thickness (`Tf`).
    pub flange_thickness: f64,
    /// Spacing between the two angles (`SP`).
    pub spacing: f64,
    /// Torsional constant (`Ix`).
    pub torsional_constant: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moi_y: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moi_z: f64,
    /// Distance from Z axis to top of section (`Cy`).
    pub dist_z_top: f64,
    /// Shear area in local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`).
    pub shear_area_z: f64,
}

/// Properties for a Tee UPT section (`Property::add_upt_property_tee`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptTeeSpec {
    /// Cross-sectional area (`Ax`).
    pub area: f64,
    /// Depth of section (`D`).
    pub depth: f64,
    /// Top flange width (`Wf`).
    pub top_flange_width: f64,
    /// Top flange thickness (`Tf`).
    pub top_flange_thickness: f64,
    /// Web thickness (`Tw`).
    pub web_thickness: f64,
    /// Torsional constant (`Ix`).
    pub torsional_constant: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moi_y: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moi_z: f64,
    /// Distance from Z axis to top of section (`Cy`).
    pub dist_z_top: f64,
    /// Shear area in local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`).
    pub shear_area_z: f64,
}

/// Properties for a pipe UPT section (`Property::add_upt_property_pipe`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptPipeSpec {
    /// Outer diameter (`OD`).
    pub outer_diameter: f64,
    /// Inner diameter (`ID`).
    pub inner_diameter: f64,
    /// Shear area in local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`).
    pub shear_area_z: f64,
}

/// Properties for a tube UPT section (`Property::add_upt_property_tube`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptTubeSpec {
    /// Cross-sectional area (`Ax`).
    pub area: f64,
    /// Depth of section (`D`).
    pub depth: f64,
    /// Outer width (`Wf`).
    pub width: f64,
    /// Wall/flange thickness (`Tf`).
    pub thickness: f64,
    /// Torsional constant (`Ix`).
    pub torsional_constant: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moi_y: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moi_z: f64,
    /// Shear area in local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area in local Z (`Az`).
    pub shear_area_z: f64,
}

/// Properties for a general UPT section (`Property::add_upt_property_general`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptGeneralSpec {
    /// Cross-sectional area (`Ax`).
    pub area: f64,
    /// Depth of section (`D`).
    pub depth: f64,
    /// Thickness parallel to depth (`Td`).
    pub thickness_parallel_depth: f64,
    /// Width of section (`B`).
    pub width: f64,
    /// Thickness parallel to flange (`Tb`).
    pub thickness_parallel_flange: f64,
    /// Torsional constant (`Ix`).
    pub torsional_constant: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moi_y: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moi_z: f64,
    /// Section modulus about local Z (`Sz`).
    pub section_modulus_z: f64,
    /// Section modulus about local Y (`Sy`).
    pub section_modulus_y: f64,
    /// Shear area parallel to local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area parallel to local Z (`Az`).
    pub shear_area_z: f64,
    /// Plastic modulus about local Z (`Pz`).
    pub plastic_modulus_z: f64,
    /// Plastic modulus about local Y (`Py`).
    pub plastic_modulus_y: f64,
    /// Warping constant (`Hss`).
    pub warping_constant: f64,
    /// Depth of web / distance between fillets (`Dee`).
    pub depth_of_web: f64,
}

/// Properties for an I-section UPT profile (`Property::add_upt_property_i_section`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptISectionSpec {
    /// Depth at start node (`Dww`).
    pub depth_start: f64,
    /// Thickness of web (`Tww`).
    pub web_thickness: f64,
    /// Depth at end node (`Dww1`).
    pub depth_end: f64,
    /// Width of top flange (`Bff`).
    pub top_flange_width: f64,
    /// Thickness of top flange (`Tff`).
    pub top_flange_thickness: f64,
    /// Width of bottom flange (`Bff1`).
    pub bottom_flange_width: f64,
    /// Thickness of bottom flange (`Tff1`).
    pub bottom_flange_thickness: f64,
    /// Shear area parallel to Y (`Ayf`).
    pub shear_area_y: f64,
    /// Shear area parallel to Z (`Azf`).
    pub shear_area_z: f64,
    /// Torsional constant (`Xif`).
    pub torsional_constant: f64,
}

/// Properties for a prismatic UPT section (`Property::add_upt_property_prismatic`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptPrismaticSpec {
    /// Cross-sectional area (`Ax`).
    pub area: f64,
    /// Torsional constant (`Ix`).
    pub torsional_constant: f64,
    /// Moment of inertia about local Y (`Iy`).
    pub moi_y: f64,
    /// Moment of inertia about local Z (`Iz`).
    pub moi_z: f64,
    /// Shear area parallel to local Y (`Ay`).
    pub shear_area_y: f64,
    /// Shear area parallel to local Z (`Az`).
    pub shear_area_z: f64,
    /// Depth along local Y (`Yd`).
    pub depth_y: f64,
    /// Depth along local Z (`Zd`).
    pub depth_z: f64,
}

/// Section type and parameter list returned by `Property::upt_table_section_properties`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptSectionPropertyValues {
    /// UPT section type code.
    pub section_type: UptSectionType,
    /// Up to 24 property parameter values returned by `OpenSTAAD`.
    pub values: Vec<f64>,
}

/// Outer and inner boundary point counts for a UPT general profile (`Property::upt_general_profile_points_count`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptProfilePointsCount {
    /// Number of outer boundary points.
    pub outer: usize,
    /// Number of inner boundary points (reserved in `OpenSTAAD`).
    pub inner: usize,
}

/// 2D local-section `(Z, Y)` point used in UPT general boundary and stress-location queries.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UptProfilePoint2D {
    /// Local Z coordinate.
    pub z: f64,
    /// Local Y coordinate.
    pub y: f64,
}

/// Outcome of creating or updating an isotropic material (`0 = Created`, `1 = Updated`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MaterialWriteOutcome {
    /// `0` — A new material was created.
    Created,
    /// `1` — An existing material with the same name was updated.
    Updated,
}

/// Material classification for isotropic materials (`SetTypeToIsotropicMaterial` / `GetTypeForIsotropicMaterial`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum IsotropicMaterialType {
    /// `0` — Not specified.
    NotSpecified,
    /// `1` — Steel.
    Steel,
    /// `2` — Concrete.
    Concrete,
    /// `3` — Aluminum.
    Aluminum,
    /// `4` — Timber.
    Timber,
    /// Any other material type code.
    Other(i32),
}

impl IsotropicMaterialType {
    /// Constructs an [`IsotropicMaterialType`] from an `OpenSTAAD` integer code.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::NotSpecified,
            1 => Self::Steel,
            2 => Self::Concrete,
            3 => Self::Aluminum,
            4 => Self::Timber,
            other => Self::Other(other),
        }
    }

    /// Converts to the `OpenSTAAD` integer material type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::NotSpecified => 0,
            Self::Steel => 1,
            Self::Concrete => 2,
            Self::Aluminum => 3,
            Self::Timber => 4,
            Self::Other(code) => code,
        }
    }
}

/// Basic material constants returned by `Property::material_property`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaterialProperty {
    /// Modulus of elasticity (`E`).
    pub elasticity: f64,
    /// Poisson's ratio.
    pub poisson: f64,
    /// Weight density.
    pub density: f64,
    /// Coefficient of thermal expansion (`alpha`).
    pub alpha: f64,
    /// Damping ratio.
    pub damping_ratio: f64,
}

/// Extended material properties returned by `Property::material_property_ex`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaterialPropertyEx {
    /// Modulus of elasticity (`E`).
    pub elasticity: f64,
    /// Poisson's ratio (`POI`).
    pub poisson: f64,
    /// Weight density (`DEN`).
    pub density: f64,
    /// Coefficient of thermal expansion (`ALP`).
    pub alpha: f64,
    /// Damping ratio (`DAMP`).
    pub damping_ratio: f64,
    /// Yield stress (`Fy`).
    pub fy: f64,
    /// Tensile strength (`Fu`).
    pub fu: f64,
    /// Yield strength ratio (`Ry`).
    pub ry: f64,
    /// Tensile strength ratio (`Rt`).
    pub rt: f64,
    /// Compressive strength (`Fcu`).
    pub fcu: f64,
}

/// Isotropic material constants returned by `Property::isotropic_material_properties`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IsotropicMaterial {
    /// Material name.
    pub name: String,
    /// Modulus of elasticity (`E`).
    pub elasticity: f64,
    /// Poisson's ratio.
    pub poisson: f64,
    /// Shear modulus (`G`).
    pub shear_modulus: f64,
    /// Weight density.
    pub density: f64,
    /// Coefficient of thermal expansion (`alpha`).
    pub alpha: f64,
    /// Damping ratio.
    pub damping_ratio: f64,
}

/// Extended isotropic material constants returned by `Property::isotropic_material_properties_ex`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IsotropicMaterialEx {
    /// Material name.
    pub name: String,
    /// Modulus of elasticity (`E`).
    pub elasticity: f64,
    /// Poisson's ratio (`POI`).
    pub poisson: f64,
    /// Shear modulus (`G`).
    pub shear_modulus: f64,
    /// Weight density (`DEN`).
    pub density: f64,
    /// Coefficient of thermal expansion (`ALP`).
    pub alpha: f64,
    /// Damping ratio (`DAMP`).
    pub damping_ratio: f64,
    /// Yield stress (`Fy`).
    pub fy: f64,
    /// Tensile strength (`Fu`).
    pub fu: f64,
    /// Yield strength ratio (`Ry`).
    pub ry: f64,
    /// Tensile strength ratio (`Rt`).
    pub rt: f64,
    /// Compressive strength (`Fcu`).
    pub fcu: f64,
}

/// Isotropic material constants and assignment flag (`Property::isotropic_material_properties_assigned`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IsotropicMaterialAssigned {
    /// Material properties.
    pub material: IsotropicMaterial,
    /// Whether the material is assigned to at least one entity.
    pub is_assigned: bool,
}

/// 2D orthotropic material properties returned by `Property::orthotropic_2d_material_properties`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Orthotropic2DMaterial {
    /// Moduli of elasticity `[E1, E2]`.
    pub elasticity: [f64; 2],
    /// Poisson's ratios `[nu12, nu21]`.
    pub poisson: [f64; 2],
    /// Shear moduli `[G12, G23, G31]`.
    pub shear_modulus: [f64; 3],
    /// Weight densities.
    pub density: [f64; 2],
    /// Coefficients of thermal expansion.
    pub alpha: [f64; 2],
    /// Damping ratios.
    pub damping_ratio: [f64; 2],
}

/// 3D orthotropic material properties returned by `Property::orthotropic_3d_material_properties`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Orthotropic3DMaterial {
    /// Moduli of elasticity `[E1, E2, E3]`.
    pub elasticity: [f64; 3],
    /// Poisson's ratios.
    pub poisson: [f64; 3],
    /// Shear moduli `[G12, G23, G31]`.
    pub shear_modulus: [f64; 3],
    /// Weight densities.
    pub density: [f64; 3],
    /// Coefficients of thermal expansion.
    pub alpha: [f64; 3],
    /// Damping ratios.
    pub damping_ratio: [f64; 3],
}

/// Input constants for creating/updating an isotropic material (`Property::create_isotropic_material_properties`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IsotropicMaterialSpec {
    /// Modulus of elasticity (`E`).
    pub elasticity: f64,
    /// Poisson's ratio.
    pub poisson: f64,
    /// Shear modulus (`G`).
    pub shear_modulus: f64,
    /// Weight density.
    pub density: f64,
    /// Coefficient of thermal expansion (`alpha`).
    pub alpha: f64,
    /// Damping ratio.
    pub damping_ratio: f64,
}

/// Extended input specification for `Property::create_isotropic_material_properties_ex`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IsotropicMaterialExSpec {
    /// Base isotropic constants.
    pub base: IsotropicMaterialSpec,
    /// Yield stress (`Fy`).
    pub fy: f64,
    /// Tensile strength (`Fu`).
    pub fu: f64,
    /// Yield strength ratio (`Ry`).
    pub ry: f64,
    /// Tensile strength ratio (`Rt`).
    pub rt: f64,
    /// Compressive strength (`Fcu`).
    pub fcu: f64,
}

/// Input specification for `Property::create_isotropic_material_steel`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SteelMaterialSpec {
    /// Base isotropic constants.
    pub base: IsotropicMaterialSpec,
    /// Tensile strength (`Fu`).
    pub fu: f64,
    /// Yield stress (`Fy`).
    pub fy: f64,
    /// Tensile strength ratio (`Rt`).
    pub rt: f64,
    /// Yield strength ratio (`Ry`).
    pub ry: f64,
    /// Whether the material is for physical members.
    pub is_physical: bool,
}

/// Input specification for `Property::create_isotropic_material_concrete`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConcreteMaterialSpec {
    /// Base isotropic constants.
    pub base: IsotropicMaterialSpec,
    /// Compressive strength (`Fcu`).
    pub fcu: f64,
    /// Whether the material is for physical members.
    pub is_physical: bool,
}

/// Input specification for `Property::create_isotropic_material_aluminum` and `create_isotropic_material_timber`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PhysicalMaterialSpec {
    /// Base isotropic constants.
    pub base: IsotropicMaterialSpec,
    /// Whether the material is for physical members.
    pub is_physical: bool,
}

/// Member specification category returned by `Property::member_spec_code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum MemberSpecCode {
    /// `0` — Truss member.
    Truss,
    /// `1` — Tension-only member.
    TensionOnly,
    /// `2` — Compression-only member.
    CompressionOnly,
    /// `3` — Cable-only member.
    CableOnly,
    /// `4` — Joist member.
    Joist,
    /// `-1` — No spec or other specification type.
    Other(i32),
}

impl MemberSpecCode {
    /// Constructs a [`MemberSpecCode`] from an `OpenSTAAD` integer code.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Truss,
            1 => Self::TensionOnly,
            2 => Self::CompressionOnly,
            3 => Self::CableOnly,
            4 => Self::Joist,
            other => Self::Other(other),
        }
    }

    /// Converts to the raw `OpenSTAAD` integer code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Truss => 0,
            Self::TensionOnly => 1,
            Self::CompressionOnly => 2,
            Self::CableOnly => 3,
            Self::Joist => 4,
            Self::Other(code) => code,
        }
    }
}

/// Member release flags and spring constants returned by `Property::member_release_spec`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberReleaseSpec {
    /// Release condition per DOF `[FX, FY, FZ, MX, MY, MZ]` (`0` = fixed, `1` = released, `<0` = spring/partial).
    pub releases: [i32; 6],
    /// Spring constants `[KFX, KFY, KFZ, KMX, KMY, KMZ]`.
    pub spring_constants: [f64; 6],
}

/// Extended member release details returned by `Property::member_release_spec_ex`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberReleaseSpecEx {
    /// Release flags `[FX, FY, FZ, MX, MY, MZ]` (`0` = none, `1` = release, `-1` = spring, `-2` = MPX/MPY/MPZ, `-3` = MP only).
    pub releases: [i32; 6],
    /// Spring constants `[KFX, KFY, KFZ, KMX, KMY, KMZ]`.
    pub spring_constants: [f64; 6],
    /// Uniform partial moment factor (`MP`).
    pub partial_moment_factor: f64,
    /// Per-axis rotational partial moment factors `[MPX, MPY, MPZ]`.
    pub rotational_factors: [f64; 3],
}

/// Cable specification parameter kind (`CreateMemberCableSpec` / `CreateMemberCableSpecEx` / `RemoveMemberCableSpecFromBeam`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CableSpecKind {
    /// `0` — Initial tension.
    InitialTension,
    /// `1` — Unstressed length.
    UnstressedLength,
}

impl CableSpecKind {
    /// Converts to the `OpenSTAAD` integer code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::InitialTension => 0,
            Self::UnstressedLength => 1,
        }
    }
}

/// Initial tension end selector passed to `Property::create_member_cable_spec_ex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CableTensionEnd {
    /// `0` — Neither start nor end node considered.
    None,
    /// `1` — Cable start node considered.
    StartNode,
    /// `2` — Cable end node considered.
    EndNode,
}

impl CableTensionEnd {
    /// Converts to the `OpenSTAAD` integer code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::None => 0,
            Self::StartNode => 1,
            Self::EndNode => 2,
        }
    }
}

/// Rigid DOF constraint mode for `Property::add_control_dependent_relation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ControlDependentRigidType {
    /// `0` — All 6 DOFs rigid.
    All,
    /// `1` — XY plane rigid.
    Xy,
    /// `2` — YZ plane rigid.
    Yz,
    /// `3` — ZX plane rigid.
    Zx,
    /// `-1` — Explicit per-DOF rigidity (`FX, FY, FZ, MX, MY, MZ`).
    Custom {
        /// Rigid in global X translation.
        fx: bool,
        /// Rigid in global Y translation.
        fy: bool,
        /// Rigid in global Z translation.
        fz: bool,
        /// Rigid in global X rotation.
        mx: bool,
        /// Rigid in global Y rotation.
        my: bool,
        /// Rigid in global Z rotation.
        mz: bool,
    },
}

impl ControlDependentRigidType {
    /// Returns `(rigid_type, fx, fy, fz, mx, my, mz)` codes for `AddControlDependentRelation`.
    #[must_use]
    pub const fn as_codes(self) -> (i32, [i32; 6]) {
        match self {
            Self::All => (0, [1, 1, 1, 1, 1, 1]),
            Self::Xy => (1, [0, 0, 0, 0, 0, 0]),
            Self::Yz => (2, [0, 0, 0, 0, 0, 0]),
            Self::Zx => (3, [0, 0, 0, 0, 0, 0]),
            Self::Custom {
                fx,
                fy,
                fz,
                mx,
                my,
                mz,
            } => (
                -1,
                [
                    fx as i32, fy as i32, fz as i32, mx as i32, my as i32, mz as i32,
                ],
            ),
        }
    }
}

/// Plate element offset direction returned by `Property::element_offset_spec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ElementOffsetDirection {
    /// `0` — Local coordinates.
    Local,
    /// `1` — Global coordinates.
    Global,
    /// `2` — Local Z-offset.
    LocalZ,
    /// Any other offset direction code.
    Other(i32),
}

impl ElementOffsetDirection {
    /// Constructs an [`ElementOffsetDirection`] from an `OpenSTAAD` integer code.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Local,
            1 => Self::Global,
            2 => Self::LocalZ,
            other => Self::Other(other),
        }
    }

    /// Converts to the raw `OpenSTAAD` integer code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Local => 0,
            Self::Global => 1,
            Self::LocalZ => 2,
            Self::Other(code) => code,
        }
    }
}

/// Plate element offset specification returned by `Property::element_offset_spec`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ElementOffsetSpec {
    /// Offset coordinate direction (`Local`, `Global`, or `LocalZ`).
    pub direction: ElementOffsetDirection,
    /// Offset vector `(x, y, z)`.
    pub offset: Point3,
}

/// Fire-proofing method code (`1 = Block (BFP)`, `2 = Contour (CFP)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum FireProofingType {
    /// `1` — Block fire-proofing (`BFP`).
    Block,
    /// `2` — Contour fire-proofing (`CFP`).
    Contour,
    /// Any other fire-proofing type code.
    Other(i32),
}

impl FireProofingType {
    /// Constructs a [`FireProofingType`] from an `OpenSTAAD` integer code.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Block,
            2 => Self::Contour,
            other => Self::Other(other),
        }
    }

    /// Converts to the `OpenSTAAD` integer code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Block => 1,
            Self::Contour => 2,
            Self::Other(code) => code,
        }
    }
}

/// Fire-proofing properties for a beam (`Property::fire_proof_data_for_beam`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FireProofingData {
    /// Fire-proofing type (`Block` or `Contour`).
    pub fire_proof_type: FireProofingType,
    /// Fire-proofing thickness.
    pub thickness: f64,
    /// Fire-proofing material density.
    pub density: f64,
}

/// Fire-proofing specification details and assigned beam count (`Property::fire_proofing_spec_details`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FireProofingSpecDetails {
    /// Fire-proofing type, thickness, and density.
    pub data: FireProofingData,
    /// Number of beams assigned to this specification.
    pub assigned_beam_count: usize,
}

/// Member/plate custom attribute name-value pair (`GetAssignedAttributeByIndex` / `GetMemberAttributeList`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemberAttribute {
    /// Attribute name.
    pub name: String,
    /// Attribute string value.
    pub value: String,
}

/// Strongly typed report identifier in `OpenSTAAD` (`OSTable`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ReportId(pub i32);

impl ReportId {
    /// Returns the raw integer report number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for ReportId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<ReportId> for i32 {
    fn from(value: ReportId) -> Self {
        value.0
    }
}

impl fmt::Display for ReportId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Strongly typed table identifier within an `OpenSTAAD` report (`OSTable`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TableId(pub i32);

impl TableId {
    /// Returns the raw integer table number.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for TableId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<TableId> for i32 {
    fn from(value: TableId) -> Self {
        value.0
    }
}

impl fmt::Display for TableId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 8-bit RGB color for table cell text formatting (`Table::set_cell_text_color`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RgbColor {
    /// Red channel (`0..=255`).
    pub red: u8,
    /// Green channel (`0..=255`).
    pub green: u8,
    /// Blue channel (`0..=255`).
    pub blue: u8,
}

impl RgbColor {
    /// Creates an 8-bit RGB color value.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}

/// Horizontal text alignment for table cells (`Table::set_cell_text_horz_alignment`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TableHorizontalAlignment {
    /// `0` — Left-aligned text.
    Left,
    /// `1` — Center-aligned text.
    Center,
    /// `2` — Right-aligned text.
    Right,
}

impl TableHorizontalAlignment {
    /// Converts to the `OpenSTAAD` integer alignment code (`0`, `1`, or `2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Left => 0,
            Self::Center => 1,
            Self::Right => 2,
        }
    }
}

/// Vertical text alignment for table cells (`Table::set_cell_text_vert_alignment`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TableVerticalAlignment {
    /// `0` — Top-aligned text.
    Top,
    /// `4` — Center-aligned text.
    Center,
    /// `8` — Bottom-aligned text.
    Bottom,
}

impl TableVerticalAlignment {
    /// Converts to the `OpenSTAAD` integer alignment code (`0`, `4`, or `8`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Top => 0,
            Self::Center => 4,
            Self::Bottom => 8,
        }
    }
}

/// Strongly typed 1-based window identifier in `OpenSTAAD` (`OSView`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct WindowId(pub i32);

impl WindowId {
    /// Returns the raw 1-based integer window identifier.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl From<i32> for WindowId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<WindowId> for i32 {
    fn from(value: WindowId) -> Self {
        value.0
    }
}

impl fmt::Display for WindowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 2D pixel dimensions returned by `View::application_desktop_size` and `View::copy_picture`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PixelSize {
    /// Horizontal dimension in pixels.
    pub width: i32,
    /// Vertical dimension in pixels.
    pub height: i32,
}

impl PixelSize {
    /// Creates a pixel dimension pair.
    #[must_use]
    pub const fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }
}

/// Outcome returned by `View::save_view` and `View::rename_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewWriteOutcome {
    /// `1` — View was saved or renamed successfully.
    Applied,
    /// `2` — Target view name already exists (and overwrite was disabled or name was in use).
    AlreadyExists,
}

/// Outcome returned by `View::open_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewOpenOutcome {
    /// `1` — Saved view was opened successfully.
    Opened,
    /// `2` — Requested saved view name does not exist.
    NotFound,
}

/// Label overlay category toggled by `View::set_label`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewLabel {
    /// `0` — Node number label.
    NodeNumber,
    /// `1` — Member number label.
    MemberNumber,
    /// `2` — Member property reference label.
    MemberPropertyRef,
    /// `3` — Material property reference label.
    MaterialPropertyRef,
    /// `4` — Support label.
    Support,
    /// `5` — Member release label.
    MemberRelease,
    /// `6` — Member orientation label.
    MemberOrientation,
    /// `7` — Member section label.
    MemberSection,
    /// `8` — Load value label.
    LoadValue,
    /// `9` — Axes label.
    Axes,
    /// `10` — Node position label.
    NodePosition,
    /// `11` — Member specification label.
    MemberSpecification,
    /// `12` — Member ends.
    MemberEnds,
    /// `13` — Plate element number label.
    PlateNumber,
    /// `14` — Plate element orientation label.
    PlateOrientation,
    /// `15` — Solid element number label.
    SolidNumber,
    /// `16` — Dimension label.
    Dimension,
    /// `17` — Floor load label.
    FloorLoad,
    /// `18` — Floor load distribution diagram label.
    FloorLoadDistribution,
    /// `19` — Wind load label.
    WindLoad,
    /// `20` — Wind load influence area diagram label.
    WindLoadInfluenceArea,
    /// `21` — Diagram info.
    DiagramInfo,
    /// Any other raw label code.
    Other(i32),
}

impl ViewLabel {
    /// Converts to the `OpenSTAAD` integer label code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::NodeNumber => 0,
            Self::MemberNumber => 1,
            Self::MemberPropertyRef => 2,
            Self::MaterialPropertyRef => 3,
            Self::Support => 4,
            Self::MemberRelease => 5,
            Self::MemberOrientation => 6,
            Self::MemberSection => 7,
            Self::LoadValue => 8,
            Self::Axes => 9,
            Self::NodePosition => 10,
            Self::MemberSpecification => 11,
            Self::MemberEnds => 12,
            Self::PlateNumber => 13,
            Self::PlateOrientation => 14,
            Self::SolidNumber => 15,
            Self::Dimension => 16,
            Self::FloorLoad => 17,
            Self::FloorLoadDistribution => 18,
            Self::WindLoad => 19,
            Self::WindLoadInfluenceArea => 20,
            Self::DiagramInfo => 21,
            Self::Other(code) => code,
        }
    }
}

/// Cutting plane selection for `View::set_section_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SectionPlane {
    /// `0` — XY plane.
    Xy,
    /// `1` — YZ plane.
    Yz,
    /// `2` — XZ plane.
    Xz,
}

impl SectionPlane {
    /// Converts to the `OpenSTAAD` integer section-plane code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Xy => 0,
            Self::Yz => 1,
            Self::Xz => 2,
        }
    }
}

/// Diagram/rendering mode toggled by `View::set_diagram_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DiagramMode {
    /// `0` — Load diagram.
    Load,
    /// `1` — Displacement diagram.
    Displacement,
    /// `2` — Bending `MY` diagram.
    BendingMy,
    /// `3` — Bending `MZ` diagram.
    BendingMz,
    /// `4` — Shear `FY` diagram.
    ShearFy,
    /// `5` — Shear `FZ` diagram.
    ShearFz,
    /// `6` — Axial force diagram.
    Axial,
    /// `7` — Torsion diagram.
    Torsion,
    /// `8` — Structure display.
    Structure,
    /// `9` — Full section rendering.
    FullSection,
    /// `10` — Section outline rendering.
    SectionOutline,
    /// `11` — Stress diagram.
    Stress,
    /// `12` — Shrink display.
    Shrink,
    /// `13` — Perspective projection.
    Perspective,
    /// `14` — Hide structure.
    HideStructure,
    /// `15` — Fill plates and solids.
    FillPlatesAndSolids,
    /// `16` — Hide plates and solids.
    HidePlatesAndSolids,
    /// `17` — Hide piping.
    HidePiping,
    /// `18` — Sort geometry.
    SortGeometry,
    /// `19` — Sort nodes.
    SortNodes,
    /// `20` — Plate stress contour (requires `View::set_stress_type` first).
    PlateStress,
    /// `21` — Solid stress contour (requires `View::set_stress_type` first).
    SolidStress,
    /// `22` — Mode shape.
    ModeShape,
    /// `23` — Stress animation.
    StressAnimation,
    /// `24` — Plate reinforcement.
    PlateReinforcement,
    /// `25` — Deck influence diagram (`STAAD.beava`).
    DeckInfluenceDiagram,
    /// `26` — Deck carriageways (`STAAD.beava`).
    DeckCarriageways,
    /// `27` — Deck triangulation (`STAAD.beava`).
    DeckTriangulation,
    /// `28` — Deck loads (`STAAD.beava`).
    DeckLoads,
    /// `29` — Deck vehicles (`STAAD.beava`).
    DeckVehicles,
    /// Any other raw diagram mode code.
    Other(i32),
}

impl DiagramMode {
    /// Converts to the `OpenSTAAD` integer diagram mode code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Load => 0,
            Self::Displacement => 1,
            Self::BendingMy => 2,
            Self::BendingMz => 3,
            Self::ShearFy => 4,
            Self::ShearFz => 5,
            Self::Axial => 6,
            Self::Torsion => 7,
            Self::Structure => 8,
            Self::FullSection => 9,
            Self::SectionOutline => 10,
            Self::Stress => 11,
            Self::Shrink => 12,
            Self::Perspective => 13,
            Self::HideStructure => 14,
            Self::FillPlatesAndSolids => 15,
            Self::HidePlatesAndSolids => 16,
            Self::HidePiping => 17,
            Self::SortGeometry => 18,
            Self::SortNodes => 19,
            Self::PlateStress => 20,
            Self::SolidStress => 21,
            Self::ModeShape => 22,
            Self::StressAnimation => 23,
            Self::PlateReinforcement => 24,
            Self::DeckInfluenceDiagram => 25,
            Self::DeckCarriageways => 26,
            Self::DeckTriangulation => 27,
            Self::DeckLoads => 28,
            Self::DeckVehicles => 29,
            Self::Other(code) => code,
        }
    }
}

/// Plate contour stress type for `ViewStressContour::Plate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlateViewStressType {
    /// `1` — Max Absolute.
    MaxAbsolute,
    /// `2` — Top Max.
    TopMax,
    /// `3` — Top Min.
    TopMin,
    /// `4` — Top Max Shear.
    TopMaxShear,
    /// `5` — Bottom Max.
    BottomMax,
    /// `6` — Bottom Min.
    BottomMin,
    /// `7` — Bottom Max Shear.
    BottomMaxShear,
    /// `8` — Max Von Mises.
    MaxVonMises,
    /// `9` — Von Mises Top Max.
    VonMisesTopMax,
    /// `10` — Von Mises Bottom Max.
    VonMisesBottomMax,
    /// `11` — Max Tresca.
    MaxTresca,
    /// `12` — Top Tresca.
    TopTresca,
    /// `13` — Bottom Tresca.
    BottomTresca,
    /// `14` — `FX`.
    Fx,
    /// `15` — `FY`.
    Fy,
    /// `16` — `FXY`.
    Fxy,
    /// `17` — `MX`.
    Mx,
    /// `18` — `MY`.
    My,
    /// `19` — `MZ`.
    Mz,
    /// `20` — `QX`.
    Qx,
    /// `21` — `QY`.
    Qy,
    /// `22` — Global.
    Global,
    /// `23` — Global Membrane Stresses.
    GlobalMembrane,
    /// `24` — Global Shear Stresses.
    GlobalShear,
    /// `25` — Base Pressure.
    BasePressure,
    /// `26` — Combined X Top.
    CombinedXTop,
    /// `27` — Combined Y Top.
    CombinedYTop,
    /// `28` — Combined XY Top.
    CombinedXyTop,
    /// `29` — Combined X Bottom.
    CombinedXBottom,
    /// `30` — Combined Y Bottom.
    CombinedYBottom,
    /// `31` — Combined XY Bottom.
    CombinedXyBottom,
    /// Any other raw plate stress code.
    Other(i32),
}

impl PlateViewStressType {
    /// Converts to the `OpenSTAAD` integer plate stress type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::MaxAbsolute => 1,
            Self::TopMax => 2,
            Self::TopMin => 3,
            Self::TopMaxShear => 4,
            Self::BottomMax => 5,
            Self::BottomMin => 6,
            Self::BottomMaxShear => 7,
            Self::MaxVonMises => 8,
            Self::VonMisesTopMax => 9,
            Self::VonMisesBottomMax => 10,
            Self::MaxTresca => 11,
            Self::TopTresca => 12,
            Self::BottomTresca => 13,
            Self::Fx => 14,
            Self::Fy => 15,
            Self::Fxy => 16,
            Self::Mx => 17,
            Self::My => 18,
            Self::Mz => 19,
            Self::Qx => 20,
            Self::Qy => 21,
            Self::Global => 22,
            Self::GlobalMembrane => 23,
            Self::GlobalShear => 24,
            Self::BasePressure => 25,
            Self::CombinedXTop => 26,
            Self::CombinedYTop => 27,
            Self::CombinedXyTop => 28,
            Self::CombinedXBottom => 29,
            Self::CombinedYBottom => 30,
            Self::CombinedXyBottom => 31,
            Self::Other(code) => code,
        }
    }
}

/// Solid contour stress type for `ViewStressContour::Solid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SolidViewStressType {
    /// `1` — `SXX`.
    Sxx,
    /// `2` — `SYY`.
    Syy,
    /// `3` — `SZZ`.
    Szz,
    /// `4` — `SXY`.
    Sxy,
    /// `5` — `SYZ`.
    Syz,
    /// `6` — `SXZ`.
    Sxz,
    /// `7` — `S11`.
    S11,
    /// `8` — `S22`.
    S22,
    /// `9` — `S33`.
    S33,
    /// `10` — Sigma Effective (Von Mises).
    SigmaEffective,
    /// Any other raw solid stress code.
    Other(i32),
}

impl SolidViewStressType {
    /// Converts to the `OpenSTAAD` integer solid stress type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Sxx => 1,
            Self::Syy => 2,
            Self::Szz => 3,
            Self::Sxy => 4,
            Self::Syz => 5,
            Self::Sxz => 6,
            Self::S11 => 7,
            Self::S22 => 8,
            Self::S33 => 9,
            Self::SigmaEffective => 10,
            Self::Other(code) => code,
        }
    }
}

/// Contour entity and stress component pair passed to `View::set_stress_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewStressContour {
    /// `entityType = 20` — Plate stress contour.
    Plate(PlateViewStressType),
    /// `entityType = 21` — Solid stress contour.
    Solid(SolidViewStressType),
}

impl ViewStressContour {
    /// Returns the `(entity_type, stress_type)` pair expected by `OpenSTAAD::SetStressType`.
    #[must_use]
    pub const fn as_codes(self) -> (i32, i32) {
        match self {
            Self::Plate(kind) => (20, kind.as_code()),
            Self::Solid(kind) => (21, kind.as_code()),
        }
    }
}

/// Node displacement annotation mode for `View::set_node_annotation_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NodeAnnotationMode {
    /// `1` — X displacement.
    XDisplacement,
    /// `2` — Y displacement.
    YDisplacement,
    /// `3` — Z displacement.
    ZDisplacement,
    /// `4` — Resultant displacement.
    ResultantDisplacement,
    /// Any other raw annotation mode code (e.g. `0` to turn off).
    Other(i32),
}

impl NodeAnnotationMode {
    /// Converts to the `OpenSTAAD` integer annotation mode code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::XDisplacement => 1,
            Self::YDisplacement => 2,
            Self::ZDisplacement => 3,
            Self::ResultantDisplacement => 4,
            Self::Other(code) => code,
        }
    }
}

/// Support reaction annotation mode for `View::set_reaction_annotation_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ReactionAnnotationMode {
    /// `1` — X reaction.
    XReaction,
    /// `2` — Y reaction.
    YReaction,
    /// `3` — Z reaction.
    ZReaction,
    /// `4` — X rotation.
    XRotation,
    /// `5` — Y rotation.
    YRotation,
    /// `6` — Z rotation.
    ZRotation,
    /// `7` — Reaction value only.
    ReactionValueOnly,
    /// Any other raw reaction annotation mode code.
    Other(i32),
}

impl ReactionAnnotationMode {
    /// Converts to the `OpenSTAAD` integer reaction annotation code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::XReaction => 1,
            Self::YReaction => 2,
            Self::ZReaction => 3,
            Self::XRotation => 4,
            Self::YRotation => 5,
            Self::ZRotation => 6,
            Self::ReactionValueOnly => 7,
            Self::Other(code) => code,
        }
    }
}

/// `STAAD.Pro` visual interface mode used by `View::interface_mode`,
/// `View::set_interface_mode`, and `View::set_mode_section_page`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InterfaceMode {
    /// `0` — Pre-processor / Analytical modeling mode.
    PreProcessor,
    /// `1` — Post-processing mode (`GetInterfaceMode` / `SetModeSectionPage`) or Physical
    /// modeling mode (`SetInterfaceMode`).
    PostProcessing,
    /// `2` — Interactive design (`GetInterfaceMode` / `SetModeSectionPage`) or Building
    /// planner (`SetInterfaceMode`).
    InteractiveDesign,
    /// `3` — Piping mode (`SetInterfaceMode`).
    PipingSet,
    /// `4` — Piping mode (`GetInterfaceMode` / `SetModeSectionPage`).
    Piping,
    /// `5` — BEAVA (`GetInterfaceMode` / `SetModeSectionPage`) or Post-processing (`SetInterfaceMode`).
    Beava,
    /// `6` — Foundation design mode.
    FoundationDesign,
    /// `7` — Connection design mode.
    ConnectionDesign,
    /// `9` — Advanced concrete design mode.
    AdvancedConcreteDesign,
    /// `10` — Advanced slab design mode.
    AdvancedSlabDesign,
    /// `11` — Earthquake mode.
    Earthquake,
    /// `12` — Steel `AutoDrafter` mode.
    SteelAutoDrafter,
    /// `13` — Chinese steel design mode.
    ChineseSteelDesign,
    /// Any other raw interface mode code.
    Other(i32),
}

impl InterfaceMode {
    /// Converts to the raw `OpenSTAAD` integer mode code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::PreProcessor => 0,
            Self::PostProcessing => 1,
            Self::InteractiveDesign => 2,
            Self::PipingSet => 3,
            Self::Piping => 4,
            Self::Beava => 5,
            Self::FoundationDesign => 6,
            Self::ConnectionDesign => 7,
            Self::AdvancedConcreteDesign => 9,
            Self::AdvancedSlabDesign => 10,
            Self::Earthquake => 11,
            Self::SteelAutoDrafter => 12,
            Self::ChineseSteelDesign => 13,
            Self::Other(code) => code,
        }
    }

    /// Decodes a raw integer code returned by `OpenSTAAD::GetInterfaceMode`.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::PreProcessor,
            1 => Self::PostProcessing,
            2 => Self::InteractiveDesign,
            3 => Self::PipingSet,
            4 => Self::Piping,
            5 => Self::Beava,
            6 => Self::FoundationDesign,
            7 => Self::ConnectionDesign,
            9 => Self::AdvancedConcreteDesign,
            10 => Self::AdvancedSlabDesign,
            11 => Self::Earthquake,
            12 => Self::SteelAutoDrafter,
            13 => Self::ChineseSteelDesign,
            other => Self::Other(other),
        }
    }
}

/// Main workflow section tab for `View::set_mode_section_page`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewSectionPage {
    /// `1` — Setup page.
    Setup,
    /// `2` — Geometry page.
    Geometry,
    /// `3` — General page.
    General,
    /// `5` — Node Results page.
    NodeResults,
    /// `6` — Beam Results page.
    BeamResults,
    /// `7` — Plate Results page.
    PlateResults,
    /// `8` — Solid Results page.
    SolidResults,
    /// Any other raw section code.
    Other(i32),
}

impl ViewSectionPage {
    /// Converts to the `OpenSTAAD` integer section code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Setup => 1,
            Self::Geometry => 2,
            Self::General => 3,
            Self::NodeResults => 5,
            Self::BeamResults => 6,
            Self::PlateResults => 7,
            Self::SolidResults => 8,
            Self::Other(code) => code,
        }
    }
}

/// Sub-page tab within a section for `View::set_mode_section_page`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewSubPage {
    /// `0` — Job Info page.
    JobInfo,
    /// `1` — Beam page.
    Beam,
    /// `4` — Plate page.
    Plate,
    /// `5` — Solid page.
    Solid,
    /// `6` — Property page.
    Property,
    /// `7` — Constant page.
    Constant,
    /// `8` — Material page.
    Material,
    /// `9` — Support page.
    Support,
    /// `10` — Member Specifications page.
    MemberSpecifications,
    /// `11` — Load page.
    Load,
    /// `17` — Reaction page.
    Reaction,
    /// `18` — Displacement page.
    Displacement,
    /// `19` — Failure page.
    Failure,
    /// `20` — Forces page.
    Forces,
    /// `21` — Beam Stress page.
    BeamStress,
    /// `22` — Plate Stress page.
    PlateStress,
    /// `23` — Solid Stress page.
    SolidStress,
    /// Any other raw sub-page code.
    Other(i32),
}

impl ViewSubPage {
    /// Converts to the `OpenSTAAD` integer sub-page code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::JobInfo => 0,
            Self::Beam => 1,
            Self::Plate => 4,
            Self::Solid => 5,
            Self::Property => 6,
            Self::Constant => 7,
            Self::Material => 8,
            Self::Support => 9,
            Self::MemberSpecifications => 10,
            Self::Load => 11,
            Self::Reaction => 17,
            Self::Displacement => 18,
            Self::Failure => 19,
            Self::Forces => 20,
            Self::BeamStress => 21,
            Self::PlateStress => 22,
            Self::SolidStress => 23,
            Self::Other(code) => code,
        }
    }
}

/// Beam diagram annotation category for `View::set_beam_annotation_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BeamAnnotationType {
    /// `0` — Axial diagram.
    Axial,
    /// `1` — Torsion diagram.
    Torsion,
    /// `2` — Moment diagram.
    Moment,
    /// `3` — Shear diagram.
    Shear,
    /// `4` — Stress diagram.
    Stress,
    /// `5` — Displacement diagram.
    Displacement,
    /// Any other raw beam annotation type code.
    Other(i32),
}

impl BeamAnnotationType {
    /// Converts to the `OpenSTAAD` integer annotation type code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Axial => 0,
            Self::Torsion => 1,
            Self::Moment => 2,
            Self::Shear => 3,
            Self::Stress => 4,
            Self::Displacement => 5,
            Self::Other(code) => code,
        }
    }
}

/// Value placement filter for `View::set_beam_annotation_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BeamAnnotationValue {
    /// `1` — End values.
    EndValues,
    /// `2` — Max absolute values.
    MaxAbsolute,
    /// `3` — Mid-span values.
    MidSpan,
    /// Any other raw annotation flag code.
    Other(i32),
}

impl BeamAnnotationValue {
    /// Converts to the `OpenSTAAD` integer annotation flag code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::EndValues => 1,
            Self::MaxAbsolute => 2,
            Self::MidSpan => 3,
            Self::Other(code) => code,
        }
    }
}

/// Active view unit category passed to `View::set_units`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewUnitKind {
    /// `-1` — No unit.
    NoUnit,
    /// `0` — Dimension.
    Dimension,
    /// `1` — Displacement.
    Displacement,
    /// `2` — Section dimension.
    SectionDimension,
    /// `3` — Section area.
    SectionArea,
    /// `4` — Inertia.
    Inertia,
    /// `5` — Force.
    Force,
    /// `6` — Moment.
    Moment,
    /// `7` — Distributed force.
    DistributedForce,
    /// `8` — Distributed moment.
    DistributedMoment,
    /// `9` — Density.
    Density,
    /// `10` — Acceleration.
    Acceleration,
    /// `11` — Spring.
    Spring,
    /// `12` — Rotational spring.
    RotSpring,
    /// `13` — Material modulus.
    MaterialModulus,
    /// `14` — Stress.
    Stress,
    /// `15` — Thermal expansion coefficient (`Alpha`).
    Alpha,
    /// `16` — Temperature.
    Temperature,
    /// `17` — Mass.
    Mass,
    /// `18` — Section modulus.
    SectionModulus,
    /// `19` — Rotational displacement.
    RotationalDisplacement,
    /// `20` — Subgrade modulus.
    SubgradeModulus,
    /// Any other raw view unit category code.
    Other(i32),
}

impl ViewUnitKind {
    /// Converts to the `OpenSTAAD` integer unit category code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::NoUnit => -1,
            Self::Dimension => 0,
            Self::Displacement => 1,
            Self::SectionDimension => 2,
            Self::SectionArea => 3,
            Self::Inertia => 4,
            Self::Force => 5,
            Self::Moment => 6,
            Self::DistributedForce => 7,
            Self::DistributedMoment => 8,
            Self::Density => 9,
            Self::Acceleration => 10,
            Self::Spring => 11,
            Self::RotSpring => 12,
            Self::MaterialModulus => 13,
            Self::Stress => 14,
            Self::Alpha => 15,
            Self::Temperature => 16,
            Self::Mass => 17,
            Self::SectionModulus => 18,
            Self::RotationalDisplacement => 19,
            Self::SubgradeModulus => 20,
            Self::Other(code) => code,
        }
    }
}

/// Missing attribute filter for `View::select_by_missing_attribute`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MissingAttribute {
    /// `1` — Missing section property.
    Property,
    /// `2` — Missing modulus of elasticity.
    ElasticityModulus,
    /// `3` — Missing material density.
    Density,
    /// `4` — Missing thermal expansion coefficient (`Alpha`).
    Alpha,
    /// `5` — Missing Poisson ratio.
    PoissonRatio,
    /// Any other raw missing-attribute code.
    Other(i32),
}

impl MissingAttribute {
    /// Converts to the `OpenSTAAD` integer attribute filter code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Property => 1,
            Self::ElasticityModulus => 2,
            Self::Density => 3,
            Self::Alpha => 4,
            Self::PoissonRatio => 5,
            Self::Other(code) => code,
        }
    }
}

/// Connected entity category used by `View::select_entities_connected_to_*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ConnectedEntityKind {
    /// `0` — Any connected geometry.
    Geometry,
    /// `1` — Beam/member.
    Beam,
    /// `2` — Plate element.
    Plate,
    /// `3` — Solid element.
    Solid,
    /// Any other raw connected-entity code.
    Other(i32),
}

impl ConnectedEntityKind {
    /// Converts to the `OpenSTAAD` integer connected-entity code.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Geometry => 0,
            Self::Beam => 1,
            Self::Plate => 2,
            Self::Solid => 3,
            Self::Other(code) => code,
        }
    }
}

/// Target window option for `View::create_new_view_for_selections_ex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SelectionViewTarget {
    /// `0` — Create a new view window.
    NewWindow,
    /// `1` — Display the selection view in the active window.
    ActiveWindow,
}

impl SelectionViewTarget {
    /// Converts to the `OpenSTAAD` integer window option code (`0` or `1`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::NewWindow => 0,
            Self::ActiveWindow => 1,
        }
    }
}

/// Image file format for `View::export_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewExportFormat {
    /// `0` — Windows Bitmap (`.bmp`).
    Bmp,
    /// `1` — JPEG (`.jpg`).
    Jpg,
    /// `2` — Truevision TGA (`.tga`).
    Tga,
    /// `3` — TIFF (`.tif`).
    Tif,
}

impl ViewExportFormat {
    /// Converts to the `OpenSTAAD` integer image format code (`0..=3`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::Bmp => 0,
            Self::Jpg => 1,
            Self::Tga => 2,
            Self::Tif => 3,
        }
    }
}

/// Diagram scale item index for `View::scale_value_by_type` and `View::set_scale_value_by_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScaleType {
    /// `0` — Point force load scale.
    PointForce,
    /// `1` — Distributed force load scale.
    DistributedForce,
    /// `2` — Point moment load scale.
    PointMoment,
    /// `3` — Distributed moment load scale.
    DistributedMoment,
    /// `4` — Pressure load scale.
    Pressure,
    /// `5` — Bending `Y` result scale.
    BendingY,
    /// `6` — Bending `Z` result scale.
    BendingZ,
    /// `7` — Shear `Y` result scale.
    ShearY,
    /// `8` — Shear `Z` result scale.
    ShearZ,
    /// `9` — Axial result scale.
    Axial,
    /// `10` — Torsion result scale.
    Torsion,
    /// `11` — Displacement result scale.
    Displacement,
    /// `12` — Beam stress result scale.
    BeamStress,
    /// `13` — Mode shape result scale.
    ModeShape,
    /// Any other raw scale index.
    Other(i32),
}

impl ScaleType {
    /// Converts to the `OpenSTAAD` integer scale index.
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::PointForce => 0,
            Self::DistributedForce => 1,
            Self::PointMoment => 2,
            Self::DistributedMoment => 3,
            Self::Pressure => 4,
            Self::BendingY => 5,
            Self::BendingZ => 6,
            Self::ShearY => 7,
            Self::ShearZ => 8,
            Self::Axial => 9,
            Self::Torsion => 10,
            Self::Displacement => 11,
            Self::BeamStress => 12,
            Self::ModeShape => 13,
            Self::Other(code) => code,
        }
    }
}

/// Steel design utilization display mode for `View::set_design_results`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DesignResultDisplay {
    /// `0` — None (hide design results).
    None,
    /// `1` — Actual utilization ratio.
    ActualRatio,
    /// `2` — Normalized utilization ratio.
    NormalizedRatio,
}

impl DesignResultDisplay {
    /// Converts to the `OpenSTAAD` integer utilization display code (`0..=2`).
    #[must_use]
    pub const fn as_code(self) -> i32 {
        match self {
            Self::None => 0,
            Self::ActualRatio => 1,
            Self::NormalizedRatio => 2,
        }
    }
}
