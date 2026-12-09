#![allow(non_camel_case_types, non_snake_case, dead_code, clippy::all)]
use std::ffi::c_void;
pub use cnc_support::postfix;
mod generated {
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
