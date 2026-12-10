use std::ffi::{c_char, c_void};
#[repr(C)]

pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
        /// Dispatch tag: which implementation actually backs this segment.
    pub Kind: PipeKind,
    /// A sink pipe's `SinkState`; null for every other segment.
    pub Sink: *mut c_void,
}
impl Pipe {
pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
unsafe fn Put_To_5(&mut self, pipe: *mut Pipe) {
        if ((self.ChainTo) != (pipe)) {
            if (!((pipe).is_null())) && (!(((*pipe).ChainFrom).is_null())) {
                (unsafe { (*(*pipe).ChainFrom).Put_To_5(std::ptr::null_mut()) });
                (*pipe).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
                (unsafe { pipe_dispatch_Flush((self.ChainTo)) });
            }
            self.ChainTo = pipe;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Pipe);
            }
        }
    }
unsafe fn Put(&mut self, mut source: *const c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { pipe_dispatch_Put((self.ChainTo), source, length) });
        }
        return (length);
    }
unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { pipe_dispatch_Flush((self.ChainTo)) });
        }
        return (0);
}
}
pub type LZWPipe_CompControl = u32;
pub const LZWPipe_CompControl_COMPRESS: LZWPipe_CompControl = 0;
pub const LZWPipe_CompControl_DECOMPRESS: LZWPipe_CompControl = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct anon_0 {
    pub CompCount: u16,
    pub UncompCount: u16,
}
#[repr(C)]

pub struct LZWPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: PipeKind,
    /// A sink pipe's `SinkState`; null for every other segment.
    pub Sink: *mut c_void,

    Control: LZWPipe_CompControl,
    Counter: i32,
    Buffer: *mut c_char,
    Buffer2: *mut c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LZWPipe {
pub unsafe fn construct(this: *mut Self, mut control: LZWPipe_CompControl, mut blocksize: i32) {
        (&raw mut (*this).Kind).write(PipeKind::LZWPipe);
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer2).write(std::ptr::null_mut());
        (&raw mut (*this).BlockSize).write(blocksize);
        (&raw mut (*this).SafetyMargin).write(0_i32);
        (&raw mut (*this).BlockHeader).write(<anon_0>::default());
        (*this).SafetyMargin = (*this).BlockSize;
        (*this).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).Buffer2 = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).BlockHeader.CompCount = 65535_u16;
    }
unsafe fn Flush(&mut self) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };
        
        assert!(!((self.Buffer).is_null()));
        let mut total: i32 = 0;
        if ((self.Counter) > (0)) {
            if ((self.Control as i32) == (LZWPipe_CompControl_DECOMPRESS as i32)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    total += (unsafe {
                        let _source: *const c_void = (self.Buffer as *const c_void);
                        let _slen: i32 = self.Counter;
                        Pipe::Put(&mut *chain, _source, _slen)
                    });
                    self.Counter = 0;
                }
                if ((self.Counter) > (0)) {
                    total += (unsafe {
                        let _source: *const c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        Pipe::Put(&mut *chain, _source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const c_void = (self.Buffer as *const c_void);
                        let _slen: i32 = self.Counter;
                        Pipe::Put(&mut *chain, _source, _slen)
                    });
                    self.Counter = 0;
                    self.BlockHeader.CompCount = 65535_u16;
                }
            } else {
                let mut len: i32 = (unsafe {
                    let mut _inbuff: Buffer = std::mem::zeroed();
                    Buffer::construct_1(&raw mut _inbuff, self.Buffer, (self.Counter as i64));
                    let mut _outbuff: Buffer = std::mem::zeroed();
                    Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0_i64);
                    LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                });
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.Counter as u16);
                total += (unsafe {
                    let _source: *const c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    Pipe::Put(&mut *chain, _source, _slen)
                });
                total += (unsafe {
                    let _source: *const c_void = (self.Buffer2 as *const c_void);
                    Pipe::Put(&mut *chain, _source, len)
                });
                self.Counter = 0;
            }
        }
        total += (unsafe { Pipe::Flush(&mut *chain, ) });
        return (total);
    }
unsafe fn Put(&mut self, mut source: *const c_void, mut slen: i32) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };
        
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { Pipe::Put(&mut *chain, source, slen) });
        }
        assert!(!((self.Buffer).is_null()));
        let mut total: i32 = 0;
        if ((self.Control as i32) == (LZWPipe_CompControl_DECOMPRESS as i32)) {
            'loop_: while ((slen) > (0)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    let mut len: i32 = (if ((slen)
                        < ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter)))
                    {
                        (slen as usize)
                    } else {
                        ((::std::mem::size_of::<anon_0>() as usize)
                            .wrapping_sub((self.Counter as usize)))
                    } as i32);
                    {
                        let mut __tmp_10 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut c_char)
                                as *mut c_void)
                        };
                        let mut __tmp_11 = { (len as usize) };
                        if __tmp_11 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_10, __tmp_11)
                        }
                        __tmp_10
                    };
                    source = ((source as *mut c_char).offset((len) as isize)
                        as *const c_void);
                    slen -= len;
                    self.Counter += len;
                    if ((self.Counter as usize) == (::std::mem::size_of::<anon_0>())) {
                        {
                            let mut __tmp_12 =
                                { ((&mut self.BlockHeader as *mut anon_0) as *mut c_void) };
                            let mut __tmp_13 = { (self.Buffer as *const c_void) };
                            if ::std::mem::size_of::<anon_0>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_13,
                                    __tmp_12,
                                    ::std::mem::size_of::<anon_0>(),
                                )
                            }
                            __tmp_12
                        };
                        self.Counter = 0;
                    }
                }
                if ((slen) > (0)) {
                    let mut len: i32 =
                        if ((slen) < ((self.BlockHeader.CompCount as i32) - (self.Counter))) {
                            slen
                        } else {
                            ((self.BlockHeader.CompCount as i32) - (self.Counter))
                        };
                    {
                        let mut __tmp_14 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut c_char)
                                as *mut c_void)
                        };
                        let mut __tmp_15 = { (len as usize) };
                        if __tmp_15 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_14, __tmp_15)
                        }
                        __tmp_14
                    };
                    slen -= len;
                    source = ((source as *mut c_char).offset((len) as isize)
                        as *const c_void);
                    self.Counter += len;
                    if ((self.Counter) == (self.BlockHeader.CompCount as i32)) {
                        (unsafe {
                            let mut _inbuff: Buffer = std::mem::zeroed();
                            Buffer::construct_1(&raw mut _inbuff, self.Buffer, 0_i64);
                            let mut _outbuff: Buffer = std::mem::zeroed();
                            Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0_i64);
                            LZW_Uncompress_2(&mut _inbuff, &mut _outbuff)
                        });
                        total += (unsafe {
                            let _source: *const c_void =
                                (self.Buffer2 as *const c_void);
                            let _slen: i32 = (self.BlockHeader.UncompCount as i32);
                            Pipe::Put(&mut *chain, _source, _slen)
                        });
                        self.Counter = 0;
                        self.BlockHeader.CompCount = 65535_u16;
                    }
                }
            }
        } else {
            if ((self.Counter) > (0)) {
                let tocopy: i32 = if ((slen) < ((self.BlockSize) - (self.Counter))) {
                    slen
                } else {
                    ((self.BlockSize) - (self.Counter))
                };
                {
                    let mut __tmp_16 = {
                        ((&mut (*self.Buffer.offset((self.Counter) as isize)) as *mut c_char)
                            as *mut c_void)
                    };
                    let mut __tmp_17 = { (tocopy as usize) };
                    if __tmp_17 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_16, __tmp_17)
                    }
                    __tmp_16
                };
                source = ((source as *mut c_char).offset((tocopy) as isize)
                    as *const c_void);
                slen -= tocopy;
                self.Counter += tocopy;
                if ((self.Counter) == (self.BlockSize)) {
                    let mut len: i32 = (unsafe {
                        let mut _inbuff: Buffer = std::mem::zeroed();
                        Buffer::construct_1(&raw mut _inbuff, self.Buffer, (self.BlockSize as i64));
                        let mut _outbuff: Buffer = std::mem::zeroed();
                        Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0_i64);
                        LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                    });
                    self.BlockHeader.CompCount = (len as u16);
                    self.BlockHeader.UncompCount = (self.BlockSize as u16);
                    total += (unsafe {
                        let _source: *const c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        Pipe::Put(&mut *chain, _source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const c_void =
                            (self.Buffer2 as *const c_void);
                        Pipe::Put(&mut *chain, _source, len)
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let mut len: i32 = (unsafe {
                    let mut _inbuff: Buffer = std::mem::zeroed();
                    Buffer::construct_2(
                        &raw mut _inbuff,
                        (source as *mut c_void),
                        (self.BlockSize as i64),
                    );
                    let mut _outbuff: Buffer = std::mem::zeroed();
                    Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0_i64);
                    LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                });
                source = ((source as *mut c_char).offset((self.BlockSize) as isize)
                    as *const c_void);
                slen -= self.BlockSize;
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.BlockSize as u16);
                total += (unsafe {
                    let _source: *const c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    Pipe::Put(&mut *chain, _source, _slen)
                });
                total += (unsafe {
                    let _source: *const c_void = (self.Buffer2 as *const c_void);
                    Pipe::Put(&mut *chain, _source, len)
                });
            }
            if ((slen) > (0)) {
                {
                    let mut __tmp_18 = { (self.Buffer as *mut c_void) };
                    let mut __tmp_19 = { (slen as usize) };
                    if __tmp_19 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_18, __tmp_19)
                    }
                    __tmp_18
                };
                self.Counter = slen;
            }
        }
        return (total);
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
pub unsafe fn construct_1(this: *mut Self, mut buffer: *mut c_char, mut size: i64) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut size: i64) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_3(this: *mut Self, mut buffer: *const c_void, mut size: i64) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_4(this: *mut Self, mut size: i64) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0_i64)) {
            (*this).BufferPtr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).IsAllocated = true;
        }
    }
pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let mut __p = (*this).BufferPtr;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0_i64;
        (*this).IsAllocated = false;
    }
}
pub type anon_3 = u32;
pub const anon_3_BITS: anon_3 = 12;
pub const anon_3_MAX_CODE: anon_3 = 4095;
pub const anon_3_FIRST_CODE: anon_3 = 257;
pub const anon_3_END_OF_STREAM: anon_3 = 256;
pub const anon_3_TABLE_SIZE: anon_3 = 5021;
pub type anon_4 = i32;
pub const anon_4_UNUSED: anon_4 = -1;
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
        (*this).CodeValue = (anon_4_UNUSED as i16);
    }
    pub unsafe fn Is_Unused(this: *const Self) -> bool {
        return (((*this).CodeValue as i32) == (anon_4_UNUSED as i32));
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
            LZWEngine {
                dict: [<LZWEngine_CodeClass>::default(); 5021],
                decode_stack: [(0 as c_char); 5021],
            }
        }
    }
}
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
unsafe fn Get_From_3(&mut self, straw: *mut Straw) {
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
unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}
#[repr(C)]

pub struct BufferStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {
        Buffer::construct_2(
            &raw mut (*this).BufferPtr,
            (buffer as *mut c_void),
            (length as i64),
        );
        (&raw mut (*this).Index).write(0);
    }
unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        let mut total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let mut len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0_i64)) {
                let theoretical_max: i32 =
                    (((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) })
                        - (self.Index as i64)) as i32);
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut c_char)
                            .offset((self.Index) as isize)
                            as *const c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, source, __tmp_1)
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

pub struct BufferPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    BufferPtr: Buffer,
    Index: i32,
}
impl BufferPipe {
pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {
        Buffer::construct_2(&raw mut (*this).BufferPtr, buffer, (length as i64));
        (&raw mut (*this).Index).write(0);
    }
unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
unsafe fn Put(&mut self, mut source: *const c_void, mut slen: i32) -> i32 {
        let mut total: i32 = 0;
        if ((unsafe { BufferPipe::Is_Valid((self as *mut BufferPipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            let mut len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0_i64)) {
                let theoretical_max: i32 =
                    (((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) })
                        - (self.Index as i64)) as i32);
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut c_char)
                            .offset((self.Index) as isize)
                            as *mut c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                    }
                    __tmp_0
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
impl LZWEngine {
pub unsafe fn Reset(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_3_TABLE_SIZE as i32)) {
                'for_body: {
                    (unsafe {
                        LZWEngine_CodeClass::Make_Unused(&raw mut (*this).dict[(i) as usize])
                    });
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Compress(this: *mut Self, input: *const Buffer, output: *const Buffer) -> i32 {
        let mut instraw: BufferStraw = std::mem::zeroed();
    BufferStraw::construct_1(&raw mut instraw, input);
        let mut outpipe: BufferPipe = std::mem::zeroed();
    BufferPipe::construct_1(&raw mut outpipe, output);
        let mut outcount: i32 = 0;
        let mut string_code: i16 = (anon_3_END_OF_STREAM as i16);
        let mut next_code: i16 = (anon_3_FIRST_CODE as i16);
        string_code = 0_i16;
        if ((unsafe {
            instraw.Get(
                ((&mut string_code as *mut i16) as *mut c_void),
                (::std::mem::size_of::<c_char>() as i32),
            )
        }) == (0))
        {
            string_code = (anon_3_END_OF_STREAM as i16);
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
                if ((index) != (-1_i32)) && ((next_code as i32) <= (anon_3_MAX_CODE as i32)) {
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
        if ((string_code as i32) != (anon_3_END_OF_STREAM as i32)) {
            string_code = (anon_3_END_OF_STREAM as i16);
            outcount += (unsafe {
                let _source: *const c_void =
                    ((&mut string_code as *mut i16) as *const c_void);
                let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
                outpipe.Put(_source, _slen)
            });
        }
        return (outcount);
    }
pub unsafe fn Uncompress(this: *mut Self, input: *const Buffer, output: *const Buffer) -> i32 {
        let mut outcount: i32 = 0;
        let mut instraw: BufferStraw = std::mem::zeroed();
    BufferStraw::construct_1(&raw mut instraw, input);
        let mut outpipe: BufferPipe = std::mem::zeroed();
    BufferPipe::construct_1(&raw mut outpipe, output);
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
        let mut next_code: i16 = (anon_3_FIRST_CODE as i16);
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
            if ((new_code as i32) == (anon_3_END_OF_STREAM as i32)) {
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
            'loop__2: while ((count) > (0_u32)) {
                count.prefix_dec();
                outcount += (unsafe {
                    let _source: *const c_void =
                        ((&mut (*this).decode_stack[(count) as usize] as *mut c_char)
                            as *const c_void);
                    let _slen: i32 = (::std::mem::size_of::<c_char>() as i32);
                    outpipe.Put(_source, _slen)
                });
            }
            if ((next_code as i32) <= (anon_3_MAX_CODE as i32)) {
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
unsafe fn Make_LZW_Hash(mut code: i16, mut character: c_char) -> i32 {
        return ((((character as u8) as i32) << ((anon_3_BITS as i32) - (8))) ^ (code as i32));
    }
unsafe fn Find_Child_Node(
        this: *mut Self,
        mut parent_code: i16,
        mut child_character: c_char,
    ) -> i32 {
        let mut hash_index: i32 =
            (unsafe { LZWEngine::Make_LZW_Hash(parent_code, child_character) });
        let mut offset: i32 = 1;
        if ((hash_index) != (0)) {
            offset = ((anon_3_TABLE_SIZE as i32) - (hash_index));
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
                hash_index += (anon_3_TABLE_SIZE as i32);
            }
            if ((initial) == (hash_index)) {
                hash_index = -1_i32;
                break;
            }
        }
        return (hash_index);
    }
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
    let mut lzw: LZWEngine = std::mem::zeroed();
    LZWEngine::Reset(&raw mut lzw);
    return (unsafe { LZWEngine::Uncompress(&raw mut lzw, inbuff, outbuff) });
}
pub unsafe fn LZW_Compress_1(inbuff: *const Buffer, outbuff: *const Buffer) -> i32 {
    let mut lzw: LZWEngine = std::mem::zeroed();
    LZWEngine::Reset(&raw mut lzw);
    return (unsafe { LZWEngine::Compress(&raw mut lzw, inbuff, outbuff) });
}

/// Which implementation a Pipe segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum PipeKind {
    Pipe = 0,
    LZWPipe = 1,
    Sink = 2,
}
impl Default for PipeKind {
    fn default() -> Self {
        PipeKind::Pipe
    }
}

/// Virtual dispatch for `Pipe::Put` through the chain.
/// Generated -- do not edit by hand.
#[allow(unused_variables)]
pub unsafe fn pipe_dispatch_Put(p: *mut Pipe, source: *const c_void, length: i32) -> i32 {
    unsafe {
        match (*p).Kind {
            PipeKind::Pipe => Pipe::Put(&mut *(p as *mut Pipe), source, length),
            PipeKind::LZWPipe => LZWPipe::Put_shim(&mut *(p as *mut LZWPipe), source, length),
            PipeKind::Sink => crate::sink_put(p, source, length),
        }
    }
}
/// Virtual dispatch for `Pipe::Flush` through the chain.
/// Generated -- do not edit by hand.
#[allow(unused_variables)]
pub unsafe fn pipe_dispatch_Flush(p: *mut Pipe) -> i32 {
    unsafe {
        match (*p).Kind {
            PipeKind::Pipe => Pipe::Flush(&mut *(p as *mut Pipe)),
            PipeKind::LZWPipe => LZWPipe::Flush_shim(&mut *(p as *mut LZWPipe)),
            PipeKind::Sink => crate::sink_flush(p),
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need. The generated
// `Put`/`Flush` are private to this module, so the shims live here where the
// visibility reaches, and the wrapper drives everything through them.
// ---------------------------------------------------------------------------

impl Pipe {
    /// `Pipe::Put_To` through the base prefix (`Pipe::Put_To_6`).
    pub unsafe fn put_to_shim(this: *mut Self, pipe: *mut Pipe) {
        Pipe::Put_To_6(this, pipe)
    }
}

impl LZWPipe {
    /// The dispatcher's entry into the derived `Put`.
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, length: i32) -> i32 {
        LZWPipe::Put(this, source, length)
    }

    /// The dispatcher's entry into the derived `Flush`.
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        LZWPipe::Flush(this)
    }

    /// `~LZWPipe`: frees the two staging buffers the constructor allocated.
    ///
    /// The normalizer strips the generated `DestructibleUnsafe` impl, so the
    /// destructor body lives here. The buffers were allocated with
    /// `Vec::from_elem(_, BlockSize + SafetyMargin)` and leaked, so the exact
    /// length is known and the same allocator frees them.
    pub unsafe fn destroy_shim(this: &mut Self) {
        let size = ((*this).BlockSize + (*this).SafetyMargin) as usize;
        if !(*this).Buffer.is_null() && size > 0 {
            drop(Vec::from_raw_parts((*this).Buffer, size, size));
            (*this).Buffer = std::ptr::null_mut();
        }
        if !(*this).Buffer2.is_null() && size > 0 {
            drop(Vec::from_raw_parts((*this).Buffer2, size, size));
            (*this).Buffer2 = std::ptr::null_mut();
        }
    }
}
