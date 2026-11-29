//! Safe-ish RAII marshaling between `staadium_core::ComValue` and Windows
//! `VARIANT`, `BSTR`, and `SAFEARRAY` structures.

use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::ptr::{self, NonNull};
use std::rc::Rc;

use staadium_core::{ArrayOutKind, ComValue, Error, InvokeArg, Result, ScalarOutKind};
use windows::Win32::Foundation::{VARIANT_BOOL, VARIANT_FALSE, VARIANT_TRUE};
use windows::Win32::System::Com::{IDispatch, SAFEARRAY, SAFEARRAYBOUND};
use windows::Win32::System::Ole::{
    SafeArrayAccessData, SafeArrayCreate, SafeArrayCreateVector, SafeArrayDestroy, SafeArrayGetDim,
    SafeArrayGetElement, SafeArrayGetLBound, SafeArrayGetUBound, SafeArrayUnaccessData,
};
use windows::Win32::System::Variant::{
    VARENUM, VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_ARRAY, VT_BOOL, VT_BSTR, VT_BYREF,
    VT_DISPATCH, VT_EMPTY, VT_I1, VT_I2, VT_I4, VT_I8, VT_INT, VT_NULL, VT_R4, VT_R8, VT_UI1,
    VT_UI2, VT_UI4, VT_UI8, VT_UINT, VT_VARIANT, VariantClear, VariantInit,
};
use windows::core::BSTR;

use crate::apartment::StaApartment;
use crate::dispatch::WindowsComObject;

/// Owned `VARIANT` that calls `VariantClear` on drop.
pub(crate) struct OwnedVariant(VARIANT);

impl OwnedVariant {
    pub(crate) fn empty() -> Self {
        // SAFETY: `VariantInit` initializes a fresh empty `VARIANT` structure.
        let v = unsafe { VariantInit() };
        Self(v)
    }

    pub(crate) fn as_mut_ptr(&mut self) -> *mut VARIANT {
        &raw mut self.0
    }

    pub(crate) fn as_raw(&self) -> &VARIANT {
        &self.0
    }

    fn from_parts(vt: VARENUM, payload: VARIANT_0_0_0) -> Self {
        Self(VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: ManuallyDrop::new(VARIANT_0_0 {
                    vt,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: payload,
                }),
            },
        })
    }
}

impl Drop for OwnedVariant {
    fn drop(&mut self) {
        // SAFETY: `self.0` was initialized by `VariantInit` or valid `from_parts` constructors
        // and owns any embedded `BSTR`/`SAFEARRAY`/`IDispatch` (and does not free `VT_BYREF` targets).
        unsafe {
            let _ = VariantClear(&raw mut self.0);
        }
    }
}

/// Owned 1D `SAFEARRAY` pointer destroyed via `SafeArrayDestroy` on drop.
pub(crate) struct OwnedSafeArray {
    ptr: NonNull<SAFEARRAY>,
}

impl OwnedSafeArray {
    fn create_vector(vt: VARENUM, len: usize, operation: &'static str) -> Result<Self> {
        let count = u32::try_from(len).map_err(|_| Error::InvalidArgument {
            parameter: "len",
            reason: format!("SAFEARRAY length {len} exceeds u32::MAX"),
        })?;
        // SAFETY: `SafeArrayCreateVector` allocates a 1D `SAFEARRAY` with lower bound 0 and `count` elements.
        let raw = unsafe { SafeArrayCreateVector(vt, 0, count) };
        NonNull::new(raw)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| Error::Com {
                operation,
                hresult: -2_147_024_882, // E_OUTOFMEMORY
                message: "SafeArrayCreateVector returned null".to_string(),
            })
    }

    fn create_2d(vt: VARENUM, rows: usize, cols: usize, operation: &'static str) -> Result<Self> {
        let row_count = u32::try_from(rows).map_err(|_| Error::InvalidArgument {
            parameter: "rows",
            reason: format!("2D SAFEARRAY row count {rows} exceeds u32::MAX"),
        })?;
        let col_count = u32::try_from(cols).map_err(|_| Error::InvalidArgument {
            parameter: "cols",
            reason: format!("2D SAFEARRAY column count {cols} exceeds u32::MAX"),
        })?;
        let bounds = [
            SAFEARRAYBOUND {
                cElements: row_count,
                lLbound: 0,
            },
            SAFEARRAYBOUND {
                cElements: col_count,
                lLbound: 0,
            },
        ];
        // SAFETY: `SafeArrayCreate` allocates a 2D `SAFEARRAY` described by the 2-element `bounds` slice.
        let raw = unsafe { SafeArrayCreate(vt, 2, bounds.as_ptr()) };
        NonNull::new(raw)
            .map(|ptr| Self { ptr })
            .ok_or_else(|| Error::Com {
                operation,
                hresult: -2_147_024_882, // E_OUTOFMEMORY
                message: "SafeArrayCreate returned null".to_string(),
            })
    }

    fn into_raw(self) -> *mut SAFEARRAY {
        let ptr = self.ptr.as_ptr();
        std::mem::forget(self);
        ptr
    }
}

impl Drop for OwnedSafeArray {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` was allocated by `SafeArrayCreateVector` and has not yet been destroyed.
        unsafe {
            let _ = SafeArrayDestroy(self.ptr.as_ptr());
        }
    }
}

/// Backing storage for one `IDispatch::Invoke` argument.
///
/// Heap-boxed targets keep stable addresses even while stored inside a `Vec`.
pub(crate) enum PreparedArg {
    In(OwnedVariant),
    InByRefArray {
        _array: OwnedSafeArray,
        _ptr_slot: Box<*mut SAFEARRAY>,
        variant: VARIANT,
    },
    OutI32 {
        storage: Box<i32>,
        variant: VARIANT,
    },
    OutF64 {
        storage: Box<f64>,
        variant: VARIANT,
    },
    OutBool {
        storage: Box<VARIANT_BOOL>,
        variant: VARIANT,
    },
    OutString {
        storage: Box<BSTR>,
        variant: VARIANT,
    },
    OutVariant {
        storage: Box<OwnedVariant>,
        variant: VARIANT,
    },
    OutArray {
        kind: ArrayOutKind,
        original: OwnedSafeArray,
        ptr_slot: Box<*mut SAFEARRAY>,
        variant: VARIANT,
    },
    OutArray2D {
        kind: ArrayOutKind,
        original: OwnedSafeArray,
        ptr_slot: Box<*mut SAFEARRAY>,
        variant: VARIANT,
    },
}

impl PreparedArg {
    fn out_i32(initial: i32) -> Self {
        let mut storage = Box::new(initial);
        let variant = byref_variant(
            VARENUM(VT_I4.0 | VT_BYREF.0),
            VARIANT_0_0_0 {
                plVal: &raw mut *storage,
            },
        );
        Self::OutI32 { storage, variant }
    }

    fn out_f64(initial: f64) -> Self {
        let mut storage = Box::new(initial);
        let variant = byref_variant(
            VARENUM(VT_R8.0 | VT_BYREF.0),
            VARIANT_0_0_0 {
                pdblVal: &raw mut *storage,
            },
        );
        Self::OutF64 { storage, variant }
    }

    fn out_bool(initial: bool) -> Self {
        let mut storage = Box::new(if initial { VARIANT_TRUE } else { VARIANT_FALSE });
        let variant = byref_variant(
            VARENUM(VT_BOOL.0 | VT_BYREF.0),
            VARIANT_0_0_0 {
                pboolVal: &raw mut *storage,
            },
        );
        Self::OutBool { storage, variant }
    }

    fn out_string(initial: BSTR) -> Self {
        let mut storage = Box::new(initial);
        let variant = byref_variant(
            VARENUM(VT_BSTR.0 | VT_BYREF.0),
            VARIANT_0_0_0 {
                pbstrVal: &raw mut *storage,
            },
        );
        Self::OutString { storage, variant }
    }

    pub(crate) fn from_invoke_arg(arg: &InvokeArg) -> Result<Self> {
        match arg {
            InvokeArg::In(val) => Ok(Self::In(com_value_to_owned_variant(val)?)),
            InvokeArg::InByRef(val) => {
                let (elem_vt, array) = com_value_to_owned_safearray(val)?;
                let mut ptr_slot = Box::new(array.ptr.as_ptr());
                let variant = byref_variant(
                    VARENUM(VT_ARRAY.0 | elem_vt.0 | VT_BYREF.0),
                    VARIANT_0_0_0 {
                        pparray: &raw mut *ptr_slot,
                    },
                );
                Ok(Self::InByRefArray {
                    _array: array,
                    _ptr_slot: ptr_slot,
                    variant,
                })
            }
            InvokeArg::OutScalar(ScalarOutKind::I32) => Ok(Self::out_i32(0)),
            InvokeArg::OutScalar(ScalarOutKind::F64) => Ok(Self::out_f64(0.0)),
            InvokeArg::OutScalar(ScalarOutKind::Bool) => Ok(Self::out_bool(false)),
            InvokeArg::OutScalar(ScalarOutKind::String) => Ok(Self::out_string(BSTR::new())),
            InvokeArg::InOutScalar(val) => match val {
                ComValue::I32(v) => Ok(Self::out_i32(*v)),
                ComValue::F64(v) => Ok(Self::out_f64(*v)),
                ComValue::Bool(b) => Ok(Self::out_bool(*b)),
                ComValue::String(s) => Ok(Self::out_string(BSTR::from(s.as_str()))),
                other => Err(Error::InvalidArgument {
                    parameter: "args",
                    reason: format!(
                        "unsupported InOutScalar `ComValue` type `{}`",
                        other.kind_name()
                    ),
                }),
            },
            InvokeArg::OutVariant => {
                let mut storage = Box::new(OwnedVariant::empty());
                let variant = byref_variant(
                    VARENUM(VT_VARIANT.0 | VT_BYREF.0),
                    VARIANT_0_0_0 {
                        pvarVal: storage.as_mut_ptr(),
                    },
                );
                Ok(Self::OutVariant { storage, variant })
            }
            InvokeArg::OutArray { kind, len } => {
                let elem_vt = match kind {
                    ArrayOutKind::I32 => VT_I4,
                    ArrayOutKind::F64 => VT_R8,
                    ArrayOutKind::String => VT_BSTR,
                };
                let original = OwnedSafeArray::create_vector(elem_vt, *len, "OutArray")?;
                let mut ptr_slot = Box::new(original.ptr.as_ptr());
                let variant = byref_variant(
                    VARENUM(VT_ARRAY.0 | elem_vt.0 | VT_BYREF.0),
                    VARIANT_0_0_0 {
                        pparray: &raw mut *ptr_slot,
                    },
                );
                Ok(Self::OutArray {
                    kind: *kind,
                    original,
                    ptr_slot,
                    variant,
                })
            }
            InvokeArg::OutArray2D { kind, rows, cols } => {
                if *kind != ArrayOutKind::F64 {
                    return Err(Error::InvalidArgument {
                        parameter: "kind",
                        reason: "OutArray2D currently supports ArrayOutKind::F64 only".to_string(),
                    });
                }
                let original = OwnedSafeArray::create_2d(VT_R8, *rows, *cols, "OutArray2D")?;
                let mut ptr_slot = Box::new(original.ptr.as_ptr());
                let variant = byref_variant(
                    VARENUM(VT_ARRAY.0 | VT_R8.0 | VT_BYREF.0),
                    VARIANT_0_0_0 {
                        pparray: &raw mut *ptr_slot,
                    },
                );
                Ok(Self::OutArray2D {
                    kind: *kind,
                    original,
                    ptr_slot,
                    variant,
                })
            }
        }
    }

    pub(crate) fn raw_variant(&self) -> VARIANT {
        match self {
            Self::In(owned) => owned.as_raw().clone(),
            Self::InByRefArray { variant, .. }
            | Self::OutI32 { variant, .. }
            | Self::OutF64 { variant, .. }
            | Self::OutBool { variant, .. }
            | Self::OutString { variant, .. }
            | Self::OutVariant { variant, .. }
            | Self::OutArray { variant, .. }
            | Self::OutArray2D { variant, .. } => variant.clone(),
        }
    }

    pub(crate) fn into_out_value(
        self,
        apartment: &Rc<StaApartment>,
        operation: &'static str,
    ) -> Result<Option<ComValue>> {
        match self {
            Self::In(_) | Self::InByRefArray { .. } => Ok(None),
            Self::OutI32 { storage, .. } => Ok(Some(ComValue::I32(*storage))),
            Self::OutF64 { storage, .. } => Ok(Some(ComValue::F64(*storage))),
            Self::OutBool { storage, .. } => Ok(Some(ComValue::Bool(*storage != VARIANT_FALSE))),
            Self::OutString { storage, .. } => Ok(Some(ComValue::String(storage.to_string()))),
            Self::OutVariant { storage, .. } => {
                variant_to_com_value(storage.as_raw(), apartment, operation).map(Some)
            }
            Self::OutArray {
                kind,
                original,
                ptr_slot,
                ..
            } => {
                let current_ptr = *ptr_slot;
                if current_ptr.is_null() {
                    return Ok(Some(empty_array_for_kind(kind)));
                }
                // SAFETY: `current_ptr` is a valid non-null 1D `SAFEARRAY` owned by `original`
                // (if unchanged) or returned by COM (if replaced).
                let value = unsafe { read_safearray_with_kind(current_ptr, kind, operation) };
                if current_ptr != original.ptr.as_ptr() {
                    // COM replaced `*pparray`; destroy the new array we received after reading it.
                    // SAFETY: `current_ptr` is non-null and distinct from `original.ptr`.
                    unsafe {
                        let _ = SafeArrayDestroy(current_ptr);
                    }
                }
                value.map(Some)
            }
            Self::OutArray2D {
                kind,
                original,
                ptr_slot,
                ..
            } => {
                let _ = kind;
                let current_ptr = *ptr_slot;
                if current_ptr.is_null() {
                    return Ok(Some(ComValue::F64Array2D {
                        rows: 0,
                        cols: 0,
                        data: Vec::new(),
                    }));
                }
                // SAFETY: `current_ptr` is a valid non-null 2D `VT_R8` `SAFEARRAY` owned by
                // `original` (if unchanged) or returned by COM (if replaced).
                let value = unsafe { read_safearray_2d_f64(current_ptr, operation) };
                if current_ptr != original.ptr.as_ptr() {
                    // SAFETY: `current_ptr` is non-null and distinct from `original.ptr`.
                    unsafe {
                        let _ = SafeArrayDestroy(current_ptr);
                    }
                }
                value.map(Some)
            }
        }
    }
}

fn empty_array_for_kind(kind: ArrayOutKind) -> ComValue {
    match kind {
        ArrayOutKind::I32 => ComValue::I32Array(Vec::new()),
        ArrayOutKind::F64 => ComValue::F64Array(Vec::new()),
        ArrayOutKind::String => ComValue::StringArray(Vec::new()),
    }
}

fn byref_variant(vt: VARENUM, payload: VARIANT_0_0_0) -> VARIANT {
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: ManuallyDrop::new(VARIANT_0_0 {
                vt,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: payload,
            }),
        },
    }
}

fn com_value_to_owned_variant(val: &ComValue) -> Result<OwnedVariant> {
    match val {
        ComValue::Empty => Ok(OwnedVariant::empty()),
        ComValue::Bool(b) => Ok(OwnedVariant::from_parts(
            VT_BOOL,
            VARIANT_0_0_0 {
                boolVal: if *b { VARIANT_TRUE } else { VARIANT_FALSE },
            },
        )),
        ComValue::I32(n) => Ok(OwnedVariant::from_parts(VT_I4, VARIANT_0_0_0 { lVal: *n })),
        ComValue::I64(n) => Ok(OwnedVariant::from_parts(VT_I8, VARIANT_0_0_0 { llVal: *n })),
        ComValue::F64(f) => Ok(OwnedVariant::from_parts(
            VT_R8,
            VARIANT_0_0_0 { dblVal: *f },
        )),
        ComValue::String(s) => {
            let bstr = BSTR::from(s.as_str());
            Ok(OwnedVariant::from_parts(
                VT_BSTR,
                VARIANT_0_0_0 {
                    bstrVal: ManuallyDrop::new(bstr),
                },
            ))
        }
        ComValue::I32Array(_) | ComValue::F64Array(_) | ComValue::StringArray(_) => {
            let (elem_vt, array) = com_value_to_owned_safearray(val)?;
            Ok(OwnedVariant::from_parts(
                VARENUM(VT_ARRAY.0 | elem_vt.0),
                VARIANT_0_0_0 {
                    parray: array.into_raw(),
                },
            ))
        }
        ComValue::Object(obj) => {
            let win_obj = obj
                .as_any()
                .and_then(|any| any.downcast_ref::<WindowsComObject>())
                .ok_or_else(|| Error::InvalidArgument {
                    parameter: "args",
                    reason: "ComValue::Object is not a WindowsComObject".to_string(),
                })?;
            let disp = win_obj.raw_dispatch().clone();
            Ok(OwnedVariant::from_parts(
                VT_DISPATCH,
                VARIANT_0_0_0 {
                    pdispVal: ManuallyDrop::new(Some(disp)),
                },
            ))
        }
        ComValue::F64Array2D { .. } | ComValue::VariantArray(_) => Err(Error::InvalidArgument {
            parameter: "args",
            reason: format!("unsupported `[in]` argument type `{}`", val.kind_name()),
        }),
    }
}

fn com_value_to_owned_safearray(val: &ComValue) -> Result<(VARENUM, OwnedSafeArray)> {
    match val {
        ComValue::I32Array(items) => {
            let arr = build_owned_safearray(VT_I4, items.len(), |raw_data| {
                // SAFETY: `raw_data` points to `items.len()` contiguous `i32` slots while locked.
                let slice =
                    unsafe { std::slice::from_raw_parts_mut(raw_data.cast::<i32>(), items.len()) };
                slice.copy_from_slice(items);
            })?;
            Ok((VT_I4, arr))
        }
        ComValue::F64Array(items) => {
            let arr = build_owned_safearray(VT_R8, items.len(), |raw_data| {
                // SAFETY: `raw_data` points to `items.len()` contiguous `f64` slots while locked.
                let slice =
                    unsafe { std::slice::from_raw_parts_mut(raw_data.cast::<f64>(), items.len()) };
                slice.copy_from_slice(items);
            })?;
            Ok((VT_R8, arr))
        }
        ComValue::StringArray(items) => {
            let arr = build_owned_safearray(VT_BSTR, items.len(), |raw_data| {
                // SAFETY: `raw_data` points to `items.len()` contiguous `BSTR` (`*const u16`) slots.
                // `into_raw()` transfers ownership of each `BSTR` to the `SAFEARRAY` (`SysFreeString` on destroy).
                let slice = unsafe {
                    std::slice::from_raw_parts_mut(raw_data.cast::<*const u16>(), items.len())
                };
                for (slot, text) in slice.iter_mut().zip(items.iter()) {
                    *slot = BSTR::from(text.as_str()).into_raw();
                }
            })?;
            Ok((VT_BSTR, arr))
        }
        other => Err(Error::InvalidArgument {
            parameter: "args",
            reason: format!(
                "expected array `ComValue` for `SAFEARRAY`, got `{}`",
                other.kind_name()
            ),
        }),
    }
}

fn build_owned_safearray<F>(elem_vt: VARENUM, len: usize, fill: F) -> Result<OwnedSafeArray>
where
    F: FnOnce(*mut c_void),
{
    let array = OwnedSafeArray::create_vector(elem_vt, len, "build_owned_safearray")?;
    if len > 0 {
        let mut raw_data: *mut c_void = ptr::null_mut();
        // SAFETY: `array.ptr` is a valid non-empty 1D `SAFEARRAY`.
        unsafe { SafeArrayAccessData(array.ptr.as_ptr(), &raw mut raw_data) }.map_err(|err| {
            Error::Com {
                operation: "SafeArrayAccessData",
                hresult: err.code().0,
                message: err.message(),
            }
        })?;
        fill(raw_data);
        // SAFETY: Balances `SafeArrayAccessData` on `array.ptr`.
        unsafe { SafeArrayUnaccessData(array.ptr.as_ptr()) }.map_err(|err| Error::Com {
            operation: "SafeArrayUnaccessData",
            hresult: err.code().0,
            message: err.message(),
        })?;
    }
    Ok(array)
}

/// Converts a COM `VARIANT` result into an OS-independent [`ComValue`].
pub(crate) fn variant_to_com_value(
    variant: &VARIANT,
    apartment: &Rc<StaApartment>,
    operation: &'static str,
) -> Result<ComValue> {
    // SAFETY: Reading `variant.Anonymous.Anonymous` is valid for any initialized `VARIANT`.
    let inner = unsafe { &*variant.Anonymous.Anonymous };
    let vt = inner.vt;

    if vt == VT_EMPTY || vt == VT_NULL {
        return Ok(ComValue::Empty);
    }

    if (vt.0 & VT_ARRAY.0) != 0 {
        let base_vt = VARENUM(vt.0 & !VT_ARRAY.0 & !VT_BYREF.0);
        // SAFETY: `vt` includes `VT_ARRAY`, so `parray` or `pparray` is the active union arm.
        let psa = unsafe {
            if (vt.0 & VT_BYREF.0) != 0 {
                let p = inner.Anonymous.pparray;
                if p.is_null() { ptr::null_mut() } else { *p }
            } else {
                inner.Anonymous.parray
            }
        };
        if psa.is_null() {
            // SAFETY: `psa` is a valid non-null `SAFEARRAY` pointer.
            let dims = unsafe { SafeArrayGetDim(psa) };
            if dims == 2 && base_vt == VT_R8 {
                // SAFETY: `psa` is verified 2D `VT_R8` `SAFEARRAY`.
                return unsafe { read_safearray_2d_f64(psa, operation) };
            }
            return match base_vt {
                x if x == VT_I4 || x == VT_I2 => Ok(ComValue::I32Array(Vec::new())),
                x if x == VT_R8 || x == VT_R4 => Ok(ComValue::F64Array(Vec::new())),
                x if x == VT_BSTR => Ok(ComValue::StringArray(Vec::new())),
                x if x == VT_VARIANT => Ok(ComValue::VariantArray(Vec::new())),
                _ => Err(Error::TypeMismatch {
                    operation,
                    expected: "supported SAFEARRAY element type",
                    actual: format!("VT_ARRAY({})", base_vt.0),
                }),
            };
        }
        // SAFETY: `psa` is a valid non-null `SAFEARRAY` pointer.
        let dims = unsafe { SafeArrayGetDim(psa) };
        if dims == 2 && base_vt == VT_R8 {
            // SAFETY: `psa` is verified 2D `VT_R8` `SAFEARRAY`.
            return unsafe { read_safearray_2d_f64(psa, operation) };
        }
        return match base_vt {
            x if x == VT_I4 => unsafe {
                read_safearray_with_kind(psa, ArrayOutKind::I32, operation)
            },
            x if x == VT_R8 => unsafe {
                read_safearray_with_kind(psa, ArrayOutKind::F64, operation)
            },
            x if x == VT_BSTR => unsafe {
                read_safearray_with_kind(psa, ArrayOutKind::String, operation)
            },
            x if x == VT_VARIANT => unsafe { read_variant_safearray(psa, apartment, operation) },
            _ => Err(Error::TypeMismatch {
                operation,
                expected: "VT_I4, VT_R8, VT_BSTR, or VT_VARIANT SAFEARRAY",
                actual: format!("VT_ARRAY({})", base_vt.0),
            }),
        };
    }

    if vt == VT_VARIANT || vt == VARENUM(VT_VARIANT.0 | VT_BYREF.0) {
        // SAFETY: `vt` is `VT_VARIANT | VT_BYREF`, so `pvarVal` points to a valid `VARIANT`.
        let nested = unsafe { inner.Anonymous.pvarVal };
        if nested.is_null() {
            return Ok(ComValue::Empty);
        }
        // SAFETY: Non-null `pvarVal` points to an initialized nested `VARIANT`.
        return variant_to_com_value(unsafe { &*nested }, apartment, operation);
    }

    // SAFETY: Each branch reads the union field matching the verified `vt` tag.
    unsafe {
        match vt {
            x if x == VT_BOOL => Ok(ComValue::Bool(inner.Anonymous.boolVal != VARIANT_FALSE)),
            x if x == VT_I1 => Ok(ComValue::I32(i32::from(inner.Anonymous.cVal))),
            x if x == VT_UI1 => Ok(ComValue::I32(i32::from(inner.Anonymous.bVal))),
            x if x == VT_I2 => Ok(ComValue::I32(i32::from(inner.Anonymous.iVal))),
            x if x == VT_UI2 => Ok(ComValue::I32(i32::from(inner.Anonymous.uiVal))),
            x if x == VT_I4 => Ok(ComValue::I32(inner.Anonymous.lVal)),
            x if x == VT_INT => Ok(ComValue::I32(inner.Anonymous.intVal)),
            x if x == VT_UI4 => Ok(u32_to_com_int(inner.Anonymous.ulVal)),
            x if x == VT_UINT => Ok(u32_to_com_int(inner.Anonymous.uintVal)),
            x if x == VT_I8 => Ok(ComValue::I64(inner.Anonymous.llVal)),
            x if x == VT_UI8 => i64::try_from(inner.Anonymous.ullVal)
                .map(ComValue::I64)
                .map_err(|_| Error::TypeMismatch {
                    operation,
                    expected: "i64-compatible VT_UI8",
                    actual: inner.Anonymous.ullVal.to_string(),
                }),
            x if x == VT_R8 => Ok(ComValue::F64(inner.Anonymous.dblVal)),
            x if x == VT_R4 => Ok(ComValue::F64(f64::from(inner.Anonymous.fltVal))),
            x if x == VT_BSTR => Ok(ComValue::String(inner.Anonymous.bstrVal.to_string())),
            x if x == VT_DISPATCH => {
                let disp: Option<IDispatch> = (*inner.Anonymous.pdispVal).clone();
                match disp {
                    Some(obj) => Ok(ComValue::Object(WindowsComObject::new(
                        obj,
                        Rc::clone(apartment),
                    ))),
                    None => Ok(ComValue::Empty),
                }
            }
            other => Err(Error::TypeMismatch {
                operation,
                expected: "supported COM VARIANT type",
                actual: format!("VARENUM({})", other.0),
            }),
        }
    }
}

fn u32_to_com_int(value: u32) -> ComValue {
    i32::try_from(value).map_or_else(|_| ComValue::I64(i64::from(value)), ComValue::I32)
}

/// Locks a 1D `SAFEARRAY` and decodes `len` elements via `decode`.
///
/// # Safety
/// `psa` must point to a valid 1D `SAFEARRAY`.
unsafe fn with_locked_safearray<F>(
    psa: *const SAFEARRAY,
    empty: ComValue,
    operation: &'static str,
    decode: F,
) -> Result<ComValue>
where
    F: FnOnce(*const c_void, usize) -> Result<ComValue>,
{
    // SAFETY: Caller guarantees `psa` is a valid `SAFEARRAY` pointer.
    let lbound = unsafe { SafeArrayGetLBound(psa, 1) }.map_err(|err| Error::Com {
        operation,
        hresult: err.code().0,
        message: err.message(),
    })?;
    // SAFETY: Caller guarantees `psa` is a valid `SAFEARRAY` pointer.
    let ubound = unsafe { SafeArrayGetUBound(psa, 1) }.map_err(|err| Error::Com {
        operation,
        hresult: err.code().0,
        message: err.message(),
    })?;

    if ubound < lbound {
        return Ok(empty);
    }

    let len_i64 = i64::from(ubound) - i64::from(lbound) + 1;
    let len = usize::try_from(len_i64).map_err(|_| Error::TypeMismatch {
        operation,
        expected: "non-negative SAFEARRAY length",
        actual: len_i64.to_string(),
    })?;

    if len == 0 {
        return Ok(empty);
    }

    let mut raw_data: *mut c_void = ptr::null_mut();
    // SAFETY: `psa` is valid and non-empty; `SafeArrayAccessData` locks the array data buffer.
    unsafe { SafeArrayAccessData(psa, &raw mut raw_data) }.map_err(|err| Error::Com {
        operation,
        hresult: err.code().0,
        message: err.message(),
    })?;

    let result = decode(raw_data, len);

    // SAFETY: Always balance `SafeArrayAccessData` with `SafeArrayUnaccessData`.
    let unaccess = unsafe { SafeArrayUnaccessData(psa) };
    if let Err(err) = unaccess {
        return Err(Error::Com {
            operation,
            hresult: err.code().0,
            message: err.message(),
        });
    }

    result
}

/// Reads elements from a 1D `SAFEARRAY` of `VARIANT`s (`VT_ARRAY | VT_VARIANT`).
///
/// # Safety
/// `psa` must point to a valid 1D `SAFEARRAY` whose elements are `VARIANT`.
unsafe fn read_variant_safearray(
    psa: *const SAFEARRAY,
    apartment: &Rc<StaApartment>,
    operation: &'static str,
) -> Result<ComValue> {
    // SAFETY: Caller guarantees `psa` is a valid 1D `VARIANT` `SAFEARRAY`.
    unsafe {
        with_locked_safearray(
            psa,
            ComValue::VariantArray(Vec::new()),
            operation,
            |raw_data, len| {
                // SAFETY: Buffer contains `len` contiguous `VARIANT` elements while locked.
                let slice = std::slice::from_raw_parts(raw_data.cast::<VARIANT>(), len);
                let mut values = Vec::with_capacity(len);
                for elem in slice {
                    values.push(variant_to_com_value(elem, apartment, operation)?);
                }
                Ok(ComValue::VariantArray(values))
            },
        )
    }
}

/// Reads elements from a 1D `SAFEARRAY`.
///
/// # Safety
/// `psa` must point to a valid 1D `SAFEARRAY` whose element type matches `kind`.
unsafe fn read_safearray_with_kind(
    psa: *const SAFEARRAY,
    kind: ArrayOutKind,
    operation: &'static str,
) -> Result<ComValue> {
    // SAFETY: Caller guarantees `psa` is a valid 1D `SAFEARRAY` matching `kind`.
    unsafe {
        with_locked_safearray(
            psa,
            empty_array_for_kind(kind),
            operation,
            |raw_data, len| match kind {
                ArrayOutKind::I32 => {
                    // SAFETY: Buffer contains `len` contiguous `i32` elements while locked.
                    let slice = std::slice::from_raw_parts(raw_data.cast::<i32>(), len);
                    Ok(ComValue::I32Array(slice.to_vec()))
                }
                ArrayOutKind::F64 => {
                    // SAFETY: Buffer contains `len` contiguous `f64` elements while locked.
                    let slice = std::slice::from_raw_parts(raw_data.cast::<f64>(), len);
                    Ok(ComValue::F64Array(slice.to_vec()))
                }
                ArrayOutKind::String => {
                    // SAFETY: Buffer contains `len` contiguous `BSTR` slots while locked.
                    let slice = std::slice::from_raw_parts(raw_data.cast::<BSTR>(), len);
                    Ok(ComValue::StringArray(
                        slice.iter().map(ToString::to_string).collect(),
                    ))
                }
            },
        )
    }
}

unsafe fn safearray_dim_bounds(
    psa: *const SAFEARRAY,
    dim: u32,
    operation: &'static str,
) -> Result<(i32, i32)> {
    // SAFETY: Caller guarantees `psa` is a valid `SAFEARRAY` pointer with at least `dim` dimensions.
    let start = unsafe { SafeArrayGetLBound(psa, dim) }.map_err(|err| Error::Com {
        operation,
        hresult: err.code().0,
        message: err.message(),
    })?;
    // SAFETY: Caller guarantees `psa` is a valid `SAFEARRAY` pointer with at least `dim` dimensions.
    let end = unsafe { SafeArrayGetUBound(psa, dim) }.map_err(|err| Error::Com {
        operation,
        hresult: err.code().0,
        message: err.message(),
    })?;
    Ok((start, end))
}

/// Reads a 2D `VT_R8` `SAFEARRAY` into row-major [`ComValue::F64Array2D`].
///
/// # Safety
/// `psa` must point to a valid 2D `SAFEARRAY` whose elements are `f64` (`VT_R8`).
unsafe fn read_safearray_2d_f64(
    psa: *const SAFEARRAY,
    operation: &'static str,
) -> Result<ComValue> {
    // SAFETY: Caller guarantees `psa` is a valid `SAFEARRAY` pointer.
    let dims = unsafe { SafeArrayGetDim(psa) };
    if dims != 2 {
        return Err(Error::TypeMismatch {
            operation,
            expected: "2D SAFEARRAY",
            actual: format!("{dims}D SAFEARRAY"),
        });
    }
    // SAFETY: `psa` is verified 2D `SAFEARRAY`.
    let (row_start, row_end) = unsafe { safearray_dim_bounds(psa, 1, operation) }?;
    // SAFETY: `psa` is verified 2D `SAFEARRAY`.
    let (col_start, col_end) = unsafe { safearray_dim_bounds(psa, 2, operation) }?;

    if row_end < row_start || col_end < col_start {
        return Ok(ComValue::F64Array2D {
            rows: 0,
            cols: 0,
            data: Vec::new(),
        });
    }

    let rows_i64 = i64::from(row_end) - i64::from(row_start) + 1;
    let cols_i64 = i64::from(col_end) - i64::from(col_start) + 1;
    let rows = usize::try_from(rows_i64).map_err(|_| Error::TypeMismatch {
        operation,
        expected: "non-negative row count",
        actual: rows_i64.to_string(),
    })?;
    let cols = usize::try_from(cols_i64).map_err(|_| Error::TypeMismatch {
        operation,
        expected: "non-negative column count",
        actual: cols_i64.to_string(),
    })?;

    let mut data = Vec::with_capacity(rows * cols);
    for row in row_start..=row_end {
        for col in col_start..=col_end {
            let indices = [row, col];
            let mut value = 0.0_f64;
            // SAFETY: `[row, col]` is within the verified bounds of `psa` and `value` matches `VT_R8`.
            unsafe {
                SafeArrayGetElement(psa, indices.as_ptr(), (&raw mut value).cast::<c_void>())
            }
            .map_err(|err| Error::Com {
                operation,
                hresult: err.code().0,
                message: err.message(),
            })?;
            data.push(value);
        }
    }

    Ok(ComValue::F64Array2D { rows, cols, data })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_in_variants() -> Result<()> {
        let apt = Rc::new(StaApartment::init()?);

        let int_var = com_value_to_owned_variant(&ComValue::I32(42))?;
        assert_eq!(
            variant_to_com_value(int_var.as_raw(), &apt, "test")?.as_i32("test")?,
            42
        );

        let float_var = com_value_to_owned_variant(&ComValue::F64(3.25))?;
        let out_f64 = variant_to_com_value(float_var.as_raw(), &apt, "test")?.as_f64("test")?;
        assert!((out_f64 - 3.25).abs() < f64::EPSILON);

        let str_var = com_value_to_owned_variant(&ComValue::String("hello staad".to_string()))?;
        assert_eq!(
            variant_to_com_value(str_var.as_raw(), &apt, "test")?.into_string("test")?,
            "hello staad"
        );

        let vt_int = OwnedVariant::from_parts(VT_INT, VARIANT_0_0_0 { intVal: 7 });
        assert_eq!(
            variant_to_com_value(vt_int.as_raw(), &apt, "test")?.as_i32("test")?,
            7
        );

        let i64_var = com_value_to_owned_variant(&ComValue::I64(0x1_0000_0042))?;
        assert_eq!(
            variant_to_com_value(i64_var.as_raw(), &apt, "test")?.as_i64("test")?,
            0x1_0000_0042
        );

        let vt_ui4 = OwnedVariant::from_parts(VT_UI4, VARIANT_0_0_0 { ulVal: u32::MAX });
        assert_eq!(
            variant_to_com_value(vt_ui4.as_raw(), &apt, "test")?.as_i64("test")?,
            i64::from(u32::MAX)
        );
        Ok(())
    }

    #[test]
    fn roundtrip_in_safearrays() -> Result<()> {
        let apt = Rc::new(StaApartment::init()?);

        let i32_list = com_value_to_owned_variant(&ComValue::I32Array(vec![3, 6, 9]))?;
        assert_eq!(
            variant_to_com_value(i32_list.as_raw(), &apt, "test")?.into_i32_array("test")?,
            vec![3, 6, 9]
        );

        let f64_list = com_value_to_owned_variant(&ComValue::F64Array(vec![1.25, -2.5]))?;
        let out_floats =
            variant_to_com_value(f64_list.as_raw(), &apt, "test")?.into_f64_array("test")?;
        assert_eq!(out_floats, vec![1.25, -2.5]);

        let text_list = com_value_to_owned_variant(&ComValue::StringArray(vec![
            "DL".to_string(),
            "LL".to_string(),
        ]))?;
        assert!(matches!(
            variant_to_com_value(text_list.as_raw(), &apt, "test")?,
            ComValue::StringArray(v) if v == ["DL", "LL"]
        ));

        let empty_list = com_value_to_owned_variant(&ComValue::I32Array(Vec::new()))?;
        assert_eq!(
            variant_to_com_value(empty_list.as_raw(), &apt, "test")?.into_i32_array("test")?,
            Vec::<i32>::new()
        );
        Ok(())
    }

    #[test]
    fn out_array_handles_empty_and_populated_safearrays() -> Result<()> {
        let apt = Rc::new(StaApartment::init()?);
        let empty = PreparedArg::from_invoke_arg(&InvokeArg::OutArray {
            kind: ArrayOutKind::I32,
            len: 0,
        })?;
        let empty_val = empty.into_out_value(&apt, "test_empty")?;
        assert!(matches!(empty_val, Some(ComValue::I32Array(v)) if v.is_empty()));

        let populated = PreparedArg::from_invoke_arg(&InvokeArg::OutArray {
            kind: ArrayOutKind::I32,
            len: 3,
        })?;
        if let PreparedArg::OutArray { ptr_slot, .. } = &populated {
            let mut raw_data: *mut c_void = ptr::null_mut();
            // SAFETY: `**ptr_slot` is a valid 3-element `VT_I4` SAFEARRAY created by `from_invoke_arg`.
            unsafe { SafeArrayAccessData(**ptr_slot, &raw mut raw_data) }.map_err(|err| {
                Error::Com {
                    operation: "SafeArrayAccessData",
                    hresult: err.code().0,
                    message: err.message(),
                }
            })?;
            // SAFETY: `raw_data` points to 3 contiguous `i32` slots while accessed.
            unsafe {
                let slice = std::slice::from_raw_parts_mut(raw_data.cast::<i32>(), 3);
                slice.copy_from_slice(&[10, 20, 30]);
                let _ = SafeArrayUnaccessData(**ptr_slot);
            }
        }
        let val = populated.into_out_value(&apt, "test_populated")?;
        assert!(matches!(val, Some(ComValue::I32Array(v)) if v == [10, 20, 30]));

        let mut out_var = PreparedArg::from_invoke_arg(&InvokeArg::OutVariant)?;
        if let PreparedArg::OutVariant { storage, .. } = &mut out_var {
            **storage = com_value_to_owned_variant(&ComValue::F64Array(vec![0.0, 3.5, 7.0]))?;
        }
        let decoded_var = out_var.into_out_value(&apt, "test_out_variant")?;
        assert!(matches!(decoded_var, Some(ComValue::F64Array(v)) if v == [0.0, 3.5, 7.0]));

        let mut inout_i32 =
            PreparedArg::from_invoke_arg(&InvokeArg::InOutScalar(ComValue::I32(100)))?;
        if let PreparedArg::OutI32 { storage, .. } = &mut inout_i32 {
            assert_eq!(**storage, 100);
            **storage = 105;
        }
        let updated_i32 = inout_i32.into_out_value(&apt, "test_inout_i32")?;
        assert!(matches!(updated_i32, Some(ComValue::I32(105))));
        Ok(())
    }

    #[test]
    fn reads_variant_safearray() -> Result<()> {
        let apt = Rc::new(StaApartment::init()?);
        let arr = OwnedSafeArray::create_vector(VT_VARIANT, 2, "test_variant_safearray")?;
        let mut raw_data: *mut c_void = ptr::null_mut();
        // SAFETY: `arr.ptr` is a valid 2-element `VT_VARIANT` `SAFEARRAY`.
        unsafe { SafeArrayAccessData(arr.ptr.as_ptr(), &raw mut raw_data) }.map_err(|err| {
            Error::Com {
                operation: "SafeArrayAccessData",
                hresult: err.code().0,
                message: err.message(),
            }
        })?;

        let elem0 = com_value_to_owned_variant(&ComValue::String("FYLD".to_string()))?;
        let elem1 = com_value_to_owned_variant(&ComValue::F64(250.0))?;
        // SAFETY: `raw_data` holds 2 initialized `VARIANT` slots while locked; writing cloned
        // `VARIANT`s into slots moves ownership into `arr`, and `VariantClear` runs on drop.
        unsafe {
            let slice = std::slice::from_raw_parts_mut(raw_data.cast::<VARIANT>(), 2);
            slice[0] = elem0.as_raw().clone();
            slice[1] = elem1.as_raw().clone();
            let _ = SafeArrayUnaccessData(arr.ptr.as_ptr());
        }
        std::mem::forget(elem0);
        std::mem::forget(elem1);

        let wrapped = OwnedVariant::from_parts(
            VARENUM(VT_ARRAY.0 | VT_VARIANT.0),
            VARIANT_0_0_0 {
                parray: arr.into_raw(),
            },
        );
        let decoded = variant_to_com_value(wrapped.as_raw(), &apt, "test_variant_safearray")?;
        assert!(matches!(
            decoded,
            ComValue::VariantArray(items)
                if items.len() == 2
                    && matches!(&items[0], ComValue::String(s) if s == "FYLD")
                    && matches!(&items[1], ComValue::F64(f) if (*f - 250.0).abs() < f64::EPSILON)
        ));
        Ok(())
    }

    #[test]
    fn out_array_2d_handles_populated_safearrays() -> Result<()> {
        use windows::Win32::System::Ole::SafeArrayPutElement;

        let apt = Rc::new(StaApartment::init()?);
        let arg = PreparedArg::from_invoke_arg(&InvokeArg::OutArray2D {
            kind: ArrayOutKind::F64,
            rows: 2,
            cols: 3,
        })?;
        if let PreparedArg::OutArray2D { ptr_slot, .. } = &arg {
            for r in 0..2_i32 {
                for c in 0..3_i32 {
                    let indices = [r, c];
                    let val = f64::from(r * 10 + c + 1);
                    // SAFETY: `**ptr_slot` is a valid 2x3 `VT_R8` `SAFEARRAY` created above.
                    unsafe {
                        SafeArrayPutElement(
                            **ptr_slot,
                            indices.as_ptr(),
                            (&raw const val).cast::<c_void>(),
                        )
                    }
                    .map_err(|err| Error::Com {
                        operation: "SafeArrayPutElement",
                        hresult: err.code().0,
                        message: err.message(),
                    })?;
                }
            }
        }
        let decoded = arg.into_out_value(&apt, "test_2d")?;
        assert!(matches!(
            decoded,
            Some(ComValue::F64Array2D { rows: 2, cols: 3, data })
                if data == [1.0, 2.0, 3.0, 11.0, 12.0, 13.0]
        ));
        Ok(())
    }
}
