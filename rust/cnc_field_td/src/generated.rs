use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FieldClass {
    ID: [c_char; 4],
    DataType: u16,
    Size: u16,
    Data: *mut c_void,
    Next: *mut FieldClass,
}
impl FieldClass {
pub unsafe fn construct_1(this: *mut Self, mut id: *mut c_char, mut data: c_char) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 1_u16;
        (*this).Size = (::std::mem::size_of::<c_char>() as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_0 = { (*this).Data };
            let mut __tmp_1 = { ((&mut data as *mut c_char) as *const c_void) };
            let mut __tmp_2 = { ((*this).Size as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn construct_2(this: *mut Self, mut id: *mut c_char, mut data: u8) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 2_u16;
        (*this).Size = (::std::mem::size_of::<u8>() as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_3 = { (*this).Data };
            let mut __tmp_4 = { ((&mut data as *mut u8) as *const c_void) };
            let mut __tmp_5 = { ((*this).Size as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
            }
            __tmp_3
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn construct_3(this: *mut Self, mut id: *mut c_char, mut data: i16) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 3_u16;
        (*this).Size = (::std::mem::size_of::<i16>() as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_6 = { (*this).Data };
            let mut __tmp_7 = { ((&mut data as *mut i16) as *const c_void) };
            let mut __tmp_8 = { ((*this).Size as usize) };
            if __tmp_8 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, __tmp_8)
            }
            __tmp_6
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn construct_4(this: *mut Self, mut id: *mut c_char, mut data: u16) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 4_u16;
        (*this).Size = (::std::mem::size_of::<u16>() as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_9 = { (*this).Data };
            let mut __tmp_10 = { ((&mut data as *mut u16) as *const c_void) };
            let mut __tmp_11 = { ((*this).Size as usize) };
            if __tmp_11 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, __tmp_11)
            }
            __tmp_9
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn construct_5(this: *mut Self, mut id: *mut c_char, mut data: i32) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 5_u16;
        (*this).Size = (::std::mem::size_of::<i32>() as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_12 = { (*this).Data };
            let mut __tmp_13 = { ((&mut data as *mut i32) as *const c_void) };
            let mut __tmp_14 = { ((*this).Size as usize) };
            if __tmp_14 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, __tmp_14)
            }
            __tmp_12
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn construct_6(this: *mut Self, mut id: *mut c_char, mut data: u32) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 6_u16;
        (*this).Size = (::std::mem::size_of::<u32>() as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_15 = { (*this).Data };
            let mut __tmp_16 = { ((&mut data as *mut u32) as *const c_void) };
            let mut __tmp_17 = { ((*this).Size as usize) };
            if __tmp_17 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_16, __tmp_15, __tmp_17)
            }
            __tmp_15
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn construct_7(
        this: *mut Self,
        mut id: *mut c_char,
        mut data: *mut c_char,
    ) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 7_u16;
        (*this).Size = (((cnc_strlen((data).cast_const())).wrapping_add(1_usize)) as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_18 = { (*this).Data };
            let mut __tmp_19 = { (data as *const c_void) };
            let mut __tmp_20 = { ((*this).Size as usize) };
            if __tmp_20 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, __tmp_20)
            }
            __tmp_18
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn construct_8(
        this: *mut Self,
        mut id: *mut c_char,
        mut data: *mut c_void,
        mut length: i32,
    ) {
        (&raw mut (*this).ID).write([(0 as c_char); 4]);
        (&raw mut (*this).DataType).write(0_u16);
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (unsafe {
            let ___dest: *mut c_char = (*this).ID.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 4]>();
            cnc_strncpy(___dest, (id).cast_const(), ___n)
        });
        (*this).DataType = 20_u16;
        (*this).Size = (length as u16);
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        {
            let mut __tmp_21 = { (*this).Data };
            let mut __tmp_22 = { (data).cast_const() };
            let mut __tmp_23 = { ((*this).Size as usize) };
            if __tmp_23 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_22, __tmp_21, __tmp_23)
            }
            __tmp_21
        };
        (*this).Next = std::ptr::null_mut();
    }
pub unsafe fn Host_To_Net(this: *mut Self) {
        'switch: {
            match { ((*this).DataType as i32) } {
                __v if __v == 1 || __v == 2 || __v == 7 || __v == 20 => {
                    break 'switch;
                }
                __v if __v == 3 || __v == 4 => {
                    (*((*this).Data as *mut u16)) = u16::to_be((*((*this).Data as *mut u16)));
                    break 'switch;
                }
                __v if __v == 5 || __v == 6 => {
                    (*((*this).Data as *mut u32)) = u32::to_be((*((*this).Data as *mut u32)));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        (*this).DataType = u16::to_be((*this).DataType);
        (*this).Size = u16::to_be((*this).Size);
    }
pub unsafe fn Net_To_Host(this: *mut Self) {
        (*this).Size = u16::from_be((*this).Size);
        (*this).DataType = u16::from_be((*this).DataType);
        'switch: {
            match { ((*this).DataType as i32) } {
                __v if __v == 1 || __v == 2 || __v == 7 || __v == 20 => {
                    break 'switch;
                }
                __v if __v == 3 || __v == 4 => {
                    (*((*this).Data as *mut u16)) = u16::from_be((*((*this).Data as *mut u16)));
                    break 'switch;
                }
                __v if __v == 5 || __v == 6 => {
                    (*((*this).Data as *mut u32)) = u32::from_be((*((*this).Data as *mut u32)));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
}
impl Default for FieldClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FieldClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

impl FieldClass {
    /// `FieldClass(id, char)`: one signed byte.
    pub unsafe fn new_i8(this: *mut Self, id: *const std::ffi::c_char, data: i8) {
        FieldClass::construct_1(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, unsigned char)`.
    pub unsafe fn new_u8(this: *mut Self, id: *const std::ffi::c_char, data: u8) {
        FieldClass::construct_2(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, short)`.
    pub unsafe fn new_i16(this: *mut Self, id: *const std::ffi::c_char, data: i16) {
        FieldClass::construct_3(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, unsigned short)`.
    pub unsafe fn new_u16(this: *mut Self, id: *const std::ffi::c_char, data: u16) {
        FieldClass::construct_4(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, long)`: Win32 `long` is 32 bits, so the value is pinned
    /// to `i32` here -- the wire format carries exactly four bytes.
    pub unsafe fn new_i32(this: *mut Self, id: *const std::ffi::c_char, data: i32) {
        FieldClass::construct_5(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, unsigned long)`.
    pub unsafe fn new_u32(this: *mut Self, id: *const std::ffi::c_char, data: u32) {
        FieldClass::construct_6(this, id as *mut std::ffi::c_char, data)
    }

    /// The field's data bytes, as the wire carries them.
    pub unsafe fn data(this: *const Self) -> *const std::ffi::c_void {
        (*this).Data
    }

    /// The field's id (four characters, not null-terminated by contract).
    pub unsafe fn id(this: *const Self) -> *const std::ffi::c_char {
        (*this).ID.as_ptr()
    }

    /// The data type tag.
    pub unsafe fn data_type(this: *const Self) -> u16 {
        (*this).DataType
    }

    /// The data size, in bytes.
    pub unsafe fn size(this: *const Self) -> u16 {
        (*this).Size
    }

    /// `~FieldClass`: frees the value the constructor allocated.
    pub unsafe fn destroy_shim(this: &mut Self) {
        if !(this.Data).is_null() && (this.Size as usize) > 0 {
            drop(Vec::from_raw_parts(
                this.Data as *mut std::ffi::c_char,
                this.Size as usize,
                this.Size as usize,
            ));
            this.Data = std::ptr::null_mut();
        }
    }
}
