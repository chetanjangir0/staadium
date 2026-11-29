//! COM Single-Threaded Apartment (STA) RAII lifecycle guard.

use staadium_core::{Error, Result};
use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};

/// RAII guard for COM apartment initialization on the current thread.
///
/// Calls `CoUninitialize` on drop only if this guard's `CoInitializeEx` call
/// succeeded (`S_OK` or `S_FALSE`).
#[derive(Debug)]
pub(crate) struct StaApartment {
    should_uninit: bool,
}

impl StaApartment {
    /// Initializes COM in STA mode for the current thread.
    pub(crate) fn init() -> Result<Self> {
        // SAFETY: `CoInitializeEx` with `None` reserved pointer and `COINIT_APARTMENTTHREADED`
        // initializes COM on the calling thread per Win32 documentation.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr == S_OK || hr == S_FALSE {
            Ok(Self {
                should_uninit: true,
            })
        } else if hr == RPC_E_CHANGED_MODE {
            // Caller already initialized COM on this thread with another apartment model;
            // do not call `CoUninitialize` for an initialization we did not acquire.
            Ok(Self {
                should_uninit: false,
            })
        } else {
            Err(Error::Com {
                operation: "CoInitializeEx",
                hresult: hr.0,
                message: windows::core::Error::from_hresult(hr).message(),
            })
        }
    }
}

impl Drop for StaApartment {
    fn drop(&mut self) {
        if self.should_uninit {
            // SAFETY: `should_uninit` is true only when `CoInitializeEx` on this same thread
            // returned `S_OK` or `S_FALSE`, balancing its COM initialization refcount.
            unsafe {
                CoUninitialize();
            }
        }
    }
}
