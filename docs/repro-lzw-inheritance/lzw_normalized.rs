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
}
#[repr(C)]

pub struct Buffer {
    BufferPtr: *mut c_void,
    Size: i64,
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
    pub unsafe fn Get_Size(this: *const Self) -> i64 {
        return ((*this).Size);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct _dosdate_t {
    pub day: u8,
    pub month: u8,
    pub year: u16,
    pub dayofweek: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct _dostime_t {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub hsecond: u8,
}
pub unsafe trait FileClass {
    unsafe fn File_Name(&self) -> *const c_char;
    unsafe fn Set_Name(&mut self, filename: *const c_char) -> *const c_char;
    unsafe fn Create(&mut self) -> i32;
    unsafe fn Delete(&mut self) -> i32;
    unsafe fn Is_Available(&mut self, forced: i32) -> i32;
    unsafe fn Is_Open(&self) -> i32;
    unsafe fn Open_8(&mut self, filename: *const c_char, rights: i32) -> i32;
    unsafe fn Open_9(&mut self, rights: i32) -> i32;
    unsafe fn Read(&mut self, buffer: *mut c_void, size: i64) -> i64;
    unsafe fn Seek(&mut self, pos: i64, dir: i32) -> i64;
    unsafe fn Size(&mut self) -> i64;
    unsafe fn Write(&mut self, buffer: *const c_void, size: i64) -> i64;
    unsafe fn Close(&mut self);
    unsafe fn Get_Date_Time(&mut self) -> u64 {
        return ((0) as u64);
    }
    unsafe fn Set_Date_Time(&mut self, _a0: u64) -> bool {
        return (false);
    }
    unsafe fn Error(&mut self, error: i32, canretry: i32, filename: *const c_char);
    unsafe fn to_pconstlibcc_char(this: *mut Self) -> *const c_char {
        return (unsafe { (*(this).cast_const()).File_Name() });
    }
}
#[repr(C)]

pub struct BufferStraw {
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        std::ptr::write(&raw mut (*this).BufferPtr, buffer);;
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {
        Buffer::construct_1(
            &raw mut (*this).BufferPtr,
            (buffer as *mut c_void),
            (length as i64),
        );
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
#[repr(C)]

pub struct FileStraw {
    File: *mut dyn FileClass,
    HasOpened: bool,
}
impl FileStraw {
    pub unsafe fn construct_1(this: *mut Self, mut file: *mut dyn FileClass) {
        (&raw mut (*this).File).write(file);
        (&raw mut (*this).HasOpened).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).File).write((file));
        (&raw mut (*this).HasOpened).write(false);
    }
    unsafe fn Valid_File(this: *mut Self) -> bool {
        return (!(((*this).File).is_null()));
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
}
#[repr(C)]

pub struct BufferPipe {
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferPipe {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        std::ptr::write(&raw mut (*this).BufferPtr, buffer);;
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {
        Buffer::construct_1(&raw mut (*this).BufferPtr, buffer, (length as i64));
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
#[repr(C)]

pub struct FilePipe {
    File: *mut dyn FileClass,
    HasOpened: bool,
}
impl FilePipe {
    pub unsafe fn construct_1(this: *mut Self, mut file: *mut dyn FileClass) {
        (&raw mut (*this).File).write(file);
        (&raw mut (*this).HasOpened).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).File).write((file));
        (&raw mut (*this).HasOpened).write(false);
    }
    unsafe fn Valid_File(this: *mut Self) -> bool {
        return (!(((*this).File).is_null()));
    }
}
pub type anon_0 = u32;
pub const anon_0_BITS: anon_0 = 12;
pub const anon_0_MAX_CODE: anon_0 = 4095;
pub const anon_0_FIRST_CODE: anon_0 = 257;
pub const anon_0_END_OF_STREAM: anon_0 = 256;
pub const anon_0_TABLE_SIZE: anon_0 = 5021;
pub type anon_1 = i32;
pub const anon_1_UNUSED: anon_1 = -1;
#[repr(C)]
#[derive(Copy, Clone)]
struct LZWEngine_CodeClass {
    pub CodeValue: i16,
    pub ParentCode: i16,
    pub CharValue: c_char,
}
impl LZWEngine_CodeClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut code: i16,
        mut parent: i16,
        mut c: c_char,
    ) {
        (&raw mut (*this).CodeValue).write(code);
        (&raw mut (*this).ParentCode).write(parent);
        (&raw mut (*this).CharValue).write(c);
    }
    pub unsafe fn Make_Unused(this: *mut Self) {
        (*this).CodeValue = (anon_1_UNUSED as i16);
    }
    pub unsafe fn Is_Unused(this: *const Self) -> bool {
        return (((*this).CodeValue as i32) == (anon_1_UNUSED as i32));
    }
    pub unsafe fn Is_Matching(this: *const Self, mut code: i16, mut c: c_char) -> bool {
        return ((((*this).ParentCode as i32) == (code as i32))
            && (((*this).CharValue as i32) == (c as i32)));
    }
}
impl Default for LZWEngine_CodeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LZWEngine_CodeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LZWEngine {
    dict: [LZWEngine_CodeClass; 5021],
    decode_stack: [c_char; 5021],
}
impl Default for LZWEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LZWEngine = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl LZWEngine {
    pub unsafe fn Reset(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_0_TABLE_SIZE as i32)) {
                'for_body: {
                    (unsafe {
                        LZWEngine_CodeClass::Make_Unused(&raw mut (*this).dict[(i) as usize])
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl LZWEngine {
    pub unsafe fn Compress(this: *mut Self, input: *const Buffer, output: *const Buffer) -> i32 {
        let mut instraw: BufferStraw::construct_1 = <BufferStraw::construct_1 as Default>::default();
    BufferStraw::construct_1::
        let mut outpipe: BufferPipe::construct_1 = <BufferPipe::construct_1 as Default>::default();
    BufferPipe::construct_1::
        let mut outcount: i32 = 0;
        let mut string_code: i16 = (anon_0_END_OF_STREAM as i16);
        let mut next_code: i16 = (anon_0_FIRST_CODE as i16);
        string_code = 0_i16;
        if ((unsafe {
            instraw.Get(
                ((&mut string_code as *mut i16) as *mut c_void),
                (::std::mem::size_of::<c_char>() as i32),
            )
        }) == (0))
        {
            string_code = (anon_0_END_OF_STREAM as i16);
        }
        'loop_: while true {
            let mut character: u8 = 0_u8;
            if ((unsafe {
                let _source: *mut c_void =
                    ((&mut character as *mut u8) as *mut c_void);
                let _slen: i32 = (::std::mem::size_of::<u8>() as i32);
                instraw.Get(_source, _slen)
            }) == (0))
            {
                break;
            }
            let mut index: i32 = (unsafe {
                LZWEngine::Find_Child_Node(this, string_code, (character as c_char))
            });
            if ((index) != (-1_i32))
                && (((*this).dict[(index) as usize].CodeValue as i32) != (-1_i32))
            {
                string_code = (*this).dict[(index) as usize].CodeValue;
            } else {
                if ((index) != (-1_i32)) && ((next_code as i32) <= (anon_0_MAX_CODE as i32)) {
                    (*this).dict[(index) as usize] = {
                        let mut __v: LZWEngine_CodeClass = std::mem::zeroed();
                        LZWEngine_CodeClass::construct_1(
                            &raw mut __v,
                            next_code,
                            string_code,
                            (character as c_char),
                        );
                        __v
                    };
                    next_code.postfix_inc();
                }
                outcount += (unsafe {
                    let _source: *const c_void =
                        ((&mut string_code as *mut i16) as *const c_void);
                    let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
                    outpipe.Put(_source, _slen)
                });
                string_code = (character as i16);
            };
        }
        outcount += (unsafe {
            let _source: *const c_void =
                ((&mut string_code as *mut i16) as *const c_void);
            let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
            outpipe.Put(_source, _slen)
        });
        if ((string_code as i32) != (anon_0_END_OF_STREAM as i32)) {
            string_code = (anon_0_END_OF_STREAM as i16);
            outcount += (unsafe {
                let _source: *const c_void =
                    ((&mut string_code as *mut i16) as *const c_void);
                let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
                outpipe.Put(_source, _slen)
            });
        }
        return (outcount);
    }
}
impl LZWEngine {
    pub unsafe fn Uncompress(this: *mut Self, input: *const Buffer, output: *const Buffer) -> i32 {
        let mut outcount: i32 = 0;
        let mut instraw: BufferStraw::construct_1 = <BufferStraw::construct_1 as Default>::default();
    BufferStraw::construct_1::
        let mut outpipe: BufferPipe::construct_1 = <BufferPipe::construct_1 as Default>::default();
    BufferPipe::construct_1::
        let mut old_code: i16 = 0_i16;
        if ((unsafe {
            let _source: *mut c_void = ((&mut old_code as *mut i16) as *mut c_void);
            let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
            instraw.Get(_source, _slen)
        }) == (0))
        {
            return (outcount);
        }
        let mut character: u8 = (old_code as u8);
        outcount += (unsafe {
            let _source: *const c_void =
                ((&mut character as *mut u8) as *const c_void);
            let _slen: i32 = (::std::mem::size_of::<u8>() as i32);
            outpipe.Put(_source, _slen)
        });
        let mut count: u32 = 0_u32;
        let mut new_code: i16 = 0_i16;
        let mut next_code: i16 = (anon_0_FIRST_CODE as i16);
        'loop_: while true {
            if ((unsafe {
                let _source: *mut c_void =
                    ((&mut new_code as *mut i16) as *mut c_void);
                let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
                instraw.Get(_source, _slen)
            }) == (0))
            {
                break;
            }
            if ((new_code as i32) == (anon_0_END_OF_STREAM as i32)) {
                break;
            }
            if ((new_code as i32) >= (next_code as i32)) {
                (*this).decode_stack[(0) as usize] = (character as c_char);
                count = 1_u32;
                count = (count).wrapping_add(
                    ((unsafe {
                        let _ptr: *mut c_char =
                            (&mut (*this).decode_stack[(1) as usize] as *mut c_char);
                        LZWEngine::Decode_String(this, _ptr, old_code)
                    }) as u32),
                );
            } else {
                count = ((unsafe {
                    let _ptr: *mut c_char = (*this).decode_stack.as_mut_ptr();
                    LZWEngine::Decode_String(this, _ptr, new_code)
                }) as u32);
            }
            character = ((*this).decode_stack[((count).wrapping_sub(1_u32)) as usize] as u8);
            'loop_: while ((count) > (0_u32)) {
                count.prefix_dec();
                outcount += (unsafe {
                    let _source: *const c_void =
                        ((&mut (*this).decode_stack[(count) as usize] as *mut c_char)
                            as *const c_void);
                    let _slen: i32 = (::std::mem::size_of::<c_char>() as i32);
                    outpipe.Put(_source, _slen)
                });
            }
            if ((next_code as i32) <= (anon_0_MAX_CODE as i32)) {
                (*this).dict[(next_code) as usize] = {
                    let mut __v: LZWEngine_CodeClass = std::mem::zeroed();
                    LZWEngine_CodeClass::construct_1(
                        &raw mut __v,
                        next_code,
                        old_code,
                        (character as c_char),
                    );
                    __v
                };
                next_code.postfix_inc();
            }
            old_code = new_code;
        }
        return (outcount);
    }
}
impl LZWEngine {
    unsafe fn Make_LZW_Hash(mut code: i16, mut character: c_char) -> i32 {
        return ((((character as u8) as i32) << ((anon_0_BITS as i32) - (8))) ^ (code as i32));
    }
}
impl LZWEngine {
    unsafe fn Find_Child_Node(
        this: *mut Self,
        mut parent_code: i16,
        mut child_character: c_char,
    ) -> i32 {
        let mut hash_index: i32 =
            (unsafe { LZWEngine::Make_LZW_Hash(parent_code, child_character) });
        let mut offset: i32 = 1;
        if ((hash_index) != (0)) {
            offset = ((anon_0_TABLE_SIZE as i32) - (hash_index));
        }
        let mut initial: i32 = hash_index;
        'loop_: while !(unsafe {
            LZWEngine_CodeClass::Is_Matching(
                &raw const (*this).dict[(hash_index) as usize],
                parent_code,
                child_character,
            )
        }) {
            if (unsafe {
                LZWEngine_CodeClass::Is_Unused(&raw const (*this).dict[(hash_index) as usize])
            }) {
                break;
            }
            hash_index -= offset;
            if ((hash_index) < (0)) {
                hash_index += (anon_0_TABLE_SIZE as i32);
            }
            if ((initial) == (hash_index)) {
                hash_index = -1_i32;
                break;
            }
        }
        return (hash_index);
    }
}
impl LZWEngine {
    unsafe fn Decode_String(this: *mut Self, mut ptr: *mut c_char, mut code: i16) -> i32 {
        let mut count: i32 = 0;
        'loop_: while ((code as i32) > (255)) {
            (*ptr.postfix_inc()) = (*this).dict[(code) as usize].CharValue;
            count.postfix_inc();
            code = (*this).dict[(code) as usize].ParentCode;
        }
        (*ptr) = (code as c_char);
        count.postfix_inc();
        return (count);
    }
}
pub unsafe fn LZW_Uncompress_2(inbuff: *const Buffer, outbuff: *const Buffer) -> i32 {
    let mut lzw: LZWEngine = <LZWEngine as Default>::default();
    return (unsafe { LZWEngine::Uncompress(&raw mut lzw, inbuff, outbuff) });
}
pub unsafe fn LZW_Compress_3(inbuff: *const Buffer, outbuff: *const Buffer) -> i32 {
    let mut lzw: LZWEngine = <LZWEngine as Default>::default();
    return (unsafe { LZWEngine::Compress(&raw mut lzw, inbuff, outbuff) });
}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Buffer::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for BufferPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for BufferStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for FilePipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("FilePipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for FileStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("FileStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Pipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Pipe for BufferPipe {}
unsafe impl Pipe for FilePipe {}
unsafe impl Straw for BufferStraw {}
unsafe impl Straw for FileStraw {}
pub unsafe fn __cpp2rust_init_globals() {}
