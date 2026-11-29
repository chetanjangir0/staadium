//! Safe, idiomatic Rust automation wrapper for `STAAD.Pro`'s `OpenSTAAD` COM API.

#![forbid(unsafe_code)]

pub use staadium_core::*;

/// Connects to an already-running `STAAD.Pro` instance via Windows COM.
///
/// Returns [`Error::UnsupportedPlatform`] on non-Windows targets.
pub fn connect() -> Result<Staadium> {
    #[cfg(windows)]
    {
        staadium_com::connect()
    }
    #[cfg(not(windows))]
    {
        Err(Error::UnsupportedPlatform)
    }
}

/// Connects to or opens a `.std` model file via Windows COM (`windows_path` must be a Windows path).
///
/// Returns [`Error::UnsupportedPlatform`] on non-Windows targets.
pub fn open_file(windows_path: &str) -> Result<Staadium> {
    #[cfg(windows)]
    {
        staadium_com::open_file(windows_path)
    }
    #[cfg(not(windows))]
    {
        let _ = windows_path;
        Err(Error::UnsupportedPlatform)
    }
}

/// Launches a fresh `STAAD.Pro` COM instance via `CoCreateInstance`.
///
/// Returns [`Error::UnsupportedPlatform`] on non-Windows targets.
pub fn launch_new() -> Result<Staadium> {
    #[cfg(windows)]
    {
        staadium_com::launch_new()
    }
    #[cfg(not(windows))]
    {
        Err(Error::UnsupportedPlatform)
    }
}
