use std::ffi::{c_char, c_void};
#[repr(C)]

pub struct Buffer {
    pub BufferPtr: *mut c_void,
    pub Size: i32,
    pub IsAllocated: bool,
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
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {
    pub Filename: *const c_char,
}
impl MixFileClass {
pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(filename);
    }
pub unsafe fn Offset(
        mut filename: *const c_char,
        mut realptr: *mut *mut c_void,
        mut mixfile: *mut *mut MixFileClass,
        mut offset: *mut i32,
        mut size: *mut i32,
    ) -> bool {
        if (filename).is_null() {
            return (false);
        }
        if ((cnc_strncmp(filename, c"MIX!".as_ptr(), 4_usize)) == (0)) {
            if !(realptr).is_null() {
                (*realptr) = ((*CNC_Mix_Payload_16_get_mut())
                    .as_mut_ptr() as *mut c_void);
            }
            if !(mixfile).is_null() {
                (*mixfile) =
                    (&raw mut (*CNC_Mix_Archive_17_get_mut())
                        as *mut MixFileClass);
            }
            if !(offset).is_null() {
                (*offset) = 0;
            }
            if !(size).is_null() {
                (*size) = 16;
            }
            return (true);
        }
        if ((cnc_strncmp(filename, c"MIXDISK!".as_ptr(), 8_usize)) == (0)) {
            (*CNC_Mix_Archive_17_get_mut()).Filename =
                (cnc_strdup(filename.offset((8) as isize))).cast_const();
            if !(realptr).is_null() {
                (*realptr) = std::ptr::null_mut();
            }
            if !(mixfile).is_null() {
                (*mixfile) =
                    (&raw mut (*CNC_Mix_Archive_17_get_mut())
                        as *mut MixFileClass);
            }
            if !(offset).is_null() {
                (*offset) = 4;
            }
            if !(size).is_null() {
                (*size) = 8;
            }
            return (true);
        }
        return (false);
    }
}
pub unsafe fn Force_CD_Available_2(mut _a0: i32) -> bool {
    return true;
}
pub unsafe fn Prog_End_3(mut _a0: *const c_char, mut _a1: bool) {}
pub unsafe fn Emergency_Exit_4(mut _a0: i32) {}
#[repr(C)]
#[derive(Clone)]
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
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        (&raw mut (*this).IsDisabled).write((false as u32));
        (unsafe { CDFileClass::Set_Name(this, filename) });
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
        (unsafe { CDFileClass::Bias(this, 0, -1_i32) });
        (*this).Filename = (cnc_strdup(filename)).cast_const();
        if ((*this).Filename).is_null() {
            (unsafe { CDFileClass::Error(this, 12, (false as i32), filename) });
        }
        (*this).Allocated = true;
        return ((*this).Filename);
    }
    pub unsafe fn Searching(this: *mut Self, mut on: i32) {
        (*this).IsDisabled = (!(on != 0) as u32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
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
    pub unsafe fn Open_9(
        this: *mut Self,
        mut filename: *const c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { CDFileClass::Set_Name(this, filename) });
        return (unsafe { CDFileClass::Open_10(this, rights) });
    }
    pub unsafe fn Open_10(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { CDFileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { CDFileClass::Error(this, 2, (false as i32), std::ptr::null()) });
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
                CDFileClass::Error(
                    this,
                    cnc_errno(),
                    (false as i32),
                    _filename,
                )
            });
            return ((false) as i32);
        }
        if (((*this).BiasStart) != (0)) || (((*this).BiasLength) != (-1_i32)) {
            (unsafe { CDFileClass::Seek(this, 0, 0) });
        }
        return ((true) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { CDFileClass::Open_10(this, 1) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        if (((*this).BiasLength) != (-1_i32)) {
            let mut remainder: i32 =
                (((*this).BiasLength) - (unsafe { CDFileClass::Seek(this, 0, 1) }));
            size = if ((size) < (remainder)) {
                size
            } else {
                remainder
            };
        }
        'loop_: while ((size) > (0)) {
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
            (unsafe { CDFileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if (((*this).BiasLength) != (-1_i32)) {
            'switch: {
                match { dir } {
                    __v if __v == 0 => {
                        if ((pos) > ((*this).BiasLength)) {
                            pos = (*this).BiasLength;
                        }
                        pos += (*this).BiasStart;
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        dir = 0;
                        pos += (((*this).BiasStart) + ((*this).BiasLength));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            let mut newpos: i32 =
                ((unsafe { CDFileClass::Raw_Seek(this, pos, dir) }) - ((*this).BiasStart));
            if ((newpos) < (0)) {
                newpos = ((unsafe {
                    let _pos: i32 = (*this).BiasStart;
                    CDFileClass::Raw_Seek(this, _pos, 0)
                }) - ((*this).BiasStart));
            }
            if ((newpos) > ((*this).BiasLength)) {
                newpos = ((unsafe {
                    let _pos: i32 = (((*this).BiasStart) + ((*this).BiasLength));
                    CDFileClass::Raw_Seek(this, _pos, 0)
                }) - ((*this).BiasStart));
            }
            return (newpos);
        }
        return (unsafe { CDFileClass::Raw_Seek(this, pos, dir) });
    }
    pub unsafe fn Size(this: *mut Self) -> i32 {
        if (((*this).BiasLength) != (-1_i32)) {
            return ((*this).BiasLength);
        }
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            let mut pos: i32 = (unsafe { CDFileClass::Raw_Seek(this, 0, 1) });
            let mut end: i32 = (unsafe { CDFileClass::Raw_Seek(this, 0, 2) });
            (unsafe { CDFileClass::Raw_Seek(this, pos, 0) });
            return (end);
        }
        let mut probe: *mut c_void = if !((*this).Filename).is_null() {
            cnc_fopen((*this).Filename, c"rb".as_ptr())
        } else {
            std::ptr::null_mut()
        };
        if (probe).is_null() {
            return (0);
        }
        cnc_fseek(probe, 0_i64 as i64, 2);
        let mut size: i32 = ((cnc_ftell(probe) as i64) as i32);
        cnc_fclose(probe);
        return (size);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { CDFileClass::Open_10(this, 2) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        'loop_: while ((size) > (0)) {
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
                    CDFileClass::Error(this, 28, (false as i32), _filename)
                });
                break;
            }
        }
        if (((*this).BiasLength) != (-1_i32)) {
            if ((unsafe { CDFileClass::Raw_Seek(this, 0, 1) })
                > (((*this).BiasStart) + ((*this).BiasLength)))
            {
                (*this).BiasLength =
                    ((unsafe { CDFileClass::Raw_Seek(this, 0, 1) })
                        - ((*this).BiasStart));
            }
        }
        cnc_fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { CDFileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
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
        (*this).BiasLength = ((unsafe { CDFileClass::Size(this) }) as i32);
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
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe { CDFileClass::Seek(this, 0, 0) });
        }
    }
    pub unsafe fn Get_File_Handle(this: *mut Self) -> *mut c_void {
        return ((*this).Handle);
    }
    pub unsafe fn Raw_Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _filename: *const c_char = (*this).Filename;
                CDFileClass::Error(this, 9, (false as i32), _filename)
            });
            return (-1_i32);
        }
        if ((cnc_fseek((*this).Handle, (pos as i64) as i64, dir)) != (0)) {
            (unsafe {
                let _filename: *const c_char = (*this).Filename;
                CDFileClass::Error(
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

pub struct CCFileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    pub BiasLength: i32,
    pub Handle: *mut c_void,
    pub Filename: *const c_char,
    pub Allocated: bool,
    pub IsDisabled: u32,

    pub Data: Buffer,
    pub Position: i32,
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self) {
        // `CDFileClass(void)` (`CDFILE.CPP:69-72`) plus `Position(0)`.
        (*this).Rights = 1_i32;
        (*this).BiasStart = 0_i32;
        (*this).BiasLength = -1_i32;
        (*this).Handle = std::ptr::null_mut();
        (*this).Filename = std::ptr::null();
        (*this).Allocated = false;
        (*this).IsDisabled = 0_u32;
        (*this).Data.BufferPtr = std::ptr::null_mut();
        (*this).Data.Size = 0;
        (*this).Data.IsAllocated = false;
        (*this).Position = 0_i32;
    }

pub unsafe fn construct_2(this: *mut Self, mut filename: *const c_char) {
        CCFileClass::construct(this);
        Buffer::construct_1(&raw mut (*this).Data, std::ptr::null_mut(), 0);
        (&raw mut (*this).Position).write(0);
        (unsafe { CDFileClass::Set_Name(this as *mut CDFileClass, filename) });
    }
pub unsafe fn Is_Resident(this: *const Self) -> bool {
        return (!((unsafe { Buffer::Get_Buffer(&raw const (*this).Data) }).is_null()));
    }
    pub unsafe fn Error(&mut self, _a0: i32, _a1: i32, _a2: *const c_char) {
        if !(unsafe {
            Force_CD_Available_2((*RequiredCD_0_get_mut()))
        }) {
            (unsafe { Prog_End_3(c"CCFileClass::Error CD not found".as_ptr(), true) });
            if !((*RunningAsDLL_1_get_mut()) != 0) {
                (unsafe { Emergency_Exit_4(1) });
            }
        }
    }
    pub unsafe fn Write(&mut self, mut buffer: *const c_void, mut size: i32) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            (unsafe {
                let _arg2: *const c_char =
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) });
                self.Error(13, (false as i32), _arg2)
            });
        }
        return (unsafe { CDFileClass::Write((self as *mut CCFileClass as *mut CDFileClass), buffer, size) });
    }
    pub unsafe fn Read(&mut self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut opened: bool = false;
        if !((unsafe { self.Is_Open() }) != 0) {
            if ((unsafe { self.Open_8(1) }) != 0) {
                opened = true;
            }
        }
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            let maximum: i32 =
                ((unsafe { Buffer::Get_Size(&raw const self.Data) }) - (self.Position));
            size = if ((maximum) < (size)) { maximum } else { size };
            if (size != 0) {
                {
                    let mut __tmp_0 = {
                        ((unsafe { Buffer::to_pmutlibcc_char(&raw const self.Data) })
                            .offset((self.Position) as isize)
                            as *const c_void)
                    };
                    let mut __tmp_1 = { (size as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
                    }
                    buffer
                };
                self.Position += size;
            }
            if opened {
                (unsafe { self.Close() });
            }
            return (size);
        }
        let s: i32 = (unsafe { CDFileClass::Read((self as *mut CCFileClass as *mut CDFileClass), buffer, size) });
        if opened {
            (unsafe { self.Close() });
        }
        return (s);
    }
    pub unsafe fn Seek(&mut self, mut pos: i32, mut dir: i32) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            'switch: {
                match { dir } {
                    __v if __v == 2 => {
                        self.Position = (unsafe { Buffer::Get_Size(&raw const self.Data) });
                        break 'switch;
                    }
                    __v if __v == 0 => {
                        self.Position = 0;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            self.Position += pos;
            self.Position = if ((self.Position) < (0)) {
                0
            } else {
                self.Position
            };
            self.Position =
                if ((self.Position) > (unsafe { Buffer::Get_Size(&raw const self.Data) })) {
                    (unsafe { Buffer::Get_Size(&raw const self.Data) })
                } else {
                    self.Position
                };
            return (self.Position);
        }
        return (unsafe { CDFileClass::Seek((self as *mut CCFileClass as *mut CDFileClass), pos, dir) });
    }
    pub unsafe fn Size(&mut self) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            return (unsafe { Buffer::Get_Size(&raw const self.Data) });
        }
        if !((unsafe { CDFileClass::Is_Available((self as *mut CCFileClass as *mut CDFileClass), (false as i32)) })
            != 0)
        {
            let mut length: i32 = 0;
            (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) }),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    (&mut length as *mut i32),
                )
            });
            return (length);
        }
        return (unsafe { CDFileClass::Size((self as *mut CCFileClass as *mut CDFileClass)) });
    }
    pub unsafe fn Is_Available(&mut self, _a0: i32) -> i32 {
        if ((unsafe { self.Is_Open() }) != 0) {
            return ((true) as i32);
        }
        if (unsafe {
            MixFileClass::Offset(
                (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) }),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        }) {
            return ((true) as i32);
        }
        return (unsafe { CDFileClass::Is_Available((self as *mut CCFileClass as *mut CDFileClass), (false as i32)) });
    }
    pub unsafe fn Is_Open(&self) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *const CCFileClass)) }) {
            return ((true) as i32);
        }
        return (unsafe { CDFileClass::Is_Open((self as *const CCFileClass as *const CDFileClass)) });
    }
    pub unsafe fn Close(&mut self) {
        Buffer::construct_1(&raw mut self.Data, std::ptr::null_mut(), 0);
        self.Position = 0;
        (unsafe { CDFileClass::Close((self as *mut CCFileClass as *mut CDFileClass)) });
    }
    pub unsafe fn Open_8(&mut self, rights: i32) -> i32 {
        (unsafe { self.Close() });
        if (((rights) & (2)) != 0)
            || ((unsafe { CDFileClass::Is_Available((self as *mut CCFileClass as *mut CDFileClass), (false as i32)) })
                != 0)
        {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass as *mut CDFileClass), rights) });
        }
        let mut mixfile: *mut MixFileClass = std::ptr::null_mut();
        let mut pointer: *mut c_void = std::ptr::null_mut();
        let mut length: i32 = 0;
        let mut start: i32 = 0;
        if (unsafe {
            MixFileClass::Offset(
                (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) }),
                (&mut pointer as *mut *mut c_void),
                (&mut mixfile as *mut *mut MixFileClass),
                (&mut start as *mut i32),
                (&mut length as *mut i32),
            )
        }) {
            assert!(!((mixfile).is_null()));
            if ((pointer).is_null()) && (!((mixfile).is_null())) {
                let dupfile: *mut c_char = cnc_strdup(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) }),
                );
                (unsafe { self.Open_7((*mixfile).Filename, 1) });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass as *mut CDFileClass), (false as i32)) });
                (unsafe {
                    CDFileClass::Set_Name((self as *mut CCFileClass as *mut CDFileClass), (dupfile).cast_const())
                });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass as *mut CDFileClass), (true as i32)) });
                cnc_free((dupfile as *mut c_void));
                (unsafe { CDFileClass::Bias((self as *mut CCFileClass as *mut CDFileClass), 0, -1_i32) });
                (unsafe { CDFileClass::Bias((self as *mut CCFileClass as *mut CDFileClass), start, length) });
                (unsafe { self.Seek(0, 0) });
            } else {
                Buffer::construct_1(&raw mut self.Data, pointer, length);
                self.Position = 0;
            }
        } else {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass as *mut CDFileClass), rights) });
        }
        return ((true) as i32);
    }
    pub unsafe fn Get_Date_Time(&mut self) -> u32 {
        let mut datetime: u32 = 0_u32;
        let mut mixfile: *mut MixFileClass = std::ptr::null_mut();
        datetime = (unsafe { CDFileClass::Get_Date_Time((self as *mut CCFileClass as *mut CDFileClass)) });
        if !(datetime != 0) {
            if (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) }),
                    std::ptr::null_mut(),
                    (&mut mixfile as *mut *mut MixFileClass),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            }) {
                return (unsafe {
                    {
                        let mut __v: CCFileClass = std::mem::zeroed();
                        CCFileClass::construct_2(&raw mut __v, (*mixfile).Filename);
                        __v
                    }
                    .Get_Date_Time()
                });
            }
        }
        return (datetime);
    }
    pub unsafe fn Set_Date_Time(&mut self, mut datetime: u32) -> bool {
        let mut status: bool = false;
        let mut mixfile: *mut MixFileClass = std::ptr::null_mut();
        status = (unsafe { CDFileClass::Set_Date_Time((self as *mut CCFileClass as *mut CDFileClass), datetime) });
        if !(status) {
            if (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) }),
                    std::ptr::null_mut(),
                    (&mut mixfile as *mut *mut MixFileClass),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            }) {
                return (unsafe {
                    {
                        let mut __v: CCFileClass = std::mem::zeroed();
                        CCFileClass::construct_2(&raw mut __v, (*mixfile).Filename);
                        __v
                    }
                    .Set_Date_Time(datetime)
                });
            }
        }
        return (status);
    }
    pub unsafe fn Open_7(&mut self, filename: *const c_char, rights: i32) -> i32 {
        (unsafe { CDFileClass::Set_Name((self as *mut CCFileClass as *mut CDFileClass), filename) });
        return (unsafe { self.Open_8(rights) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Handles_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Handles_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Handles_5_SyncCell<T> {}
unsafe impl<T> Send for Handles_5_SyncCell<T> {}

unsafe fn __static_init_Handles_5() -> Handles_5_SyncCell<[CCFileClass; 10]> {
    Handles_5_SyncCell(unsafe { 
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct(&raw mut __v);
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Handles_5: std::sync::OnceLock<Handles_5_SyncCell<[CCFileClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Handles_5_get() -> &'static [CCFileClass; 10] {
    &Handles_5.get_or_init(|| unsafe { __static_init_Handles_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Handles_5_get_mut() -> &'static mut [CCFileClass; 10] {
    let cell = Handles_5.get_or_init(|| unsafe { __static_init_Handles_5() });
    &mut (*(cell as *const Handles_5_SyncCell<[CCFileClass; 10]> as *mut Handles_5_SyncCell<[CCFileClass; 10]>)).0
}
pub unsafe fn Open_File_6(mut file_name: *const c_char, mut mode: i32) -> i32 {
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[CCFileClass; 10]>() as usize)
                .wrapping_div((::std::mem::size_of::<CCFileClass>() as usize)))
                as i32))
        {
            'for_body: {
                if !((unsafe {
                    (*Handles_5_get_mut())[(index) as usize]
                        .Is_Open()
                }) != 0)
                {
                    if ((unsafe {
                        (*Handles_5_get_mut())
                            [(index) as usize]
                            .Open_7(file_name, mode)
                    }) != 0)
                    {
                        return (index);
                    }
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
    }
    return (-1_i32);
}
pub unsafe fn Close_File_7(mut handle: i32) {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_5_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        (unsafe {
            (*Handles_5_get_mut())[(handle) as usize].Close()
        });
    }
}
pub unsafe fn Read_File_8(mut handle: i32, mut buf: *mut c_void, mut bytes: u32) -> i32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_5_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return (unsafe {
            (*Handles_5_get_mut())[(handle) as usize]
                .Read(buf, (bytes as i32))
        });
    }
    return (0);
}
pub unsafe fn Write_File_9(mut handle: i32, mut buf: *const c_void, mut bytes: u32) -> i32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_5_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return (unsafe {
            (*Handles_5_get_mut())[(handle) as usize]
                .Write(buf, (bytes as i32))
        });
    }
    return (0);
}
pub unsafe fn Find_File_10(mut file_name: *const c_char) -> i32 {
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_2(&raw mut file, file_name);
    return (unsafe { file.Is_Available((false as i32)) });
}
pub unsafe fn Load_Alloc_Data_11(
    mut name: *const c_char,
    mut _a1: i32,
) -> *mut c_void {
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_2(&raw mut file, name);
    return (unsafe { Load_Alloc_Data_12(&mut file) });
}
pub unsafe fn File_Size_13(mut handle: i32) -> u32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_5_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return ((unsafe {
            (*Handles_5_get_mut())[(handle) as usize].Size()
        }) as u32);
    }
    return ((0) as u32);
}
pub unsafe fn Seek_File_14(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_5_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return ((unsafe {
            (*Handles_5_get_mut())[(handle) as usize]
                .Seek(offset, starting)
        }) as u32);
    }
    return ((0) as u32);
}
pub unsafe fn Unfragment_File_Cache_15() {}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_0_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_0_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_0_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_0() -> RequiredCD_0_SyncCell<i32> {
    RequiredCD_0_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_0: std::sync::OnceLock<RequiredCD_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_0_get() -> &'static i32 {
    &RequiredCD_0.get_or_init(|| unsafe { __static_init_RequiredCD_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_0_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_0.get_or_init(|| unsafe { __static_init_RequiredCD_0() });
    &mut (*(cell as *const RequiredCD_0_SyncCell<i32> as *mut RequiredCD_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_1_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_1_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_1_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_1() -> RunningAsDLL_1_SyncCell<i32> {
    RunningAsDLL_1_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_1: std::sync::OnceLock<RunningAsDLL_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_1_get() -> &'static i32 {
    &RunningAsDLL_1.get_or_init(|| unsafe { __static_init_RunningAsDLL_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_1_get_mut() -> &'static mut i32 {
    let cell = RunningAsDLL_1.get_or_init(|| unsafe { __static_init_RunningAsDLL_1() });
    &mut (*(cell as *const RunningAsDLL_1_SyncCell<i32> as *mut RunningAsDLL_1_SyncCell<i32>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Mix_Payload_16_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Mix_Payload_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Mix_Payload_16_SyncCell<T> {}
unsafe impl<T> Send for CNC_Mix_Payload_16_SyncCell<T> {}

unsafe fn __static_init_CNC_Mix_Payload_16() -> CNC_Mix_Payload_16_SyncCell<[c_char; 16]> {
    CNC_Mix_Payload_16_SyncCell(unsafe { 
        [
            ('M' as c_char),
            ('I' as c_char),
            ('X' as c_char),
            ('-' as c_char),
            ('P' as c_char),
            ('A' as c_char),
            ('Y' as c_char),
            ('L' as c_char),
            ('O' as c_char),
            ('A' as c_char),
            ('D' as c_char),
            ('-' as c_char),
            ('0' as c_char),
            ('1' as c_char),
            ('2' as c_char),
            ('3' as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static CNC_Mix_Payload_16: std::sync::OnceLock<CNC_Mix_Payload_16_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Payload_16_get() -> &'static [c_char; 16] {
    &CNC_Mix_Payload_16.get_or_init(|| unsafe { __static_init_CNC_Mix_Payload_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Payload_16_get_mut() -> &'static mut [c_char; 16] {
    let cell = CNC_Mix_Payload_16.get_or_init(|| unsafe { __static_init_CNC_Mix_Payload_16() });
    &mut (*(cell as *const CNC_Mix_Payload_16_SyncCell<[c_char; 16]> as *mut CNC_Mix_Payload_16_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Mix_Archive_17_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Mix_Archive_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Mix_Archive_17_SyncCell<T> {}
unsafe impl<T> Send for CNC_Mix_Archive_17_SyncCell<T> {}

unsafe fn __static_init_CNC_Mix_Archive_17() -> CNC_Mix_Archive_17_SyncCell<MixFileClass> {
    CNC_Mix_Archive_17_SyncCell(unsafe { 
        {
            let mut __v: MixFileClass = std::mem::zeroed();
            MixFileClass::construct(&raw mut __v, c"ARCHIVE.MIX".as_ptr());
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CNC_Mix_Archive_17: std::sync::OnceLock<CNC_Mix_Archive_17_SyncCell<MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Archive_17_get() -> &'static MixFileClass {
    &CNC_Mix_Archive_17.get_or_init(|| unsafe { __static_init_CNC_Mix_Archive_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Archive_17_get_mut() -> &'static mut MixFileClass {
    let cell = CNC_Mix_Archive_17.get_or_init(|| unsafe { __static_init_CNC_Mix_Archive_17() });
    &mut (*(cell as *const CNC_Mix_Archive_17_SyncCell<MixFileClass> as *mut CNC_Mix_Archive_17_SyncCell<MixFileClass>)).0
}

pub unsafe fn Load_Alloc_Data_12(_a0: *mut CCFileClass) -> *mut c_void {
    return std::ptr::null_mut();
}

pub unsafe fn __cpp2rust_init_globals() {
    let _ = Handles_5_get();
    *RequiredCD_0_get();
    *RunningAsDLL_1_get();
    *CNC_Mix_Payload_16_get();
    *CNC_Mix_Archive_17_get();
}
