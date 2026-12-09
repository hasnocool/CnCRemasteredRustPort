use std::ffi::{c_char, c_void};
pub unsafe fn Get_CD_Index_0(mut cd_drive: i32, mut timeout: i32) -> i32 {
    return (unsafe { crate::cnc_cdfile_get_cd_index(cd_drive, timeout) });
}
#[repr(C)]
#[derive(Clone)]
pub struct BufferIOFileClass {
    pub Rights: i32,
    pub Filename: *mut c_char,
    pub Handle: *mut c_void,
}
impl BufferIOFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Rights).write(0_i32);
        (&raw mut (*this).Filename).write(std::ptr::null_mut());
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (*this).Rights = 0;
        (*this).Filename = std::ptr::null_mut();
        (*this).Handle = std::ptr::null_mut();
        (unsafe { BufferIOFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const c_char,
    ) -> *const c_char {
        (unsafe { BufferIOFileClass::Close(this) });
        if !(((*this).Filename).is_null()) {
            cnc_free(((*this).Filename as *mut c_void));
            (*this).Filename = std::ptr::null_mut();
        }
        if (filename).is_null() {
            return std::ptr::null();
        }
        (*this).Filename = cnc_strdup(filename);
        return ((*this).Filename).cast_const();
    }
    pub unsafe fn File_Name(this: *const Self) -> *const c_char {
        return ((*this).Filename).cast_const();
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { BufferIOFileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        };
        let mut probe: *mut c_void =
            cnc_fopen(((*this).Filename).cast_const(), c"rb".as_ptr());
        if (probe).is_null() {
            return ((false) as i32);
        }
        cnc_fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { BufferIOFileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { BufferIOFileClass::Error(this, 2, false, std::ptr::null()) });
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
        (*this).Handle = cnc_fopen(((*this).Filename).cast_const(), mode);
        if ((*this).Handle).is_null() {
            (unsafe {
                let _filename: *const c_char = ((*this).Filename).cast_const();
                BufferIOFileClass::Error(
                    this,
                    cnc_errno(),
                    false,
                    _filename,
                )
            });
            return ((false) as i32);
        }
        return ((true) as i32);
    }
    pub unsafe fn Close(this: *mut Self) {
        if !(((*this).Handle).is_null()) {
            cnc_fclose((*this).Handle);
            (*this).Handle = std::ptr::null_mut();
        }
    }
    pub unsafe fn Error(
        this: *mut Self,
        mut error: i32,
        mut can_retry: bool,
        mut filename: *const c_char,
    ) {
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct CDFileClass_SearchDriveType {
    pub Next: *mut c_void,
    pub Path: *const c_char,
}
#[repr(C)]
#[derive(Clone)]
pub struct CDFileClass {
    pub Rights: i32,
    pub Filename: *mut c_char,
    pub Handle: *mut c_void,
    pub IsDisabled: u32,
}
impl CDFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).IsDisabled).write((false as u32));
        (unsafe { CDFileClass::Set_Name(this, filename) });
    }
pub unsafe fn Searching(this: *mut Self, mut on: i32) {
        (*this).IsDisabled = (!(on != 0) as u32);
    }
pub unsafe fn Is_There_Search_Drives() -> bool {
        return (!((*First_2_get_mut()).is_null()));
    }
pub unsafe fn Get_CD_Drive() -> i32 {
        return (*CurrentCDDrive_4_get_mut());
    }
pub unsafe fn Get_Last_CD_Drive() -> i32 {
        return (*LastCDDrive_5_get_mut());
    }
pub unsafe fn Reset_Raw_Path() {
        (*RawPath_3_get_mut())[(0) as usize] =
            (0 as c_char);
    }
pub unsafe fn Open_6(this: *mut Self, mut rights: i32) -> i32 {
        return (unsafe { BufferIOFileClass::Open(this as *mut BufferIOFileClass, rights) });
    }
pub unsafe fn Refresh_Search_Drives() {
        (unsafe { CDFileClass::Clear_Search_Drives() });
        (unsafe {
            CDFileClass::Set_Search_Drives(
                (*RawPath_3_get_mut()).as_mut_ptr(),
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
            != ((*RawPath_3_get_mut()).as_mut_ptr()))
        {
            (unsafe {
                crate::cnc_strcat(
                    (*RawPath_3_get_mut()).as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
            (unsafe {
                crate::cnc_strcat(
                    (*RawPath_3_get_mut()).as_mut_ptr(),
                    (pathlist).cast_const(),
                )
            });
        }
        let mut ptr: *const c_char =
            (unsafe { crate::cnc_strtok(pathlist, c";".as_ptr()) }).cast_const();
        'loop_: while !((ptr).is_null()) {
            if ((cnc_strlen(ptr)) > (0_usize)) {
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
                    if ((*CurrentCDDrive_4_get_mut()) != 0) {
                        found = (true as i32);
                        if ((unsafe {
                            Get_CD_Index_0(
                                (*CurrentCDDrive_4_get_mut()),
                                ((2) * (60)),
                            )
                        }) >= (0))
                        {
                            path[(0) as usize] = (((*CurrentCDDrive_4_get_mut()) + (('A' as c_char) as i32))
                                as c_char);
                            (unsafe { CDFileClass::Add_Search_Drive(path.as_mut_ptr()) });
                        }
                    }
                    ptr = (unsafe { crate::cnc_strtok(std::ptr::null_mut(), c";".as_ptr()) }).cast_const();
                    continue 'loop_;
                }
                found = (true as i32);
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
pub unsafe fn Add_Search_Drive(mut path: *mut c_char) {
        let mut srch: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        srch = (Box::leak(Box::new(<CDFileClass_SearchDriveType>::default()))
            as *mut CDFileClass_SearchDriveType);
        (*srch).Path = (cnc_strdup((path).cast_const())).cast_const();
        (*srch).Next = std::ptr::null_mut();
        if !(!(*First_2_get_mut()).is_null()) {
            (*First_2_get_mut()) = srch;
        } else {
            let mut chain: *mut CDFileClass_SearchDriveType =
                (*First_2_get_mut());
            'loop_: while !((*chain).Next).is_null() {
                chain = ((*chain).Next as *mut CDFileClass_SearchDriveType);
            }
            (*chain).Next = (srch as *mut c_void);
        }
    }
pub unsafe fn Set_CD_Drive(mut drive: i32) {
        (*LastCDDrive_5_get_mut()) =
            (*CurrentCDDrive_4_get_mut());
        (*CurrentCDDrive_4_get_mut()) = drive;
    }
pub unsafe fn Clear_Search_Drives() {
        let mut chain: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        chain = (*First_2_get_mut());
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
        (*First_2_get_mut()) = std::ptr::null_mut();
    }
pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const c_char,
    ) -> *const c_char {
        (unsafe { BufferIOFileClass::Set_Name(this as *mut BufferIOFileClass, filename) });
        if (((*this).IsDisabled != 0)
            || (!(!(*First_2_get_mut()).is_null())))
            || ((unsafe { BufferIOFileClass::Is_Available(this as *mut BufferIOFileClass, (false as i32)) }) != 0)
        {
            return (unsafe { BufferIOFileClass::File_Name(this as *mut BufferIOFileClass) });
        }
        let mut srch: *mut CDFileClass_SearchDriveType =
            (*First_2_get_mut());
        'loop_: while !(srch).is_null() {
            let mut path: [c_char; 260] = [(0 as c_char); 260];
            (unsafe { cnc_strcpy(path.as_mut_ptr(), (*srch).Path) });
            (unsafe { crate::cnc_strcat(path.as_mut_ptr(), filename) });
            (unsafe { BufferIOFileClass::Set_Name(this as *mut BufferIOFileClass, (path.as_mut_ptr()).cast_const()) });
            if ((unsafe { BufferIOFileClass::Is_Available(this as *mut BufferIOFileClass, (false as i32)) }) != 0) {
                return (unsafe { BufferIOFileClass::File_Name(this as *mut BufferIOFileClass) });
            }
            srch = ((*srch).Next as *mut CDFileClass_SearchDriveType);
        }
        (unsafe { BufferIOFileClass::Set_Name(this as *mut BufferIOFileClass, filename) });
        return (unsafe { BufferIOFileClass::File_Name(this as *mut BufferIOFileClass) });
    }
pub unsafe fn Open_5(
        this: *mut Self,
        mut filename: *const c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { BufferIOFileClass::Close(this as *mut BufferIOFileClass) });
        if !(!(filename).is_null()) {
            (unsafe { BufferIOFileClass::Error(this as *mut BufferIOFileClass, 2, false, std::ptr::null()) });
        }
        if ((*this).IsDisabled != 0) || ((rights) == (2)) {
            (unsafe { BufferIOFileClass::Set_Name(this as *mut BufferIOFileClass, filename) });
            return (unsafe { BufferIOFileClass::Open(this as *mut BufferIOFileClass, rights) });
        }
        (unsafe { CDFileClass::Set_Name(this, filename) });
        return (unsafe { BufferIOFileClass::Open(this as *mut BufferIOFileClass, rights) });
    }
pub unsafe fn Get_Search_Path(mut index: i32) -> *const c_char {
        if (*First_2_get_mut()).is_null() {
            return std::ptr::null();
        }
        let mut sd: *mut CDFileClass_SearchDriveType =
            (*First_2_get_mut());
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
struct First_2_SyncCell<T>(T);
impl<T> std::ops::Deref for First_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for First_2_SyncCell<T> {}
unsafe impl<T> Send for First_2_SyncCell<T> {}

unsafe fn __static_init_First_2() -> First_2_SyncCell<*mut CDFileClass_SearchDriveType> {
    First_2_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static First_2: std::sync::OnceLock<First_2_SyncCell<*mut CDFileClass_SearchDriveType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn First_2_get() -> &'static *mut CDFileClass_SearchDriveType {
    &First_2.get_or_init(|| unsafe { __static_init_First_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn First_2_get_mut() -> &'static mut *mut CDFileClass_SearchDriveType {
    let cell = First_2.get_or_init(|| unsafe { __static_init_First_2() });
    &mut (*(cell as *const First_2_SyncCell<*mut CDFileClass_SearchDriveType> as *mut First_2_SyncCell<*mut CDFileClass_SearchDriveType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentCDDrive_4_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentCDDrive_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentCDDrive_4_SyncCell<T> {}
unsafe impl<T> Send for CurrentCDDrive_4_SyncCell<T> {}

unsafe fn __static_init_CurrentCDDrive_4() -> CurrentCDDrive_4_SyncCell<i32> {
    CurrentCDDrive_4_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CurrentCDDrive_4: std::sync::OnceLock<CurrentCDDrive_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentCDDrive_4_get() -> &'static i32 {
    &CurrentCDDrive_4.get_or_init(|| unsafe { __static_init_CurrentCDDrive_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentCDDrive_4_get_mut() -> &'static mut i32 {
    let cell = CurrentCDDrive_4.get_or_init(|| unsafe { __static_init_CurrentCDDrive_4() });
    &mut (*(cell as *const CurrentCDDrive_4_SyncCell<i32> as *mut CurrentCDDrive_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastCDDrive_5_SyncCell<T>(T);
impl<T> std::ops::Deref for LastCDDrive_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastCDDrive_5_SyncCell<T> {}
unsafe impl<T> Send for LastCDDrive_5_SyncCell<T> {}

unsafe fn __static_init_LastCDDrive_5() -> LastCDDrive_5_SyncCell<i32> {
    LastCDDrive_5_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static LastCDDrive_5: std::sync::OnceLock<LastCDDrive_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastCDDrive_5_get() -> &'static i32 {
    &LastCDDrive_5.get_or_init(|| unsafe { __static_init_LastCDDrive_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastCDDrive_5_get_mut() -> &'static mut i32 {
    let cell = LastCDDrive_5.get_or_init(|| unsafe { __static_init_LastCDDrive_5() });
    &mut (*(cell as *const LastCDDrive_5_SyncCell<i32> as *mut LastCDDrive_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RawPath_3_SyncCell<T>(T);
impl<T> std::ops::Deref for RawPath_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RawPath_3_SyncCell<T> {}
unsafe impl<T> Send for RawPath_3_SyncCell<T> {}

unsafe fn __static_init_RawPath_3() -> RawPath_3_SyncCell<[c_char; 512]> {
    RawPath_3_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static RawPath_3: std::sync::OnceLock<RawPath_3_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RawPath_3_get() -> &'static [c_char; 512] {
    &RawPath_3.get_or_init(|| unsafe { __static_init_RawPath_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RawPath_3_get_mut() -> &'static mut [c_char; 512] {
    let cell = RawPath_3.get_or_init(|| unsafe { __static_init_RawPath_3() });
    &mut (*(cell as *const RawPath_3_SyncCell<[c_char; 512]> as *mut RawPath_3_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn harderr_handler_6(mut _a0: u32, mut _a1: u32, mut _a2: *mut u32) -> i32 {
    return (0);
}
pub unsafe fn Is_Disk_Inserted_7(mut disk: i32) -> i32 {
    disk;
    return (true as i32);
}

pub unsafe fn __cpp2rust_init_globals() {
    *First_2_get();
    *CurrentCDDrive_4_get();
    *LastCDDrive_5_get();
    *RawPath_3_get();
}
