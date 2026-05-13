
//! Error types for vita2d-rs.

use std::ffi::NulError;

/// Errors that can occur when using the vita2d library.
#[derive(Debug)]
pub enum Vita2dError {
    /// vita2d_init or vita2d_fini returned a non-zero error code.
    InitFailed(i32),
    /// A texture could not be created (OOM or invalid parameters).
    TextureCreationFailed,
    /// A font could not be loaded.
    FontLoadFailed,
    /// A PGF font could not be loaded.
    PgfLoadFailed,
    /// A PVF font could not be loaded.
    PvfLoadFailed,
    /// The string passed to the FFI contained a null byte and could not be
    /// converted to a CString.
    NulError(NulError),
    /// A render target texture could not be created.
    RenderTargetCreationFailed,
}

impl std::fmt::Display for Vita2dError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Vita2dError::InitFailed(code) => {
                write!(f, "vita2d initialization failed with error code {code}")
            }
            Vita2dError::TextureCreationFailed => {
                write!(f, "failed to create texture")
            }
            Vita2dError::FontLoadFailed => {
                write!(f, "failed to load font")
            }
            Vita2dError::PgfLoadFailed => {
                write!(f, "failed to load PGF font")
            }
            Vita2dError::PvfLoadFailed => {
                write!(f, "failed to load PVF font")
            }
            Vita2dError::NulError(e) => {
                write!(f, "string contains null byte: {e}")
            }
            Vita2dError::RenderTargetCreationFailed => {
                write!(f, "failed to create render target texture")
            }
        }
    }
}

impl std::error::Error for Vita2dError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Vita2dError::NulError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<NulError> for Vita2dError {
    fn from(e: NulError) -> Self {
        Vita2dError::NulError(e)
    }
}