//! `ComInit` from `REDALERT/COMINIT.CPP` / `COMINIT.H`.
//!
//! Nine live lines: an empty class whose constructor calls `OleInitialize(NULL)`
//! and whose destructor calls `OleUninitialize()`, plus the file-scope instance
//! `Global_COM_Initializer` that makes both happen at load and unload. Measured,
//! the class set is empty and the only external names are four SDK spellings --
//! `HRESULT`, `OleInitialize`, `OleUninitialize`, `NULL` -- which the win32shim
//! does not carry, so `cominitstub.h` spells them from the shipped headers
//! (`winerror.h`'s `typedef long HRESULT;`, `ole2.h`'s two declarations).
//!
//! What the module *is* is an ordering: the constructor runs before `main`, the
//! destructor after it, and the two calls must happen exactly once each. The
//! translation keeps that shape -- the [file-scope instance](global_instance)
//! constructs on first use, `destroy` calls `OleUninitialize` -- and the
//! differential harness drives both halves through the same two counting
//! entry points the stub defines, so the constructor path and the destructor
//! path are each observed rather than assumed.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;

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
    include!("generated.rs");
}

pub use generated::*;

/// `ComInit`: the object whose lifetime brackets the program.
pub use generated::ComInit;

/// `HRESULT`, `winerror.h`'s `typedef long`, which is 32 bits on the game's
/// Windows target (this host's `long` is 64, and cpp2rust spells the typedef
/// with the host's width).
pub use generated::HRESULT;

/// The file-scope `ComInit Global_COM_Initializer`: constructed exactly once,
/// on first use, and never dropped by the translation -- the shipped program's
/// destructor runs at unload, which the host spells as an explicit
/// [`destroy`] rather than as a `Drop` impl that the linker could order after
/// the object's use.
pub fn global_instance() -> &'static ComInit {
    unsafe { Global_COM_Initializer_4_get() }
}

/// `ComInit::~ComInit` on the file-scope instance: calls `OleUninitialize()`.
///
/// The C++ destructor runs exactly once, so a caller that calls this twice
/// gets two `OleUninitialize` calls, exactly as it would have in the game.
pub fn destroy() {
    unsafe { Global_COM_Initializer_4_get_mut().destroy() }
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
//
// `OleInitialize`'s `HRESULT` is not observable through the class -- the shipped
// body discards it -- so the constructor path is observed through the stub's
// call count, which the harness reads on both sides. These entry points are how
// it drives the two paths.
//
// **They are compiled only for the differential harness.** The crate's tests link
// on their own, without the stub, and a C++ program links .a archives without
// pulling object files nothing references -- so a `#[cfg(test)]` split would
// still fail the test link, while a feature-gated split keeps the test binary
// free of the two C symbols and the `.a` carrying them for the harness.
// ---------------------------------------------------------------------------

#[cfg(feature = "differential-harness")]
#[no_mangle]
pub unsafe extern "C" fn cnc_cominit_construct() {
    let _ = Global_COM_Initializer_4_get();
}

#[cfg(feature = "differential-harness")]
#[no_mangle]
pub unsafe extern "C" fn cnc_cominit_destruct() {
    Global_COM_Initializer_4_get_mut().destroy();
}

/// The shipped `HRESULT` width, so the harness can check both sides agree on it.
#[no_mangle]
pub unsafe extern "C" fn cnc_cominit_hresult_width() -> i32 {
    std::mem::size_of::<HRESULT>() as i32
}
