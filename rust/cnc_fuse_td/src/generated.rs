use std::ffi::{c_char, c_void};
pub unsafe fn Coord_X_0(mut coord: u32) -> i32 {
    return (((((((coord) as i32) as i64) & (65535_i64)) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_1(mut coord: u32) -> i32 {
    return (((((coord) as u32) >> (16)) as i16) as i32);
}
pub unsafe fn MIN_2(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
pub unsafe fn MAX_3(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileClass {
    pub Rights: i32,
    pub Handle: *mut c_void,
    pub Filename: *const c_char,
    pub Allocated: bool,
}
impl FileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        (unsafe { FileClass::Set_Name(this, filename) });
    }
    pub unsafe fn File_Name(this: *const Self) -> *const c_char {
        return ((*this).Filename);
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const c_char,
    ) -> *const c_char {
        if (!(((*this).Filename).is_null())) && ((*this).Allocated) {
            cnc_free((((*this).Filename as *mut c_char) as *mut c_void));
            (*this).Filename = std::ptr::null();
            (*this).Allocated = false;
        }
        if (filename).is_null() {
            return std::ptr::null();
        }
        (*this).Filename = (cnc_strdup(filename)).cast_const();
        (*this).Allocated = true;
        return ((*this).Filename);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        }
        if (forced != 0) {
            (unsafe { FileClass::Open_8(this, 1) });
            (unsafe { FileClass::Close(this) });
            return ((true) as i32);
        }
        let mut probe: *mut c_void = cnc_fopen((*this).Filename, c"rb".as_ptr());
        if (probe).is_null() {
            return ((false) as i32);
        }
        cnc_fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Open_7(
        this: *mut Self,
        mut filename: *const c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { FileClass::Set_Name(this, filename) });
        return (unsafe { FileClass::Open_8(this, rights) });
    }
    pub unsafe fn Open_8(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { FileClass::Close(this) });
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        (*this).Rights = rights;
        let mut mode: *const c_char = std::ptr::null();
        'switch: {
            match { rights } {
                __v if __v == 1 => {
                    mode = c"rb".as_ptr();
                    break 'switch;
                }
                __v if __v == 2 => {
                    mode = c"wb".as_ptr();
                    break 'switch;
                }
                __v if __v == ((1) | (2)) => {
                    mode = c"rb+".as_ptr();
                    break 'switch;
                }
                _ => {
                    return ((false) as i32);
                }
            }
        };
        (*this).Handle = cnc_fopen((*this).Filename, mode);
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut got: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_8(this, 1) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        got = ((cnc_fread(buffer, 1_usize, (size as usize), (*this).Handle)) as i32);
        cnc_fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { FileClass::Close(this) });
        }
        return (got);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        let mut got: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_8(this, 2) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        got = ((cnc_fwrite(buffer, 1_usize, (size as usize), (*this).Handle)) as i32);
        cnc_fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { FileClass::Close(this) });
        }
        return (got);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            return (-1_i32);
        }
        if ((cnc_fseek((*this).Handle, (pos as i64) as i64, dir)) != (0)) {
            return (-1_i32);
        }
        return ((cnc_ftell((*this).Handle) as i64) as i32);
    }
    pub unsafe fn Size(this: *mut Self) -> i32 {
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if ((*this).Filename).is_null() {
                return (0);
            }
            let mut probe: *mut c_void = cnc_fopen((*this).Filename, c"rb".as_ptr());
            if (probe).is_null() {
                return (0);
            }
            cnc_fseek(probe, 0_i64 as i64, 2 /* SEEK_END */);
            let mut size: i32 = ((cnc_ftell(probe) as i64) as i32);
            cnc_fclose(probe);
            return (size);
        }
        let mut pos: i32 = (unsafe { FileClass::Seek(this, 0, 1 /* SEEK_CUR */) });
        let mut end: i32 = (unsafe { FileClass::Seek(this, 0, 2 /* SEEK_END */) });
        (unsafe { FileClass::Seek(this, pos, 0 /* SEEK_SET */) });
        return (end);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            cnc_fclose((*this).Handle);
            (*this).Handle = (std::ptr::null_mut());
        }
    }
    pub unsafe fn Error(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: *const c_char) {
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FuseClass {
    pub Timer: u8,
    pub Arming: u8,
    pub HeadTo: u32,
    pub Proximity: i16,
}
impl Default for FuseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FuseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl FuseClass {
pub unsafe fn Fuse_Target(this: *mut Self) -> u32 {
        return ((*this).HeadTo);
    }
pub unsafe fn Arm_Fuse(
        this: *mut Self,
        mut location: u32,
        mut target: u32,
        mut timeto: i32,
        mut arming: i32,
    ) {
        timeto = (unsafe { MAX_3(timeto, arming) });
        (*this).Timer = ((unsafe { MIN_2(timeto, 255) }) as u8);
        (*this).Arming = ((unsafe { MIN_2(arming, 255) }) as u8);
        (*this).HeadTo = target;
        (*this).Proximity = ((unsafe { Distance_4(location, target) }) as i16);
    }
pub unsafe fn Fuse_Checkup(this: *mut Self, mut newlocation: u32) -> bool {
        let mut proximity: i32 = 0_i32;
        if ((*this).Timer != 0) {
            (*this).Timer.postfix_dec();
        }
        if ((*this).Arming != 0) {
            (*this).Arming.postfix_dec();
        } else {
            if !((*this).Timer != 0) {
                return (true);
            }
            proximity = (unsafe { Distance_4(newlocation, (*this).HeadTo) });
            if ((proximity) < (16)) {
                return (true);
            }
            if ((proximity) < (256)) && ((proximity) > ((*this).Proximity as i32)) {
                return (true);
            }
            (*this).Proximity = (proximity as i16);
        }
        return (false);
    }
pub unsafe fn Fuse_Write(this: *mut Self, file: *mut FileClass) {
        (unsafe {
            let _buffer: *const c_void =
                ((&mut (*this).Timer as *mut u8) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const c_void =
                ((&mut (*this).Arming as *mut u8) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const c_void =
                ((&mut (*this).HeadTo as *mut u32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const c_void =
                ((&mut (*this).Proximity as *mut i16) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i16>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
    }
pub unsafe fn Fuse_Read(this: *mut Self, file: *mut FileClass) {
        (unsafe {
            let _buffer: *mut c_void =
                ((&mut (*this).Timer as *mut u8) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *mut c_void =
                ((&mut (*this).Arming as *mut u8) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *mut c_void =
                ((&mut (*this).HeadTo as *mut u32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *mut c_void =
                ((&mut (*this).Proximity as *mut i16) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i16>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
    }
}

pub unsafe fn Distance_4(mut coord1: u32, mut coord2: u32) -> i32 {
    // Routed onto the already-migrated `COORD.CPP` crate rather than
    // duplicated here: `cnc_coord::distance` is this same near-metric.
    return cnc_coord::distance(coord1, coord2);
}
pub unsafe fn __cpp2rust_init_globals() {}
