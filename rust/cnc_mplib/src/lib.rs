//! The nine MGen VxD register wrappers -- `REDALERT/MPLIB.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **75 own
//! live lines**, empty class set. Every function is the same shape
//! (`MPLIB.CPP:29-126`): declare a `REGISTERS`, write a subset of its
//! fields, call `int386`, return one field. `Yield` uses interrupt
//! `0x2f` with `w.ax = 0x1680`; the other eight use `CHUNNEL_INT`
//! (`0x48`, `MPLIB.CPP:25`) with `x.eax = ORD << 16 | MGENVXD_DEVICE_ID`
//! plus `ebx`/`ecx` arguments, and return `eax` (or, for
//! `MGenGetMasterNode`, also `*size = ecx`).
//!
//! **The closure** (`cpp/extracted/mplib/mplibstub.h`) is the absent
//! vendor surface: `union REGS` in the spelling the unit uses, the
//! `int386` recorder, `RTQ_NODE`, and the `MGENVXD_*` constants. The
//! vendor header carrying the constant values is not in the shipped
//! tree, so the stub chooses distinct values (device id `0x4D47`,
//! ordinals 1-8); both harness sides compile the same stub, so what is
//! compared is the unit's framing and register routing.
//!
//! `tools/patch_mplib_output.py` asserts the generated shape; no
//! rewrites are needed.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
}

pub use generated::{CNC_MPLIB_Record, DWORDREGS, REGS, RTQ_NODE, WORDREGS};

/// `CHUNNEL_INT` (`MPLIB.CPP:25`): the VxD multiplex interrupt.
pub const CHUNNEL_INT: i32 = 0x48;
/// `MGENVXD_DEVICE_ID` -- stub value (`mplibstub.h`); the vendor
/// `mgenord.h` is absent from the shipped tree.
pub const MGENVXD_DEVICE_ID: u32 = 0x4D47;
/// `DPMIAPI_POST_WINDOWS_ORD` -- stub value.
pub const DPMIAPI_POST_WINDOWS_ORD: u32 = 1;
/// `MGENVXD_GETQUEUECTR_ORD` -- stub value.
pub const MGENVXD_GETQUEUECTR_ORD: u32 = 2;
/// `MGENVXD_MOVENODE_ORD` -- stub value.
pub const MGENVXD_MOVENODE_ORD: u32 = 3;
/// `MGENVXD_GETNODE_ORD` -- stub value.
pub const MGENVXD_GETNODE_ORD: u32 = 4;
/// `MGENVXD_MASTERNODE_ORD` -- stub value.
pub const MGENVXD_MASTERNODE_ORD: u32 = 5;
/// `MGENVXD_FLUSHNODE_ORD` -- stub value.
pub const MGENVXD_FLUSHNODE_ORD: u32 = 6;
/// `MGENVXD_MCOUNT_ORD` -- stub value.
pub const MGENVXD_MCOUNT_ORD: u32 = 7;
/// `MGENVXD_SANITYCHECK_ORD` -- stub value.
pub const MGENVXD_SANITYCHECK_ORD: u32 = 8;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// `Yield` (`MPLIB.CPP:29-36`): interrupt `0x2f`, `w.ax = 0x1680`.
pub fn yield_() {
    init();
    unsafe { generated::Yield_8() }
}

/// `PostWindowsMessage` (`MPLIB.CPP:38-47`).
pub fn post_windows_message() {
    init();
    unsafe { generated::PostWindowsMessage_9() }
}

/// `MGenGetQueueCtr` (`MPLIB.CPP:49-58`).
pub fn mgen_get_queue_ctr(q_no: i32) -> i32 {
    init();
    unsafe { generated::MGenGetQueueCtr_10(q_no) }
}

/// `MGenMoveTo` (`MPLIB.CPP:60-70`).
pub fn mgen_move_to(q_from: i32, q_to: i32) -> *mut RTQ_NODE {
    init();
    unsafe { generated::MGenMoveTo_11(q_from, q_to) }
}

/// `MGenGetNode` (`MPLIB.CPP:72-81`).
pub fn mgen_get_node(q: i32) -> *mut RTQ_NODE {
    init();
    unsafe { generated::MGenGetNode_12(q) }
}

/// `MGenGetMasterNode` (`MPLIB.CPP:83-92`): `*size = ecx`, returns `eax`.
pub fn mgen_get_master_node(size: *mut u32) -> *mut RTQ_NODE {
    init();
    unsafe { generated::MGenGetMasterNode_13(size) }
}

/// `MGenFlushNodes` (`MPLIB.CPP:94-104`).
pub fn mgen_flush_nodes(q_from: i32, q_to: i32) -> i32 {
    init();
    unsafe { generated::MGenFlushNodes_14(q_from, q_to) }
}

/// `MGenMCount` (`MPLIB.CPP:106-116`).
pub fn mgen_m_count(lower: u32, upper: u32) -> i32 {
    init();
    unsafe { generated::MGenMCount_15(lower, upper) }
}

/// `MGenSanityCheck` (`MPLIB.CPP:118-126`).
pub fn mgen_sanity_check() -> i32 {
    init();
    unsafe { generated::MGenSanityCheck_16() }
}

// --- recorder / input plumbing (the stub TU's C ABI) -----------------------

/// The shared recorder; layout identical to `CNC_MPLIB_Record` in
/// `cpp/extracted/mplib/mplibstub.h`.
pub fn record_get() -> *const CNC_MPLIB_Record {
    init();
    unsafe { generated::CNC_MPLIB_Record_Get_1() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MPLIB_Record_Reset_2() }
}

pub fn out_eax_set(value: u32) {
    init();
    unsafe { generated::CNC_MPLIB_Int386_OutEax_Set_3(value) }
}

pub fn out_ebx_set(value: u32) {
    init();
    unsafe { generated::CNC_MPLIB_Int386_OutEbx_Set_4(value) }
}

pub fn out_ecx_set(value: u32) {
    init();
    unsafe { generated::CNC_MPLIB_Int386_OutEcx_Set_5(value) }
}

pub fn out_edx_set(value: u32) {
    init();
    unsafe { generated::CNC_MPLIB_Int386_OutEdx_Set_6(value) }
}

// --- C ABI for the differential harness ------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_yield() {
    yield_()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_post_windows_message() {
    post_windows_message()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_get_queue_ctr(q_no: i32) -> i32 {
    mgen_get_queue_ctr(q_no)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_move_to(q_from: i32, q_to: i32) -> *mut RTQ_NODE {
    mgen_move_to(q_from, q_to)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_get_node(q: i32) -> *mut RTQ_NODE {
    mgen_get_node(q)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_get_master_node(size: *mut u32) -> *mut RTQ_NODE {
    mgen_get_master_node(size)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_flush_nodes(q_from: i32, q_to: i32) -> i32 {
    mgen_flush_nodes(q_from, q_to)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_m_count(lower: u32, upper: u32) -> i32 {
    mgen_m_count(lower, upper)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_sanity_check() -> i32 {
    mgen_sanity_check()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_record_get() -> *const CNC_MPLIB_Record {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_out_eax_set(value: u32) {
    out_eax_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_out_ebx_set(value: u32) {
    out_ebx_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_out_ecx_set(value: u32) {
    out_ecx_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplib_out_edx_set(value: u32) {
    out_edx_set(value)
}
