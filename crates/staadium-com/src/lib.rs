//! Windows COM (`IDispatch`) transport backend for Staadium.
//!
//! All `unsafe` FFI and COM lifetime invariants are quarantined inside this crate.

#[cfg(windows)]
mod apartment;
#[cfg(windows)]
mod dispatch;
#[cfg(windows)]
mod rot;
#[cfg(windows)]
mod variant;

#[cfg(not(windows))]
use staadium_core::Error;
use staadium_core::{Result, Staadium};

#[cfg(windows)]
pub use rot::WindowsComTransport;

/// Connects to an already-running `STAAD.Pro` instance on Windows.
pub fn connect() -> Result<Staadium> {
    #[cfg(windows)]
    {
        Staadium::connect_with(&WindowsComTransport)
    }
    #[cfg(not(windows))]
    {
        Err(Error::UnsupportedPlatform)
    }
}

/// Opens or attaches to a `.std` file via Windows COM automation.
pub fn open_file(windows_path: &str) -> Result<Staadium> {
    #[cfg(windows)]
    {
        Staadium::open_file_with(&WindowsComTransport, windows_path)
    }
    #[cfg(not(windows))]
    {
        let _ = windows_path;
        Err(Error::UnsupportedPlatform)
    }
}

/// Launches a fresh `STAAD.Pro` COM server via `CoCreateInstance`.
pub fn launch_new() -> Result<Staadium> {
    #[cfg(windows)]
    {
        Staadium::launch_new_with(&WindowsComTransport)
    }
    #[cfg(not(windows))]
    {
        Err(Error::UnsupportedPlatform)
    }
}
