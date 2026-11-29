//! Shared internal helpers for `OpenSTAAD` `ComObject` wrappers.

use crate::error::{Error, Result};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};

/// Checks a return [`ComValue`] for a negative `OpenSTAAD` status code if it is an `I32`.
pub(crate) fn check_optional_status(value: &ComValue) -> Result<()> {
    if let ComValue::I32(code) = value {
        Error::check_status(*code)?;
    }
    Ok(())
}

/// Checks a truthy status return (`Bool(true)` / positive `I32` / `Empty`) and errors on
/// `false`, `0`, or negative `OpenSTAAD` codes.
pub(crate) fn check_truthy_status(value: &ComValue) -> Result<()> {
    match value {
        ComValue::I32(code) if *code < 0 => Err(Error::from_openstaad_code(*code)),
        ComValue::Bool(false) | ComValue::I32(0) => Err(Error::from_openstaad_code(-1)),
        ComValue::Bool(true) | ComValue::I32(_) | ComValue::Empty => Ok(()),
        other => Err(Error::TypeMismatch {
            operation: "OpenSTAAD status",
            expected: "Bool or status I32",
            actual: other.kind_name().to_string(),
        }),
    }
}

/// Checks a COM `BOOL`/`VARIANT_BOOL` return where `-1` (`VARIANT_TRUE`) or positive `I32`
/// indicates success and `false` or `0` indicates failure.
pub(crate) fn check_com_bool_return(value: &ComValue, operation: &'static str) -> Result<()> {
    match value {
        ComValue::Bool(false) | ComValue::I32(0) => Err(Error::from_openstaad_code(-1)),
        ComValue::Bool(true) | ComValue::Empty | ComValue::I32(_) => Ok(()),
        other => Err(Error::TypeMismatch {
            operation,
            expected: "Bool, I32, or Empty",
            actual: other.kind_name().to_string(),
        }),
    }
}

/// Calls a zero-argument `OpenSTAAD` count getter and validates it is non-negative.
pub(crate) fn query_count(obj: &dyn ComObject, method: &'static str) -> Result<usize> {
    let res = obj.invoke(method, &[])?;
    let count = res.return_value.as_i32(method)?;
    let non_negative = Error::check_status(count)?;
    usize::try_from(non_negative).map_err(|_| Error::TypeMismatch {
        operation: method,
        expected: "non-negative count",
        actual: non_negative.to_string(),
    })
}

/// Queries a count via `count_method`, then fills a pre-sized `i32` `SAFEARRAY` via `list_method`.
pub(crate) fn query_presized_i32_list(
    obj: &dyn ComObject,
    count_method: &'static str,
    list_method: &'static str,
) -> Result<Vec<i32>> {
    let count = query_count(obj, count_method)?;
    if count == 0 {
        return Ok(Vec::new());
    }
    let res = obj.invoke(
        list_method,
        &[InvokeArg::OutArray {
            kind: ArrayOutKind::I32,
            len: count,
        }],
    )?;
    check_optional_status(&res.return_value)?;
    let (_, mut outs) = res.into_out_values(list_method, 1)?;
    outs.remove(0).into_i32_array(list_method)
}

/// Invokes a zero-argument unit getter that writes into a single `VT_BYREF | VT_BSTR` out-param.
pub(crate) fn query_unit_bstr(obj: &dyn ComObject, method: &'static str) -> Result<String> {
    let res = obj.invoke(method, &[InvokeArg::OutScalar(ScalarOutKind::String)])?;
    check_optional_status(&res.return_value)?;
    let (_, mut outs) = res.into_out_values(method, 1)?;
    outs.remove(0).into_string(method)
}

/// Converts a `Vec<T>` into a fixed-size `[T; N]`, returning [`Error::TypeMismatch`] on mismatch.
pub(crate) fn vec_into_fixed<T, const N: usize>(
    values: Vec<T>,
    operation: &'static str,
) -> Result<[T; N]> {
    values.try_into().map_err(|v: Vec<T>| Error::TypeMismatch {
        operation,
        expected: "fixed-size array",
        actual: format!("length {}", v.len()),
    })
}

/// Converts a `usize` count or index into `i32`, returning [`Error::InvalidArgument`] on overflow.
pub(crate) fn checked_i32_len(len: usize, parameter: &'static str) -> Result<i32> {
    i32::try_from(len).map_err(|_| Error::InvalidArgument {
        parameter,
        reason: format!("count {len} exceeds i32 range"),
    })
}

/// Extracts a non-negative `usize` from a COM integer value.
pub(crate) fn out_usize(value: &ComValue, operation: &'static str) -> Result<usize> {
    let raw = value.as_i32(operation)?;
    let non_negative = Error::check_status(raw)?;
    usize::try_from(non_negative).map_err(|_| Error::TypeMismatch {
        operation,
        expected: "non-negative count",
        actual: non_negative.to_string(),
    })
}

/// Invokes a parameterized `OpenSTAAD` count getter and validates it is non-negative.
pub(crate) fn query_count_with_args(
    obj: &dyn ComObject,
    method: &'static str,
    args: &[InvokeArg],
) -> Result<usize> {
    let res = obj.invoke(method, args)?;
    out_usize(&res.return_value, method)
}
