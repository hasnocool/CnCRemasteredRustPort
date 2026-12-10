//! `BuildingClass` -- `REDALERT/BUILDING.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
use std::os::raw::c_char;
use cnc_support::libcshim::{cnc_atoi, cnc_strchr, cnc_strlen, cnc_strncpy};
pub use cnc_support::postfix;

mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::fx::*;
    include!("generated.rs");
}

pub use generated::*;
