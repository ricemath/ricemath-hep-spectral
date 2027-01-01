//! WebAssembly exports for the spectral recipes (f64 only, no wasm-bindgen).
//!
//! Every function returns a status: 0 for success, else the error kind (1 input, 2 length,
//! 3 overflow, 4 null pointer, 5 other). The last error is read with `error_kind`,
//! `error_name_ptr` and `error_reason_ptr`. Outputs go to buffers that the caller got from
//! `alloc`. The host gives two imports for the callback exports: `host_phi` and `host_f`.

mod abi;
mod exports;
mod forms;
pub use abi::{
    alloc, dealloc, error_kind, error_name_len, error_name_ptr, error_reason_len, error_reason_ptr,
};
pub use exports::*;
pub use forms::*;
