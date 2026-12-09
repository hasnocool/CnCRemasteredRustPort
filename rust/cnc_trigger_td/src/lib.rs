//! `TriggerClass` -- `TIBERIANDAWN/TRIGGER.CPP`, translated.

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

// ---------------------------------------------------------------------------
// Foreign collaborators the shipped unit calls but does not define. The C++
// side is `cpp/extracted/trigger_td/triggerstub.cpp`; these are the same
// recorders, field for field.
// ---------------------------------------------------------------------------

impl HouseClass {
    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        let value = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16);
        HouseHeap::Ptr(value, house as i32)
    }

    pub unsafe fn Flag_To_Win(this: *mut Self) -> bool {
        (*this).IsToWin = 1;
        true
    }

    pub unsafe fn Flag_To_Lose(this: *mut Self) -> bool {
        (*this).IsToLose = 1;
        true
    }

    pub unsafe fn Begin_Production(_this: *mut Self) {}
}

impl TeamTypeClass {
    pub unsafe fn Create_One_Of(_this: *const Self) -> *mut TeamClass {
        std::ptr::null_mut()
    }

    pub unsafe fn Destroy_All_Of(_this: *const Self) {}

    pub unsafe fn As_Pointer(_name: *const c_char) -> *mut TeamTypeClass {
        std::ptr::null_mut()
    }
}

impl TeamClass {
    pub unsafe fn Remove_2(this: *mut Self, _unit: *mut UnitClass) {
        (*this).Removed += 1;
    }

    pub unsafe fn Remove_3(this: *mut Self, _infantry: *mut InfantryClass) {
        (*this).Removed += 1;
    }
}

pub unsafe fn Cell_Coord_26(cell: i16) -> u32 {
    cell as u16 as u32
}

pub unsafe fn Do_Reinforcements_27(_team: *mut TeamTypeClass) -> bool {
    true
}

pub unsafe fn WWGetPrivateProfileString_29(
    _section: *const c_char,
    _entry: *const c_char,
    def: *const c_char,
    buffer: *mut c_char,
    size: i32,
    _file: *mut c_char,
) -> i32 {
    if size <= 0 {
        return 0;
    }
    if !def.is_null() {
        cnc_strncpy(buffer, def, size as usize);
        *buffer.offset(size as isize - 1) = 0;
        return cnc_strlen(buffer) as i32;
    }
    *buffer = 0;
    0
}

pub unsafe fn WWWritePrivateProfileString_33(
    _section: *const c_char,
    _entry: *const c_char,
    _value: *const c_char,
    _file: *mut c_char,
) -> bool {
    true
}

static mut STRTOK_STATE: *mut c_char = std::ptr::null_mut();

pub unsafe fn strtok_30(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    let mut current = if string.is_null() { STRTOK_STATE } else { string };
    if current.is_null() {
        return std::ptr::null_mut();
    }
    while *current != 0 && cnc_strchr(delimiters, *current as i32) != std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current == 0 {
        STRTOK_STATE = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let start = current;
    while *current != 0 && cnc_strchr(delimiters, *current as i32) == std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current != 0 {
        *current = 0;
        STRTOK_STATE = current.offset(1);
    } else {
        STRTOK_STATE = std::ptr::null_mut();
    }
    start
}

pub unsafe fn atol_31(text: *const c_char) -> i64 {
    cnc_atoi(text) as i64
}

/// Free functions the generated bodies call, re-exported into the module.
pub mod fx {
    pub use super::{
        atol_31, strtok_30, Cell_Coord_26, Do_Reinforcements_27,
        WWGetPrivateProfileString_29, WWWritePrivateProfileString_33,
    };
}
