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
