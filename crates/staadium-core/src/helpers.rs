//! Shared internal helpers for `OpenSTAAD` `ComObject` wrappers.

use crate::error::{Error, Result};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg};

/// Checks a return [`ComValue`] for a negative `OpenSTAAD` status code if it is an `I32`.
pub(crate) fn check_optional_status(value: &ComValue) -> Result<()> {
    if let ComValue::I32(code) = value {
        Error::check_status(*code)?;
    }
    Ok(())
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
