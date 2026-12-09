//! `REDALERT/GETCPU.CPP` against the shipped CPUID.ASM semantics.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! the vendor bytes are CPUID leaf 0's EBX/EDX/ECX in little-endian order, the
//! family is leaf 1 EAX bits 8..11, and MMX is leaf 1 EDX bit 23. The measured
//! host has vendor `GenuineIntel`, family 6 and MMX present, which is the
//! value pinned below. A first reading miss: `strncpy` does **not** NUL-append
//! when the source is at least as long as the requested length, so a 13-byte
//! copy of the 12-byte vendor is `GenuineIntel ` with no terminator at index 13.

#![cfg(target_arch = "x86_64")]

use cnc_getcpu::*;

#[test]
fn cpu_detection_matches_the_shipped_cpuid_semantics() {
    let mut cpu_type = 0i32;
    let mut mmx = false;
    let mut vendor = [0u8; 16];
    get_cpu_type(&mut cpu_type, &mut mmx, &mut vendor);

    // Read off CPUID leaf 1 on this measured host: family 6, MMX bit 23 set.
    assert_eq!(cpu_type, 6, "CPUID leaf 1 family");
    assert!(mmx, "CPUID leaf 1 EDX bit 23");

    // Read off CPUID leaf 0: EBX, EDX, ECX in little-endian order.
    assert_eq!(&vendor[0..12], b"GenuineIntel");
    // The 12-byte vendor is followed by the four spaces CPUID.ASM stores.
    assert_eq!(&vendor[12..16], b"    ");
}

#[test]
fn strncpy_uses_the_requested_length_without_terminating() {
    // A 13-byte request copies all 12 vendor bytes and the first space; the
    // byte after the copy is untouched, exactly as `strncpy` leaves it.
    let mut cpu_type = 0i32;
    let mut mmx = 0i32;
    let mut vendor = [0x7fu8; 16];
    unsafe {
        cnc_getcpu::generated::Get_CPU_Type_2(
            &mut cpu_type,
            &mut mmx,
            vendor.as_mut_ptr() as *mut i8,
            13,
        );
    }
    assert_eq!(&vendor[0..13], b"GenuineIntel ");
    assert_eq!(vendor[13], 0x7f, "strncpy does not append a NUL");

    // A zero length copies nothing, so the sentinels survive.
    let mut untouched = [0x5au8; 8];
    unsafe {
        cnc_getcpu::generated::Get_CPU_Type_2(
            &mut cpu_type,
            &mut mmx,
            untouched.as_mut_ptr() as *mut i8,
            0,
        );
    }
    assert_eq!(untouched, [0x5au8; 8]);
}
