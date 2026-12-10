//! CPU detection — `GETCPU.CPP` translated.
//!
//! The unit is a single entry point `Get_CPU_Type` whose closure is the three
//! CPUID.ASM symbols:
//!
//! * `Detect_MMX_Availability()` — CPUID leaf 0 vendor, CPUID leaf 1 family
//!   (bits 8..11 of EAX) and MMX (bit 23 of EDX); it also writes the globals.
//! * `CPUType` — the family byte, Pentium=5 and up.
//! * `VendorID` — CPUID leaf 0, EBX/EDX/ECX stored as 12 little-endian bytes
//!   followed by four space bytes. The game initialises it to `"Not available"`.
//!
//! Both the original MASM and this port run on x86-64, where CPUID is always
//! available and the AC/ID flag toggles are no-ops (the architecture guarantees
//! CPUID). The port therefore starts at CPUID.ASM's "processor is at least 486"
//! path and executes the same leaves; the harness proves that against GNU
//! inline assembly issuing the same leaves.
//!
//! The original also declared `Init_MMX` (never reached) and `Get_CPU_Clock`
//! (belongs to MPU.CPP, not this unit); neither is carried.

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
pub mod generated {
    use crate::libcshim::*;
    include!("generated.rs");
}

pub use generated::*;

/// Safe wrapper returning the CPU type, MMX flag, and vendor string.
///
/// The vendor buffer is written exactly like the shipped `strncpy`:
/// `vendor_id_length` bytes are copied from the vendor array, no NUL is added,
/// and a zero length copies nothing.
pub fn get_cpu_type(cpu_type: &mut i32, mmx: &mut bool, vendor_id: &mut [u8]) {
    let mut mmx_int = 0i32;
    unsafe {
        Get_CPU_Type_2(
            cpu_type,
            &mut mmx_int,
            vendor_id.as_mut_ptr() as *mut i8,
            vendor_id.len() as i32,
        );
    }
    *mmx = mmx_int != 0;
}

// ---------------------------------------------------------------------------
// CPUID.ASM implementation on x86-64
// ---------------------------------------------------------------------------

#[cfg(target_arch = "x86_64")]
mod cpuid_impl {
    use core::arch::x86_64::__cpuid;

    /// CPUID.ASM's `CPUType` byte, initialised to 0 as the assembly's `.data`
    /// section does. The exported symbol is exactly `CPUType`.
    #[no_mangle]
    pub static mut CPUType: i8 = 0;

    /// CPUID.ASM's 19-byte `VendorID`, initialised to `"Not available"` plus
    /// six NUL bytes. The exported symbol is exactly `VendorID`.
    #[no_mangle]
    pub static mut VendorID: [u8; 19] = *b"Not available\0\0\0\0\0\0";

    #[no_mangle]
    pub unsafe extern "C" fn Detect_MMX_Availability() -> i32 {
        // Leaf 0 gives the vendor string and the highest basic leaf.
        let regs0 = __cpuid(0);
        VendorID[0..4].copy_from_slice(&regs0.ebx.to_le_bytes());
        VendorID[4..8].copy_from_slice(&regs0.edx.to_le_bytes());
        VendorID[8..12].copy_from_slice(&regs0.ecx.to_le_bytes());
        VendorID[12..16].copy_from_slice(b"    ");

        if regs0.eax < 1 {
            // The shipped path leaves CPUType at 4 when CPUID leaf 1 is absent.
            CPUType = 4;
            return 0;
        }

        // Leaf 1: family in EAX bits 8..11, MMX in EDX bit 23.
        let regs1 = __cpuid(1);
        let family = ((regs1.eax >> 8) & 0xF) as i8;
        CPUType = family;
        if family >= 5 && (regs1.edx & (1 << 23)) != 0 {
            1
        } else {
            0
        }
    }
}

#[cfg(not(target_arch = "x86_64"))]
compile_error!("cnc_getcpu only supports x86_64 (CPUID.ASM was x86)");

// ---------------------------------------------------------------------------
// C ABI for the differential harness
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_getcpu_detect_mmx() -> i32 {
    #[cfg(target_arch = "x86_64")]
    return cpuid_impl::Detect_MMX_Availability();
    #[cfg(not(target_arch = "x86_64"))]
    return 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_getcpu_cpu_type() -> i8 {
    #[cfg(target_arch = "x86_64")]
    return cpuid_impl::CPUType;
    #[cfg(not(target_arch = "x86_64"))]
    return 4;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_getcpu_vendor_id() -> *const i8 {
    #[cfg(target_arch = "x86_64")]
    return (*std::ptr::addr_of_mut!(cpuid_impl::VendorID)).as_ptr() as *const i8;
    #[cfg(not(target_arch = "x86_64"))]
    return core::ptr::null();
}

/// The size of the vendor ID array (19 bytes in CPUID.ASM).
#[no_mangle]
pub unsafe extern "C" fn cnc_getcpu_vendor_id_size() -> i32 {
    19
}

/// Run the translated `Get_CPU_Type` with an explicit vendor-copy length, so
/// the harness can compare every `strncpy` length against the C++ extraction.
#[no_mangle]
pub unsafe extern "C" fn cnc_getcpu_get_cpu_type(
    cpu_type: *mut i32,
    mmx: *mut i32,
    vendor_id: *mut i8,
    vendor_id_length: i32,
) {
    Get_CPU_Type_2(cpu_type, mmx, vendor_id, vendor_id_length);
}
