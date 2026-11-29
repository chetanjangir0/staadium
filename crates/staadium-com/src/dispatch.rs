//! Windows `IDispatch` automation wrapper with per-object `DISPID` caching.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ptr;
use std::rc::Rc;

use staadium_core::{ComObject, Error, InvokeArg, InvokeResult, Result};
use windows::Win32::Foundation::DISP_E_EXCEPTION;
use windows::Win32::System::Com::{
    CLSCTX, CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, DISPATCH_FLAGS, DISPATCH_METHOD,
    DISPATCH_PROPERTYGET, DISPPARAMS, EXCEPINFO, IDispatch,
};
use windows::core::{GUID, HSTRING, PCWSTR};

use crate::apartment::StaApartment;
use crate::rot::create_com_object_in_apartment;
use crate::variant::{OwnedVariant, PreparedArg, variant_to_com_value};

const LOCALE_USER_DEFAULT: u32 = 0x0400;
static IID_NULL: GUID = GUID::zeroed();

/// Thread-pinned Windows `IDispatch` wrapper implementing [`ComObject`].
#[derive(Debug)]
pub(crate) struct WindowsComObject {
    dispatch: IDispatch,
    apartment: Rc<StaApartment>,
    dispid_cache: RefCell<HashMap<String, i32>>,
}

impl WindowsComObject {
    pub(crate) fn new(dispatch: IDispatch, apartment: Rc<StaApartment>) -> Rc<Self> {
        Rc::new(Self {
            dispatch,
            apartment,
            dispid_cache: RefCell::new(HashMap::new()),
        })
    }

    pub(crate) fn raw_dispatch(&self) -> &IDispatch {
        &self.dispatch
    }

    fn dispid(&self, name: &str) -> Result<i32> {
        if let Ok(cache) = self.dispid_cache.try_borrow()
            && let Some(&id) = cache.get(name)
        {
            return Ok(id);
        }

        let wide = HSTRING::from(name);
        let raw_name = PCWSTR(wide.as_ptr());
        let mut dispid = 0_i32;

        // SAFETY: `self.dispatch` is a valid STA `IDispatch` pointer; `raw_name` points to a
        // null-terminated UTF-16 string and `dispid` points to a valid stack `i32`.
        unsafe {
            self.dispatch.GetIDsOfNames(
                &raw const IID_NULL,
                &raw const raw_name,
                1,
                LOCALE_USER_DEFAULT,
                &raw mut dispid,
            )
        }
        .map_err(|err| Error::Com {
            operation: "IDispatch::GetIDsOfNames",
            hresult: err.code().0,
            message: format!("member `{name}` lookup failed: {}", err.message()),
        })?;

        if let Ok(mut cache) = self.dispid_cache.try_borrow_mut() {
            cache.insert(name.to_string(), dispid);
        }
        Ok(dispid)
    }

    fn invoke_raw(
        &self,
        name: &str,
        flags: DISPATCH_FLAGS,
        args: &[InvokeArg],
    ) -> Result<InvokeResult> {
        let dispid = self.dispid(name)?;
        let prepared: Vec<PreparedArg> = args
            .iter()
            .map(PreparedArg::from_invoke_arg)
            .collect::<Result<_>>()?;

        // `IDispatch::Invoke` expects positional arguments in reverse order.
        let mut raw_variants: Vec<_> = prepared
            .iter()
            .rev()
            .map(PreparedArg::raw_variant)
            .collect();

        let c_args = u32::try_from(raw_variants.len()).map_err(|_| Error::InvalidArgument {
            parameter: "args",
            reason: "argument count exceeds u32::MAX".to_string(),
        })?;

        let params = DISPPARAMS {
            rgvarg: if raw_variants.is_empty() {
                ptr::null_mut()
            } else {
                raw_variants.as_mut_ptr()
            },
            rgdispidNamedArgs: ptr::null_mut(),
            cArgs: c_args,
            cNamedArgs: 0,
        };

        let mut result_var = OwnedVariant::empty();
        let mut excep = EXCEPINFO::default();
        let mut arg_err = 0_u32;

        // SAFETY: `self.dispatch` is valid in this STA thread; `params.rgvarg` points to `c_args`
        // valid `VARIANT` values backed by `prepared`, and `result_var`/`excep`/`arg_err` are valid.
        let invoke_res = unsafe {
            self.dispatch.Invoke(
                dispid,
                &raw const IID_NULL,
                LOCALE_USER_DEFAULT,
                flags,
                &raw const params,
                Some(result_var.as_mut_ptr()),
                Some(&raw mut excep),
                Some(&raw mut arg_err),
            )
        };

        if let Err(err) = invoke_res {
            let hr = err.code();
            let detail = if hr == DISP_E_EXCEPTION {
                if let Some(fill) = excep.pfnDeferredFillIn {
                    // SAFETY: `pfnDeferredFillIn` is provided by the COM server to populate `excep`.
                    unsafe {
                        let _ = fill(&raw mut excep);
                    }
                }
                let desc = excep.bstrDescription.to_string();
                if desc.is_empty() {
                    format!(
                        "member `{name}` raised COM exception (scode {:#010x})",
                        excep.scode
                    )
                } else {
                    format!("member `{name}` raised exception: {desc}")
                }
            } else {
                format!("member `{name}` failed: {}", err.message())
            };
            return Err(Error::Com {
                operation: "IDispatch::Invoke",
                hresult: hr.0,
                message: detail,
            });
        }

        let return_value =
            variant_to_com_value(result_var.as_raw(), &self.apartment, "IDispatch::Invoke")?;

        let mut out_values = Vec::new();
        for item in prepared {
            if let Some(val) = item.into_out_value(&self.apartment, "IDispatch::Invoke")? {
                out_values.push(val);
            }
        }

        Ok(InvokeResult {
            return_value,
            out_values,
        })
    }
}

impl ComObject for WindowsComObject {
    fn get_property(&self, name: &str) -> Result<staadium_core::ComValue> {
        let res = self.invoke_raw(name, DISPATCH_PROPERTYGET, &[])?;
        Ok(res.return_value)
    }

    fn get_property_with_args(
        &self,
        name: &str,
        args: &[InvokeArg],
    ) -> Result<staadium_core::ComValue> {
        let res = self.invoke_raw(name, DISPATCH_PROPERTYGET, args)?;
        Ok(res.return_value)
    }

    fn invoke(&self, name: &str, args: &[InvokeArg]) -> Result<InvokeResult> {
        self.invoke_raw(name, DISPATCH_METHOD, args)
    }

    fn create_object(&self, prog_id: &str) -> Result<Rc<dyn ComObject>> {
        create_com_object_in_apartment(
            prog_id,
            &self.apartment,
            CLSCTX(CLSCTX_INPROC_SERVER.0 | CLSCTX_LOCAL_SERVER.0),
        )
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}
