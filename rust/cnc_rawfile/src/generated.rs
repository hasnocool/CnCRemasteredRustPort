use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct cnc_errno_slot_0_SyncCell<T>(T);
impl<T> std::ops::Deref for cnc_errno_slot_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for cnc_errno_slot_0_SyncCell<T> {}
unsafe impl<T> Send for cnc_errno_slot_0_SyncCell<T> {}

unsafe fn __static_init_cnc_errno_slot_0() -> cnc_errno_slot_0_SyncCell<i32> {
    cnc_errno_slot_0_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static cnc_errno_slot_0: std::sync::OnceLock<cnc_errno_slot_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn cnc_errno_slot_0_get() -> &'static i32 {
    &cnc_errno_slot_0.get_or_init(|| unsafe { __static_init_cnc_errno_slot_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn cnc_errno_slot_0_get_mut() -> &'static mut i32 {
    let cell = cnc_errno_slot_0.get_or_init(|| unsafe { __static_init_cnc_errno_slot_0() });
    &mut (*(cell as *const cnc_errno_slot_0_SyncCell<i32> as *mut cnc_errno_slot_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Hard_Error_Occured_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Hard_Error_Occured_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Hard_Error_Occured_1_SyncCell<T> {}
unsafe impl<T> Send for Hard_Error_Occured_1_SyncCell<T> {}

unsafe fn __static_init_Hard_Error_Occured_1() -> Hard_Error_Occured_1_SyncCell<i16> {
    Hard_Error_Occured_1_SyncCell(unsafe {  0_i16
    })
}

/// The static, initialised exactly once.
pub static Hard_Error_Occured_1: std::sync::OnceLock<Hard_Error_Occured_1_SyncCell<i16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Hard_Error_Occured_1_get() -> &'static i16 {
    &Hard_Error_Occured_1.get_or_init(|| unsafe { __static_init_Hard_Error_Occured_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Hard_Error_Occured_1_get_mut() -> &'static mut i16 {
    let cell = Hard_Error_Occured_1.get_or_init(|| unsafe { __static_init_Hard_Error_Occured_1() });
    &mut (*(cell as *const Hard_Error_Occured_1_SyncCell<i16> as *mut Hard_Error_Occured_1_SyncCell<i16>)).0
}
pub unsafe fn _dos_open_2(
    mut name: *const c_char,
    mut flags: i32,
    mut out: *mut *mut c_void,
) -> i32 {
    if (((flags) & (64)) != 0) {
        (*out) = cnc_fopen(name, c"r+b".as_ptr());
        if (*out).is_null() {
            (*out) = cnc_fopen(name, c"w+b".as_ptr());
        }
    } else {
        (*out) = cnc_fopen(name, c"rb".as_ptr());
    }
    if (*out).is_null() {
        (*cnc_errno_slot_0_get_mut()) =
            cnc_errno();
        return (1);
    }
    return (0);
}
pub unsafe fn _dos_creat_3(
    mut name: *const c_char,
    mut _a1: i32,
    mut out: *mut *mut c_void,
) -> i32 {
    (*out) = cnc_fopen(name, c"wb".as_ptr());
    if (*out).is_null() {
        (*cnc_errno_slot_0_get_mut()) =
            cnc_errno();
        return (1);
    }
    return (0);
}
pub unsafe fn _dos_read_4(
    mut handle: *mut c_void,
    mut buffer: *mut c_void,
    mut count: u32,
    mut actual: *mut u32,
) -> i32 {
    (*actual) = ((cnc_fread(buffer, 1_usize, (count as usize), handle)) as u32);
    return (0);
}
pub unsafe fn _dos_write_5(
    mut handle: *mut c_void,
    mut buffer: *const c_void,
    mut count: u32,
    mut actual: *mut u32,
) -> i32 {
    (*actual) = ((cnc_fwrite(buffer, 1_usize, (count as usize), handle)) as u32);
    if ((*actual) != (count)) {
        (*cnc_errno_slot_0_get_mut()) =
            cnc_errno();
        return (1);
    }
    return (0);
}
pub unsafe fn _dos_close_6(mut handle: *mut c_void) -> i32 {
    return (cnc_fclose(handle));
}
pub unsafe fn filelength_7(mut handle: *mut c_void) -> i32 {
    let mut here: i32 = ((cnc_ftell(handle) as i64) as i32);
    let mut end: i32 = 0_i32;
    if ((here) < (0)) {
        return (-1_i32);
    }
    if ((cnc_fseek(handle, 0_i64 as i64, 2 /* SEEK_END */)) != (0)) {
        return (-1_i32);
    }
    end = ((cnc_ftell(handle) as i64) as i32);
    cnc_fseek(
        handle,
        ((here as i32) as i64) as i64,
        0 /* SEEK_SET */,
    );
    return (end);
}
pub unsafe fn lseek_8(mut handle: *mut c_void, mut pos: i32, mut dir: i32) -> i32 {
    if ((cnc_fseek(handle, ((pos as i32) as i64) as i64, dir)) != (0)) {
        return (-1_i32);
    }
    return ((cnc_ftell(handle) as i64) as i32);
}
pub unsafe fn _dos_getftime_9(
    mut handle: *mut c_void,
    mut date: *mut u16,
    mut time: *mut u16,
) -> i32 {
    return (unsafe { cnc_dos_getftime(handle, date, time) });
}
pub unsafe fn _dos_setftime_11(mut handle: *mut c_void, mut date: u16, mut time: u16) -> i32 {
    return (unsafe { cnc_dos_setftime(handle, date, time) });
}
#[repr(C)]

pub struct RawFileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    pub BiasLength: i32,
    pub Handle: *mut c_void,
    pub Filename: *const c_char,
    pub Date: u16,
    pub Time: u16,
    pub Allocated: bool,
}
impl RawFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Rights).write(0);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(filename);
        (&raw mut (*this).Date).write(0_u16);
        (&raw mut (*this).Time).write(0_u16);
        (&raw mut (*this).Allocated).write(false);
    }
pub unsafe fn Get_File_Handle(this: *mut Self) -> *mut c_void {
        return ((*this).Handle);
    }
unsafe fn Transfer_Block_Size(this: *mut Self) -> i32 {
        return (((((((2147483647_u32).wrapping_mul((2_u32 as u32)) as u32)
            .wrapping_add((1_u32 as u32))) as i32) as i64)
            - (16_i64)) as i32);
    }
pub unsafe fn File_Name(this: *const Self) -> *const c_char {
        return ((*this).Filename);
    }
pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
pub unsafe fn Error(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: *const c_char) {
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
        (unsafe { RawFileClass::Bias(this, 0, -1_i32) });
        (*this).Filename = (cnc_strdup(filename)).cast_const();
        if ((*this).Filename).is_null() {
            (unsafe { RawFileClass::Error(this, 12, (false as i32), filename) });
        }
        (*this).Allocated = true;
        return ((*this).Filename);
    }
pub unsafe fn Open_12(
        this: *mut Self,
        mut filename: *const c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { RawFileClass::Set_Name(this, filename) });
        return (unsafe { RawFileClass::Open_13(this, rights) });
    }
pub unsafe fn Open_13(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { RawFileClass::Error(this, 2, (false as i32), std::ptr::null()) });
        }
        (*this).Rights = rights;
        'loop_: while true {
            (*Hard_Error_Occured_1_get_mut()) = 0_i16;
            'switch: {
                match { rights } {
                    __v if __v == 1 => {
                        (unsafe {
                            let _name: *const c_char = (*this).Filename;
                            let _out: *mut *mut c_void =
                                (&mut (*this).Handle as *mut *mut c_void);
                            _dos_open_2(_name, ((0) | (0)), _out)
                        });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (unsafe {
                            let _name: *const c_char = (*this).Filename;
                            let _out: *mut *mut c_void =
                                (&mut (*this).Handle as *mut *mut c_void);
                            _dos_creat_3(_name, 0, _out)
                        });
                        break 'switch;
                    }
                    __v if __v == ((1) | (2)) => {
                        (unsafe {
                            let _name: *const c_char = (*this).Filename;
                            let _out: *mut *mut c_void =
                                (&mut (*this).Handle as *mut *mut c_void);
                            _dos_open_2(_name, (((2) | (64)) | (0)), _out)
                        });
                        break 'switch;
                    }
                    _ => {
                        (*cnc_errno_slot_0_get_mut()) =
                            22;
                        break 'switch;
                    }
                }
            };
            if (((*this).BiasStart) != (0)) || (((*this).BiasLength) != (-1_i32)) {
                (unsafe { RawFileClass::Seek(this, 0, 0 /* SEEK_SET */) });
            }
            if ((*this).Handle).is_null() {
                if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*Hard_Error_Occured_1_get_mut())
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                } else {
                    if ((*cnc_errno_slot_0_get_mut())
                        == (2))
                    {
                        (unsafe {
                            let _arg2: *const c_char = (*this).Filename;
                            RawFileClass::Error(this, 2, (true as i32), _arg2)
                        });
                    } else {
                        (unsafe {
                            let _arg2: *const c_char = (*this).Filename;
                            RawFileClass::Error(
                                this,
                                (*cnc_errno_slot_0_get_mut()),
                                (false as i32),
                                _arg2,
                            )
                        });
                    }
                }
                continue 'loop_;
            }
            break;
        }
        return ((true) as i32);
    }
pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        let mut open_failed: bool = false;
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        }
        if (forced != 0) {
            (unsafe { RawFileClass::Open_13(this, 1) });
            (unsafe { RawFileClass::Close(this) });
            return ((true) as i32);
        }
        'loop_: while true {
            (*Hard_Error_Occured_1_get_mut()) = 0_i16;
            open_failed = ((unsafe {
                let _name: *const c_char = (*this).Filename;
                let _out: *mut *mut c_void = (&mut (*this).Handle as *mut *mut c_void);
                _dos_open_2(_name, ((0) | (0)), _out)
            }) != 0);
            if (open_failed)
                && ((*cnc_errno_slot_0_get_mut())
                    == (2))
            {
                return ((false) as i32);
            }
            if (open_failed)
                && ((*cnc_errno_slot_0_get_mut())
                    == (13))
            {
                (unsafe {
                    let _arg2: *const c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        (*cnc_errno_slot_0_get_mut()),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            }
            if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                (unsafe {
                    let _arg2: *const c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*Hard_Error_Occured_1_get_mut())
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if open_failed {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*cnc_errno_slot_0_get_mut()),
                            (false as i32),
                            _arg2,
                        )
                    });
                }
            }
            if !(open_failed) {
                break;
            };
        }
        if ((unsafe { _dos_close_6((*this).Handle) }) != 0) {
            (unsafe {
                let _arg2: *const c_char = (*this).Filename;
                RawFileClass::Error(
                    this,
                    (*cnc_errno_slot_0_get_mut()),
                    (false as i32),
                    _arg2,
                )
            });
        }
        (*this).Handle = (std::ptr::null_mut());
        return ((true) as i32);
    }
pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            'loop_: while true {
                (*Hard_Error_Occured_1_get_mut()) = 0_i16;
                if ((unsafe { _dos_close_6((*this).Handle) }) != 0) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*cnc_errno_slot_0_get_mut()),
                            (false as i32),
                            _arg2,
                        )
                    });
                }
                if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*Hard_Error_Occured_1_get_mut())
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                    continue 'loop_;
                }
                break;
            }
            (*this).Handle = (std::ptr::null_mut());
        }
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { RawFileClass::Open_13(this, 1) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        if (((*this).BiasLength) != (-1_i32)) {
            let mut remainder: i32 =
                (((*this).BiasLength) - (unsafe { RawFileClass::Seek(this, 0, 1 /* SEEK_CUR */) }));
            size = if ((size) < (remainder)) {
                size
            } else {
                remainder
            };
        }
        let mut readresult: i32 = 0_i32;
        'loop_: while (size != 0) {
            let mut desired: u32 = 0_u32;
            let mut actual: u32 = 0_u32;
            desired = (if ((size as i64) < (32000_i64)) {
                (size as i64)
            } else {
                32000_i64
            } as u32);
            (*Hard_Error_Occured_1_get_mut()) = 0_i16;
            readresult = (unsafe {
                _dos_read_4((*this).Handle, buffer, desired, (&mut actual as *mut u32))
            });
            if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                (unsafe {
                    let _arg2: *const c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*Hard_Error_Occured_1_get_mut())
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if ((readresult) != (0)) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*cnc_errno_slot_0_get_mut()),
                            (false as i32),
                            _arg2,
                        )
                    });
                } else {
                    buffer = ((buffer as *mut c_char).offset((actual) as isize)
                        as *mut c_void);
                    bytesread = ((bytesread as u32).wrapping_add(actual)) as i32;
                    size = ((size as u32).wrapping_sub(actual)) as i32;
                    if ((actual) != (desired)) {
                        break;
                    }
                }
            }
        }
        if (opened != 0) {
            (unsafe { RawFileClass::Close(this) });
        }
        return (bytesread);
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { RawFileClass::Open_13(this, 2) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        let mut writeresult: i32 = 0_i32;
        'loop_: while (size != 0) {
            let mut desired: u32 = 0_u32;
            let mut actual: u32 = 0_u32;
            (*Hard_Error_Occured_1_get_mut()) = 0_i16;
            desired = (size as u32);
            writeresult = (unsafe {
                _dos_write_5((*this).Handle, buffer, desired, (&mut actual as *mut u32))
            });
            if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                (unsafe {
                    let _arg2: *const c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*Hard_Error_Occured_1_get_mut())
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if ((writeresult) != (0)) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*cnc_errno_slot_0_get_mut()),
                            (false as i32),
                            _arg2,
                        )
                    });
                } else {
                    buffer = ((buffer as *mut c_char).offset((actual) as isize)
                        as *const c_void);
                    bytesread = ((bytesread as u32).wrapping_add(actual)) as i32;
                    size = ((size as u32).wrapping_sub(actual)) as i32;
                    if ((actual) != (desired)) {
                        (unsafe {
                            let _arg2: *const c_char = (*this).Filename;
                            RawFileClass::Error(this, 28, (false as i32), _arg2)
                        });
                    }
                }
            }
        }
        if (((*this).BiasLength) != (-1_i32)) {
            if ((unsafe { RawFileClass::Raw_Seek(this, 0, 1 /* SEEK_CUR */) })
                > (((*this).BiasStart) + ((*this).BiasLength)))
            {
                (*this).BiasLength =
                    ((unsafe { RawFileClass::Raw_Seek(this, 0, 1 /* SEEK_CUR */) })
                        - ((*this).BiasStart));
            }
        }
        if (opened != 0) {
            (unsafe { RawFileClass::Close(this) });
        }
        return (bytesread);
    }
pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if (((*this).BiasLength) != (-1_i32)) {
            'switch: {
                match { dir } {
                    __v if __v == 0 /* SEEK_SET */ => {
                        if ((pos) > ((*this).BiasLength)) {
                            pos = (*this).BiasLength;
                        }
                        pos += (*this).BiasStart;
                        break 'switch;
                    }
                    __v if __v == 1 /* SEEK_CUR */ => {
                        break 'switch;
                    }
                    __v if __v == 2 /* SEEK_END */ => {
                        dir = 0 /* SEEK_SET */;
                        pos += (((*this).BiasStart) + ((*this).BiasLength));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            let mut newpos: i32 =
                ((unsafe { RawFileClass::Raw_Seek(this, pos, dir) }) - ((*this).BiasStart));
            if ((newpos) < (0)) {
                newpos = ((unsafe {
                    let _pos: i32 = (*this).BiasStart;
                    RawFileClass::Raw_Seek(this, _pos, 0 /* SEEK_SET */)
                }) - ((*this).BiasStart));
            }
            if ((newpos) > ((*this).BiasLength)) {
                newpos = ((unsafe {
                    let _pos: i32 = (((*this).BiasStart) + ((*this).BiasLength));
                    RawFileClass::Raw_Seek(this, _pos, 0 /* SEEK_SET */)
                }) - ((*this).BiasStart));
            }
            return (newpos);
        }
        return (unsafe { RawFileClass::Raw_Seek(this, pos, dir) });
    }
pub unsafe fn Size(this: *mut Self) -> i32 {
        let mut size: i32 = 0;
        if (((*this).BiasLength) != (-1_i32)) {
            return ((*this).BiasLength);
        }
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            'loop_: while true {
                (*Hard_Error_Occured_1_get_mut()) = 0_i16;
                size = (unsafe { filelength_7((*this).Handle) });
                if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*Hard_Error_Occured_1_get_mut())
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                    continue 'loop_;
                } else {
                    if ((size) == (-1_i32)) {
                        (unsafe {
                            let _arg2: *const c_char = (*this).Filename;
                            RawFileClass::Error(
                                this,
                                (*cnc_errno_slot_0_get_mut()),
                                (false as i32),
                                _arg2,
                            )
                        });
                    }
                }
                break;
            }
        } else {
            if ((unsafe { RawFileClass::Open_13(this, 1) }) != 0) {
                size = (unsafe { RawFileClass::Size(this) });
                (unsafe { RawFileClass::Close(this) });
            }
        }
        (*this).BiasLength = ((size) - ((*this).BiasStart));
        return ((*this).BiasLength);
    }
pub unsafe fn Create(this: *mut Self) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if ((unsafe { RawFileClass::Open_13(this, 2) }) != 0) {
            if (((*this).BiasLength) != (-1_i32)) {
                (unsafe { RawFileClass::Seek(this, 0, 0 /* SEEK_SET */) });
            }
            (unsafe { RawFileClass::Close(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Delete(this: *mut Self) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if !(!((*this).Filename).is_null()) {
            (unsafe { RawFileClass::Error(this, 2, (false as i32), std::ptr::null()) });
        }
        'loop_: while true {
            if !((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                return ((false) as i32);
            }
            (*Hard_Error_Occured_1_get_mut()) = 0_i16;
            if ((unsafe { cnc_remove((*this).Filename) }) == (-1_i32)) {
                if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*Hard_Error_Occured_1_get_mut())
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                    continue 'loop_;
                }
                if ((*cnc_errno_slot_0_get_mut())
                    == (2))
                {
                    break;
                }
                (unsafe {
                    let _arg2: *const c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        (*cnc_errno_slot_0_get_mut()),
                        (false as i32),
                        _arg2,
                    )
                });
            }
            break;
        }
        return ((true) as i32);
    }
pub unsafe fn Get_Date_Time(this: *mut Self) -> u32 {
        let mut time: u16 = 0_u16;
        let mut date: u16 = 0_u16;
        let mut datetime: u32 = 0_u32;
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if ((unsafe {
                _dos_getftime_9(
                    (*this).Handle,
                    (&mut date as *mut u16),
                    (&mut time as *mut u16),
                )
            }) != 0)
            {
                return (datetime);
            }
        } else {
            if ((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                (unsafe { RawFileClass::Open_13(this, 1) });
                if ((unsafe {
                    _dos_getftime_9(
                        (*this).Handle,
                        (&mut date as *mut u16),
                        (&mut time as *mut u16),
                    )
                }) != 0)
                {
                    (unsafe { RawFileClass::Close(this) });
                    return (datetime);
                }
                (unsafe { RawFileClass::Close(this) });
            } else {
                return (datetime);
            }
        }
        datetime = ((((date as i32) << (16)) + (time as i32)) as u32);
        return (datetime);
    }
pub unsafe fn Set_Date_Time(this: *mut Self, mut datetime: u32) -> bool {
        let mut time: u16 = 0_u16;
        let mut date: u16 = 0_u16;
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if (((*this).Rights) == (1)) {
                time = (((datetime) & (65535_u32)) as u16);
                date = ((((datetime) >> (16)) & (65535_u32)) as u16);
                if !((unsafe { _dos_setftime_11((*this).Handle, date, time) }) != 0) {
                    return (true);
                }
            }
        } else {
            if ((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                (unsafe { RawFileClass::Open_13(this, 1) });
                time = (((datetime) & (65535_u32)) as u16);
                date = ((((datetime) >> (16)) & (65535_u32)) as u16);
                if !((unsafe { _dos_setftime_11((*this).Handle, date, time) }) != 0) {
                    (unsafe { RawFileClass::Close(this) });
                    return (true);
                }
                (unsafe { RawFileClass::Close(this) });
            }
        }
        return (false);
    }
pub unsafe fn Bias(this: *mut Self, mut start: i32, mut length: i32) {
        if ((start) == (0)) {
            (*this).BiasStart = 0;
            (*this).BiasLength = -1_i32;
            return;
        }
        (*this).BiasLength = (unsafe { RawFileClass::Size(this) });
        (*this).BiasStart += start;
        if ((length) != (-1_i32)) {
            (*this).BiasLength = if (((*this).BiasLength) < (length)) {
                (*this).BiasLength
            } else {
                length
            };
        }
        (*this).BiasLength = if (((*this).BiasLength) > (0)) {
            (*this).BiasLength
        } else {
            0
        };
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe { RawFileClass::Seek(this, 0, 0 /* SEEK_SET */) });
        }
    }
unsafe fn Raw_Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _arg2: *const c_char = (*this).Filename;
                RawFileClass::Error(this, 9, (false as i32), _arg2)
            });
        }
        'loop_: while true {
            (*Hard_Error_Occured_1_get_mut()) = 0_i16;
            pos = (unsafe { lseek_8((*this).Handle, pos, dir) });
            if ((*Hard_Error_Occured_1_get_mut()) != 0) {
                (unsafe {
                    let _arg2: *const c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*Hard_Error_Occured_1_get_mut())
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if ((pos) == (-1_i32)) {
                    (unsafe {
                        let _arg2: *const c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*cnc_errno_slot_0_get_mut()),
                            (false as i32),
                            _arg2,
                        )
                    });
                }
            }
            break;
        }
        return (pos);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *cnc_errno_slot_0_get();
    *Hard_Error_Occured_1_get();
}

impl RawFileClass {
    /// `RawFileClass(void)`: the header's inline default constructor, which the
    /// normaliser strips with the `DefaultConstructibleUnsafe` impl. The writes
    /// are its initialiser list, in declaration order -- note `Rights(READ)`,
    /// which is what separates it from the filename form.
    pub unsafe fn default_construct(this: *mut Self) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Date).write(0_u16);
        (&raw mut (*this).Time).write(0_u16);
        (&raw mut (*this).Allocated).write(false);
    }
}
