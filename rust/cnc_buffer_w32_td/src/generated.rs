use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct BufferClass {
    pub Buffer: *mut c_void,
    pub Size: i32,
    pub Allocated: i32,
}
impl BufferClass {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        if !(buffer).is_null() {
            (*this).Buffer = ((buffer as *mut u8) as *mut c_void);
            (*this).Allocated = 0;
        } else {
            (*this).Buffer = (({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).Allocated = 1;
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        (*this).Buffer = (({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        (*this).Allocated = 1;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

impl BufferClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).Buffer = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).Allocated = 0;
    }
    pub unsafe fn destroy_buffer(this: *mut Self) {
        if ((*this).Allocated != 0) && !((*this).Buffer).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).Buffer as *mut u8,
                (*this).Size as usize,
                (*this).Size as usize,
            ));
        }
    }
}
