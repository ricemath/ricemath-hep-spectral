//! C boundary for the spectral recipes. See `docs/c-api.md` for the buffer contract.

mod boundary;
mod exports;
#[rustfmt::skip]
mod forms;
pub use boundary::Detail;
pub use exports::*;
pub use forms::*;
