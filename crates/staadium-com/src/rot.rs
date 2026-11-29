//! Running Object Table (ROT) and file-moniker connection to `STAAD.Pro`.

use std::rc::Rc;

use staadium_core::{ComObject, ComTransport, Error, Result};
use windows::Win32::Foundation::MK_E_UNAVAILABLE;
use windows::Win32::System::Com::{CLSIDFromProgID, CoGetObject, IDispatch};
use windows::Win32::System::Ole::GetActiveObject;
use windows::core::{HSTRING, Interface, w};

use crate::apartment::StaApartment;
use crate::dispatch::WindowsComObject;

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
        let apartment = Rc::new(StaApartment::init()?);
        let wide_path = HSTRING::from(windows_path);

        // SAFETY: `wide_path` is a null-terminated UTF-16 string and `apartment` has initialized
        // STA COM on the current thread.
        let dispatch: IDispatch =
            unsafe { CoGetObject(&wide_path, None) }.map_err(|err| Error::Com {
                operation: "CoGetObject",
                hresult: err.code().0,
                message: err.message(),
            })?;

        Ok(WindowsComObject::new(dispatch, apartment))
    }
}
