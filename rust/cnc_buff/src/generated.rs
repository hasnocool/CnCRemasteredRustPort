use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct Buffer {
    BufferPtr: *mut c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_3(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_4(this: *mut Self, mut buffer: *const c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0)) {
            (*this).BufferPtr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).IsAllocated = true;
        }
    }
pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut c_char {
        return ((*this).BufferPtr as *mut c_char);
    }
pub unsafe fn Get_Buffer(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((*this).Size);
    }
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
pub unsafe fn copy_assign(this: *mut Self, buffer: *const Self) -> *mut Self {
        if ((unsafe { Buffer::to_pmutlibcc_void(&raw const (*buffer)) })
            != (this as *mut c_void))
        {
            if (*this).IsAllocated {
                {
                    let mut __p = (*this).BufferPtr;
                    if !__p.is_null() {
                        drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p as *mut c_char,
                            ((*this).Size as usize),
                        )))
                    }
                };
            }
            (*this).IsAllocated = false;
            (*this).BufferPtr = (*buffer).BufferPtr;
            (*this).Size = (*buffer).Size;
        }
        return &mut (*this);
    }
pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let mut __p = (*this).BufferPtr;
                if !__p.is_null() {
                    drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p as *mut c_char,
                            ((*this).Size as usize),
                        )))
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).IsAllocated = false;
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
