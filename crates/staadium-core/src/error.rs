//! Error hierarchy for Staadium.

use std::fmt;

/// Convenience alias for Staadium results.
pub type Result<T> = std::result::Result<T, Error>;

/// Categorized `OpenSTAAD` API error codes returned by `STAAD.Pro`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum OpenStaadErrorKind {
    /// General unspecified `OpenSTAAD` error (`-1`).
    General,
    /// Invalid `.std` model path (`-2`).
    InvalidModelPath,
    /// Invalid argument passed to `OpenSTAAD` (`-100`).
    InvalidArgument,
    /// No STAAD model is currently open (`-101`).
    ModelNotOpened,
    /// Expected a multidimensional array (`-106`).
    MultidimArrayExpected,
    /// Expected an array (`-107`).
    ArrayExpected,
    /// Provided output array is too small (`-108`).
    ArraySizeSmall,
    /// Provided array has zero size (`-109`).
    ArraySizeZero,
    /// No beam, plate, or solid is selected (`-110`).
    NoEntitySelected,
    /// Double-precision floating-point value expected (`-112`).
    DoubleExpected,
    /// Integer value expected (`-113`).
    IntegerExpected,
    /// OLE automation exception inside `STAAD.Pro` (`-114`).
    OleException,
    /// License does not support this API (`-115`).
    LicenseNotSupported,
    /// Array size is less than required (`-125`).
    ArraySizeLessThanRequired,
    /// Index out of range (`-130`).
    IndexOutOfRange,
    /// Invalid direction code (`-131`).
    InvalidDirectionCode,
    /// Target file already exists (`-1003`).
    FileAlreadyExists,
    /// Requested node was not found (`-2001`).
    NodeNotFound,
    /// Error adding node (`-2004`).
    ErrorAddNode,
    /// No node selected (`-2005`).
    NoNodeSelected,
    /// Invalid node number (`-2006`).
    InvalidNodeNo,
    /// Requested beam/member was not found (`-3001`).
    BeamNotFound,
    /// Beam already exists (`-3002`).
    BeamAlreadyExists,
    /// Identical beam already exists (`-3003`).
    IdenticalBeamAlreadyExists,
    /// Error adding beam (`-3004`).
    ErrorAddBeam,
    /// No beam selected (`-3005`).
    NoBeamSelected,
    /// Invalid member number (`-3006`).
    InvalidMemberNo,
    /// Load case not found (`-8002`).
    LoadCaseNotFound,
    /// Beam forces not loaded (`-9004`).
    BeamForcesNotLoaded,
    /// Analysis result not found (`-9915`).
    ResultNotFound,
    /// Any other `OpenSTAAD` negative status code.
    Unknown(i32),
}

impl OpenStaadErrorKind {
    /// Maps a raw `OpenSTAAD` status code to its semantic kind and message.
    #[must_use]
    pub const fn from_code(code: i32) -> (Self, &'static str) {
        match code {
            -1 => (Self::General, "General OpenSTAAD error"),
            -2 => (Self::InvalidModelPath, "Invalid model path"),
            -100 => (Self::InvalidArgument, "Invalid argument"),
            -101 => (Self::ModelNotOpened, "STAAD model is not opened"),
            -106 => (
                Self::MultidimArrayExpected,
                "Multidimensional array expected",
            ),
            -107 => (Self::ArrayExpected, "Array expected"),
            -108 => (Self::ArraySizeSmall, "Provided array size is too small"),
            -109 => (Self::ArraySizeZero, "Provided array size is zero"),
            -110 => (Self::NoEntitySelected, "No beam, plate, or solid selected"),
            -112 => (Self::DoubleExpected, "Double-precision float expected"),
            -113 => (Self::IntegerExpected, "Integer expected"),
            -114 => (Self::OleException, "OLE exception in STAAD.Pro"),
            -115 => (
                Self::LicenseNotSupported,
                "License does not support this operation",
            ),
            -125 => (
                Self::ArraySizeLessThanRequired,
                "Array size is less than required",
            ),
            -130 => (Self::IndexOutOfRange, "Index out of range"),
            -131 => (Self::InvalidDirectionCode, "Invalid direction code"),
            -1003 => (Self::FileAlreadyExists, "File already exists"),
            -2001 => (Self::NodeNotFound, "Node not found"),
            -2004 => (Self::ErrorAddNode, "Error adding node"),
            -2005 => (Self::NoNodeSelected, "No node selected"),
            -2006 => (Self::InvalidNodeNo, "Invalid node number"),
            -3001 => (Self::BeamNotFound, "Beam not found"),
            -3002 => (Self::BeamAlreadyExists, "Beam already exists"),
            -3003 => (
                Self::IdenticalBeamAlreadyExists,
                "Identical beam already exists",
            ),
            -3004 => (Self::ErrorAddBeam, "Error adding beam"),
            -3005 => (Self::NoBeamSelected, "No beam selected"),
            -3006 => (Self::InvalidMemberNo, "Invalid member number"),
            -8002 => (Self::LoadCaseNotFound, "Load case not found"),
            -9004 => (Self::BeamForcesNotLoaded, "Beam forces not loaded"),
            -9915 => (Self::ResultNotFound, "Result not found"),
            other => (Self::Unknown(other), "Unspecified OpenSTAAD error"),
        }
    }
}

impl fmt::Display for OpenStaadErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = match self {
            Self::General => -1,
            Self::InvalidModelPath => -2,
            Self::InvalidArgument => -100,
            Self::ModelNotOpened => -101,
            Self::MultidimArrayExpected => -106,
            Self::ArrayExpected => -107,
            Self::ArraySizeSmall => -108,
            Self::ArraySizeZero => -109,
            Self::NoEntitySelected => -110,
            Self::DoubleExpected => -112,
            Self::IntegerExpected => -113,
            Self::OleException => -114,
            Self::LicenseNotSupported => -115,
            Self::ArraySizeLessThanRequired => -125,
            Self::IndexOutOfRange => -130,
            Self::InvalidDirectionCode => -131,
            Self::FileAlreadyExists => -1003,
            Self::NodeNotFound => -2001,
            Self::ErrorAddNode => -2004,
            Self::NoNodeSelected => -2005,
            Self::InvalidNodeNo => -2006,
            Self::BeamNotFound => -3001,
            Self::BeamAlreadyExists => -3002,
            Self::IdenticalBeamAlreadyExists => -3003,
            Self::ErrorAddBeam => -3004,
            Self::NoBeamSelected => -3005,
            Self::InvalidMemberNo => -3006,
            Self::LoadCaseNotFound => -8002,
            Self::BeamForcesNotLoaded => -9004,
            Self::ResultNotFound => -9915,
            Self::Unknown(other) => *other,
        };
        let (_, msg) = Self::from_code(code);
        write!(f, "{msg} (code {code})")
    }
}

/// Top-level error returned by all Staadium operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No active `STAAD.Pro` COM automation instance is running in the ROT.
    #[error("no running STAAD.Pro instance found")]
    StaadNotRunning,

    /// Underlying Windows COM / `IDispatch` call failed.
    #[error("COM call `{operation}` failed (HRESULT {hresult:#010x}): {message}")]
    Com {
        /// Name of the COM operation or method that failed.
        operation: &'static str,
        /// Raw Windows `HRESULT` value.
        hresult: i32,
        /// Human-readable error message.
        message: String,
    },

    /// `OpenSTAAD` returned a negative error status code.
    #[error("OpenSTAAD error {code}: {message}")]
    OpenStaad {
        /// Raw `OpenSTAAD` status code.
        code: i32,
        /// Categorized error kind.
        kind: OpenStaadErrorKind,
        /// Description associated with the code.
        message: String,
    },

    /// Caller supplied an invalid argument before invoking COM.
    #[error("invalid argument `{parameter}`: {reason}")]
    InvalidArgument {
        /// Parameter name.
        parameter: &'static str,
        /// Validation failure description.
        reason: String,
    },

    /// COM returned an unexpected `VARIANT` or output count/type.
    #[error("type mismatch in `{operation}`: expected {expected}, got {actual}")]
    TypeMismatch {
        /// Operation or method name.
        operation: &'static str,
        /// Expected Rust/COM type description.
        expected: &'static str,
        /// Actual received type description.
        actual: String,
    },

    /// Live Windows COM automation is unavailable on this platform.
    #[error("Windows COM automation is only supported on Windows targets")]
    UnsupportedPlatform,
}

impl Error {
    /// Constructs an [`Error::OpenStaad`] from a negative `OpenSTAAD` status code.
    #[must_use]
    pub fn from_openstaad_code(code: i32) -> Self {
        let (kind, msg) = OpenStaadErrorKind::from_code(code);
        Self::OpenStaad {
            code,
            kind,
            message: msg.to_string(),
        }
    }

    /// Checks a raw `OpenSTAAD` return status code, returning `Err` if `< 0`.
    pub fn check_status(code: i32) -> Result<i32> {
        if code < 0 {
            Err(Self::from_openstaad_code(code))
        } else {
            Ok(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_and_unknown_codes() {
        let err = Error::from_openstaad_code(-2001);
        assert_eq!(
            err,
            Error::OpenStaad {
                code: -2001,
                kind: OpenStaadErrorKind::NodeNotFound,
                message: "Node not found".to_string(),
            }
        );

        let unknown = Error::from_openstaad_code(-99999);
        assert_eq!(
            unknown,
            Error::OpenStaad {
                code: -99999,
                kind: OpenStaadErrorKind::Unknown(-99999),
                message: "Unspecified OpenSTAAD error".to_string(),
            }
        );
    }

    #[test]
    fn check_status_accepts_non_negative_and_rejects_negative() {
        assert_eq!(Error::check_status(0), Ok(0));
        assert_eq!(Error::check_status(42), Ok(42));
        assert!(Error::check_status(-101).is_err());
    }
}
