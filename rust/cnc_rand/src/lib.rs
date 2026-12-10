//! The deterministic random-number tables — `REDALERT/RAND.CPP`, translated.
//!
//! The unit is two functions and one table:
//!
//! * `Sim_Random` walks a 256-byte permutation, advancing a file-scope index and
//!   answering the byte there. It is deterministic: the table is a permutation
//!   of every byte value, so 256 consecutive draws return all 256 values exactly
//!   once.
//! * `Sim_IRandom(minval, maxval)` is `Fixed_To_Cardinal(maxval - minval,
//!   Sim_Random()) + minval` — the fixed-point range pick.
//! * `Fixed_To_Cardinal` is the unit's only closure member, and it was recorded
//!   as blocked by the six MASM instructions in `JSHELL.H`/`COORDA.ASM`:
//!
//!     ```text
//!     mul     edx              EDX:EAX = EAX * EDX, unsigned
//!     add     eax,080h         round up by half a fixed unit
//!     test    eax,0FF000000h   any bit above the low 24 set?
//!     jz      ok
//!     mov     eax,000FFFFFFh   overflow: clamp to 0xFFFF after the shift
//!     ok:
//!     shr     eax,8            fixed -> cardinal
//!     ```
//!
//!   Every step is a 32-bit unsigned operation, so the whole thing is a pure
//!   integer expression. Two details are not obvious from reading it:
//!
//!   * `mul edx` keeps only the **low 32 bits** of the 64-bit product, so a
//!     product that overflows the 32-bit register is truncated first and only
//!     then rounded — `fixed_to_cardinal(0x10000, 0x10000)` is `0`, not a clamp.
//!   * the overflow test runs **after** the `+0x80`, and clamps to `0x00FFFFFF`,
//!     which the trailing `shr 8` turns into exactly `0xFFFF`.
//!
//! The second non-portable construct is the shipped `((unsigned char&)
//! SimRandIndex)++`, which increments the **low byte** of the 32-bit index. The
//! harness runs that shipped line on the C++ side and this translation on the
//! Rust side; `tools/patch_rand_output.py` re-spells the Rust increment as
//! `(index + 1) & 0xFF`, the wrap the reference cast performs on little-endian
//! x86.
//!
//! This module was recorded as blocked by the assembler. It is not: the wall was
//! one six-instruction integer routine, and the harness proves the re-spelling
//! against the real instructions.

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

pub use generated::*;

/// The next byte of the shipped table walk.
pub fn sim_random() -> i32 {
    unsafe { generated::Sim_Random_2() }
}

/// A value in `[minval, maxval]`, the shipped fixed-point range pick.
pub fn sim_irandom(minval: i32, maxval: i32) -> i32 {
    unsafe { generated::Sim_IRandom_4(minval, maxval) }
}

/// `COORDA.ASM`'s `Fixed_To_Cardinal`: the low half of the 32-bit product,
/// `+ 0x80`, `0xFFFF` when the high byte is set, else `>> 8`.
pub fn fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    unsafe { generated::Fixed_To_Cardinal_0(base, fixed) }
}

/// Reset the table-walk index, so a test can replay the sequence from the top.
///
/// The game resets it when a scenario starts; a caller that never resets it
/// continues from wherever the last draw left it, which is the shipped
/// behaviour.
pub fn reset_index() {
    unsafe {
        *generated::SimRandIndex_1_get_mut() = 0;
    }
}

/// The current table-walk index, `0..=255`.
pub fn index() -> i32 {
    unsafe { *generated::SimRandIndex_1_get() }
}

// ---------------------------------------------------------------------------
// C ABI
//
// `Fixed_To_Cardinal` hops the boundary as two `u32`s and answers a `u32`;
// `Sim_Random` and `Sim_IRandom` are `int`. The index is exposed so the
// differential harness can reset both sides to the same starting point.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_rand_fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    fixed_to_cardinal(base, fixed)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_rand_sim_random() -> i32 {
    sim_random()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_rand_sim_irandom(minval: i32, maxval: i32) -> i32 {
    sim_irandom(minval, maxval)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_rand_reset() {
    reset_index()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_rand_index() -> i32 {
    index()
}

#[test]
fn the_crate_is_wired() {
    // The table is the shipped permutation and the walk wraps, so the first
    // draw after a reset is table[1] and the 256th is table[0].
    reset_index();
    assert_eq!(sim_random(), 0xCE);
    reset_index();
    let mut seen = [false; 256];
    for _ in 0..256 {
        let v = sim_random();
        assert!((0..256).contains(&v));
        seen[v as usize] = true;
    }
    assert!(seen.iter().all(|s| *s));
    assert_eq!(index(), 0);
}
