use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FieldClass {
    pub ID: [c_char; 4],
    pub DataType: u16,
    pub Size: u16,
    pub Data: *mut c_void,
    pub Next: *mut FieldClass,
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
#[repr(C)]
#[derive(Clone)]
pub struct PacketClass {
    pub Size: u16,
    pub ID: i16,
    pub Head: *mut FieldClass,
    pub Current: *mut FieldClass,
}
impl PacketClass {
pub unsafe fn construct_1(this: *mut Self, mut id: i16) {
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).ID).write(0_i16);
        (&raw mut (*this).Head).write(std::ptr::null_mut());
        (&raw mut (*this).Current).write(std::ptr::null_mut());
        (*this).Size = 0_u16;
        (*this).ID = id;
        (*this).Head = std::ptr::null_mut();
    }
pub unsafe fn construct_2(this: *mut Self, mut curbuf: *mut c_char) {
        (&raw mut (*this).Size).write(0_u16);
        (&raw mut (*this).ID).write(0_i16);
        (&raw mut (*this).Head).write(std::ptr::null_mut());
        (&raw mut (*this).Current).write(std::ptr::null_mut());
        let mut remaining_size: i32 = 0_i32;
        (*this).Size = std::ptr::read_unaligned(curbuf as *const u16);
        curbuf = (curbuf).wrapping_add((::std::mem::size_of::<u16>() as usize) as usize);
        (*this).Size = u16::from_be((*this).Size);
        (*this).ID = std::ptr::read_unaligned(curbuf as *const i16);
        curbuf = (curbuf).wrapping_add((::std::mem::size_of::<i16>() as usize) as usize);
        (*this).ID = ((u16::from_be(((*this).ID as u16))) as i16);
        (*this).Head = std::ptr::null_mut();
        remaining_size = (((*this).Size as i32) - (4));
        'loop_: while ((remaining_size) > (0)) {
            let mut field: *mut FieldClass = {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                
                __p
            };
            {
                let mut __tmp_0 = { (field as *mut c_void) };
                let mut __tmp_1 = { (curbuf as *const c_void) };
                if ((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                    (((::std::mem::size_of::<*mut c_void>() as usize).wrapping_mul(2_usize))
                        as usize),
                )) != 0
                {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_1,
                        __tmp_0,
                        ((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                            (((::std::mem::size_of::<*mut c_void>() as usize)
                                .wrapping_mul(2_usize)) as usize),
                        )),
                    )
                }
                __tmp_0
            };
            curbuf = (curbuf).wrapping_add(
                (((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                    (((::std::mem::size_of::<*mut c_void>() as usize).wrapping_mul(2_usize))
                        as usize),
                )) as usize) as usize,
            );
            remaining_size = ((remaining_size as usize).wrapping_sub(
                (((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                    (((::std::mem::size_of::<*mut c_void>() as usize).wrapping_mul(2_usize))
                        as usize),
                )) as usize),
            )) as i32;
            let mut size: i32 = ((u16::from_be((*field).Size)) as i32);
            (*field).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            {
                let mut __tmp_2 = { (*field).Data };
                let mut __tmp_3 = { (curbuf as *const c_void) };
                let mut __tmp_4 = { (size as usize) };
                if __tmp_4 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                }
                __tmp_2
            };
            curbuf = (curbuf).wrapping_add(size as usize);
            remaining_size -= size;
            let mut pad: i32 = (((4) - (((u16::from_be((*field).Size)) as i32) & (3))) & (3));
            curbuf = (curbuf).wrapping_add(pad as usize);
            remaining_size -= pad;
            (unsafe { FieldClass::Net_To_Host(&raw mut (*field)) });
            (unsafe { PacketClass::Add_Field_4(this, field) });
        }
    }
pub unsafe fn Add_Field_5(
        this: *mut Self,
        mut field: *mut c_char,
        mut data: c_char,
    ) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_1(__p, field, data);
                __p
            })
        });
    }
pub unsafe fn Add_Field_6(this: *mut Self, mut field: *mut c_char, mut data: u8) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_2(__p, field, data);
                __p
            })
        });
    }
pub unsafe fn Add_Field_7(this: *mut Self, mut field: *mut c_char, mut data: i16) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_3(__p, field, data);
                __p
            })
        });
    }
pub unsafe fn Add_Field_8(this: *mut Self, mut field: *mut c_char, mut data: u16) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_4(__p, field, data);
                __p
            })
        });
    }
pub unsafe fn Add_Field_9(this: *mut Self, mut field: *mut c_char, mut data: i32) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_5(__p, field, data);
                __p
            })
        });
    }
pub unsafe fn Add_Field_10(this: *mut Self, mut field: *mut c_char, mut data: u32) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_6(__p, field, data);
                __p
            })
        });
    }
pub unsafe fn Add_Field_11(
        this: *mut Self,
        mut field: *mut c_char,
        mut data: *mut c_char,
    ) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_7(__p, field, data);
                __p
            })
        });
    }
pub unsafe fn Add_Field_12(
        this: *mut Self,
        mut field: *mut c_char,
        mut data: *mut c_void,
        mut length: i32,
    ) {
        (unsafe {
            PacketClass::Add_Field_4(this, {
                let __p: *mut FieldClass = Box::leak(Box::new(std::mem::zeroed()));
                FieldClass::construct_8(__p, field, data, length);
                __p
            })
        });
    }
pub unsafe fn Add_Field_4(this: *mut Self, mut field: *mut FieldClass) {
        (*field).Next = (*this).Head;
        (*this).Head = field;
    }
pub unsafe fn Create_Comms_Packet(this: *mut Self, size: *mut i32) -> *mut c_char {
        let mut current: *mut FieldClass = std::ptr::null_mut();
        (*size) = 4;
        current = (*this).Head;
        'loop_: while !(current).is_null() {
            'for_body: {
                (*size) += ((((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                    (((::std::mem::size_of::<*mut c_void>() as usize).wrapping_mul(2_usize))
                        as usize),
                )) as u16) as i32);
                (*size) += ((*current).Size as i32);
                (*size) += (((4) - ((*size) & (3))) & (3));
            }
            current = (*current).Next;
        }
        let mut retval: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*size) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        let mut curbuf: *mut c_char = retval;
        std::ptr::write_unaligned(curbuf as *mut u16, ((u16::to_be(((*size) as u16))) as u16));
        curbuf = (curbuf).wrapping_add((::std::mem::size_of::<u16>() as usize) as usize);
        std::ptr::write_unaligned(curbuf as *mut i16, ((u16::to_be(((*this).ID as u16))) as i16));
        curbuf = (curbuf).wrapping_add((::std::mem::size_of::<i16>() as usize) as usize);
        current = (*this).Head;
        'loop_: while !(current).is_null() {
            'for_body: {
                (unsafe { FieldClass::Host_To_Net(&raw mut (*current)) });
                {
                    let mut __tmp_5 = { (curbuf as *mut c_void) };
                    let mut __tmp_6 = { (current as *const c_void) };
                    if ((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                        (((::std::mem::size_of::<*mut c_void>() as usize)
                            .wrapping_mul(2_usize)) as usize),
                    )) != 0
                    {
                        ::std::ptr::copy_nonoverlapping(
                            __tmp_6,
                            __tmp_5,
                            ((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                                (((::std::mem::size_of::<*mut c_void>() as usize)
                                    .wrapping_mul(2_usize))
                                    as usize),
                            )),
                        )
                    }
                    __tmp_5
                };
                curbuf = (curbuf).wrapping_add(
                    (((::std::mem::size_of::<FieldClass>() as usize).wrapping_sub(
                        (((::std::mem::size_of::<*mut c_void>() as usize)
                            .wrapping_mul(2_usize)) as usize),
                    )) as usize) as usize,
                );
                {
                    let mut __tmp_7 = { (curbuf as *mut c_void) };
                    let mut __tmp_8 = { ((*current).Data).cast_const() };
                    let mut __tmp_9 = { ((u16::from_be((*current).Size)) as usize) };
                    if __tmp_9 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, __tmp_9)
                    }
                    __tmp_7
                };
                curbuf = (curbuf).wrapping_add(((u16::from_be((*current).Size)) as i32) as usize);
                let mut pad: i32 = (((4) - (((u16::from_be((*current).Size)) as i32) & (3))) & (3));
                if (pad != 0) {
                    {
                        let mut __tmp_10 = { (curbuf as *mut c_void) };
                        let mut byte_0 = __tmp_10 as *mut u8;
                        for offset in 0..(pad as usize) {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_10
                    };
                    curbuf = (curbuf).wrapping_add(pad as usize);
                }
                (unsafe { FieldClass::Net_To_Host(&raw mut (*current)) });
            }
            current = (*current).Next;
        }
        return (retval);
    }
pub unsafe fn Find_Field(this: *mut Self, mut id: *mut c_char) -> *mut FieldClass {
        {
            let mut current: *mut FieldClass = (*this).Head;
            'loop_: while !(current).is_null() {
                'for_body: {
                    if ((cnc_strncmp(
                        (id).cast_const(),
                        ((*current).ID.as_mut_ptr()).cast_const(),
                        4_usize,
                    )) == (0))
                    {
                        return current;
                    }
                }
                current = (*current).Next;
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Field_14(
        this: *mut Self,
        mut id: *mut c_char,
        data: *mut c_char,
    ) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            (*data) = std::ptr::read_unaligned(((*field).Data) as *const c_char);
        }
        return (if !(field).is_null() { true } else { false });
    }
pub unsafe fn Get_Field_15(this: *mut Self, mut id: *mut c_char, data: *mut u8) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            (*data) = std::ptr::read_unaligned(((*field).Data) as *const u8);
        }
        return (if !(field).is_null() { true } else { false });
    }
pub unsafe fn Get_Field_16(this: *mut Self, mut id: *mut c_char, data: *mut i16) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            (*data) = std::ptr::read_unaligned(((*field).Data) as *const i16);
        }
        return (if !(field).is_null() { true } else { false });
    }
pub unsafe fn Get_Field_17(this: *mut Self, mut id: *mut c_char, data: *mut u16) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            (*data) = std::ptr::read_unaligned(((*field).Data) as *const u16);
        }
        return (if !(field).is_null() { true } else { false });
    }
pub unsafe fn Get_Field_18(this: *mut Self, mut id: *mut c_char, data: *mut i32) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            (*data) = std::ptr::read_unaligned(((*field).Data) as *const i32);
        }
        return (if !(field).is_null() { true } else { false });
    }
pub unsafe fn Get_Field_20(
        this: *mut Self,
        mut id: *mut c_char,
        mut data: *mut c_char,
    ) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            (unsafe { cnc_strcpy(data, ((*field).Data as *mut c_char).cast_const()) });
        }
        return (if !(field).is_null() { true } else { false });
    }
pub unsafe fn Get_Field_19(this: *mut Self, mut id: *mut c_char, data: *mut u32) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            (*data) = std::ptr::read_unaligned(((*field).Data) as *const u32);
        }
        return (if !(field).is_null() { true } else { false });
    }
pub unsafe fn Get_Field_21(
        this: *mut Self,
        mut id: *mut c_char,
        mut data: *mut c_void,
        length: *mut i32,
    ) -> bool {
        let mut field: *mut FieldClass = (unsafe { PacketClass::Find_Field(this, id) });
        if !(field).is_null() {
            {
                let mut __tmp_11 = { ((*field).Data).cast_const() };
                let mut __tmp_12 = {
                    ((if ((((*field).Size) as i32) < (*length)) {
                        (((*field).Size) as i32)
                    } else {
                        (*length)
                    }) as usize)
                };
                if __tmp_12 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_11, data, __tmp_12)
                }
                data
            };
            (*length) = ((*field).Size as i32);
        }
        return (if !(field).is_null() { true } else { false });
    }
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

pub unsafe fn __cpp2rust_init_globals() {}
