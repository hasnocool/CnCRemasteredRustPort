extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn Get_CPU_Type_2(
    cpu_type: *mut i32,
    mmx: *mut i32,
    mut vendor_id: *mut libc::c_char,
    mut vendor_id_length: i32,
) {
    (*mmx) = (unsafe { Detect_MMX_Availability_3() });
    (*cpu_type) = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CPUType_0)) as i32);
    let mut vendor_ptr: *mut libc::c_char =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VendorID_1))[(0) as usize]
            as *mut libc::c_char);
    (unsafe {
        strncpy_4(
            vendor_id,
            (vendor_ptr).cast_const(),
            (vendor_id_length as usize),
        )
    });
}
pub unsafe fn __cpp2rust_init_globals() {}
