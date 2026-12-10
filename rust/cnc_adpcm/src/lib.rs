//! The SOS ADPCM decoder from `REDALERT/ADPCM.CPP`, translated.
//!
//! The shipped unit is two functions and two tables. `sosCODECInitStream`
//! clears the two fields the decoder resumes from, and
//! `sosCODECDecompressData` turns each compressed byte into two 16-bit samples
//! by walking the shipped `IndexTable` / `DiffTable` pair -- a 4-bit IMA ADPCM
//! nibble decoder.
//!
//! **This unit was recorded as a "no-class" unit, and it is.** Measured:
//! `tools/measure_units.py` reports 44 own live lines and an empty class set
//! under both flag sets. The closure `function.h` used to supply is exactly one
//! struct (`_SOS_COMPRESS_INFO`) and the two constant tables; `adpcmstub.h`
//! carries them, with the shipped Win32 widths pinned (`long` is 32 bits there,
//! not the host's 64). The extraction compiles against that closure alone.
//!
//! The tables *are* the codec. Both are asserted value-for-value by
//! `tools/patch_adpcm_output.py` and again by the differential harness, because
//! one wrong entry changes the decoded signal at one index and nowhere else.
//!
//! The decoder's arithmetic, including its saturation to the signed 16-bit
//! range, is pinned by `cpp/harness/adpcm_diff.cpp` against the shipped
//! function over silence, ramp and full-scale blocks.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;
pub use cnc_support::{goto, goto_block};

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
    include!("generated.rs");
}

pub use generated::_SOS_COMPRESS_INFO as SosCompressInfo;

/// The 89 x 16 index table, as shipped.
pub fn index_table() -> &'static [u16; 1424] {
    unsafe { generated::IndexTable_0_get() }
}

/// The 89 x 16 difference table, as shipped.
pub fn diff_table() -> &'static [i32; 1424] {
    unsafe { generated::DiffTable_1_get() }
}

/// `sosCODECInitStream`: clear the sample index and the predicted sample.
pub fn init_stream(info: &mut SosCompressInfo) {
    unsafe { generated::sosCODECInitStream_2(info) }
}

/// `sosCODECDecompressData`: decode `numbytes` compressed bytes into
/// `2 * numbytes` samples in the caller's `lpDest`.
///
/// The shipped function writes both the samples and the resumed state through
/// `info`, and answers `numbytes << 2` -- which the loop has already decremented
/// to zero, so the shipped answer is **always 0**. That is the shipped shape,
/// not a simplification here.
pub fn decompress_data(info: &mut SosCompressInfo, numbytes: u32) -> u32 {
    unsafe { generated::sosCODECDecompressData_3(info, numbytes) }
}

/// Decode a compressed block and hand back the signed samples and the resumed
/// state. A safe wrapper over the shipped pointer-and-state interface.
///
/// The shipped output is an `unsigned short` holding the two's-complement
/// sample; this wrapper reinterprets it as `i16`, which is the same bits.
pub fn decode(input: &[u8], predicted: i32, sample_index: u32) -> (Vec<i16>, i32, u32) {
    let mut out = vec![0u16; input.len() * 2];
    let mut info = SosCompressInfo::default();
    info.lpSource = input.as_ptr() as *mut std::ffi::c_char;
    info.lpDest = out.as_mut_ptr() as *mut std::ffi::c_char;
    info.dwPredicted = predicted;
    info.dwSampleIndex = sample_index;
    decompress_data(&mut info, input.len() as u32);
    let samples = out.into_iter().map(|s| s as i16).collect();
    (samples, info.dwPredicted, info.dwSampleIndex)
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// The shipped struct, by pointer, exactly as the C++ caller passes it.
#[no_mangle]
pub unsafe extern "C" fn cnc_adpcm_init_stream(info: *mut SosCompressInfo) {
    generated::sosCODECInitStream_2(info)
}

/// The shipped decoder: pointer-plus-count in, count-in-bytes out.
#[no_mangle]
pub unsafe extern "C" fn cnc_adpcm_decompress_data(
    info: *mut SosCompressInfo,
    numbytes: u32,
) -> u32 {
    generated::sosCODECDecompressData_3(info, numbytes)
}

/// The table length, for the differential harness's exhaustive table sweep.
#[no_mangle]
pub unsafe extern "C" fn cnc_adpcm_table_len() -> u32 {
    1424
}

/// One `IndexTable` entry.
#[no_mangle]
pub unsafe extern "C" fn cnc_adpcm_index_table(index: u32) -> u32 {
    generated::IndexTable_0_get()[index as usize] as u32
}

/// One `DiffTable` entry.
#[no_mangle]
pub unsafe extern "C" fn cnc_adpcm_diff_table(index: u32) -> i32 {
    generated::DiffTable_1_get()[index as usize]
}

/// The translated struct's size, so the harness can assert the C and Rust
/// layouts agree before passing one side's pointer as the other's.
#[no_mangle]
pub unsafe extern "C" fn cnc_adpcm_struct_size() -> u32 {
    std::mem::size_of::<SosCompressInfo>() as u32
}
