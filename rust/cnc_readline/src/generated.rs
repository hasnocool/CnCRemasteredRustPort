use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe trait FileClass {
    unsafe fn File_Name(&self) -> *const c_char;
    unsafe fn Set_Name(&mut self, filename: *const c_char) -> *const c_char;
    unsafe fn Create(&mut self) -> i32;
    unsafe fn Delete(&mut self) -> i32;
    unsafe fn Is_Available(&mut self, forced: i32) -> i32;
    unsafe fn Is_Open(&self) -> i32;
    unsafe fn Open_8(&mut self, filename: *const c_char, rights: i32) -> i32;
    unsafe fn Open_9(&mut self, rights: i32) -> i32;
    unsafe fn Read(&mut self, buffer: *mut c_void, size: i32) -> i32;
    unsafe fn Seek(&mut self, pos: i32, dir: i32) -> i32;
    unsafe fn Size(&mut self) -> i32;
    unsafe fn Write(&mut self, buffer: *const c_void, size: i32) -> i32;
    unsafe fn Close(&mut self);
    unsafe fn Get_Date_Time(&mut self) -> u32 {
        return ((0) as u32);
    }
    unsafe fn Set_Date_Time(&mut self, _a0: u32) -> bool {
        return (false);
    }
    unsafe fn Error(&mut self, error: i32, canretry: i32, filename: *const c_char);
}
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]

pub struct FileStraw<'a> {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    File: *mut (dyn FileClass + 'a),
    HasOpened: bool,
}
impl<'a> FileStraw<'a> {
pub unsafe fn construct_1(this: *mut Self, mut file: *mut (dyn FileClass + 'a)) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
        (&raw mut (*this).File).write(file);
        (&raw mut (*this).HasOpened).write(false);
    }
pub unsafe fn construct_2(this: *mut Self, file: *mut (dyn FileClass + 'a)) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
        (&raw mut (*this).File).write((file));
        (&raw mut (*this).HasOpened).write(false);
    }
unsafe fn Valid_File(this: *mut Self) -> bool {
        return (!(((*this).File).is_null()));
    }
pub unsafe fn Get(&mut self, source: *mut c_void, slen: i32) -> i32 {
        if ((unsafe { FileStraw::Valid_File((self as *mut FileStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { (*(self.File).cast_const()).Is_Open() }) != 0) {
                self.HasOpened = true;
                if !((unsafe { (*self.File).Is_Available((false as i32)) }) != 0) {
                    return (0);
                }
                if !((unsafe { (*self.File).Open_9(1) }) != 0) {
                    return (0);
                }
            }
            return (unsafe { (*self.File).Read(source, slen) });
        }
        return (0);
    }

    /// `FileStraw::~FileStraw`: close the file if this straw opened it.
    pub unsafe fn destruct(this: *mut Self) {
        if (unsafe { FileStraw::Valid_File(this) }) && ((*this).HasOpened) {
            (unsafe { (*(*this).File).Close() });
            (*this).HasOpened = false;
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn strtrimcpp_0(mut buffer: *mut c_char) {
    if !(buffer).is_null() {
        let mut source: *mut c_char = buffer;
        'loop_: while ((unsafe { cnc_isspace(((*source) as i32)) }) != 0) {
            source.postfix_inc();
        }
        if ((source) != (buffer)) {
            (unsafe { cnc_strcpy(buffer, (source).cast_const()) });
        }
        {
            let mut index: i32 =
                (((cnc_strlen((buffer).cast_const())).wrapping_sub(1_usize)) as i32);
            'loop_: while ((index) >= (0)) {
                'for_body: {
                    if ((unsafe { cnc_isspace(((*buffer.offset((index) as isize)) as i32)) }) != 0) {
                        (*buffer.offset((index) as isize)) = ('\0' as c_char);
                    } else {
                        break 'loop_;
                    }
                }
                index.postfix_dec();
            }
        }
    }
}
pub unsafe fn Read_Line_3(
    file: *mut (dyn FileClass + '_),
    mut buffer: *mut c_char,
    mut len: i32,
    eof: *mut bool,
) -> i32 {
    let mut straw = std::mem::MaybeUninit::<FileStraw<'_>>::uninit();
    FileStraw::construct_2(straw.as_mut_ptr(), file);
    let result = (unsafe {
        Read_Line_4(
            (straw.as_mut_ptr() as *mut (dyn crate::GetSource + '_)),
            buffer,
            len,
            eof,
        )
    });
    (unsafe { FileStraw::destruct(straw.as_mut_ptr()) });
    return result;
}
pub unsafe fn Read_Line_4(
    file: *mut (dyn crate::GetSource + '_),
    mut buffer: *mut c_char,
    mut len: i32,
    eof: *mut bool,
) -> i32 {
    if ((len) == (0)) || ((buffer).is_null()) {
        return (0);
    }
    let mut count: i32 = 0;
    'loop_: while true {
        let mut c: c_char = (0 as c_char);
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&mut c as *mut c_char) as *mut c_void);
            let _slen: i32 = (::std::mem::size_of::<c_char>() as i32);
            (*file).get(_buffer, _slen)
        }) as usize)
            != (::std::mem::size_of::<c_char>()))
        {
            (*eof) = true;
            (*buffer.offset((0) as isize)) = ('\0' as c_char);
            break;
        }
        if ((c as i32) == (('\n' as c_char) as i32)) {
            break;
        }
        if ((c as i32) != (('\r' as c_char) as i32)) && (((count) + (1)) < (len)) {
            (*buffer.offset((count.postfix_inc()) as isize)) = c;
        };
    }
    (*buffer.offset((count) as isize)) = ('\0' as c_char);
    (unsafe { strtrimcpp_0(buffer) });
    return ((cnc_strlen((buffer).cast_const())) as i32);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

pub unsafe fn __cpp2rust_init_globals() {}
