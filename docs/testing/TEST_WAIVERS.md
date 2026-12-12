# Parity Test Waivers

Crates with no `tests/parity.rs` and the evidence why. A waiver means the
crate has no shipped behaviour to test: the original translation unit is
compiled out of the shipped build, or the Rust crate is a deliberate
scaffold (measured 0 own live lines). Fabricating tests for these would
invent behaviour the shipped game does not have. Revisit a waiver only
when a real translation (`src/generated.rs` with live code) lands.

| Crate | Original | Evidence | Rust scaffold |
|---|---|---|---|
| cnc_comqueue | REDALERT/COMQUEUE.CPP | `#if (0)` at COMQUEUE.CPP:53 | lib.rs 18 lines, 0 pub fn, no generated.rs |
| cnc_comqueue_td | TIBERIANDAWN/COMQUEUE.CPP | `#if (0)` at COMQUEUE.CPP:52 | lib.rs 11 lines, 0 pub fn, no generated.rs |
| cnc_crew | REDALERT/CREW.CPP | 37-line TU, comments + `#include "function.h"` at line 35 only; 0 own live lines (lib.rs doc, `tools/measure_units.py --defines shipped`) | lib.rs 14 lines, 0 pub fn, no generated.rs |
| cnc_crew_td | TIBERIANDAWN/CREW.CPP | Same empty TU as RA (see cnc_crew lib.rs doc) | lib.rs 12 lines, 0 pub fn, no generated.rs |
| cnc_debug | REDALERT/DEBUG.CPP | Whole TU under `#ifdef CHEAT_KEYS` (DEBUG.CPP:44-557); `DEFINES.H:153-155` defines it only for INTERNAL/PLAYTEST, absent from shipped defines; 0 own live lines (lib.rs doc) | lib.rs 15 lines, 0 pub fn, no generated.rs |
| cnc_dibfile | REDALERT/DIBFILE.CPP | `#if (0)` at DIBFILE.CPP:45 | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_dibutil | REDALERT/DIBUTIL.CPP | `#if (0)` at DIBUTIL.CPP:57 | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_dpmi | REDALERT/DPMI.CPP | `#if (0)` at DPMI.CPP:34 | lib.rs 16 lines, 0 pub fn, no generated.rs |
| cnc_dpmi_td | TIBERIANDAWN/DPMI.CPP | `#if (0)` at DPMI.CPP:36 | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_dynavec | REDALERT/DYNAVEC.CPP | `#if (0)` at DYNAVEC.CPP:40 | lib.rs 15 lines, 0 pub fn, no generated.rs |
| cnc_egos | REDALERT/EGOS.CPP | `#if(0)` at EGOS.CPP:39 | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_iconlist | REDALERT/ICONLIST.CPP | Whole TU under `#ifdef WOLAPI_INTEGRATION` (ICONLIST.CPP:16-907), absent from shipped defines (lib.rs doc) | lib.rs 21 lines, 0 pub fn, no generated.rs |
| cnc_inibin | REDALERT/INIBIN.CPP | Empty scaffold, compiled-out convention (lib.rs doc) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_mpmgrw | REDALERT/MPMGRW.CPP | `#if (0)` at MPMGRW.CPP:16 | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_mpu | REDALERT/MPU.CPP | Empty scaffold, compiled-out convention (lib.rs doc) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_nullconn_td | TIBERIANDAWN/NULLCONN.CPP | `#if (0)` at NULLCONN.CPP:46 | lib.rs 20 lines, 0 pub fn, no generated.rs |
| cnc_nullmgr | REDALERT/NULLMGR.CPP | `#if (0)` at NULLMGR.CPP:49 | lib.rs 15 lines, 0 pub fn, no generated.rs |
| cnc_nullmgr_td | TIBERIANDAWN/NULLMGR.CPP | `#if (0)` at NULLMGR.CPP:57 | lib.rs 11 lines, 0 pub fn, no generated.rs |
| cnc_rawolapi | (no C++ TU) | Empty scaffold, compiled-out convention (lib.rs doc) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_rotbmp | REDALERT/ROTBMP.CPP | `#if (0)` ROTBMP.CPP:35-413 (lib.rs doc) | lib.rs 14 lines, 0 pub fn, no generated.rs |
| cnc_seditdlg | REDALERT/SEDITDLG.CPP | `#ifdef WOLAPI_INTEGRATION` SEDITDLG.CPP:16-383, absent from shipped defines (lib.rs doc) | lib.rs 15 lines, 0 pub fn, no generated.rs |
| cnc_sendfile | REDALERT/SENDFILE.CPP | `#if (0)` SENDFILE.CPP (lib.rs doc) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_seqconn | REDALERT/SEQCONN.CPP | `#if (0)` SEQCONN.CPP:42-560 (lib.rs doc) | lib.rs 15 lines, 0 pub fn, no generated.rs |
| cnc_seqconn_td | TIBERIANDAWN/SEQCONN.CPP | `#if (0)` SEQCONN.CPP:46-561 (lib.rs doc) | lib.rs 21 lines, 0 pub fn, no generated.rs |
| cnc_surface | REDALERT/SURFACE.CPP | `#if (0)` SURFACE.CPP:34-160 (lib.rs doc) | lib.rs 15 lines, 0 pub fn, no generated.rs |
| cnc_tooltip | REDALERT/TOOLTIP.CPP | `#if (0)` TOOLTIP.CPP:17-294 (lib.rs doc) | lib.rs 13 lines, 0 pub fn, no generated.rs |
| cnc_version | (no C++ TU) | Empty scaffold, compiled-out convention (lib.rs doc) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_wol_cgam | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_wol_chat | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_wol_dnld | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_wol_logn | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_wol_main | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_wol_opt | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_wolapiob | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_woledit | (WOLAPI, no shipped TU) | Empty scaffold, compiled-out convention (lib.rs:1-4) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_alloc_td | TIBERIANDAWN/ALLOC.CPP | Whole file `#if (0)` at ALLOC.CPP:40-EOF (lib.rs doc) | lib.rs 11 lines, 0 pub fn, no generated.rs |
| cnc_bench | (no shipped TU) | Empty scaffold, compiled-out convention (lib.rs doc) | lib.rs 9 lines, 0 pub fn, no generated.rs |
| cnc_bigcheck | REDALERT/BIGCHECK.CPP | Whole body `#ifdef WOLAPI_INTEGRATION` BIGCHECK.CPP:19-81 (lib.rs doc) | lib.rs 24 lines, 0 pub fn, no generated.rs |
| cnc_class | (no shipped TU) | Empty scaffold, compiled-out convention (lib.rs doc) | lib.rs 9 lines, 0 pub fn, no generated.rs |

Verification for the 39 crates above: `cargo test --tests` and clippy pass
with 0 tests (nothing to run). Waivers recorded wave-3 (fix/1to1-blockers-wave3).

## ABI waivers (de-virtualised polymorphic classes)

The cpp2rust translation drops the C++ vptr and widens `:1` bitfields to whole
words. Deliberate, not drift: the extracted closures carry no object model that
would dispatch through the vtable, and no consumer overlays C++ memory onto the
Rust side -- the differential harness reads every Rust answer through an
`extern "C"` accessor on an opaque pointer, and the game's DLL interface only
touches game objects with member access compiled into the C++ side. Instead of
matching the vptr ABI, both layouts stay pinned loudly on each side:

| Crate | Original | Waiver | Evidence |
|---|---|---|---|
| cnc_abstract | REDALERT/ABSTRACT.H:77,84,91 | Rust `AbstractClass` keeps no vptr; `IsActive`/`IsRecentlyCreated` are whole `u32` words at offsets 16/20 of a 24-byte struct (`rust/cnc_abstract/src/generated.rs:248-254`). C++ offsets pinned by `static_assert` in `cpp/harness/abstract_diff.cpp`, Rust offsets by const asserts in `rust/cnc_abstract/src/lib.rs`, regen pinned by `tools/patch_abstract_output.py` | `unsigned IsActive:1` at ABSTRACT.H:77, `unsigned IsRecentlyCreated:1` at :84, `virtual ~AbstractClass` at :91; harness boundary `cpp/harness/abstract_diff.cpp:16-46`; DLL interface member access only (`REDALERT/DLLInterface.cpp:3748`) |

Revisit if a consumer ever shares an `AbstractClass` object across the C++/Rust
boundary; the vptr then returns through the regen pipeline, never a hand edit.