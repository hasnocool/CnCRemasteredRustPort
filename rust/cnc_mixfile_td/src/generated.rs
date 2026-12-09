use std::ffi::{c_char, c_void};
pub unsafe fn strupr_0(mut s: *mut c_char) -> *mut c_char {
    {
        let mut p: *mut c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = (({
                    let mut __tmp_0 = { (((*p) as u8) as i32) };
                    if (0..=255).contains(&__tmp_0) {
                        (__tmp_0 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_0
                    }
                }) as c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
}
#[repr(C)]

pub struct FileStub {
    Handle: *mut c_void,
    Name: *mut c_char,
}
impl FileStub {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (&raw mut (*this).Name).write(std::ptr::null_mut());
        (unsafe { FileStub::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const c_char,
    ) -> *const c_char {
        cnc_free(((*this).Name as *mut c_void));
        (*this).Name = if !(filename).is_null() {
            cnc_strdup(filename)
        } else {
            std::ptr::null_mut()
        };
        return ((*this).Name).cast_const();
    }
    pub unsafe fn File_Name(this: *const Self) -> *const c_char {
        return ((*this).Name).cast_const();
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        let mut probe: *mut c_void = (if !((*this).Name).is_null() {
            cnc_fopen(((*this).Name).cast_const(), c"rb".as_ptr())
        } else {
            std::ptr::null_mut()
        } as *mut c_void);
        if !(!(probe).is_null()) {
            return 0;
        }
        cnc_fclose((probe as *mut c_void));
        return 1;
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Open_8(this: *mut Self) -> i32 {
        (unsafe { FileStub::Close(this) });
        (*this).Handle = (if !((*this).Name).is_null() {
            cnc_fopen(((*this).Name).cast_const(), c"rb".as_ptr())
        } else {
            std::ptr::null_mut()
        } as *mut c_void);
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Open_9(this: *mut Self, mut filename: *const c_char, mut _a1: i32) -> i32 {
        (unsafe { FileStub::Set_Name(this, filename) });
        return (unsafe { FileStub::Open_8(this) });
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        if ((!(!((*this).Handle).is_null())) || (!(!(buffer).is_null()))) || ((size) < (1)) {
            return 0;
        }
        return ((cnc_fread(
            buffer,
            1_usize,
            (size as usize),
            ((*this).Handle as *mut c_void),
        )) as i32);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !(!((*this).Handle).is_null()) {
            return -1_i32;
        }
        if ((cnc_fseek(
            ((*this).Handle as *mut c_void),
            (pos as i64) as i64,
            dir,
        )) != (0))
        {
            return -1_i32;
        }
        return ((cnc_ftell(((*this).Handle as *mut c_void)) as i64) as i32);
    }
    pub unsafe fn Close(this: *mut Self) {
        if !((*this).Handle).is_null() {
            cnc_fclose(((*this).Handle as *mut c_void));
            (*this).Handle = std::ptr::null_mut();
        }
    }
}
pub unsafe fn Force_CD_Available_3(mut _a0: i32) -> bool {
    return true;
}
pub unsafe fn Prog_End_4(mut _a0: *const c_char, mut _a1: bool) {}
pub unsafe fn Add_Long_To_Pointer_5(
    mut ptr: *mut c_void,
    mut add: i32,
) -> *mut c_void {
    return (((ptr as *mut c_char).offset((add) as isize)) as *mut c_void);
}
#[repr(C)]

pub struct LinkClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass_SubBlock {
    pub CRC: i32,
    pub Offset: i32,
    pub Size: i32,
}
impl MixFileClass_SubBlock {
    pub unsafe fn operator_lt(this: *const Self, two: *mut MixFileClass_SubBlock) -> i32 {
        return ((((*this).CRC) < ((*two).CRC)) as i32);
    }
    pub unsafe fn operator_gt(this: *const Self, two: *mut MixFileClass_SubBlock) -> i32 {
        return ((((*this).CRC) > ((*two).CRC)) as i32);
    }
    pub unsafe fn operator_eq(this: *const Self, two: *mut MixFileClass_SubBlock) -> i32 {
        return ((((*this).CRC) == ((*two).CRC)) as i32);
    }
}
#[repr(C, packed)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass_FileHeader {
    pub count: i16,
    pub size: i32,
}
#[repr(C)]

pub struct MixFileClass {
    /// The `LinkClass` base, whose two links are the first two
    /// fields of the shipped object.
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub Filename: *const c_char,
    pub Count: i32,
    pub DataSize: i32,
    pub Buffer: *mut MixFileClass_SubBlock,
    pub Data: *mut c_void,
}
impl MixFileClass {
pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Count).write(0_i32);
        (&raw mut (*this).DataSize).write(0_i32);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        let mut file: FileStub = std::mem::zeroed();
        (*this).Data = std::ptr::null_mut();
        (*this).Count = 0;
        (*this).Buffer = std::ptr::null_mut();
        (unsafe { FileStub::Set_Name(&raw mut file, filename) });
        (*this).Filename =
            (cnc_strdup((unsafe { FileStub::File_Name(&raw const file) })))
                .cast_const();
        if !(unsafe {
            Force_CD_Available_3((*RequiredCD_1_get_mut()))
        }) {
            (unsafe { Prog_End_4(c"MixFileClass::MixFileClass CD not found".as_ptr(), true) });
            if !(*RunningAsDLL_2_get_mut()) {
                std::process::exit(1);
            };
            return;
        }
        if ((unsafe { FileStub::Is_Available(&raw mut file, (true as i32)) }) != 0) {
            let mut fileheader: MixFileClass_FileHeader = <MixFileClass_FileHeader>::default();
            (unsafe { FileStub::Open_8(&raw mut file) });
            (unsafe {
                let _buffer: *mut c_void =
                    ((&mut fileheader as *mut MixFileClass_FileHeader) as *mut c_void);
                let _size: i32 = (::std::mem::size_of::<MixFileClass_FileHeader>() as i32);
                FileStub::Read(&raw mut file, _buffer, _size)
            });
            (*this).Count = (fileheader.count as i32);
            (*this).DataSize = fileheader.size;
            (*this).Buffer = ({ let mut __v: ::std::vec::Vec<MixFileClass_SubBlock> = ::std::vec::from_elem(<MixFileClass_SubBlock>::default(), (0..((*this).Count as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            if !((*this).Buffer).is_null() {
                (unsafe {
                    let _buffer: *mut c_void = ((*this).Buffer as *mut c_void);
                    let _size: i32 = ((((*this).Count as usize)
                        .wrapping_mul((::std::mem::size_of::<MixFileClass_SubBlock>() as usize)))
                        as i32);
                    FileStub::Read(&raw mut file, _buffer, _size)
                });
            }
            (unsafe { FileStub::Close(&raw mut file) });
        } else {
            return;
        }
        (*this).Data = std::ptr::null_mut();
        (unsafe { LinkClass::Zap(&mut *(this as *mut LinkClass)) });
        if !(!(*First_6_get_mut()).is_null()) {
            (*First_6_get_mut()) = this;
        } else {
            (unsafe {
                LinkClass::Add_Tail(&mut *(this as *mut LinkClass), (*First_6_get_mut()) as *mut LinkClass)
            });
        }
    }
pub unsafe fn Free_3(mut filename: *const c_char) -> bool {
        let mut ptr: *mut MixFileClass = (unsafe { MixFileClass::Finder(filename) });
        if !(ptr).is_null() {
            (unsafe { MixFileClass::Free_5(&raw mut (*ptr)) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Free_All() {
        'loop_: while !(*First_6_get_mut()).is_null() {
            {
                let mut __p = (*First_6_get_mut());
                if !__p.is_null() {
                    
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut ptr: *mut c_void = std::ptr::null_mut();
        (unsafe {
            MixFileClass::Offset_8(
                filename,
                (&mut ptr as *mut *mut c_void),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        });
        return (ptr).cast_const();
    }
unsafe fn Finder(mut filename: *const c_char) -> *mut MixFileClass {
        let mut ptr: *mut MixFileClass = std::ptr::null_mut();
        ptr = (*First_6_get_mut());
        'loop_: while !(ptr).is_null() {
            if ((cnc_strcasecmp(
                (&(*(*ptr).Filename.offset(
                    ((cnc_strlen((*ptr).Filename)).wrapping_sub(cnc_strlen(filename))) as isize,
                )) as *const c_char),
                filename,
            )) == (0))
            {
                return (ptr);
            }
            ptr = ((unsafe { LinkClass::Get_Next(&*(ptr as *const LinkClass)) }) as *mut MixFileClass);
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Cache_7(mut filename: *const c_char) -> bool {
        let mut mixer: *mut MixFileClass = (unsafe { MixFileClass::Finder(filename) });
        if !(mixer).is_null() {
            return (unsafe { MixFileClass::Cache_6(&raw mut (*mixer)) });
        }
        return (false);
    }
pub unsafe fn Cache_6(this: *mut Self) -> bool {
        if !((*this).Data).is_null() {
            return (true);
        }
        (*this).Data = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).DataSize as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        if !((*this).Data).is_null() {
            let mut file: FileStub = std::mem::zeroed();
    FileStub::construct_1(&raw mut file, (*this).Filename);
            (unsafe { FileStub::Open_8(&raw mut file) });
            (unsafe {
                FileStub::Seek(
                    &raw mut file,
                    ((((::std::mem::size_of::<MixFileClass_SubBlock>() as usize)
                        .wrapping_mul(((*this).Count as usize)))
                    .wrapping_add((::std::mem::size_of::<MixFileClass_FileHeader>() as usize)))
                        as i32),
                    1,
                )
            });
            let mut actual: i32 = (unsafe {
                let _buffer: *mut c_void = (*this).Data;
                let _size: i32 = (*this).DataSize;
                FileStub::Read(&raw mut file, _buffer, _size)
            });
            if ((actual) != ((*this).DataSize)) {
                ();
            }
            (unsafe { FileStub::Close(&raw mut file) });
            return (true);
        }
        ();
        return (false);
    }
pub unsafe fn Free_5(this: *mut Self) {
        if !((*this).Data).is_null() {
            {
                let mut __p = (*this).Data;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p as *mut c_char, (*this).DataSize.max(0) as usize)))
                }
            };
            (*this).Data = std::ptr::null_mut();
        }
    }
pub unsafe fn Offset_8(
        mut filename: *const c_char,
        mut realptr: *mut *mut c_void,
        mut mixfile: *mut *mut MixFileClass,
        mut offset: *mut i32,
        mut size: *mut i32,
    ) -> bool {
        let mut ptr: *mut MixFileClass = std::ptr::null_mut();
        if !(!(filename).is_null()) {
            return (false);
        }
        let mut file_name_copy: [c_char; 260] = [(0 as c_char); 260];
        (unsafe { cnc_strcpy(file_name_copy.as_mut_ptr(), filename) });
        (unsafe { strupr_0(file_name_copy.as_mut_ptr()) });
        let mut crc: i32 = (unsafe {
            let _buffer: *const c_void =
                (file_name_copy.as_mut_ptr() as *const c_void);
            let _length: i32 = ((cnc_strlen((file_name_copy.as_mut_ptr()).cast_const())) as i32);
            Calculate_CRC_9(_buffer, _length)
        });
        let mut key: MixFileClass_SubBlock = <MixFileClass_SubBlock>::default();
        key.CRC = crc;
        ptr = (*First_6_get_mut());
        'loop_: while !(ptr).is_null() {
            let mut block: *mut MixFileClass_SubBlock = std::ptr::null_mut();
            block = ((cnc_bsearch(
                ((&mut key as *mut MixFileClass_SubBlock) as *const c_void),
                ((*ptr).Buffer as *const c_void),
                ((*ptr).Count as usize),
                ::std::mem::size_of::<MixFileClass_SubBlock>(),
                Some(std::mem::transmute::<
                    *const (),
                    unsafe extern "C" fn(*const c_void, *const c_void) -> i32,
                >(
                    (compfunc_7 as unsafe fn(*const c_void, *const c_void) -> i32)
                        as *const (),
                )),
            )) as *mut MixFileClass_SubBlock);
            if !(block).is_null() {
                if !(mixfile).is_null() {
                    (*mixfile) = ptr;
                }
                if !(size).is_null() {
                    (*size) = (*block).Size;
                }
                if !(realptr).is_null() {
                    (*realptr) = std::ptr::null_mut();
                }
                if !(offset).is_null() {
                    (*offset) = (*block).Offset;
                }
                if (!(realptr).is_null()) && (!((*ptr).Data).is_null()) {
                    (*realptr) = (unsafe { Add_Long_To_Pointer_5((*ptr).Data, (*block).Offset) });
                }
                if (!(!((*ptr).Data).is_null())) && (!(offset).is_null()) {
                    (*offset) = (((*offset) as usize).wrapping_add(
                        ((::std::mem::size_of::<MixFileClass_SubBlock>() as usize)
                            .wrapping_mul(((*ptr).Count as usize)))
                        .wrapping_add((::std::mem::size_of::<MixFileClass_FileHeader>() as usize)),
                    )) as i32;
                }
                return (true);
            }
            ptr = ((unsafe { LinkClass::Get_Next(&*(ptr as *const LinkClass)) }) as *mut MixFileClass);
        }
        return (false);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct First_6_SyncCell<T>(T);
impl<T> std::ops::Deref for First_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for First_6_SyncCell<T> {}
unsafe impl<T> Send for First_6_SyncCell<T> {}

unsafe fn __static_init_First_6() -> First_6_SyncCell<*mut MixFileClass> {
    First_6_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static First_6: std::sync::OnceLock<First_6_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn First_6_get() -> &'static *mut MixFileClass {
    &First_6.get_or_init(|| unsafe { __static_init_First_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn First_6_get_mut() -> &'static mut *mut MixFileClass {
    let cell = First_6.get_or_init(|| unsafe { __static_init_First_6() });
    &mut (*(cell as *const First_6_SyncCell<*mut MixFileClass> as *mut First_6_SyncCell<*mut MixFileClass>)).0
}

pub unsafe fn compfunc_7(mut ptr1: *const c_void, mut ptr2: *const c_void) -> i32 {
    if ((*(ptr1 as *const i32)) < (*(ptr2 as *const i32))) {
        return (-1_i32);
    }
    if ((*(ptr1 as *const i32)) > (*(ptr2 as *const i32))) {
        return (1);
    }
    return (0);
}

impl LinkClass {
pub unsafe fn copy_from(this: *mut Self, mut link: *mut LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { LinkClass::Zap(&mut *(this as *mut LinkClass)) });
        (unsafe { (*this).Add(link) });
    }
pub unsafe fn Zap(&mut self) {
        self.Next = std::ptr::null_mut();
        self.Prev = std::ptr::null_mut();
    }
pub unsafe fn copy_assign(this: *mut Self, mut link: *mut LinkClass) -> *mut LinkClass {
        (unsafe { LinkClass::Remove(&mut *(this as *mut LinkClass)) });
        (unsafe { (*this).Add(link) });
        return &mut (*link);
    }
pub unsafe fn Get_Next(&self) -> *mut LinkClass {
        return (self.Next);
    }
unsafe fn Get_Prev(&self) -> *mut LinkClass {
        return (self.Prev);
    }
pub unsafe fn Head_Of_List_8(&self) -> *const LinkClass {
        let mut link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Prev).is_null() {
            link = ((*link).Prev).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
    }
pub unsafe fn Tail_Of_List_10(&self) -> *const LinkClass {
        let mut link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Next).is_null() {
            link = ((*link).Next).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
    }
unsafe fn Add(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (*list).Next;
        (*list).Next = (self as *mut LinkClass);
        self.Prev = (list);
        self.Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = (self as *mut LinkClass);
        }
        return &mut (*(unsafe { self.Head_Of_List_8().cast_mut() }));
    }
unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Head_Of_List_8().cast_mut() });
        (*ptr).Prev = (self as *mut LinkClass);
        self.Next = ptr;
        self.Prev = std::ptr::null_mut();
        return &mut (*(self as *mut LinkClass));
    }
pub unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Tail_Of_List_10().cast_mut() });
        (*ptr).Next = (self as *mut LinkClass);
        self.Prev = ptr;
        self.Next = std::ptr::null_mut();
        return &mut (*(unsafe { self.Head_Of_List_8().cast_mut() }));
    }
pub unsafe fn Remove(&mut self) -> *mut LinkClass {
        let head: *mut LinkClass = (unsafe { self.Head_Of_List_8().cast_mut() });
        let tail: *mut LinkClass = (unsafe { self.Tail_Of_List_10().cast_mut() });
        if !(self.Prev).is_null() {
            (*self.Prev).Next = self.Next;
        }
        if !(self.Next).is_null() {
            (*self.Next).Prev = self.Prev;
        }
        self.Prev = std::ptr::null_mut();
        self.Next = std::ptr::null_mut();
        if ((head) == (self as *mut LinkClass)) {
            if ((tail) == (self as *mut LinkClass)) {
                return std::ptr::null_mut();
            }
            return (unsafe { (*tail).Head_Of_List_8().cast_mut() });
        }
        return (head);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_1_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_1_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_1_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_1() -> RequiredCD_1_SyncCell<i32> {
    RequiredCD_1_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_1: std::sync::OnceLock<RequiredCD_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_1_get() -> &'static i32 {
    &RequiredCD_1.get_or_init(|| unsafe { __static_init_RequiredCD_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_1_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_1.get_or_init(|| unsafe { __static_init_RequiredCD_1() });
    &mut (*(cell as *const RequiredCD_1_SyncCell<i32> as *mut RequiredCD_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_2_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_2_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_2_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_2() -> RunningAsDLL_2_SyncCell<bool> {
    RunningAsDLL_2_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_2: std::sync::OnceLock<RunningAsDLL_2_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_2_get() -> &'static bool {
    &RunningAsDLL_2.get_or_init(|| unsafe { __static_init_RunningAsDLL_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_2_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_2.get_or_init(|| unsafe { __static_init_RunningAsDLL_2() });
    &mut (*(cell as *const RunningAsDLL_2_SyncCell<bool> as *mut RunningAsDLL_2_SyncCell<bool>)).0
}
pub unsafe fn Calculate_CRC_9(mut buffer: *const c_void, mut length: i32) -> i32 {
    let mut crc: u32 = 0_u32;
    let mut p: *const u8 = (buffer as *const u8);
    let mut n: i32 = length;
    let mut words: i32 = ((n) / (4));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (words)) {
            'for_body: {
                let mut word: u32 = (((((*p.offset((0) as isize)) as u32)
                    | (((*p.offset((1) as isize)) as u32) << (8)))
                    | (((*p.offset((2) as isize)) as u32) << (16)))
                    | (((*p.offset((3) as isize)) as u32) << (24)));
                crc = (((crc) << (1)) | ((crc) >> (31)));
                crc = (crc).wrapping_add(word);
                p = (p).wrapping_add((4 as i32) as usize);
            }
            i.postfix_inc();
        }
    }
    let mut rest: i32 = ((n) & (3));
    if (rest != 0) {
        let mut word: u32 = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (rest)) {
                'for_body: {
                    word |= (((*p.offset((i) as isize)) as u32) << ((8) * (i)));
                }
                i.postfix_inc();
            }
        }
        crc = (((crc) << (1)) | ((crc) >> (31)));
        crc = (crc).wrapping_add(word);
    }
    return (crc as i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    *First_6_get();
    *RequiredCD_1_get();
    *RunningAsDLL_2_get();
}
