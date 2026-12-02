//! OS-independent COM automation transport seam.
//!
//! All `OpenSTAAD` method wrappers live in `staadium-core` and communicate with
//! either `staadium-com` (Windows `IDispatch`) or `MockTransport` (WSL/unit tests)
//! through [`ComTransport`] and [`ComObject`].

use std::any::Any;
use std::fmt;
use std::rc::Rc;

use crate::error::{Error, Result};

/// Scalar type expected for a `VT_BYREF` COM `[out]` parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScalarOutKind {
    /// 32-bit signed integer (`VT_I4 | VT_BYREF`).
    I32,
    /// 64-bit IEEE float (`VT_R8 | VT_BYREF`).
    F64,
    /// Automation boolean (`VT_BOOL | VT_BYREF`).
    Bool,
    /// Automation string (`VT_BSTR | VT_BYREF`).
    String,
}

/// Element type for a pre-sized `[out]` `SAFEARRAY` `VARIANT` parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArrayOutKind {
    /// 32-bit signed integer array (`VT_ARRAY | VT_I4 | VT_BYREF`).
    I32,
    /// 64-bit IEEE float array (`VT_ARRAY | VT_R8 | VT_BYREF`).
    F64,
    /// Automation string array (`VT_ARRAY | VT_BSTR | VT_BYREF`).
    String,
}

/// Argument passed into a COM `IDispatch::Invoke` call.
#[derive(Debug, Clone)]
pub enum InvokeArg {
    /// Read-only `[in]` value.
    In(ComValue),
    /// `[in]` `SAFEARRAY` passed by reference (`VT_BYREF | VT_ARRAY | ...`),
    /// required by `OpenSTAAD` methods whose IDL declares `VARIANT*` array inputs.
    InByRef(ComValue),
    /// Mutable `[out]` scalar parameter (`VT_BYREF`).
    OutScalar(ScalarOutKind),
    /// Mutable `[in, out]` scalar parameter (`VT_BYREF`), initialized from the supplied scalar.
    InOutScalar(ComValue),
    /// Server-allocated `[in, out] VARIANT*` parameter (`VT_VARIANT | VT_BYREF`),
    /// used when `OpenSTAAD` populates an un-sized array or scalar directly.
    OutVariant,
    /// Pre-sized `[out]` `SAFEARRAY` parameter (`VT_ARRAY | VT_BYREF`).
    OutArray {
        /// Element type of the pre-allocated array.
        kind: ArrayOutKind,
        /// Number of elements pre-allocated before the COM call.
        len: usize,
    },
    /// Pre-sized 2D `[out]` `SAFEARRAY` parameter (`VT_ARRAY | VT_BYREF`).
    OutArray2D {
        /// Element type of the pre-allocated 2D array.
        kind: ArrayOutKind,
        /// Number of rows (dimension 1).
        rows: usize,
        /// Number of columns (dimension 2).
        cols: usize,
    },
}

/// OS-independent representation of a COM `VARIANT` value.
#[derive(Clone)]
pub enum ComValue {
    /// `VT_EMPTY` / `VT_NULL`.
    Empty,
    /// `VT_BOOL`.
    Bool(bool),
    /// `VT_I4` (or widened smaller integer).
    I32(i32),
    /// `VT_I8` (or widened unsigned 32-bit integer exceeding `i32::MAX`).
    I64(i64),
    /// `VT_R8` (or widened `VT_R4`).
    F64(f64),
    /// `VT_BSTR`.
    String(String),
    /// 1D `SAFEARRAY` of `i32`.
    I32Array(Vec<i32>),
    /// 1D `SAFEARRAY` of `f64`.
    F64Array(Vec<f64>),
    /// 2D `SAFEARRAY` of `f64` stored in row-major order (`rows * cols` elements).
    F64Array2D {
        /// Row count (dimension 1).
        rows: usize,
        /// Column count (dimension 2).
        cols: usize,
        /// Row-major flattened elements.
        data: Vec<f64>,
    },
    /// 1D `SAFEARRAY` of `String`.
    StringArray(Vec<String>),
    /// 1D `SAFEARRAY` of heterogeneous `VARIANT` values (`VT_ARRAY | VT_VARIANT`).
    VariantArray(Vec<ComValue>),
    /// Sub-object `IDispatch` handle (e.g. `Geometry`, `Load`).
    Object(Rc<dyn ComObject>),
}

impl fmt::Debug for ComValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("Empty"),
            Self::Bool(v) => f.debug_tuple("Bool").field(v).finish(),
            Self::I32(v) => f.debug_tuple("I32").field(v).finish(),
            Self::I64(v) => f.debug_tuple("I64").field(v).finish(),
            Self::F64(v) => f.debug_tuple("F64").field(v).finish(),
            Self::String(v) => f.debug_tuple("String").field(v).finish(),
            Self::I32Array(v) => f.debug_tuple("I32Array").field(v).finish(),
            Self::F64Array(v) => f.debug_tuple("F64Array").field(v).finish(),
            Self::F64Array2D { rows, cols, data } => f
                .debug_struct("F64Array2D")
                .field("rows", rows)
                .field("cols", cols)
                .field("data", data)
                .finish(),
            Self::StringArray(v) => f.debug_tuple("StringArray").field(v).finish(),
            Self::VariantArray(v) => f.debug_tuple("VariantArray").field(v).finish(),
            Self::Object(_) => f.write_str("Object(<ComObject>)"),
        }
    }
}

impl ComValue {
    /// Returns a human-readable type label for diagnostics.
    #[must_use]
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::Bool(_) => "Bool",
            Self::I32(_) => "I32",
            Self::I64(_) => "I64",
            Self::F64(_) => "F64",
            Self::String(_) => "String",
            Self::I32Array(_) => "I32Array",
            Self::F64Array(_) => "F64Array",
            Self::F64Array2D { .. } => "F64Array2D",
            Self::StringArray(_) => "StringArray",
            Self::VariantArray(_) => "VariantArray",
            Self::Object(_) => "Object",
        }
    }

    /// Extracts a boolean value (also accepting integer variants where `0` is `false`),
    /// returning [`Error::TypeMismatch`] otherwise.
    pub fn as_bool(&self, operation: &'static str) -> Result<bool> {
        match self {
            Self::Bool(b) => Ok(*b),
            Self::I32(n) => Ok(*n != 0),
            Self::I64(n) => Ok(*n != 0),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "Bool",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Extracts an `i32` (or an `I64` within `i32` bounds), returning [`Error::TypeMismatch`]
    /// otherwise.
    pub fn as_i32(&self, operation: &'static str) -> Result<i32> {
        match self {
            Self::I32(v) => Ok(*v),
            Self::I64(v) => i32::try_from(*v).map_err(|_| Error::TypeMismatch {
                operation,
                expected: "I32",
                actual: v.to_string(),
            }),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "I32",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Extracts an `i64` (accepting `I32` promotion), returning [`Error::TypeMismatch`] otherwise.
    pub fn as_i64(&self, operation: &'static str) -> Result<i64> {
        match self {
            Self::I64(v) => Ok(*v),
            Self::I32(v) => Ok(i64::from(*v)),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "I64",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Extracts an `f64` (accepting `I32` promotion if COM returns an integer),
    /// returning [`Error::TypeMismatch`] otherwise.
    pub fn as_f64(&self, operation: &'static str) -> Result<f64> {
        match self {
            Self::F64(v) => Ok(*v),
            Self::I32(v) => Ok(f64::from(*v)),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "F64",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Consumes the value as a `String`, returning [`Error::TypeMismatch`] otherwise.
    pub fn into_string(self, operation: &'static str) -> Result<String> {
        match self {
            Self::String(v) => Ok(v),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "String",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Consumes the value as a `Vec<i32>`, returning [`Error::TypeMismatch`] otherwise.
    pub fn into_i32_array(self, operation: &'static str) -> Result<Vec<i32>> {
        match self {
            Self::I32Array(v) => Ok(v),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "I32Array",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Consumes the value as a `Vec<f64>`, returning [`Error::TypeMismatch`] otherwise.
    pub fn into_f64_array(self, operation: &'static str) -> Result<Vec<f64>> {
        match self {
            Self::F64Array(v) => Ok(v),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "F64Array",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Consumes the value as a 2D `f64` array `(rows, cols, row_major_data)`, returning
    /// [`Error::TypeMismatch`] otherwise.
    pub fn into_f64_array_2d(self, operation: &'static str) -> Result<(usize, usize, Vec<f64>)> {
        match self {
            Self::F64Array2D { rows, cols, data } => Ok((rows, cols, data)),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "F64Array2D",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Consumes the value as a `Vec<String>`, returning [`Error::TypeMismatch`] otherwise.
    pub fn into_string_array(self, operation: &'static str) -> Result<Vec<String>> {
        match self {
            Self::StringArray(v) => Ok(v),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "StringArray",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    /// Consumes the value as a [`ComObject`] handle, returning [`Error::TypeMismatch`] otherwise.
    pub fn into_object(self, operation: &'static str) -> Result<Rc<dyn ComObject>> {
        match self {
            Self::Object(obj) => Ok(obj),
            other => Err(Error::TypeMismatch {
                operation,
                expected: "Object",
                actual: other.kind_name().to_string(),
            }),
        }
    }
}

/// Output of a COM `IDispatch::Invoke` call.
#[derive(Debug, Clone)]
pub struct InvokeResult {
    /// Direct return value of the COM method (`pVarResult`).
    pub return_value: ComValue,
    /// Values populated into `[out]` scalar/array parameters, in argument order.
    pub out_values: Vec<ComValue>,
}

impl InvokeResult {
    /// Extracts the expected number of `[out]` values, validating exact length.
    pub fn into_out_values(
        self,
        operation: &'static str,
        expected_count: usize,
    ) -> Result<(ComValue, Vec<ComValue>)> {
        if self.out_values.len() != expected_count {
            return Err(Error::TypeMismatch {
                operation,
                expected: "matching out-parameter count",
                actual: format!(
                    "expected {expected_count} out-parameters, got {}",
                    self.out_values.len()
                ),
            });
        }
        Ok((self.return_value, self.out_values))
    }
}

/// Automation object seam representing a COM `IDispatch` interface.
pub trait ComObject: fmt::Debug {
    /// Reads a COM property (`DISPATCH_PROPERTYGET`), e.g. `Geometry` or `Load`.
    fn get_property(&self, name: &str) -> Result<ComValue>;

    /// Reads an indexed/parameterized COM property (`DISPATCH_PROPERTYGET` with arguments).
    fn get_property_with_args(&self, name: &str, args: &[InvokeArg]) -> Result<ComValue> {
        let _ = (name, args);
        Err(Error::UnsupportedPlatform)
    }

    /// Invokes a COM method (`DISPATCH_METHOD`), passing `[in]` and `[out]` args.
    fn invoke(&self, name: &str, args: &[InvokeArg]) -> Result<InvokeResult>;

    /// Instantiates a secondary COM `ProgID` (e.g. `StaadPro.MembSteelDgnParams`)
    /// inside the same STA COM apartment as this object.
    fn create_object(&self, prog_id: &str) -> Result<Rc<dyn ComObject>> {
        let _ = prog_id;
        Err(Error::UnsupportedPlatform)
    }

    /// Internal runtime downcast hook used by platform COM backends to extract `IDispatch`.
    #[doc(hidden)]
    fn as_any(&self) -> Option<&dyn Any> {
        None
    }
}

/// Entrypoint seam for establishing a `STAAD.Pro` COM session.
pub trait ComTransport: fmt::Debug {
    /// Connects to the currently active `STAAD.Pro` COM server (`StaadPro.OpenSTAAD`).
    fn connect_active(&self) -> Result<Rc<dyn ComObject>>;

    /// Connects to or opens a specific `.std` model path (expects a Windows path).
    fn open_file(&self, windows_path: &str) -> Result<Rc<dyn ComObject>>;

    /// Launches a fresh `STAAD.Pro` COM automation server (`CoCreateInstance`).
    fn launch_new(&self) -> Result<Rc<dyn ComObject>> {
        Err(Error::UnsupportedPlatform)
    }

    /// Instantiates a COM object by `ProgID` (e.g. `StaadPro.MembSteelDgnParams`).
    fn create_object(&self, prog_id: &str) -> Result<Rc<dyn ComObject>> {
        let _ = prog_id;
        Err(Error::UnsupportedPlatform)
    }

    /// Enumerates open `.std` model paths registered in the Running Object Table (ROT).
    fn running_models(&self) -> Result<Vec<String>> {
        Err(Error::UnsupportedPlatform)
    }

    /// Connects to a specific already-open `.std` model registered in the Running Object Table.
    fn connect_model(&self, windows_path: &str) -> Result<Rc<dyn ComObject>> {
        let _ = windows_path;
        Err(Error::UnsupportedPlatform)
    }
}
