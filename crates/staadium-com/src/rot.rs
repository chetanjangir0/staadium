//! Running Object Table (ROT) and file-moniker connection to `STAAD.Pro`.

use std::collections::BTreeSet;
use std::rc::Rc;

use staadium_core::{ComObject, ComTransport, ComValue, Error, InvokeArg, Result};
use windows::Win32::Foundation::MK_E_UNAVAILABLE;
use windows::Win32::System::Com::{
    CLSCTX, CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, CLSIDFromProgID, CoCreateInstance,
    CoTaskMemFree, CreateBindCtx, GetRunningObjectTable, IBindCtx, IDispatch, IMoniker,
    IRunningObjectTable,
};
use windows::Win32::System::Ole::GetActiveObject;
use windows::core::{HSTRING, Interface, PCWSTR, PWSTR, w};

use crate::apartment::StaApartment;
use crate::dispatch::WindowsComObject;

struct OwnedCoTaskPwstr(PWSTR);

impl Drop for OwnedCoTaskPwstr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` was allocated by COM task allocator (`IMoniker::GetDisplayName`).
            unsafe {
                CoTaskMemFree(Some(self.0.0.cast()));
            }
        }
    }
}

fn open_rot_and_bind_ctx() -> Result<(IRunningObjectTable, IBindCtx)> {
    // SAFETY: `GetRunningObjectTable` takes reserved 0 and returns the thread-accessible ROT.
    let rot = unsafe { GetRunningObjectTable(0) }.map_err(|err| Error::Com {
        operation: "GetRunningObjectTable",
        hresult: err.code().0,
        message: err.message(),
    })?;
    // SAFETY: `CreateBindCtx` takes reserved 0 and allocates a valid bind context.
    let bind_ctx = unsafe { CreateBindCtx(0) }.map_err(|err| Error::Com {
        operation: "CreateBindCtx",
        hresult: err.code().0,
        message: err.message(),
    })?;
    Ok((rot, bind_ctx))
}

fn std_monikers(rot: &IRunningObjectTable, bind_ctx: &IBindCtx) -> Result<Vec<(String, IMoniker)>> {
    // SAFETY: `rot` is a valid `IRunningObjectTable` in the current apartment.
    let enumerator = unsafe { rot.EnumRunning() }.map_err(|err| Error::Com {
        operation: "IRunningObjectTable::EnumRunning",
        hresult: err.code().0,
        message: err.message(),
    })?;

    let mut found = Vec::new();
    loop {
        let mut slots: [Option<IMoniker>; 1] = [None];
        let mut fetched = 0_u32;
        // SAFETY: `slots` has capacity 1 and `fetched` is a valid stack `u32`.
        let hr = unsafe { enumerator.Next(&mut slots, Some(&raw mut fetched)) };
        if hr.is_err() || fetched == 0 {
            break;
        }
        let Some(moniker) = slots[0].take() else {
            break;
        };
        // SAFETY: `moniker` and `bind_ctx` are valid COM interfaces in this STA apartment.
        let Ok(raw_name) = (unsafe { moniker.GetDisplayName(bind_ctx, None) }) else {
            continue;
        };
        let guard = OwnedCoTaskPwstr(raw_name);
        if guard.0.is_null() {
            continue;
        }
        // SAFETY: `guard.0` is a non-null, null-terminated UTF-16 string returned by `GetDisplayName`.
        let Ok(name) = (unsafe { guard.0.to_string() }) else {
            continue;
        };
        let trimmed = name.trim();
        if trimmed.to_ascii_lowercase().ends_with(".std") {
            found.push((trimmed.to_string(), moniker));
        }
    }
    Ok(found)
}

fn normalize_std_key(path: &str) -> String {
    path.trim().replace('/', "\\").to_ascii_lowercase()
}

/// Instantiates a COM object implementing `IDispatch` in an existing STA `apartment`.
pub(crate) fn create_com_object_in_apartment(
    prog_id: &str,
    apartment: &Rc<StaApartment>,
    clsctx: CLSCTX,
) -> Result<Rc<dyn ComObject>> {
    let wide = HSTRING::from(prog_id);
    // SAFETY: `wide` is a null-terminated UTF-16 ProgID string for the duration of this call.
    let clsid = unsafe { CLSIDFromProgID(PCWSTR(wide.as_ptr())) }.map_err(|err| Error::Com {
        operation: "CLSIDFromProgID",
        hresult: err.code().0,
        message: format!("ProgID `{prog_id}` lookup failed: {}", err.message()),
    })?;

    // SAFETY: `clsid` is valid and `apartment` initialized STA COM on the calling thread.
    let dispatch: IDispatch =
        unsafe { CoCreateInstance(&raw const clsid, None, clsctx) }.map_err(|err| Error::Com {
            operation: "CoCreateInstance",
            hresult: err.code().0,
            message: format!("ProgID `{prog_id}` creation failed: {}", err.message()),
        })?;

    Ok(WindowsComObject::new(dispatch, Rc::clone(apartment)))
}

/// Windows COM transport connecting to `StaadPro.OpenSTAAD` via `IDispatch`.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsComTransport;

impl ComTransport for WindowsComTransport {
    fn connect_active(&self) -> Result<Rc<dyn ComObject>> {
        let apartment = Rc::new(StaApartment::init()?);

        // SAFETY: `w!("StaadPro.OpenSTAAD")` is a static null-terminated UTF-16 ProgID string.
        let clsid =
            unsafe { CLSIDFromProgID(w!("StaadPro.OpenSTAAD")) }.map_err(|err| Error::Com {
                operation: "CLSIDFromProgID",
                hresult: err.code().0,
                message: err.message(),
            })?;

        let mut punk = None;
        // SAFETY: `clsid` is a valid GUID and `punk` is an initialized stack `Option<IUnknown>`.
        let active_res = unsafe { GetActiveObject(&raw const clsid, None, &raw mut punk) };
        if let Err(err) = active_res {
            if err.code() == MK_E_UNAVAILABLE {
                return Err(Error::StaadNotRunning);
            }
            return Err(Error::Com {
                operation: "GetActiveObject",
                hresult: err.code().0,
                message: err.message(),
            });
        }

        let unknown = punk.ok_or(Error::StaadNotRunning)?;
        let dispatch: IDispatch = unknown.cast().map_err(|err| Error::Com {
            operation: "IUnknown::cast::<IDispatch>",
            hresult: err.code().0,
            message: err.message(),
        })?;

        Ok(WindowsComObject::new(dispatch, apartment))
    }

    fn open_file(&self, windows_path: &str) -> Result<Rc<dyn ComObject>> {
        let root = self.connect_active().or_else(|_| self.launch_new())?;
        root.invoke(
            "OpenSTAADFile",
            &[InvokeArg::In(ComValue::String(windows_path.to_string()))],
        )?;
        Ok(root)
    }

    fn launch_new(&self) -> Result<Rc<dyn ComObject>> {
        let apartment = Rc::new(StaApartment::init()?);
        create_com_object_in_apartment("StaadPro.OpenSTAAD", &apartment, CLSCTX_LOCAL_SERVER)
    }

    fn create_object(&self, prog_id: &str) -> Result<Rc<dyn ComObject>> {
        let apartment = Rc::new(StaApartment::init()?);
        create_com_object_in_apartment(
            prog_id,
            &apartment,
            CLSCTX(CLSCTX_INPROC_SERVER.0 | CLSCTX_LOCAL_SERVER.0),
        )
    }

    fn running_models(&self) -> Result<Vec<String>> {
        let _apartment = StaApartment::init()?;
        let (rot, bind_ctx) = open_rot_and_bind_ctx()?;
        let mut entries = std_monikers(&rot, &bind_ctx)?;
        entries.sort_by_key(|(name, _)| name.to_ascii_lowercase());
        let mut seen = BTreeSet::new();
        let mut models = Vec::new();
        for (name, _) in entries {
            let key = normalize_std_key(&name);
            if seen.insert(key) {
                models.push(name);
            }
        }
        Ok(models)
    }

    fn connect_model(&self, windows_path: &str) -> Result<Rc<dyn ComObject>> {
        let apartment = Rc::new(StaApartment::init()?);
        let (rot, bind_ctx) = open_rot_and_bind_ctx()?;
        let wanted = normalize_std_key(windows_path);
        for (name, moniker) in std_monikers(&rot, &bind_ctx)? {
            if normalize_std_key(&name) != wanted {
                continue;
            }
            // SAFETY: `rot` and `moniker` are valid COM interfaces in this STA apartment.
            let unknown = unsafe { rot.GetObject(&moniker) }.map_err(|err| Error::Com {
                operation: "IRunningObjectTable::GetObject",
                hresult: err.code().0,
                message: err.message(),
            })?;
            let dispatch: IDispatch = unknown.cast().map_err(|err| Error::Com {
                operation: "IUnknown::cast::<IDispatch>",
                hresult: err.code().0,
                message: err.message(),
            })?;
            return Ok(WindowsComObject::new(dispatch, apartment));
        }
        Err(Error::StaadNotRunning)
    }
}
