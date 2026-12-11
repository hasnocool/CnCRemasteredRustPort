//! Westwood Online string table — `REDALERT/WOLSTRNG.CPP`, translated.
//!
//! The unit is **188 own live lines** and the live code is **187 `const char[]`
//! definitions**. There is no function, no class and no external name: measured,
//! the class set is empty and the dependency closure is empty, so there is no
//! object-model wall here at all. The wall the unit was recorded against was its
//! size; it is a table.
//!
//! The shipped build defines `ENGLISH`, so what the shipped binary carries is
//! the `#ifdef ENGLISH` arm. The German and French arms below the `#else` are
//! dead under the shipped definitions and are kept in the extraction so that is
//! visible, not as a second table this crate owns.
//!
//! The translator spells every entry as a `static` behind a `OnceLock`, reading
//! its bytes from the literal with `transmute(*b"...\0")`. `src/generated.rs`
//! keeps that shape; the crate's own table is the same literals without the
//! runtime `OnceLock` indirection, derived from the generated initialisers by
//! `tools/patch_wolstrng_output.py`. It publishes the table two ways:
//!
//! * [`table`] is the whole table as [`Entry`] values, each entry's bytes minus
//!   its NUL terminator, in the shipped order;
//! * [`lookup`] answers an entry by its shipped name, which is how the game's
//!   call sites reach it — `TXT_WOL_CONNECT` in C++ is `lookup("TXT_WOL_CONNECT")`
//!   here, and an unknown name answers `None` rather than a placeholder.
//!
//! Every entry is `const char[]` on the C++ side, so nothing here hands out a
//! mutable reference: the generated `_get_mut` accessors were dropped by
//! `tools/patch_wolstrng_output.py`. The game reads these strings at its dialog
//! call sites, and the table is shipped read-only.
//!
//! The differential harness (`cpp/harness/wolstrng_diff.cpp`) compares **all 187
//! entries** against the shipped table, name and bytes, including the lengths and
//! the `%s`/`%i`/`%u`/`%%` format edges.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::c_char;

/// One entry of the shipped table.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// The shipped identifier, `TXT_WOL_...`, exactly as `WOLSTRNG.H` declares
    /// it.
    pub name: &'static str,
    /// The message, exactly as the shipped source spells it — the `%s`, `%i`,
    /// `%u` and `%%` format markers are part of it, because the game passes the
    /// string straight to the dialog code. No NUL terminator.
    pub text: &'static [u8],
}

/// The 187 entries, in the source's order.
///
/// `src/wolstrng_table.rs` is derived by `tools/patch_wolstrng_output.py` from
/// the translator's own initialisers, so the bytes are the shipped literal's and
/// there is no second transcription to drift. Each pair is `(name, bytes)` with
/// the NUL terminator included; the accessors trim it.
///
/// The order is the English arm's definition order, not the header's:
/// `TXT_WOL_TOPLEVELTITLE` is defined early and declared late, and
/// `TXT_WOL_GAMECHANNELS` / `TXT_WOL_CHANNELLISTLOADING` /
/// `TXT_WOL_REDALERTLOBBIES` are defined far from where the header groups them.
/// The table follows the definitions because that is the shipped file's order.
macro_rules! entries {
    ($(($name:literal, $literal:literal)),* $(,)?) => {
        /// The 187 names, in the same order as the bytes.
        const NAMES: [&str; 187] = [$($name),*];

        /// The 187 messages, each ending in its shipped NUL.
        const TEXTS: [&[u8]; 187] = [$($literal),*];
    };
}

include!("wolstrng_table.rs");

/// The whole table, in the shipped order.
pub fn table() -> &'static [Entry] {
    &ENTRIES
}

/// The message bytes excluding the trailing NUL — what a C++ caller reads.
const fn trim(bytes: &'static [u8]) -> &'static [u8] {
    match bytes.split_last() {
        Some((&0, rest)) => rest,
        _ => bytes,
    }
}

/// The 187 entries, each an identifier and its bytes.
const ENTRIES: [Entry; 187] = {
    let mut entries = [Entry {
        name: "",
        text: b"",
    }; 187];
    let mut i = 0;
    while i < 187 {
        entries[i] = Entry {
            name: NAMES[i],
            text: trim(TEXTS[i]),
        };
        i += 1;
    }
    entries
};

/// An entry by its shipped identifier.
///
/// This is the lookup edge: the C++ call sites name the entry directly, so the
/// name *is* the key. An unknown name answers `None`; the names are compared
/// whole, so `TXT_WOL_PAGE` and `TXT_WOL_PAGE_OFF` are different entries and
/// neither is a prefix match of the other.
pub fn lookup(name: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|entry| entry.name == name)
}

/// An entry's bytes by identifier, NUL terminator excluded.
pub fn text(name: &str) -> Option<&'static [u8]> {
    lookup(name).map(|entry| entry.text)
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
//
// The table is static, so the ABI hands out `'static` pointers into it, which
// stay valid for the process lifetime; an out-of-range index answers null.
// ---------------------------------------------------------------------------

/// The number of entries the shipped table defines.
#[no_mangle]
pub extern "C" fn cnc_wolstrng_count() -> i32 {
    ENTRIES.len() as i32
}

/// The identifiers as C strings, built once from the table.
static C_NAMES: std::sync::LazyLock<Vec<std::ffi::CString>> = std::sync::LazyLock::new(|| {
    NAMES
        .iter()
        .map(|name| {
            std::ffi::CString::new((*name).split('\0').next().unwrap_or(""))
                .expect("a shipped identifier")
        })
        .collect()
});

/// The shipped identifier at `index`, C-string, or null when out of range.
#[no_mangle]
pub extern "C" fn cnc_wolstrng_name(index: i32) -> *const c_char {
    C_NAMES
        .get(index as usize)
        .map_or(std::ptr::null(), |name| name.as_ptr())
}

/// The message at `index`, C-string, or null when out of range.
#[no_mangle]
pub extern "C" fn cnc_wolstrng_text(index: i32) -> *const c_char {
    match TEXTS.get(index as usize) {
        Some(bytes) => bytes.as_ptr() as *const c_char,
        None => std::ptr::null(),
    }
}

/// The byte length of the message at `index`, excluding the NUL, or `-1` when
/// out of range.
#[no_mangle]
pub extern "C" fn cnc_wolstrng_len(index: i32) -> i32 {
    match ENTRIES.get(index as usize) {
        Some(entry) => entry.text.len() as i32,
        None => -1,
    }
}

/// The NUL-terminated bytes at `index`, or null when out of range. This is the
/// whole shipped array, terminator included, for a caller comparing the table
/// byte for byte.
#[no_mangle]
pub extern "C" fn cnc_wolstrng_bytes(index: i32) -> *const c_char {
    match TEXTS.get(index as usize) {
        Some(bytes) => bytes.as_ptr() as *const c_char,
        None => std::ptr::null(),
    }
}

/// The declared array length at `index` — the message plus its NUL — or `-1`
/// when out of range.
#[no_mangle]
pub extern "C" fn cnc_wolstrng_capacity(index: i32) -> i32 {
    match TEXTS.get(index as usize) {
        Some(bytes) => bytes.len() as i32,
        None => -1,
    }
}

#[test]
fn the_crate_is_wired() {
    let entry = lookup("TXT_WOL_CONNECT").expect("the shipped connect button");
    assert_eq!(entry.text, b"Connect");
    assert_eq!(text("TXT_WOL_CONNECT").unwrap(), b"Connect");
    assert_eq!(table().len(), 187);
}
