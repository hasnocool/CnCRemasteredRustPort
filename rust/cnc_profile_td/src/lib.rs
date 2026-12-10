//! The private-profile API — `TIBERIANDAWN/PROFILE.CPP`, translated.
//!
//! This is the in-memory INI scanner the Tiberian Dawn game reads its `.CFG`
//! settings through: `[Sound]`'s card/IRQ/DMA/port, the `[Language]` choice, and
//! the generic section/entry read and write calls the rest of the game uses.
//!
//! **This unit reaches no `*Class` at all.** Measured with
//! `tools/measure_units.py`: 231 own live lines and an empty class set — unlike
//! the Red Alert copy, the TD unit never touches `INIClass`. Its whole closure
//! is `NewConfigType`, `MAX_ENTRY_SIZE`, and the C-library/CRT helpers
//! (`memicmp`, `strupr`, `strtrim`, `sscanf("%x")`, `strcspn`), all supplied by
//! `cpp/extracted/profile_td/profilestub.h` on the C++ side and spelled out in
//! the generated translation on the Rust side.
//!
//! The scan itself is the shipped one, including its quirks, because the
//! differential harness compares every buffer byte for byte:
//!
//! * `WWGetPrivateProfileString` builds `[section]` in a 50-byte stack buffer;
//! * it looks for a `\n` before the bracket and a `\n` + `\r` pair around the
//!   entry, so the buffer is the CRLF dialect the game writes;
//! * a read of a whole section returns every entry name, each NUL-terminated,
//!   with a double NUL at the end;
//! * `WWGetPrivateProfileHex` pre-fills its staging buffer with `'0'`, so the
//!   default is the numeric zero the shipped code then parses;
//! * `WWWritePrivateProfileString` appends, erases and re-inserts in place, and
//!   the caller's buffer is the database.
//!
//! The three CRT calls the support shim does not carry are spelled out in
//! `src/generated.rs`: a NUL-stopping `strncasecmp` (glibc's, which both sides
//! call), a `%x` parse, and `strcspn`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, CStr};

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
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

pub use generated::*;

/// Read the `[Sound]` / `[Language]` config block out of an INI buffer.
///
/// `profile` is the NUL-terminated buffer; `config` receives the nine fields.
/// The shipped return is `true` when the card, IRQ and DMA are all zero — its
/// caller treats that as "nothing configured".
pub fn read_private_config_struct(profile: &mut [u8], config: &mut NewConfigType) -> bool {
    unsafe { generated::Read_Private_Config_Struct(profile.as_mut_ptr() as *mut c_char, config) }
}

/// Read `[section] entry` as a hexadecimal integer.
pub fn get_private_profile_hex(section: &CStr, entry: &CStr, profile: &mut [u8]) -> u32 {
    unsafe {
        generated::WWGetPrivateProfileHex(
            section.as_ptr(),
            entry.as_ptr(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Read `[section] entry` as a decimal integer, `def` when the entry is absent.
pub fn get_private_profile_int(section: &CStr, entry: &CStr, def: i32, profile: &mut [u8]) -> i32 {
    unsafe {
        generated::WWGetPrivateProfileInt(
            section.as_ptr(),
            entry.as_ptr(),
            def,
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// The used length of a NUL-terminated working buffer.
fn used(profile: &[u8]) -> usize {
    profile
        .iter()
        .position(|b| *b == 0)
        .expect("the profile buffer must be NUL-terminated")
}

/// The writers shift and append in place; a slice with no room past its NUL
/// would let the generated code write past the end. Refuse that with a panic
/// instead of corrupting memory.
fn require_room(profile: &[u8], extra: usize) {
    let need = used(profile) + extra + 1;
    assert!(
        profile.len() >= need,
        "profile buffer needs {need} bytes, has {}",
        profile.len()
    );
}

/// List every entry name in `[section]`, NUL-separated with a double NUL.
///
/// This is the shipped `WWGetPrivateProfileString(section, NULL, NULL, ...)`
/// call; the safe entry-based wrapper cannot express a NULL entry, so the
/// listing gets its own function.
pub fn list_private_profile_section(
    section: &CStr,
    retbuffer: &mut [u8],
    profile: &mut [u8],
) -> bool {
    assert!(!retbuffer.is_empty(), "the listing buffer must have room");
    unsafe {
        !generated::WWGetPrivateProfileString(
            section.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            retbuffer.as_mut_ptr() as *mut c_char,
            retbuffer.len() as i32,
            profile.as_mut_ptr() as *mut c_char,
        )
        .is_null()
    }
}

/// Write a decimal integer to `[section] entry`, in place.
pub fn write_private_profile_int(
    section: &CStr,
    entry: &CStr,
    value: i32,
    profile: &mut [u8],
) -> bool {
    // A 32-bit decimal, its '=', and CRLF; the section may also be appended.
    require_room(
        profile,
        section.to_bytes().len() + entry.to_bytes().len() + 16,
    );
    unsafe {
        generated::WWWritePrivateProfileInt(
            section.as_ptr(),
            entry.as_ptr(),
            value,
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Read `[section] entry` into `retbuffer`, returning `true` when it was found.
///
/// The shipped function returns a pointer either at the entry, at the section,
/// or at `retbuffer`; the safe wrapper reports only whether an entry was found,
/// which is what its callers use it for.
pub fn get_private_profile_string(
    section: &CStr,
    entry: &CStr,
    def: Option<&CStr>,
    retbuffer: &mut [u8],
    profile: &mut [u8],
) -> bool {
    assert!(!retbuffer.is_empty(), "retbuffer must have room for a NUL");
    unsafe {
        !generated::WWGetPrivateProfileString(
            section.as_ptr(),
            entry.as_ptr(),
            def.map_or(std::ptr::null(), |d| d.as_ptr()),
            retbuffer.as_mut_ptr() as *mut c_char,
            retbuffer.len() as i32,
            profile.as_mut_ptr() as *mut c_char,
        )
        .is_null()
    }
}

/// Write a string to `[section] entry`, appending the section or the entry when
/// either is absent, and erasing the old entry first. In place.
pub fn write_private_profile_string(
    section: &CStr,
    entry: &CStr,
    string: &CStr,
    profile: &mut [u8],
) -> bool {
    require_room(
        profile,
        section.to_bytes().len() + entry.to_bytes().len() + string.to_bytes().len() + 16,
    );
    unsafe {
        generated::WWWritePrivateProfileString(
            section.as_ptr(),
            entry.as_ptr(),
            string.as_ptr(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Delete `[section] entry`, as `WWWritePrivateProfileString(section, entry,
/// NULL, ...)` does.
pub fn delete_private_profile_entry(section: &CStr, entry: &CStr, profile: &mut [u8]) -> bool {
    unsafe {
        generated::WWWritePrivateProfileString(
            section.as_ptr(),
            entry.as_ptr(),
            std::ptr::null(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Delete the whole `[section]`, as `WWWritePrivateProfileString(section, NULL,
/// NULL, ...)` does. The section header itself stays; its body and the gap up to
/// the next section are removed.
pub fn delete_private_profile_section(section: &CStr, profile: &mut [u8]) -> bool {
    unsafe {
        generated::WWWritePrivateProfileString(
            section.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI
//
// The differential harness owns its buffers on the C++ side and hands the Rust
// side the same bytes. `cnc_profile_td_get_string` returns a small code rather
// than a raw pointer: `-1` = NULL (not found), `-2` = `retbuffer` (the profile
// or section was missing, or a whole-section listing was written), otherwise
// the byte offset of the entry inside `profile` -- so both sides can compare a
// pointer answer without comparing unrelated addresses.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_td_read_config(
    profile: *mut c_char,
    config: *mut NewConfigType,
) -> bool {
    generated::Read_Private_Config_Struct(profile, config)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_td_get_hex(
    section: *const c_char,
    entry: *const c_char,
    profile: *mut c_char,
) -> u32 {
    generated::WWGetPrivateProfileHex(section, entry, profile)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_td_get_int(
    section: *const c_char,
    entry: *const c_char,
    def: i32,
    profile: *mut c_char,
) -> i32 {
    generated::WWGetPrivateProfileInt(section, entry, def, profile)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_td_write_int(
    section: *const c_char,
    entry: *const c_char,
    value: i32,
    profile: *mut c_char,
) -> bool {
    generated::WWWritePrivateProfileInt(section, entry, value, profile)
}

/// See the ABI note above for the return code's meaning.
#[no_mangle]
pub unsafe extern "C" fn cnc_profile_td_get_string(
    section: *const c_char,
    entry: *const c_char,
    def: *const c_char,
    retbuffer: *mut c_char,
    retlen: i32,
    profile: *mut c_char,
) -> i64 {
    let answer =
        generated::WWGetPrivateProfileString(section, entry, def, retbuffer, retlen, profile);
    if answer.is_null() {
        -1
    } else if !retbuffer.is_null() && answer == retbuffer {
        -2
    } else {
        (answer as usize).wrapping_sub(profile as usize) as i64
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_td_write_string(
    section: *const c_char,
    entry: *const c_char,
    string: *const c_char,
    profile: *mut c_char,
) -> bool {
    generated::WWWritePrivateProfileString(section, entry, string, profile)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_td_max_entry_size() -> i32 {
    15
}

#[test]
fn the_crate_is_wired() {
    let mut config: NewConfigType = unsafe { std::mem::zeroed() };
    let mut profile = b"[Sound]\r\nCard=0\r\nIRQ=0\r\nDMA=0\r\n\0".to_vec();
    assert!(read_private_config_struct(&mut profile, &mut config));
    assert_eq!(config.DigitCard, 0);
    assert_eq!(config.IRQ, 0);
    assert_eq!(config.DMA, 0);
}
