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
