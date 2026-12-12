use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe trait FileClass {
    unsafe fn File_Name(&self) -> *const c_char;
    unsafe fn Set_Name(&mut self, filename: *const c_char) -> *const c_char;
    unsafe fn Create(&mut self) -> i32;
    unsafe fn Delete(&mut self) -> i32;
    unsafe fn Is_Available(&mut self, forced: i32) -> i32;
    unsafe fn Is_Open(&self) -> i32;
    unsafe fn Open_8(&mut self, filename: *const c_char, rights: i32) -> i32;
    unsafe fn Open_9(&mut self, rights: i32) -> i32;
    unsafe fn Read(&mut self, buffer: *mut c_void, size: i32) -> i32;
    unsafe fn Seek(&mut self, pos: i32, dir: i32) -> i32;
    unsafe fn Size(&mut self) -> i32;
    unsafe fn Write(&mut self, buffer: *const c_void, size: i32) -> i32;
    unsafe fn Close(&mut self);
    unsafe fn Get_Date_Time(&mut self) -> u32 {
        return ((0) as u32);
    }
    unsafe fn Set_Date_Time(&mut self, _a0: u32) -> bool {
        return (false);
    }
    unsafe fn Error(&mut self, error: i32, canretry: i32, filename: *const c_char);
    unsafe fn to_pconstlibcc_char(this: *mut Self) -> *const c_char {
        return (unsafe { (*(this).cast_const()).File_Name() });
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct RAMFileClass {
    pub Buffer: *mut c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Offset: i32,
    pub Access: i32,
    pub IsOpen: bool,
    pub IsAllocated: bool,
}
impl RAMFileClass {
pub unsafe fn construct(this: *mut Self, mut buffer: *mut c_void, mut len: i32) {
        (&raw mut (*this).Buffer).write((buffer as *mut c_char));
        (&raw mut (*this).MaxLength).write(len);
        (&raw mut (*this).Length).write(len);
        (&raw mut (*this).Offset).write(0);
        (&raw mut (*this).Access).write(1);
        (&raw mut (*this).IsOpen).write(false);
        (&raw mut (*this).IsAllocated).write(false);
        if ((buffer).is_null()) && ((len) > (0)) {
            (*this).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(len as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            (*this).IsAllocated = true;
        }
    }
pub unsafe fn File_Name(this: *const Self) -> *const c_char {
        return (c"UNKNOWN").as_ptr();
    }
pub unsafe fn Set_Name(this: *mut Self, mut _a0: *const c_char) -> *const c_char {
        return (unsafe { RAMFileClass::File_Name((this).cast_const()) });
    }
pub unsafe fn Get_Date_Time(this: *mut Self) -> u32 {
        return ((0) as u32);
    }
pub unsafe fn Set_Date_Time(this: *mut Self, mut _a0: u32) -> bool {
        return (true);
    }
pub unsafe fn Error(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: *const c_char) {
    }
pub unsafe fn to_pconstlibcc_char(this: *mut Self) -> *const c_char {
        return (unsafe { RAMFileClass::File_Name((this).cast_const()) });
    }
pub unsafe fn Create(this: *mut Self) -> i32 {
        if !((unsafe { RAMFileClass::Is_Open((this).cast_const()) }) != 0) {
            (*this).Length = 0;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Delete(this: *mut Self) -> i32 {
        if !((unsafe { RAMFileClass::Is_Open((this).cast_const()) }) != 0) {
            (*this).Length = 0;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Is_Available(this: *mut Self, mut _a0: i32) -> i32 {
        return ((true) as i32);
    }
pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return (((*this).IsOpen) as i32);
    }
pub unsafe fn Open_9(this: *mut Self, mut _a0: *const c_char, mut access: i32) -> i32 {
        return (unsafe { RAMFileClass::Open_10(this, access) });
    }
pub unsafe fn Open_10(this: *mut Self, mut access: i32) -> i32 {
        if (((*this).Buffer).is_null())
            || ((unsafe { RAMFileClass::Is_Open((this).cast_const()) }) != 0)
        {
            return ((false) as i32);
        }
        (*this).Offset = 0;
        (*this).Access = access;
        (*this).IsOpen = true;
        'switch: {
            match { access } {
                __v if __v == 2 => {
                    (*this).Length = 0;
                    break 'switch;
                }
                __v if __v == ((1) | (2)) => {
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe { RAMFileClass::Is_Open((this).cast_const()) });
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        if ((((*this).Buffer).is_null()) || ((buffer).is_null())) || ((size) == (0)) {
            return (0);
        }
        let mut hasopened: bool = false;
        if !((unsafe { RAMFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe { RAMFileClass::Open_10(this, 1) });
            hasopened = true;
        } else {
            if ((((*this).Access) & (1)) == (0)) {
                return (0);
            }
        }
        let mut tocopy: i32 = if ((size) < (((*this).Length) - ((*this).Offset))) {
            size
        } else {
            (((*this).Length) - ((*this).Offset))
        };
        {
            let mut __tmp_0 = {
                ((&mut (*(*this).Buffer.offset(((*this).Offset) as isize)) as *mut c_char)
                    as *const c_void)
            };
            let mut __tmp_1 = { (tocopy as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
            }
            buffer
        };
        (*this).Offset += tocopy;
        if hasopened {
            (unsafe { RAMFileClass::Close(this) });
        }
        return (tocopy);
    }
pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if (((*this).Buffer).is_null())
            || (!((unsafe { RAMFileClass::Is_Open((this).cast_const()) }) != 0))
        {
            return ((*this).Offset);
        }
        let mut maxoffset: i32 = (*this).Length;
        if ((((*this).Access) & (2)) != (0)) {
            maxoffset = (*this).MaxLength;
        }
        'switch: {
            match { dir } {
                __v if __v == 1 /* SEEK_CUR */ => {
                    (*this).Offset += pos;
                    break 'switch;
                }
                __v if __v == 0 /* SEEK_SET */ => {
                    (*this).Offset = ((0) + (pos));
                    break 'switch;
                }
                __v if __v == 2 /* SEEK_END */ => {
                    (*this).Offset = ((maxoffset) + (pos));
                    break 'switch;
                }
                _ => {}
            }
        };
        if (((*this).Offset) < (0)) {
            (*this).Offset = 0;
        }
        if (((*this).Offset) > (maxoffset)) {
            (*this).Offset = maxoffset;
        }
        if (((*this).Offset) > ((*this).Length)) {
            (*this).Length = (*this).Offset;
        }
        return ((*this).Offset);
    }
pub unsafe fn Size(this: *mut Self) -> i32 {
        return ((*this).Length);
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        if ((((*this).Buffer).is_null()) || ((buffer).is_null())) || ((size) == (0)) {
            return (0);
        }
        let mut hasopened: bool = false;
        if !((unsafe { RAMFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe { RAMFileClass::Open_10(this, 2) });
            hasopened = true;
        } else {
            if ((((*this).Access) & (2)) == (0)) {
                return (0);
            }
        }
        let mut maxwrite: i32 = (((*this).MaxLength) - ((*this).Offset));
        let mut towrite: i32 = if ((size) < (maxwrite)) {
            size
        } else {
            maxwrite
        };
        {
            let mut __tmp_2 = {
                ((&mut (*(*this).Buffer.offset(((*this).Offset) as isize)) as *mut c_char)
                    as *mut c_void)
            };
            let mut __tmp_3 = { (towrite as usize) };
            if __tmp_3 != 0 {
                ::std::ptr::copy_nonoverlapping(buffer, __tmp_2, __tmp_3)
            }
            __tmp_2
        };
        (*this).Offset += towrite;
        if (((*this).Offset) > ((*this).Length)) {
            (*this).Length = (*this).Offset;
        }
        if hasopened {
            (unsafe { RAMFileClass::Close(this) });
        }
        return (towrite);
    }
pub unsafe fn Close(this: *mut Self) {
        (*this).IsOpen = false;
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
