use std::ffi::{c_char, c_void};
#[repr(C)]

pub struct RawFileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    pub BiasLength: i32,
    pub Handle: *mut c_void,
    pub Filename: *const c_char,
    pub Allocated: bool,
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        (unsafe { RawFileClass::Set_Name(this, filename) });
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
        (unsafe { RawFileClass::Bias(this, 0, -1_i32) });
        (*this).Filename = (cnc_strdup(filename)).cast_const();
        if ((*this).Filename).is_null() {
            (unsafe { RawFileClass::Error(this, 12, (false as i32), filename) });
        }
        (*this).Allocated = true;
        return ((*this).Filename);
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
            if ((unsafe { cnc_remove((*this).Filename) }) == (-1_i32)) {
                if (cnc_errno() == (2)) {
                    break;
                }
                (unsafe {
                    let _filename: *const c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        cnc_errno(),
                        (false as i32),
                        _filename,
                    )
                });
                break;
            }
            break;
        }
        return ((true) as i32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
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
        let mut probe: *mut c_void = cnc_fopen((*this).Filename, c"rb".as_ptr());
        if (probe).is_null() {
            if (cnc_errno() == (2)) {
                return ((false) as i32);
            }
            return ((false) as i32);
        }
        cnc_fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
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
        if ((*this).Handle).is_null() {
            (unsafe {
                let _filename: *const c_char = (*this).Filename;
                RawFileClass::Error(
                    this,
                    cnc_errno(),
                    (false as i32),
                    _filename,
                )
            });
            return ((false) as i32);
        }
        if (((*this).BiasStart) != (0)) || (((*this).BiasLength) != (-1_i32)) {
            (unsafe { RawFileClass::Seek(this, 0, 0 /* SEEK_SET */) });
        }
        return ((true) as i32);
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
        'loop_: while (size != 0) {
            let mut desired: i32 = (if ((size as i64) < (32000_i64)) {
                (size as i64)
            } else {
                32000_i64
            } as i32);
            let mut actual: usize =
                cnc_fread(buffer, 1_usize, (desired as usize), (*this).Handle);
            buffer =
                ((buffer as *mut c_char).offset((actual) as isize) as *mut c_void);
            bytesread += (actual as i32);
            size -= (actual as i32);
            if ((actual) != (desired as usize)) {
                break;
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
        if (((*this).BiasLength) != (-1_i32)) {
            return ((*this).BiasLength);
        }
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            let mut pos: i32 = (unsafe { RawFileClass::Raw_Seek(this, 0, 1 /* SEEK_CUR */) });
            let mut end: i32 = (unsafe { RawFileClass::Raw_Seek(this, 0, 2 /* SEEK_END */) });
            (unsafe { RawFileClass::Raw_Seek(this, pos, 0 /* SEEK_SET */) });
            return (end);
        }
        let mut probe: *mut c_void = cnc_fopen((*this).Filename, c"rb".as_ptr());
        if (probe).is_null() {
            if (cnc_errno() == (2)) {
                return (0);
            }
            return (0);
        }
        cnc_fseek(probe, 0_i64 as i64, 2 /* SEEK_END */);
        let mut size: i32 = ((cnc_ftell(probe) as i64) as i32);
        cnc_fclose(probe);
        return (size);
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
        'loop_: while (size != 0) {
            let mut desired: i32 = (if ((size as i64) < (32000_i64)) {
                (size as i64)
            } else {
                32000_i64
            } as i32);
            let mut actual: usize =
                cnc_fwrite(buffer, 1_usize, (desired as usize), (*this).Handle);
            buffer =
                ((buffer as *mut c_char).offset((actual) as isize) as *const c_void);
            bytesread += (actual as i32);
            size -= (actual as i32);
            if ((actual) != (desired as usize)) {
                (unsafe {
                    let _filename: *const c_char = (*this).Filename;
                    RawFileClass::Error(this, 28, (false as i32), _filename)
                });
                break;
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
        cnc_fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { RawFileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            cnc_fclose((*this).Handle);
            (*this).Handle = (std::ptr::null_mut());
        }
    }
    pub unsafe fn Get_Date_Time(this: *mut Self) -> u32 {
        return ((0) as u32);
    }
    pub unsafe fn Set_Date_Time(this: *mut Self, mut datetime: u32) -> bool {
        return (true);
    }
    pub unsafe fn Error(
        this: *mut Self,
        mut error: i32,
        mut canretry: i32,
        mut filename: *const c_char,
    ) {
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
    pub unsafe fn Get_File_Handle(this: *mut Self) -> *mut c_void {
        return ((*this).Handle);
    }
    unsafe fn Transfer_Block_Size(this: *mut Self) -> i32 {
        return (((((((2147483647_u32).wrapping_mul((2_u32 as u32)) as u32)
            .wrapping_add((1_u32 as u32))) as i32) as i64)
            - (16_i64)) as i32);
    }
    unsafe fn Raw_Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _filename: *const c_char = (*this).Filename;
                RawFileClass::Error(this, 9, (false as i32), _filename)
            });
            return (-1_i32);
        }
        if ((cnc_fseek((*this).Handle, (pos as i64) as i64, dir)) != (0)) {
            (unsafe {
                let _filename: *const c_char = (*this).Filename;
                RawFileClass::Error(
                    this,
                    cnc_errno(),
                    (false as i32),
                    _filename,
                )
            });
            return (-1_i32);
        }
        return ((cnc_ftell((*this).Handle) as i64) as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct CDFileClass_SearchDriveType {
    pub Next: *mut c_void,
    pub Path: *const c_char,
}
#[repr(C)]

pub struct CDFileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    pub BiasLength: i32,
    pub Handle: *mut c_void,
    pub Filename: *const c_char,
    pub Allocated: bool,
    pub IsDisabled: u32,
}
impl CDFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).IsDisabled).write((false as u32));
        (unsafe { CDFileClass::Set_Name(this, filename) });
        {
            let mut byte_0 = ((*RawPath_2_get_mut()).as_mut_ptr()
                as *mut c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[c_char; 512]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*RawPath_2_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
    }
pub unsafe fn Searching(this: *mut Self, mut on: i32) {
        (*this).IsDisabled = (!(on != 0) as u32);
    }
pub unsafe fn Is_There_Search_Drives() -> bool {
        return (!((*First_1_get_mut()).is_null()));
    }
pub unsafe fn Get_CD_Drive() -> i32 {
        return (*CurrentCDDrive_3_get_mut());
    }
pub unsafe fn Get_Last_CD_Drive() -> i32 {
        return (*LastCDDrive_4_get_mut());
    }
pub unsafe fn Reset_Raw_Path() {
        (*RawPath_2_get_mut())[(0) as usize] =
            (0 as c_char);
    }
pub unsafe fn Open_6(this: *mut Self, mut rights: i32) -> i32 {
        return (unsafe { RawFileClass::Open_13(this as *mut RawFileClass, rights) });
    }
pub unsafe fn Refresh_Search_Drives() {
        (unsafe { CDFileClass::Clear_Search_Drives() });
        (unsafe {
            CDFileClass::Set_Search_Drives(
                (*RawPath_2_get_mut()).as_mut_ptr(),
            )
        });
    }
pub unsafe fn Set_Search_Drives(mut pathlist: *mut c_char) -> i32 {
        let mut found: i32 = 0;
        let mut empty: i32 = 0;
        if !(!(pathlist).is_null()) {
            return (0);
        }
        if ((pathlist)
            != ((*RawPath_2_get_mut()).as_mut_ptr()))
        {
            (unsafe {
                crate::cnc_strcat(
                    (*RawPath_2_get_mut()).as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
            (unsafe {
                crate::cnc_strcat(
                    (*RawPath_2_get_mut()).as_mut_ptr(),
                    (pathlist).cast_const(),
                )
            });
        }
        let mut ptr: *const c_char =
            (unsafe { crate::cnc_strtok(pathlist, c";".as_ptr()) }).cast_const();
        'loop_: while !(ptr).is_null() {
            if (cnc_strlen(ptr) != 0) {
                let mut path: [c_char; 260] = [(0 as c_char); 260];
                (unsafe { cnc_strcpy(path.as_mut_ptr(), ptr) });
                'switch: {
                    match {
                        (path[((cnc_strlen((path.as_mut_ptr()).cast_const()))
                            .wrapping_sub(1_usize))] as i32)
                    } {
                        __v if __v == ((':' as c_char) as i32)
                            || __v == (('\\' as c_char) as i32) =>
                        {
                            break 'switch;
                        }
                        _ => {
                            (unsafe { crate::cnc_strcat(path.as_mut_ptr(), c"\\".as_ptr()) });
                            break 'switch;
                        }
                    }
                };
                if ((cnc_strncmp((path.as_mut_ptr()).cast_const(), c"?:".as_ptr(), 2_usize))
                    == (0))
                {
                    if ((*CurrentCDDrive_3_get_mut()) != 0) {
                        found = 1;
                        if ((unsafe {
                            Get_CD_Index_9(
                                (*CurrentCDDrive_3_get_mut()),
                                ((2) * (60)),
                            )
                        }) >= (0))
                        {
                            path[(0) as usize] = (((*CurrentCDDrive_3_get_mut()) + (('A' as c_char) as i32))
                                as c_char);
                            (unsafe { CDFileClass::Add_Search_Drive(path.as_mut_ptr()) });
                        }
                    }
                    ptr = (unsafe { crate::cnc_strtok(std::ptr::null_mut(), c";".as_ptr()) }).cast_const();
                    continue 'loop_;
                }
                found = 1;
                (unsafe { CDFileClass::Add_Search_Drive(path.as_mut_ptr()) });
            }
            ptr = (unsafe { crate::cnc_strtok(std::ptr::null_mut(), c";".as_ptr()) }).cast_const();
        }
        if !(found != 0) {
            return (1);
        }
        if (empty != 0) {
            return (2);
        }
        return (0);
    }
pub unsafe fn Set_CD_Drive(mut drive: i32) {
        (*LastCDDrive_4_get_mut()) =
            (*CurrentCDDrive_3_get_mut());
        (*CurrentCDDrive_3_get_mut()) = drive;
    }
pub unsafe fn Add_Search_Drive(mut path: *mut c_char) {
        let mut srch: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        srch = (Box::leak(Box::new(<CDFileClass_SearchDriveType>::default()))
            as *mut CDFileClass_SearchDriveType);
        (*srch).Path = (cnc_strdup((path).cast_const())).cast_const();
        (*srch).Next = std::ptr::null_mut();
        if !(!(*First_1_get_mut()).is_null()) {
            (*First_1_get_mut()) = srch;
        } else {
            let mut chain: *mut CDFileClass_SearchDriveType =
                (*First_1_get_mut());
            'loop_: while !((*chain).Next).is_null() {
                chain = ((*chain).Next as *mut CDFileClass_SearchDriveType);
            }
            (*chain).Next = (srch as *mut c_void);
        }
    }
pub unsafe fn Clear_Search_Drives() {
        let mut chain: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        chain = (*First_1_get_mut());
        'loop_: while !(chain).is_null() {
            let mut next: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
            next = ((*chain).Next as *mut CDFileClass_SearchDriveType);
            if !((*chain).Path).is_null() {
                cnc_free(
                    (((*chain).Path as *mut c_char) as *mut c_void),
                );
            }
            {
                let mut __p = chain;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            chain = next;
        }
        (*First_1_get_mut()) = std::ptr::null_mut();
    }
pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const c_char,
    ) -> *const c_char {
        (unsafe { RawFileClass::Set_Name(this as *mut RawFileClass, filename) });
        if (((*this).IsDisabled != 0)
            || (!(!(*First_1_get_mut()).is_null())))
            || ((unsafe { RawFileClass::Is_Available(this as *mut RawFileClass, (false as i32)) }) != 0)
        {
            return (unsafe { RawFileClass::File_Name(this as *mut RawFileClass) });
        }
        let mut srch: *mut CDFileClass_SearchDriveType =
            (*First_1_get_mut());
        'loop_: while !(srch).is_null() {
            let mut path: [c_char; 260] = [(0 as c_char); 260];
            (unsafe { cnc_strcpy(path.as_mut_ptr(), (*srch).Path) });
            (unsafe { crate::cnc_strcat(path.as_mut_ptr(), filename) });
            (unsafe { RawFileClass::Set_Name(this as *mut RawFileClass, (path.as_mut_ptr()).cast_const()) });
            if ((unsafe { RawFileClass::Is_Available(this as *mut RawFileClass, (false as i32)) }) != 0) {
                return (unsafe { RawFileClass::File_Name(this as *mut RawFileClass) });
            }
            srch = ((*srch).Next as *mut CDFileClass_SearchDriveType);
        }
        (unsafe { RawFileClass::Set_Name(this as *mut RawFileClass, filename) });
        return (unsafe { RawFileClass::File_Name(this as *mut RawFileClass) });
    }
pub unsafe fn Open_5(
        this: *mut Self,
        mut filename: *const c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { RawFileClass::Close(this as *mut RawFileClass) });
        if !(!(filename).is_null()) {
            (unsafe { RawFileClass::Error(this as *mut RawFileClass, 2, (false as i32), std::ptr::null()) });
        }
        if ((*this).IsDisabled != 0) || ((rights) == (2)) {
            return (unsafe { RawFileClass::Open_12(this as *mut RawFileClass, filename, rights) });
        }
        (unsafe { CDFileClass::Set_Name(this, filename) });
        return (unsafe { RawFileClass::Open_13(this as *mut RawFileClass, rights) });
    }
pub unsafe fn Get_Search_Path(mut index: i32) -> *const c_char {
        if (*First_1_get_mut()).is_null() {
            return std::ptr::null();
        }
        let mut sd: *mut CDFileClass_SearchDriveType =
            (*First_1_get_mut());
        {
            let mut i: i32 = 0;
            'loop_: while ((i) <= (index)) {
                'for_body: {
                    if ((i) == (index)) {
                        return (*sd).Path;
                    }
                    sd = ((*sd).Next as *mut CDFileClass_SearchDriveType);
                    if (sd).is_null() {
                        return std::ptr::null();
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct First_1_SyncCell<T>(T);
impl<T> std::ops::Deref for First_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for First_1_SyncCell<T> {}
unsafe impl<T> Send for First_1_SyncCell<T> {}

unsafe fn __static_init_First_1() -> First_1_SyncCell<*mut CDFileClass_SearchDriveType> {
    First_1_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static First_1: std::sync::OnceLock<First_1_SyncCell<*mut CDFileClass_SearchDriveType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn First_1_get() -> &'static *mut CDFileClass_SearchDriveType {
    &First_1.get_or_init(|| unsafe { __static_init_First_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn First_1_get_mut() -> &'static mut *mut CDFileClass_SearchDriveType {
    let cell = First_1.get_or_init(|| unsafe { __static_init_First_1() });
    &mut (*(cell as *const First_1_SyncCell<*mut CDFileClass_SearchDriveType> as *mut First_1_SyncCell<*mut CDFileClass_SearchDriveType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentCDDrive_3_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentCDDrive_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentCDDrive_3_SyncCell<T> {}
unsafe impl<T> Send for CurrentCDDrive_3_SyncCell<T> {}

unsafe fn __static_init_CurrentCDDrive_3() -> CurrentCDDrive_3_SyncCell<i32> {
    CurrentCDDrive_3_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CurrentCDDrive_3: std::sync::OnceLock<CurrentCDDrive_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentCDDrive_3_get() -> &'static i32 {
    &CurrentCDDrive_3.get_or_init(|| unsafe { __static_init_CurrentCDDrive_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentCDDrive_3_get_mut() -> &'static mut i32 {
    let cell = CurrentCDDrive_3.get_or_init(|| unsafe { __static_init_CurrentCDDrive_3() });
    &mut (*(cell as *const CurrentCDDrive_3_SyncCell<i32> as *mut CurrentCDDrive_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastCDDrive_4_SyncCell<T>(T);
impl<T> std::ops::Deref for LastCDDrive_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastCDDrive_4_SyncCell<T> {}
unsafe impl<T> Send for LastCDDrive_4_SyncCell<T> {}

unsafe fn __static_init_LastCDDrive_4() -> LastCDDrive_4_SyncCell<i32> {
    LastCDDrive_4_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static LastCDDrive_4: std::sync::OnceLock<LastCDDrive_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastCDDrive_4_get() -> &'static i32 {
    &LastCDDrive_4.get_or_init(|| unsafe { __static_init_LastCDDrive_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastCDDrive_4_get_mut() -> &'static mut i32 {
    let cell = LastCDDrive_4.get_or_init(|| unsafe { __static_init_LastCDDrive_4() });
    &mut (*(cell as *const LastCDDrive_4_SyncCell<i32> as *mut LastCDDrive_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RawPath_2_SyncCell<T>(T);
impl<T> std::ops::Deref for RawPath_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RawPath_2_SyncCell<T> {}
unsafe impl<T> Send for RawPath_2_SyncCell<T> {}

unsafe fn __static_init_RawPath_2() -> RawPath_2_SyncCell<[c_char; 512]> {
    RawPath_2_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static RawPath_2: std::sync::OnceLock<RawPath_2_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RawPath_2_get() -> &'static [c_char; 512] {
    &RawPath_2.get_or_init(|| unsafe { __static_init_RawPath_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RawPath_2_get_mut() -> &'static mut [c_char; 512] {
    let cell = RawPath_2.get_or_init(|| unsafe { __static_init_RawPath_2() });
    &mut (*(cell as *const RawPath_2_SyncCell<[c_char; 512]> as *mut RawPath_2_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn Is_Disk_Inserted_5(mut disk: i32) -> i32 {
    return (true as i32);
}

pub unsafe fn Get_CD_Drive_10() -> i32 {
    return (0);
}

pub unsafe fn Get_CD_Index_9(mut _a0: i32, mut _a1: i32) -> i32 {
    return (-1_i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    *First_1_get();
    *CurrentCDDrive_3_get();
    *LastCDDrive_4_get();
    *RawPath_2_get();
}
