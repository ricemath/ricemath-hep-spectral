//! C boundary for the spectral recipes. See `docs/c-api.md` for the buffer contract.

mod boundary;
mod exports;
pub use boundary::Detail;
pub use exports::*;
