use std::ffi::{c_char, c_void};
pub unsafe fn Add_Long_To_Pointer_0(
    mut ptr: *mut c_void,
    mut add: i32,
) -> *mut c_void {
    return (((ptr as *mut c_char).offset((add) as isize)) as *mut c_void);
}
pub unsafe fn Mem_Copy_1(
    mut source: *const c_void,
    mut dest: *mut c_void,
    mut length: u32,
) {
    if (length != 0) {
        {
            let mut __tmp_0 = { (length as usize) };
            if __tmp_0 != 0 {
                ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
            }
            dest
        };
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
                (*realptr) = ((*CNC_Mix_Payload_18_get_mut())
                    .as_mut_ptr() as *mut c_void);
            }
            if !(mixfile).is_null() {
                (*mixfile) =
                    (&raw mut (*CNC_Mix_Archive_19_get_mut())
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
        if ((cnc_strncmp(filename, c"MIXDISK!".as_ptr(), 8_usize)) == (0)) {
            (*CNC_Mix_Archive_19_get_mut()).Filename =
                (cnc_strdup(filename.offset((8) as isize))).cast_const();
            if !(realptr).is_null() {
                (*realptr) = std::ptr::null_mut();
            }
            if !(mixfile).is_null() {
                (*mixfile) =
                    (&raw mut (*CNC_Mix_Archive_19_get_mut())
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
pub unsafe fn Force_CD_Available_4(mut _a0: i32) -> bool {
    return true;
}
pub unsafe fn Prog_End_5(mut _a0: *const c_char, mut _a1: bool) {}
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

    pub FromDisk: bool,
    pub Pointer: *mut c_void,
    pub Start: i32,
    pub Position: i32,
    pub Length: i32,
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self) {
        // `CDFileClass(void)` (`CDFILE.CPP:69-72`) plus the five members
        // `CCFILE.CPP:146-152` sets.
        (*this).Rights = 1_i32;
        (*this).BiasStart = 0_i32;
        (*this).BiasLength = -1_i32;
        (*this).Handle = std::ptr::null_mut();
        (*this).Filename = std::ptr::null();
        (*this).Allocated = false;
        (*this).IsDisabled = 0_u32;
        (*this).FromDisk = false;
        (*this).Pointer = std::ptr::null_mut();
        (*this).Start = 0_i32;
        (*this).Position = 0_i32;
        (*this).Length = 0_i32;
    }

pub unsafe fn construct_2(this: *mut Self, mut filename: *const c_char) {
        CCFileClass::construct(this);
        (&raw mut (*this).FromDisk).write(false);
        (&raw mut (*this).Pointer).write(std::ptr::null_mut());
        (&raw mut (*this).Start).write(0);
        (&raw mut (*this).Position).write(0);
        (&raw mut (*this).Length).write(0);
        (unsafe { CDFileClass::Set_Name(this as *mut CDFileClass, filename) });
    }
    pub unsafe fn Error(&mut self, _a0: i32, _a1: i32, _a2: *const c_char) {
        if !(unsafe {
            Force_CD_Available_4((*RequiredCD_2_get_mut()))
        }) {
            (unsafe { Prog_End_5(c"CCFileClass::Error CD not found".as_ptr(), true) });
            if !((*RunningAsDLL_3_get_mut()) != 0) {
                std::process::exit(1);
            }
        }
    }
    pub unsafe fn Write(&mut self, mut buffer: *const c_void, mut size: i32) -> i32 {
        if (!(self.Pointer).is_null()) || (self.FromDisk) {
            (unsafe {
                let _arg2: *const c_char =
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) });
                self.Error(13, (false as i32), _arg2)
            });
        }
        return (unsafe { CDFileClass::Write((self as *mut CCFileClass as *mut CDFileClass), buffer, size) });
    }
    pub unsafe fn Read(&mut self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut opened: i32 = (false as i32);
        if !((unsafe { self.Is_Open() }) != 0) {
            if ((unsafe { self.Open_5(1) }) != 0) {
                opened = (true as i32);
            }
        }
        if !(self.Pointer).is_null() {
            let maximum: i32 = ((self.Length) - (self.Position));
            size = (if ((maximum) < (size)) {
                (maximum)
            } else {
                (size)
            });
            if (size != 0) {
                (unsafe {
                    Mem_Copy_1(
                        (unsafe {
                            let _ptr: *mut c_void = self.Pointer;
                            let _add: i32 = self.Position;
                            Add_Long_To_Pointer_0(_ptr, _add)
                        })
                        .cast_const(),
                        buffer,
                        (size as u32),
                    )
                });
                self.Position += size;
            }
            if (opened != 0) {
                (unsafe { self.Close() });
            }
            return (size);
        }
        if self.FromDisk {
            let maximum: i32 = ((self.Length) - (self.Position));
            size = (if ((maximum) < (size)) {
                (maximum)
            } else {
                (size)
            });
            if ((size) > (0)) {
                (unsafe {
                    let _pos: i32 = ((self.Start) + (self.Position));
                    CDFileClass::Seek((self as *mut CCFileClass as *mut CDFileClass), _pos, 0)
                });
                size = (unsafe { CDFileClass::Read((self as *mut CCFileClass as *mut CDFileClass), buffer, size) });
                self.Position += size;
            }
            if (opened != 0) {
                (unsafe { self.Close() });
            }
            return (size);
        }
        let s: i32 = (unsafe { CDFileClass::Read((self as *mut CCFileClass as *mut CDFileClass), buffer, size) });
        if (opened != 0) {
            (unsafe { self.Close() });
        }
        return (s);
    }
    pub unsafe fn Seek(&mut self, mut pos: i32, mut dir: i32) -> i32 {
        if (!(self.Pointer).is_null()) || (self.FromDisk) {
            'switch: {
                match { dir } {
                    __v if __v == 2 => {
                        self.Position = self.Length;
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
            if ((self.Position) < (0)) {
                self.Position = 0;
            }
            if ((self.Position) > (self.Length)) {
                self.Position = self.Length;
            }
            return (self.Position);
        }
        return (unsafe { CDFileClass::Seek((self as *mut CCFileClass as *mut CDFileClass), pos, dir) });
    }
    pub unsafe fn Size(&mut self) -> i32 {
        if (!(self.Pointer).is_null()) || (self.FromDisk) {
            return (self.Length);
        }
        return (unsafe { CDFileClass::Size((self as *mut CCFileClass as *mut CDFileClass)) });
    }
    pub unsafe fn Is_Available(&mut self, _a0: i32) -> i32 {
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
        if !(self.Pointer).is_null() {
            return ((true) as i32);
        }
        return (unsafe { CDFileClass::Is_Open((self as *const CCFileClass as *const CDFileClass)) });
    }
    pub unsafe fn Close(&mut self) {
        self.FromDisk = false;
        self.Pointer = std::ptr::null_mut();
        self.Position = 0;
        self.Start = 0;
        self.Length = 0;
        (unsafe { CDFileClass::Close((self as *mut CCFileClass as *mut CDFileClass)) });
    }
    pub unsafe fn Open_5(&mut self, rights: i32) -> i32 {
        (unsafe { self.Close() });
        if (((rights) & (2)) != 0)
            || ((unsafe { CDFileClass::Is_Available((self as *mut CCFileClass as *mut CDFileClass), (false as i32)) })
                != 0)
        {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass as *mut CDFileClass), rights) });
        }
        let mut mixfile: *mut MixFileClass = std::ptr::null_mut();
        if (unsafe {
            let _filename: *const c_char =
                (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) });
            let _realptr: *mut *mut c_void =
                (&mut self.Pointer as *mut *mut c_void);
            let _offset: *mut i32 = (&mut self.Start as *mut i32);
            let _size: *mut i32 = (&mut self.Length as *mut i32);
            MixFileClass::Offset(
                _filename,
                _realptr,
                (&mut mixfile as *mut *mut MixFileClass),
                _offset,
                _size,
            )
        }) {
            if !(!(self.Pointer).is_null()) {
                let start: i32 = self.Start;
                let length: i32 = self.Length;
                let dupfile: *const c_char = (cnc_strdup(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass as *mut CDFileClass)) }),
                ))
                .cast_const();
                (unsafe { self.Open_4((*mixfile).Filename, 1) });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass as *mut CDFileClass), (false as i32)) });
                (unsafe { CDFileClass::Set_Name((self as *mut CCFileClass as *mut CDFileClass), dupfile) });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass as *mut CDFileClass), (true as i32)) });
                if !(dupfile).is_null() {
                    cnc_free((dupfile as *mut c_void));
                }
                self.Start = start;
                self.Length = length;
                self.FromDisk = true;
            }
        } else {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass as *mut CDFileClass), rights) });
        }
        return ((true) as i32);
    }
    pub unsafe fn Open_4(&mut self, filename: *const c_char, rights: i32) -> i32 {
        (unsafe { CDFileClass::Set_Name((self as *mut CCFileClass as *mut CDFileClass), filename) });
        return (unsafe { self.Open_5(rights) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Handles_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Handles_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Handles_6_SyncCell<T> {}
unsafe impl<T> Send for Handles_6_SyncCell<T> {}

unsafe fn __static_init_Handles_6() -> Handles_6_SyncCell<[CCFileClass; 10]> {
    Handles_6_SyncCell(unsafe { 
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct(&raw mut __v);
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Handles_6: std::sync::OnceLock<Handles_6_SyncCell<[CCFileClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Handles_6_get() -> &'static [CCFileClass; 10] {
    &Handles_6.get_or_init(|| unsafe { __static_init_Handles_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Handles_6_get_mut() -> &'static mut [CCFileClass; 10] {
    let cell = Handles_6.get_or_init(|| unsafe { __static_init_Handles_6() });
    &mut (*(cell as *const Handles_6_SyncCell<[CCFileClass; 10]> as *mut Handles_6_SyncCell<[CCFileClass; 10]>)).0
}
pub unsafe fn Open_File_7(mut file_name: *const c_char, mut mode: i32) -> i32 {
    {
        let mut index: i32 = 0;
        'loop_: while ((index as usize)
            < ((::std::mem::size_of::<[CCFileClass; 10]>() as usize)
                .wrapping_div((::std::mem::size_of::<CCFileClass>() as usize))))
        {
            'for_body: {
                if !((unsafe {
                    (*Handles_6_get_mut())[(index) as usize]
                        .Is_Open()
                }) != 0)
                {
                    (unsafe {
                        CDFileClass::Set_Name(
                            ((&raw mut (*Handles_6_get_mut())
                                [(index) as usize]) as *mut CCFileClass as *mut CDFileClass),
                            file_name,
                        )
                    });
                    if ((unsafe {
                        (*Handles_6_get_mut())
                            [(index) as usize]
                            .Open_5(mode)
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
pub unsafe fn Close_File_8(mut handle: i32) {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_6_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        (unsafe {
            (*Handles_6_get_mut())[(handle) as usize].Close()
        });
    }
}
pub unsafe fn Read_File_9(mut handle: i32, mut buf: *mut c_void, mut bytes: u32) -> i32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_6_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return (unsafe {
            (*Handles_6_get_mut())[(handle) as usize]
                .Read(buf, (bytes as i32))
        });
    }
    return (0);
}
pub unsafe fn Write_File_10(
    mut handle: i32,
    mut buf: *const c_void,
    mut bytes: u32,
) -> i32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_6_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return (unsafe {
            (*Handles_6_get_mut())[(handle) as usize]
                .Write(buf, (bytes as i32))
        });
    }
    return (0);
}
pub unsafe fn Find_File_11(mut file_name: *const c_char) -> i32 {
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_2(&raw mut file, file_name);
    return (unsafe { file.Is_Available((false as i32)) });
}
pub unsafe fn Load_Alloc_Data_12(
    mut name: *const c_char,
    mut _a1: i32,
) -> *mut c_void {
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_2(&raw mut file, name);
    return (unsafe { Load_Alloc_Data_13(&mut file) });
}
pub unsafe fn File_Size_14(mut handle: i32) -> u32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_6_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return ((unsafe {
            (*Handles_6_get_mut())[(handle) as usize].Size()
        }) as u32);
    }
    return ((0) as u32);
}
pub unsafe fn Seek_File_15(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*Handles_6_get_mut())[(handle) as usize].Is_Open()
        }) != 0)
    {
        return ((unsafe {
            (*Handles_6_get_mut())[(handle) as usize]
                .Seek(offset, starting)
        }) as u32);
    }
    return ((0) as u32);
}
pub unsafe fn WWDOS_Shutdown_16() {
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (10)) {
            'for_body: {
                (unsafe {
                    CDFileClass::Set_Name(
                        ((&raw mut (*Handles_6_get_mut())
                            [(index) as usize]) as *mut CCFileClass as *mut CDFileClass),
                        std::ptr::null(),
                    )
                });
            }
            index.postfix_inc();
        }
    }
}
pub unsafe fn Unfragment_File_Cache_17() {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_2_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_2_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_2_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_2() -> RequiredCD_2_SyncCell<i32> {
    RequiredCD_2_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_2: std::sync::OnceLock<RequiredCD_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_2_get() -> &'static i32 {
    &RequiredCD_2.get_or_init(|| unsafe { __static_init_RequiredCD_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_2_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_2.get_or_init(|| unsafe { __static_init_RequiredCD_2() });
    &mut (*(cell as *const RequiredCD_2_SyncCell<i32> as *mut RequiredCD_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_3_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_3_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_3_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_3() -> RunningAsDLL_3_SyncCell<i32> {
    RunningAsDLL_3_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_3: std::sync::OnceLock<RunningAsDLL_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_3_get() -> &'static i32 {
    &RunningAsDLL_3.get_or_init(|| unsafe { __static_init_RunningAsDLL_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_3_get_mut() -> &'static mut i32 {
    let cell = RunningAsDLL_3.get_or_init(|| unsafe { __static_init_RunningAsDLL_3() });
    &mut (*(cell as *const RunningAsDLL_3_SyncCell<i32> as *mut RunningAsDLL_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Mix_Payload_18_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Mix_Payload_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Mix_Payload_18_SyncCell<T> {}
unsafe impl<T> Send for CNC_Mix_Payload_18_SyncCell<T> {}

unsafe fn __static_init_CNC_Mix_Payload_18() -> CNC_Mix_Payload_18_SyncCell<[c_char; 16]> {
    CNC_Mix_Payload_18_SyncCell(unsafe { 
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
pub static CNC_Mix_Payload_18: std::sync::OnceLock<CNC_Mix_Payload_18_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Payload_18_get() -> &'static [c_char; 16] {
    &CNC_Mix_Payload_18.get_or_init(|| unsafe { __static_init_CNC_Mix_Payload_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Payload_18_get_mut() -> &'static mut [c_char; 16] {
    let cell = CNC_Mix_Payload_18.get_or_init(|| unsafe { __static_init_CNC_Mix_Payload_18() });
    &mut (*(cell as *const CNC_Mix_Payload_18_SyncCell<[c_char; 16]> as *mut CNC_Mix_Payload_18_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Mix_Archive_19_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Mix_Archive_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Mix_Archive_19_SyncCell<T> {}
unsafe impl<T> Send for CNC_Mix_Archive_19_SyncCell<T> {}

unsafe fn __static_init_CNC_Mix_Archive_19() -> CNC_Mix_Archive_19_SyncCell<MixFileClass> {
    CNC_Mix_Archive_19_SyncCell(unsafe { 
        {
            let mut __v: MixFileClass = std::mem::zeroed();
            MixFileClass::construct(&raw mut __v, c"ARCHIVE.MIX".as_ptr());
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CNC_Mix_Archive_19: std::sync::OnceLock<CNC_Mix_Archive_19_SyncCell<MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Archive_19_get() -> &'static MixFileClass {
    &CNC_Mix_Archive_19.get_or_init(|| unsafe { __static_init_CNC_Mix_Archive_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Mix_Archive_19_get_mut() -> &'static mut MixFileClass {
    let cell = CNC_Mix_Archive_19.get_or_init(|| unsafe { __static_init_CNC_Mix_Archive_19() });
    &mut (*(cell as *const CNC_Mix_Archive_19_SyncCell<MixFileClass> as *mut CNC_Mix_Archive_19_SyncCell<MixFileClass>)).0
}

pub unsafe fn Load_Alloc_Data_13(_a0: *mut CCFileClass) -> *mut c_void {
    return std::ptr::null_mut();
}

pub unsafe fn __cpp2rust_init_globals() {
    let _ = Handles_6_get();
    *RequiredCD_2_get();
    *RunningAsDLL_3_get();
    *CNC_Mix_Payload_18_get();
    *CNC_Mix_Archive_19_get();
}
