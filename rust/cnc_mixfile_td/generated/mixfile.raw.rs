extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn strupr_0(mut s: *mut libc::c_char) -> *mut libc::c_char {
    {
        let mut p: *mut libc::c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = (({
                    let mut __tmp_0 = { (((*p) as u8) as i32) };
                    if (0..=255).contains(&__tmp_0) {
                        (__tmp_0 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_0
                    }
                }) as libc::c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct FileStub {
    Handle: *mut ::libc::c_void,
    Name: *mut libc::c_char,
}
impl FileStub {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (&raw mut (*this).Name).write(std::ptr::null_mut());
        (unsafe { FileStub::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        libcc2rs::free_unsafe(((*this).Name as *mut ::libc::c_void));
        (*this).Name = if !(filename).is_null() {
            libcc2rs::strdup_unsafe(filename)
        } else {
            std::ptr::null_mut()
        };
        return ((*this).Name).cast_const();
    }
    pub unsafe fn File_Name(this: *const Self) -> *const libc::c_char {
        return ((*this).Name).cast_const();
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        let mut probe: *mut ::libc::c_void = (if !((*this).Name).is_null() {
            libc::fopen(((*this).Name).cast_const(), c"rb".as_ptr())
        } else {
            std::ptr::null_mut()
        } as *mut ::libc::c_void);
        if !(!(probe).is_null()) {
            return 0;
        }
        libc::fclose((probe as *mut ::libc::FILE));
        return 1;
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Open_8(this: *mut Self) -> i32 {
        (unsafe { FileStub::Close(this) });
        (*this).Handle = (if !((*this).Name).is_null() {
            libc::fopen(((*this).Name).cast_const(), c"rb".as_ptr())
        } else {
            std::ptr::null_mut()
        } as *mut ::libc::c_void);
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Open_9(this: *mut Self, mut filename: *const libc::c_char, mut _a1: i32) -> i32 {
        (unsafe { FileStub::Set_Name(this, filename) });
        return (unsafe { FileStub::Open_8(this) });
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        if ((!(!((*this).Handle).is_null())) || (!(!(buffer).is_null()))) || ((size) < (1)) {
            return 0;
        }
        return ((libcc2rs::fread_unsafe(
            buffer,
            1_usize,
            (size as usize),
            ((*this).Handle as *mut ::libc::FILE),
        )) as i32);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !(!((*this).Handle).is_null()) {
            return -1_i32;
        }
        if ((libc::fseek(
            ((*this).Handle as *mut ::libc::FILE),
            (pos as i64) as ::libc::c_long,
            dir,
        )) != (0))
        {
            return -1_i32;
        }
        return ((libc::ftell(((*this).Handle as *mut ::libc::FILE)) as i64) as i32);
    }
    pub unsafe fn Close(this: *mut Self) {
        if !((*this).Handle).is_null() {
            libc::fclose(((*this).Handle as *mut ::libc::FILE));
            (*this).Handle = std::ptr::null_mut();
        }
    }
}
impl DefaultConstructibleUnsafe for FileStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (&raw mut (*this).Name).write(std::ptr::null_mut());
    }
}
impl DestructibleUnsafe for FileStub {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { FileStub::Close(this) });
        libcc2rs::free_unsafe(((*this).Name as *mut ::libc::c_void));
    }
}
pub unsafe fn Force_CD_Available_3(mut _a0: i32) -> bool {
    return true;
}
pub unsafe fn Prog_End_4(mut _a0: *const libc::c_char, mut _a1: bool) {}
pub unsafe fn Add_Long_To_Pointer_5(
    mut ptr: *mut ::libc::c_void,
    mut add: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *mut libc::c_char).offset((add) as isize)) as *mut ::libc::c_void);
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe)]
pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl LinkClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
impl LessThanComparableUnsafe for MixFileClass_SubBlock {
    unsafe fn less(this: *const Self, two: *const Self) -> bool {
        ((MixFileClass_SubBlock::operator_lt(this, two.cast_mut())) != 0)
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
struct MixFileClass_FileHeader {
    pub count: i16,
    pub size: i32,
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DefaultConstructibleUnsafe)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct MixFileClass {
    pub Filename: *const libc::c_char,
    Count: i32,
    DataSize: i32,
    Buffer: *mut MixFileClass_SubBlock,
    Data: *mut ::libc::c_void,
}
impl MixFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Count).write(0_i32);
        (&raw mut (*this).DataSize).write(0_i32);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        object_unsafe!(file, FileStub);
        (*this).Data = std::ptr::null_mut();
        (*this).Count = 0;
        (*this).Buffer = std::ptr::null_mut();
        (unsafe { FileStub::Set_Name(&raw mut file, filename) });
        (*this).Filename =
            (libcc2rs::strdup_unsafe((unsafe { FileStub::File_Name(&raw const file) })))
                .cast_const();
        if !(unsafe {
            Force_CD_Available_3((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_1)))
        }) {
            (unsafe { Prog_End_4(c"MixFileClass::MixFileClass CD not found".as_ptr(), true) });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_2)) {
                libcc2rs::cpp2rust_exit(1);
            };
            return;
        }
        if ((unsafe { FileStub::Is_Available(&raw mut file, (true as i32)) }) != 0) {
            let mut fileheader: MixFileClass_FileHeader = <MixFileClass_FileHeader>::default();
            (unsafe { FileStub::Open_8(&raw mut file) });
            (unsafe {
                let _buffer: *mut ::libc::c_void =
                    ((&mut fileheader as *mut MixFileClass_FileHeader) as *mut ::libc::c_void);
                let _size: i32 = (::std::mem::size_of::<MixFileClass_FileHeader>() as i32);
                FileStub::Read(&raw mut file, _buffer, _size)
            });
            (*this).Count = (fileheader.count as i32);
            (*this).DataSize = fileheader.size;
            (*this).Buffer = Box::leak(
                (0..((*this).Count as usize))
                    .map(|_| <MixFileClass_SubBlock>::default())
                    .collect::<Box<[MixFileClass_SubBlock]>>(),
            );
            if !((*this).Buffer).is_null() {
                (unsafe {
                    let _buffer: *mut ::libc::c_void = ((*this).Buffer as *mut ::libc::c_void);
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
        (unsafe { (*this).Zap() });
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut First_6)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_6)) = this;
        } else {
            (unsafe {
                (*this).Add_Tail(&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut First_6))))
            });
        }
    }
}
static mut First_6: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl MixFileClass {
    pub unsafe fn Free_3(mut filename: *const libc::c_char) -> bool {
        let mut ptr: *mut MixFileClass = (unsafe { MixFileClass::Finder(filename) });
        if !(ptr).is_null() {
            (unsafe { MixFileClass::Free_5(&raw mut (*ptr)) });
            return (true);
        }
        return (false);
    }
}
impl MixFileClass {
    pub unsafe fn Free_All() {
        'loop_: while !(*std::cell::LazyCell::force_mut(&mut *&raw mut First_6)).is_null() {
            {
                let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut First_6));
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl DestructibleUnsafe for MixFileClass {
    unsafe fn destroy(this: *mut Self) {
        if !((*this).Filename).is_null() {
            libcc2rs::free_unsafe((((*this).Filename as *mut libc::c_char) as *mut ::libc::c_void));
        }
        if !((*this).Data).is_null() {
            {
                let __p = (*this).Data;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
        }
        if !((*this).Buffer).is_null() {
            {
                let __p = (*this).Buffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<MixFileClass_SubBlock>(),
                    )))
                }
            };
        }
        if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut First_6))) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_6)) =
                ((unsafe { (*this).Get_Next() }) as *mut MixFileClass);
        } else {
            (unsafe { (*this).Remove() });
        }
    }
}
impl MixFileClass {}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = std::ptr::null_mut();
        (unsafe {
            MixFileClass::Offset_8(
                filename,
                (&mut ptr as *mut *mut ::libc::c_void),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        });
        return (ptr).cast_const();
    }
}
impl MixFileClass {
    unsafe fn Finder(mut filename: *const libc::c_char) -> *mut MixFileClass {
        let mut ptr: *mut MixFileClass = std::ptr::null_mut();
        ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut First_6));
        'loop_: while !(ptr).is_null() {
            if ((libc::strcasecmp(
                (&(*(*ptr).Filename.offset(
                    ((libc::strlen((*ptr).Filename)).wrapping_sub(libc::strlen(filename))) as isize,
                )) as *const libc::c_char),
                filename,
            )) == (0))
            {
                return (ptr);
            }
            ptr = ((unsafe { (*ptr).Get_Next() }) as *mut MixFileClass);
        }
        return std::ptr::null_mut();
    }
}
impl MixFileClass {
    pub unsafe fn Cache_7(mut filename: *const libc::c_char) -> bool {
        let mut mixer: *mut MixFileClass = (unsafe { MixFileClass::Finder(filename) });
        if !(mixer).is_null() {
            return (unsafe { MixFileClass::Cache_6(&raw mut (*mixer)) });
        }
        return (false);
    }
}
impl MixFileClass {
    pub unsafe fn Cache_6(this: *mut Self) -> bool {
        if !((*this).Data).is_null() {
            return (true);
        }
        (*this).Data = (Box::leak(
            (0..((*this).DataSize as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        ) as *mut ::libc::c_void);
        if !((*this).Data).is_null() {
            object_unsafe!(file, FileStub::construct_1((*this).Filename));
            (unsafe { FileStub::Open_8(&raw mut file) });
            (unsafe {
                FileStub::Seek(
                    &raw mut file,
                    ((((::std::mem::size_of::<MixFileClass_SubBlock>() as usize)
                        .wrapping_mul(((*this).Count as usize)))
                    .wrapping_add((::std::mem::size_of::<MixFileClass_FileHeader>() as usize)))
                        as i32),
                    ::libc::SEEK_CUR,
                )
            });
            let mut actual: i32 = (unsafe {
                let _buffer: *mut ::libc::c_void = (*this).Data;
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
}
impl MixFileClass {
    pub unsafe fn Free_5(this: *mut Self) {
        if !((*this).Data).is_null() {
            {
                let __p = (*this).Data;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
            (*this).Data = std::ptr::null_mut();
        }
    }
}
pub unsafe fn compfunc_7(mut ptr1: *const ::libc::c_void, mut ptr2: *const ::libc::c_void) -> i32 {
    if ((*(ptr1 as *const i32)) < (*(ptr2 as *const i32))) {
        return (-1_i32);
    }
    if ((*(ptr1 as *const i32)) > (*(ptr2 as *const i32))) {
        return (1);
    }
    return (0);
}
impl MixFileClass {
    pub unsafe fn Offset_8(
        mut filename: *const libc::c_char,
        mut realptr: *mut *mut ::libc::c_void,
        mut mixfile: *mut *mut MixFileClass,
        mut offset: *mut i32,
        mut size: *mut i32,
    ) -> bool {
        let mut ptr: *mut MixFileClass = std::ptr::null_mut();
        if !(!(filename).is_null()) {
            return (false);
        }
        let mut file_name_copy: [libc::c_char; 260] = [(0 as libc::c_char); 260];
        (unsafe { strcpy_8(file_name_copy.as_mut_ptr(), filename) });
        (unsafe { strupr_0(file_name_copy.as_mut_ptr()) });
        let mut crc: i32 = (unsafe {
            let _buffer: *const ::libc::c_void =
                (file_name_copy.as_mut_ptr() as *const ::libc::c_void);
            let _length: i32 = ((libc::strlen((file_name_copy.as_mut_ptr()).cast_const())) as i32);
            Calculate_CRC_9(_buffer, _length)
        });
        let mut key: MixFileClass_SubBlock = <MixFileClass_SubBlock>::default();
        key.CRC = crc;
        ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut First_6));
        'loop_: while !(ptr).is_null() {
            let mut block: *mut MixFileClass_SubBlock = std::ptr::null_mut();
            block = ((libc::bsearch(
                ((&mut key as *mut MixFileClass_SubBlock) as *const ::libc::c_void),
                ((*ptr).Buffer as *const ::libc::c_void),
                ((*ptr).Count as usize),
                ::std::mem::size_of::<MixFileClass_SubBlock>(),
                Some(std::mem::transmute::<
                    *const (),
                    unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
                >(
                    (compfunc_7 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32)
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
            ptr = ((unsafe { (*ptr).Get_Next() }) as *mut MixFileClass);
        }
        return (false);
    }
}
impl LinkClass {
    pub unsafe fn copy_from(this: *mut Self, link: *mut LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Zap() });
        (unsafe { (*this).Add(link) });
    }
}
impl DefaultConstructibleUnsafe for LinkClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Zap() });
    }
}
impl LinkClass {}
impl DestructibleUnsafe for LinkClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Remove() });
    }
}
impl LinkClass {
    unsafe fn Zap(&mut self) {
        self.Next = std::ptr::null_mut();
        self.Prev = std::ptr::null_mut();
    }
}
impl LinkClass {
    pub unsafe fn copy_assign(this: *mut Self, link: *mut LinkClass) -> *mut LinkClass {
        (unsafe { (*this).Remove() });
        (unsafe { (*this).Add(link) });
        return &mut (*link);
    }
}
impl LinkClass {
    unsafe fn Get_Next(&self) -> *mut LinkClass {
        return (self.Next);
    }
}
impl LinkClass {
    unsafe fn Get_Prev(&self) -> *mut LinkClass {
        return (self.Prev);
    }
}
impl LinkClass {
    unsafe fn Head_Of_List_8(&self) -> *const LinkClass {
        let link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Prev).is_null() {
            link = ((*link).Prev).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
    }
}
impl LinkClass {
    unsafe fn Tail_Of_List_10(&self) -> *const LinkClass {
        let link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Next).is_null() {
            link = ((*link).Next).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
    }
}
impl LinkClass {
    unsafe fn Add(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (*list).Next;
        (*list).Next = (self as *mut LinkClass);
        self.Prev = (list);
        self.Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = (self as *mut LinkClass);
        }
        return &mut (*(unsafe { self.Head_Of_List_9() }));
    }
}
impl LinkClass {
    unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Head_Of_List_9() });
        (*ptr).Prev = (self as *mut LinkClass);
        self.Next = ptr;
        self.Prev = std::ptr::null_mut();
        return &mut (*(self as *mut LinkClass));
    }
}
impl LinkClass {
    unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Tail_Of_List_11() });
        (*ptr).Next = (self as *mut LinkClass);
        self.Prev = ptr;
        self.Next = std::ptr::null_mut();
        return &mut (*(unsafe { self.Head_Of_List_9() }));
    }
}
impl LinkClass {
    unsafe fn Remove(&mut self) -> *mut LinkClass {
        let head: *mut LinkClass = (unsafe { self.Head_Of_List_9() });
        let tail: *mut LinkClass = (unsafe { self.Tail_Of_List_11() });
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
            return (unsafe { (*tail).Head_Of_List_9() });
        }
        return (head);
    }
}
pub static mut RequiredCD_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut RunningAsDLL_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Calculate_CRC_9(mut buffer: *const ::libc::c_void, mut length: i32) -> i32 {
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
impl CopyAssignableUnsafe for FileStub {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("FileStub::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for FileStub {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("FileStub::copy_constructor is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for MixFileClass_SubBlock {
    unsafe fn equal(this: *const Self, two: *const Self) -> bool {
        ((MixFileClass_SubBlock::operator_eq(this, two.cast_mut())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const First_6);
    std::cell::LazyCell::force(&*&raw const RequiredCD_1);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_2);
}
