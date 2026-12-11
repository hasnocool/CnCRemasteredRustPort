//! `RulesClass` from `REDALERT/RULES.CPP` / `RULES.H`.
//!
//! The Red Alert rules table: the default constructor's shipped initialiser
//! list, the typed INI readers (`Process` and its ten sections), the
//! `_Scale_To_256` helper and `Is_MCV_Deploy`.
//!
//! The unit includes `function.h` and `vortex.h`; the closure those umbrellas
//! supply is carried by `cpp/extracted/rules/rulesstub.h`/`.cpp`, translated
//! with the unit so the Rust and C++ halves of the differential harness run the
//! same closure. The typed INI getters read a deterministic synthetic table
//! (`Stub_INI_Set`); the type heaps, theme table, vortex setters, ground table
//! and free name lookups are recorders.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");

    // `fixed`'s comparison operators are dropped by cpp2rust; re-add them over
    // the same 32-bit `Raw` field the shipped operators compare, exactly as
    // `cnc_ccini` and `cnc_ini` do for their closures.
    impl std::clone::Clone for fixed {
        fn clone(&self) -> Self {
            unsafe { std::ptr::read(self) }
        }
    }
    impl std::marker::Copy for fixed {}

    impl std::cmp::PartialEq for fixed {
        fn eq(&self, other: &Self) -> bool {
            unsafe { (*self).Data.Raw == (*other).Data.Raw }
        }
    }
    impl std::cmp::Eq for fixed {}

    impl std::cmp::PartialOrd for fixed {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            unsafe { (*self).Data.Raw.partial_cmp(&(*other).Data.Raw) }
        }
    }
    impl std::cmp::Ord for fixed {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            unsafe { (*self).Data.Raw.cmp(&(*other).Data.Raw) }
        }
    }

    /// `strtok` (`STRTOK` from the C library), as the unit's comma splitter
    /// uses it: the first call passes the buffer, later calls pass null and
    /// continue on the same buffer.
    static mut STRTOK_SAVE: *mut std::ffi::c_char = std::ptr::null_mut();

    /// # Safety
    /// `s` must be a writable NUL-terminated buffer on the first call; `delim`
    /// must be NUL-terminated.
    pub unsafe fn strtok_90(
        s: *mut std::ffi::c_char,
        delim: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char {
        unsafe {
            let mut cursor = if s.is_null() { STRTOK_SAVE } else { s };
            if cursor.is_null() || delim.is_null() {
                return std::ptr::null_mut();
            }
            let delimiters = std::ffi::CStr::from_ptr(delim).to_bytes();
            let is_delim = |c: u8| delimiters.contains(&c);

            while *cursor != 0 && is_delim(*cursor as u8) {
                cursor = cursor.add(1);
            }
            if *cursor == 0 {
                STRTOK_SAVE = cursor;
                return std::ptr::null_mut();
            }
            let token = cursor;
            while *cursor != 0 && !is_delim(*cursor as u8) {
                cursor = cursor.add(1);
            }
            if *cursor == 0 {
                STRTOK_SAVE = cursor;
            } else {
                *cursor = 0;
                STRTOK_SAVE = cursor.add(1);
            }
            token
        }
    }

    /// `strpbrk`: the first byte of `s` that appears in `accept`.
    ///
    /// # Safety
    /// Both pointers must be NUL-terminated.
    pub unsafe fn cnc_strpbrk(
        s: *const std::ffi::c_char,
        accept: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char {
        unsafe {
            if s.is_null() || accept.is_null() {
                return std::ptr::null_mut();
            }
            let set = std::ffi::CStr::from_ptr(accept).to_bytes();
            let mut cursor = s;
            while *cursor != 0 {
                if set.contains(&(*cursor as u8)) {
                    return cursor as *mut std::ffi::c_char;
                }
                cursor = cursor.add(1);
            }
            std::ptr::null_mut()
        }
    }

    /// `snprintf(dst, size, "%s", value)`, the only form the closure uses.
    ///
    /// # Safety
    /// `dst` must be writable for `size` bytes; `value` must be NUL-terminated.
    pub unsafe fn cnc_snprintf(
        dst: *mut std::ffi::c_char,
        size: usize,
        _fmt: *const std::ffi::c_char,
        value: *const std::ffi::c_char,
    ) {
        unsafe {
            if dst.is_null() || size == 0 {
                return;
            }
            let bytes: &[u8] = if value.is_null() {
                b""
            } else {
                std::ffi::CStr::from_ptr(value).to_bytes()
            };
            let count = bytes.len().min(size - 1);
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, count);
            *dst.add(count) = 0;
        }
    }

    /// The shipped `fixed`'s 32-bit raw value (`FIXED.H:82-176`).
    pub fn fixed_raw(value: fixed) -> u32 {
        unsafe { value.Data.Raw }
    }
}

pub use generated::*;

mod abi;

/// Build a `RulesClass` with the shipped default constructor.
pub fn rules_default() -> RulesClass {
    unsafe {
        let mut value: RulesClass = std::mem::zeroed();
        RulesClass::construct(&raw mut value);
        value
    }
}

/// Run the shipped `RulesClass::Process` over the synthetic INI database.
///
/// # Safety
/// The caller must have set up the synthetic INI table with `Stub_INI_*`.
pub unsafe fn rules_process(value: &mut RulesClass, ini: *mut CCINIClass) -> bool {
    unsafe { RulesClass::Process(value, ini) }
}

/// Clear the synthetic INI table.
pub fn stub_ini_clear() {
    unsafe { Stub_INI_Clear_64() }
}

/// Add one synthetic INI entry.
pub fn stub_ini_set(section: &str, entry: &str, value: &str) {
    let section = std::ffi::CString::new(section.split('\0').next().unwrap_or("")).unwrap();
    let entry = std::ffi::CString::new(entry.split('\0').next().unwrap_or("")).unwrap();
    let value = std::ffi::CString::new(value.split('\0').next().unwrap_or("")).unwrap();
    unsafe { Stub_INI_Set_65(section.as_ptr(), entry.as_ptr(), value.as_ptr()) }
}

/// A copy of the closure's recorder.
pub fn stub_record() -> RulesStubRecord {
    unsafe { std::ptr::read(StubRecord_43_get()) }
}

/// `_Scale_To_256` (`RULES.CPP:70-78`).
pub fn scale_to_256(val: i32) -> i32 {
    unsafe { _Scale_To_256_82(val) }
}

/// `Is_MCV_Deploy` (`RULES.CPP:1050-1073`).
pub fn is_mcv_deploy() -> bool {
    unsafe { Is_MCV_Deploy_94() }
}

/// Set the two `Special` fields `Is_MCV_Deploy` consults.
pub fn set_special(use_mcv: bool, is_mcv: bool) {
    let special = unsafe { Special_57_get_mut() };
    special.UseMCVDeploy = use_mcv;
    special.IsMCVDeploy = is_mcv;
}

/// Set `Rule.IsMCVDeploy`, the value `Is_MCV_Deploy` falls back to.
pub fn set_rule_mcv(is_mcv: u32) {
    unsafe { Rule_52_get_mut() }.IsMCVDeploy = is_mcv;
}

/// The crate tables the `Powerups` reader fills: shares, animations, data.
pub fn crate_tables() -> ([i32; 18], [AnimType; 18], [i32; 18]) {
    unsafe {
        (
            *CrateShares_60_get_mut(),
            *CrateAnims_61_get_mut(),
            *CrateData_58_get_mut(),
        )
    }
}

/// The `Ground` table, as `(five cost raws, buildable)` per land type.
pub fn ground_table() -> [([u32; 5], bool); 9] {
    let mut table = [([0_u32; 5], false); 9];
    let ground = unsafe { Ground_53_get_mut() };
    for land in 0..9 {
        for speed in 0..5 {
            table[land].0[speed] = fixed_raw((*ground)[land].Cost[speed]);
        }
        table[land].1 = (*ground)[land].Build;
    }
    table
}
