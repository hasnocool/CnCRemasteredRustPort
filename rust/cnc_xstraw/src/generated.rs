use std::ffi::{c_char, c_void};
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
pub unsafe fn Get_From_3(&mut self, straw: *mut Straw) {
        if ((self.ChainTo) != (straw)) {
            if (!((straw).is_null())) && (!(((*straw).ChainFrom).is_null())) {
                (unsafe { (*(*straw).ChainFrom).Get_From_3(std::ptr::null_mut()) });
                (*straw).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
            }
            self.ChainTo = straw;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Straw);
            }
        }
    }
pub unsafe fn Get(&mut self, source: *mut c_void, slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct Buffer {
    pub BufferPtr: *mut c_void,
    pub Size: i32,
    IsAllocated: bool,
}
impl Buffer {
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
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_1(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_3(this: *mut Self, mut buffer: *const c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_4(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0)) {
            (*this).BufferPtr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).IsAllocated = true;
        }
    }
pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let mut __p = (*this).BufferPtr;
                if !__p.is_null() {
                    let __len = (*this).Size.max(0) as usize;
                    if __len != 0 {
                        ::std::mem::drop(Box::from_raw(
                            ::std::slice::from_raw_parts_mut(__p, __len),
                        ))
                    }
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).IsAllocated = false;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct FileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    pub Handle: *mut c_void,
    pub Filename: *const c_char,
    pub Allocated: bool,
}
impl FileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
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
        if ((*this).Filename).is_null() {
            (unsafe { FileClass::Error(this, 12, (false as i32), filename) });
        }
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
            (unsafe { FileClass::Open_9(this, 1) });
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
    pub unsafe fn Open_8(
        this: *mut Self,
        mut filename: *const c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { FileClass::Set_Name(this, filename) });
        return (unsafe { FileClass::Open_9(this, rights) });
    }
    pub unsafe fn Open_9(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { FileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { FileClass::Error(this, 2, (false as i32), std::ptr::null()) });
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
                FileClass::Error(
                    this,
                    cnc_errno(),
                    (false as i32),
                    _filename,
                )
            });
            return ((false) as i32);
        }
        return ((true) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_9(this, 1) }) != 0) {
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
            (unsafe { FileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _filename: *const c_char = (*this).Filename;
                FileClass::Error(this, 9, (false as i32), _filename)
            });
            return (-1_i32);
        }
        if ((cnc_fseek((*this).Handle, (pos as i64) as i64, dir)) != (0)) {
            (unsafe {
                let _filename: *const c_char = (*this).Filename;
                FileClass::Error(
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
    pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        let mut byteswritten: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_9(this, 2) }) != 0) {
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
            byteswritten += (actual as i32);
            size -= (actual as i32);
            if ((actual) != (desired as usize)) {
                (unsafe {
                    let _filename: *const c_char = (*this).Filename;
                    FileClass::Error(this, 28, (false as i32), _filename)
                });
                break;
            }
        }
        cnc_fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { FileClass::Close(this) });
        }
        return (byteswritten);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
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
    pub unsafe fn Bias(this: *mut Self, mut bias: i32) {
        (*this).BiasStart += bias;
    }
}
#[repr(C)]

pub struct BufferStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    pub BufferPtr: Buffer,
    pub Index: i32,
}
impl BufferStraw {
pub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {
        Buffer::construct_1(
            &raw mut (*this).BufferPtr,
            (buffer as *mut c_void),
            length,
        );
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
pub unsafe fn Get(&mut self, source: *mut c_void, slen: i32) -> i32 {
        let mut total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let mut len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_2 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut c_char)
                            .offset((self.Index) as isize)
                            as *const c_void)
                    };
                    let mut __tmp_3 = { (len as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_2, source, __tmp_3)
                    }
                    source
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
#[repr(C)]

pub struct FileStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    pub File: *mut FileClass,
    pub HasOpened: bool,
}
impl FileStraw {
pub unsafe fn construct_1(this: *mut Self, mut file: *mut FileClass) {
        (&raw mut (*this).File).write(file);
        (&raw mut (*this).HasOpened).write(false);
    }
pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).File).write((file));
        (&raw mut (*this).HasOpened).write(false);
    }
pub unsafe fn Valid_File(this: *mut Self) -> bool {
        return (!(((*this).File).is_null()));
    }
pub unsafe fn Get(&mut self, source: *mut c_void, slen: i32) -> i32 {
        if ((unsafe { FileStraw::Valid_File((self as *mut FileStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { FileClass::Is_Open(&raw const (*(self.File).cast_const())) }) != 0) {
                self.HasOpened = true;
                if !((unsafe { FileClass::Is_Available(&raw mut (*self.File), (false as i32)) })
                    != 0)
                {
                    return (0);
                }
                if !((unsafe { FileClass::Open_9(&raw mut (*self.File), 1) }) != 0) {
                    return (0);
                }
            }
            return (unsafe { FileClass::Read(&raw mut (*self.File), source, slen) });
        }
        return (0);
    }
}
#[repr(C)]

pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
pub unsafe fn Put_To_5(&mut self, pipe: *mut Pipe) {
        if ((self.ChainTo) != (pipe)) {
            if (!((pipe).is_null())) && (!(((*pipe).ChainFrom).is_null())) {
                (unsafe { (*(*pipe).ChainFrom).Put_To_5(std::ptr::null_mut()) });
                (*pipe).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
                (unsafe { (*self.ChainTo).Flush() });
            }
            self.ChainTo = pipe;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Pipe);
            }
        }
    }
pub unsafe fn Put(&mut self, source: *const c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Put(source, length) });
        }
        return (length);
    }
pub unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct BufferPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    pub BufferPtr: Buffer,
    pub Index: i32,
}
impl BufferPipe {
pub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {
        Buffer::construct_1(&raw mut (*this).BufferPtr, buffer, length);
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
pub unsafe fn Put(&mut self, source: *const c_void, slen: i32) -> i32 {
        let mut total: i32 = 0;
        if ((unsafe { BufferPipe::Is_Valid((self as *mut BufferPipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            let mut len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_2 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut c_char)
                            .offset((self.Index) as isize)
                            as *mut c_void)
                    };
                    let mut __tmp_3 = { (len as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_2, __tmp_3)
                    }
                    __tmp_2
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
#[repr(C)]

pub struct FilePipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    pub File: *mut FileClass,
    pub HasOpened: bool,
}
impl FilePipe {
pub unsafe fn construct_1(this: *mut Self, mut file: *mut FileClass) {
        (&raw mut (*this).File).write(file);
        (&raw mut (*this).HasOpened).write(false);
    }
pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).File).write((file));
        (&raw mut (*this).HasOpened).write(false);
    }
pub unsafe fn Valid_File(this: *mut Self) -> bool {
        return (!(((*this).File).is_null()));
    }
pub unsafe fn Put(&mut self, source: *const c_void, slen: i32) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };
        
        if ((unsafe { FilePipe::Valid_File((self as *mut FilePipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { FileClass::Is_Open(&raw const (*(self.File).cast_const())) }) != 0) {
                self.HasOpened = true;
                (unsafe { FileClass::Open_9(&raw mut (*self.File), 2) });
            }
            return (unsafe { FileClass::Write(&raw mut (*self.File), source, slen) });
        }
        return (0);
    }
pub unsafe fn End(&mut self) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };
        
        let mut total: i32 = (unsafe { Pipe::End(&mut *chain, ) });
        if (unsafe { FilePipe::Valid_File((self as *mut FilePipe)) }) && (self.HasOpened) {
            self.HasOpened = false;
            (unsafe { FileClass::Close(&raw mut (*self.File)) });
        }
        return (total);
    }
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);

pub unsafe fn __cpp2rust_init_globals() {}

// `Pipe::End`: the base's inline member, re-emitted from its shipped body. Its
// `Flush()` reaches `Pipe::Flush` -- the chain flush -- because neither
// `BufferPipe` nor `FilePipe` overrides it.
impl Pipe {
    pub unsafe fn End(&mut self) -> i32 {
        return (unsafe { self.Flush() });
    }
}
