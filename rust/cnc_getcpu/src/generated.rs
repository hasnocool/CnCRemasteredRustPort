use std::ffi::{c_char};
pub unsafe fn Get_CPU_Type_2(
    cpu_type: *mut i32,
    mmx: *mut i32,
    mut vendor_id: *mut c_char,
    mut vendor_id_length: i32,
) {
    (*mmx) = (unsafe { detect_mmx_availability() });
    (*cpu_type) = (CPU_TYPE as i32);
    let mut vendor_ptr: *mut c_char =
        (&raw mut VENDOR_ID as *mut c_char);
    (unsafe {
        cnc_strncpy(
            vendor_id,
            (vendor_ptr).cast_const(),
            (vendor_id_length as usize),
        )
    });
}
pub unsafe fn __cpp2rust_init_globals() {}


// CPUID.ASM's closure, implemented by cnc_getcpu's Rust root on x86-64.
unsafe extern "C" {
    #[link_name = "Detect_MMX_Availability"]
    fn detect_mmx_availability() -> i32;
    #[link_name = "CPUType"]
    static mut CPU_TYPE: i8;
    #[link_name = "VendorID"]
    static mut VENDOR_ID: i8;
}
