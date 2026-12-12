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
unsafe fn Put(&mut self, mut source: *const c_void, mut length: i32) -> i32 {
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
pub type LZOPipe_CompControl = u32;
pub const LZOPipe_CompControl_COMPRESS: LZOPipe_CompControl = 0;
pub const LZOPipe_CompControl_DECOMPRESS: LZOPipe_CompControl = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct anon_0 {
    pub CompCount: u16,
    pub UncompCount: u16,
}
#[repr(C)]

pub struct LZOPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: PipeKind,
    /// A sink pipe's `SinkState`; null for every other segment.
    pub Sink: *mut c_void,

    Control: LZOPipe_CompControl,
    Counter: i32,
    Buffer: *mut c_char,
    Buffer2: *mut c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LZOPipe {
pub unsafe fn construct(this: *mut Self, mut control: LZOPipe_CompControl, mut blocksize: i32) {
        (&raw mut (*this).Kind).write(PipeKind::LZOPipe);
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
            if ((self.Control as i32) == (LZOPipe_CompControl_DECOMPRESS as i32)) {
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
                let mut len: u32 = (::std::mem::size_of::<*mut c_char>() as u32);
                let dictionary: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                (unsafe {
                    let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                    let _src_len: u32 = (self.Counter as u32);
                    let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                    lzo1x_1_compress_1(
                        _src,
                        _src_len,
                        _dst,
                        (&mut len as *mut u32),
                        (dictionary as *mut c_void),
                    )
                });
                {
                    let mut __p = dictionary;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            cnc_malloc_usable_size(__p as *mut c_void)
                                / ::std::mem::size_of::<c_char>(),
                        )))
                    }
                };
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
                    Pipe::Put(&mut *chain, _source, (len as i32))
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
        if ((self.Control as i32) == (LZOPipe_CompControl_DECOMPRESS as i32)) {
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
                        let mut length: u32 = (::std::mem::size_of::<*mut c_char>() as u32);
                        (unsafe {
                            let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                            let _src_len: u32 = (self.BlockHeader.CompCount as u32);
                            let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                            lzo1x_decompress_2(
                                _src,
                                _src_len,
                                _dst,
                                (&mut length as *mut u32),
                                std::ptr::null_mut(),
                            )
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
                    let mut len: u32 = (::std::mem::size_of::<*mut c_char>() as u32);
                    let dictionary: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                    (unsafe {
                        let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                        let _src_len: u32 = (self.BlockSize as u32);
                        let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                        lzo1x_1_compress_1(
                            _src,
                            _src_len,
                            _dst,
                            (&mut len as *mut u32),
                            (dictionary as *mut c_void),
                        )
                    });
                    {
                        let mut __p = dictionary;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<c_char>(),
                            )))
                        }
                    };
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
                        Pipe::Put(&mut *chain, _source, (len as i32))
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let mut len: u32 = (::std::mem::size_of::<*mut c_char>() as u32);
                let dictionary: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                (unsafe {
                    let _src_len: u32 = (self.BlockSize as u32);
                    let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                    lzo1x_1_compress_1(
                        (source as *mut u8).cast_const(),
                        _src_len,
                        _dst,
                        (&mut len as *mut u32),
                        (dictionary as *mut c_void),
                    )
                });
                {
                    let mut __p = dictionary;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            cnc_malloc_usable_size(__p as *mut c_void)
                                / ::std::mem::size_of::<c_char>(),
                        )))
                    }
                };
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
                    Pipe::Put(&mut *chain, _source, (len as i32))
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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct Buffer {
    BufferPtr: *mut c_void,
    Size: i32,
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
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn do_compress_3(
    mut in_: *const u8,
    mut in_len: u32,
    mut out: *mut u8,
    mut out_len: *mut u32,
    mut wrkmem: *mut c_void,
) -> i32 {
    let mut ip: *const u8 = std::ptr::null();
    let mut dv: u32 = 0_u32;
    let mut op: *mut u8 = std::ptr::null_mut();
    let in_end: *const u8 = in_.offset((in_len) as isize);
    let ip_end: *const u8 = in_
        .offset((in_len) as isize)
        .offset(-((9) as isize))
        .offset(-((4) as isize));
    let mut ii: *const u8 = std::ptr::null();
    let dict: *mut *const u8 = (wrkmem as *mut *const u8);
    let mut m_pos: *const u8 = std::ptr::null();
    let mut m_len: u32 = 0_u32;
    let mut m_off: isize = 0_isize;
    let mut lit: u32 = 0_u32;
    let mut state: i32 = (anon_4_S_HEAD as i32);
    op = out;
    ip = in_;
    ii = ip;
    dv = ((((((*(ip).offset((2) as isize)) as u32) << (5))
        ^ ((*(ip).offset((1) as isize)) as u32))
        << (5))
        ^ ((*(ip).offset((0) as isize)) as u32));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    'loop_: while ((state) != (anon_4_S_DONE as i32)) {
        'switch: {
            match { state } {
                __v if __v == (anon_4_S_HEAD as i32) => {
                    let mut dindex: u32 =
                        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0));
                    m_pos = (*dict.offset((dindex) as isize));
                    (*dict.offset((dindex) as isize)) = (ip);
                    if ((((m_pos) < (in_))
                        || (({
                            m_off = (((ip as usize - m_pos as usize) / ::std::mem::size_of::<u8>())
                                as i64 as isize);
                            m_off
                        }) <= (0_isize)))
                        || ((m_off) > (49151_isize)))
                    {
                    } else if (((*m_pos.offset((0) as isize)) as i32)
                        != ((*ip.offset((0) as isize)) as i32))
                        || (((*m_pos.offset((1) as isize)) as i32)
                            != ((*ip.offset((1) as isize)) as i32))
                    {
                    } else {
                        if (((*m_pos.offset((2) as isize)) as i32)
                            == ((*ip.offset((2) as isize)) as i32))
                        {
                            lit = ((((ip as usize - ii as usize) / ::std::mem::size_of::<u8>())
                                as i64) as u32);
                            m_pos = (m_pos).wrapping_add((3 as i32) as usize);
                            if ((m_off) <= (2048_isize)) {
                                state = (anon_4_S_MATCH as i32);
                                break 'switch;
                            }
                            if ((lit) == (3_u32)) {
                                assert!(((op.offset(-((2) as isize))) > (out)));
                                (*op.offset((-2_i32) as isize)) = (((*op.offset((-2_i32) as isize))
                                    as i32)
                                    | (((3) as u8) as i32))
                                    as u8;
                                (*op.postfix_inc()) = (*ii.postfix_inc());
                                (*op.postfix_inc()) = (*ii.postfix_inc());
                                (*op.postfix_inc()) = (*ii.postfix_inc());
                                state = (anon_4_S_CODE_MATCH as i32);
                                break 'switch;
                            }
                            if (((*m_pos) as i32) == ((*ip.offset((3) as isize)) as i32)) {
                                state = (anon_4_S_MATCH as i32);
                                break 'switch;
                            }
                        } else {
                        }
                    }
                    ip.prefix_inc();
                    if ((ip) >= (ip_end)) {
                        state = (anon_4_S_DONE as i32);
                        break 'switch;
                    }
                    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
                    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
                    break 'switch;
                }
                __v if __v == (anon_4_S_MATCH as i32) => {
                    if ((lit) > (0_u32)) {
                        let mut t: u32 = lit;
                        if ((t) <= (3_u32)) {
                            assert!(((op.offset(-((2) as isize))) > (out)));
                            (*op.offset((-2_i32) as isize)) =
                                (((*op.offset((-2_i32) as isize)) as i32) | (((t) as u8) as i32))
                                    as u8;
                        } else {
                            if ((t) <= (18_u32)) {
                                (*op.postfix_inc()) = (((t).wrapping_sub(3_u32)) as u8);
                            } else {
                                let mut tt: u32 = (t).wrapping_sub(18_u32);
                                (*op.postfix_inc()) = 0_u8;
                                'loop__2: while ((tt) > (255_u32)) {
                                    tt = (tt).wrapping_sub(255_u32);
                                    (*op.postfix_inc()) = 0_u8;
                                }
                                assert!(((tt) > (0_u32)));
                                (*op.postfix_inc()) = ((tt) as u8);
                            }
                        }
                        let mut __do_while = true;
                        'loop__3: while __do_while || (((t.prefix_dec_deref())) > (0_u32)) {
                            __do_while = false;
                            (*op.postfix_inc()) = (*ii.postfix_inc());
                        }
                    }
                    state = (anon_4_S_CODE_MATCH as i32);
                    break 'switch;
                }
                __v if __v == (anon_4_S_CODE_MATCH as i32) => {
                    assert!(((ii) == (ip)));
                    ip = (ip).wrapping_add((3 as i32) as usize);
                    if (((((((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32))
                    {
                        ip.prefix_dec();
                        m_len = ((((ip as usize - ii as usize) / ::std::mem::size_of::<u8>())
                            as i64) as u32);
                        assert!(((m_len) >= (3_u32)));
                        assert!(((m_len) <= (8_u32)));
                        if ((m_off) <= (2048_isize)) {
                            m_off -= 1_isize;
                            (*op.postfix_inc()) = ((((((m_len).wrapping_sub(1_u32)) << (5))
                                as isize)
                                | (((m_off) & (7_isize)) << (2)))
                                as u8);
                            (*op.postfix_inc()) = (((m_off) >> (3)) as u8);
                            state = (anon_4_S_TAIL as i32);
                        } else {
                            if ((m_off) <= (16384_isize)) {
                                m_off -= 1_isize;
                                (*op.postfix_inc()) =
                                    (((32_u32) | ((m_len).wrapping_sub(2_u32))) as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            } else {
                                m_off -= 16384_isize;
                                assert!(((m_off) > (0_isize)));
                                assert!(((m_off) <= (32767_isize)));
                                (*op.postfix_inc()) = ((((16_isize)
                                    | (((m_off) & (16384_isize)) >> (11)))
                                    | (((m_len).wrapping_sub(2_u32)) as isize))
                                    as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            }
                        }
                    } else {
                        let mut end: *const u8 = std::ptr::null();
                        end = in_end;
                        'loop__4: while ((ip) < (end)) && (((*m_pos) as i32) == ((*ip) as i32)) {
                            m_pos.postfix_inc();
                            ip.postfix_inc();
                        }
                        m_len = ((((ip as usize - ii as usize) / ::std::mem::size_of::<u8>())
                            as i64) as u32);
                        assert!(((m_len) >= (3_u32)));
                        if ((m_off) <= (16384_isize)) {
                            m_off -= 1_isize;
                            if ((m_len) <= (33_u32)) {
                                (*op.postfix_inc()) =
                                    (((32_u32) | ((m_len).wrapping_sub(2_u32))) as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            } else {
                                m_len = (m_len).wrapping_sub(33_u32);
                                (*op.postfix_inc()) = (((32) | (0)) as u8);
                                state = (anon_4_S_M3_M4_LEN as i32);
                            }
                        } else {
                            m_off -= 16384_isize;
                            assert!(((m_off) > (0_isize)));
                            assert!(((m_off) <= (32767_isize)));
                            if ((m_len) <= (9_u32)) {
                                (*op.postfix_inc()) = ((((16_isize)
                                    | (((m_off) & (16384_isize)) >> (11)))
                                    | (((m_len).wrapping_sub(2_u32)) as isize))
                                    as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            } else {
                                m_len = (m_len).wrapping_sub(9_u32);
                                (*op.postfix_inc()) =
                                    (((16_isize) | (((m_off) & (16384_isize)) >> (11))) as u8);
                                state = (anon_4_S_M3_M4_LEN as i32);
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (anon_4_S_M3_M4_LEN as i32) => {
                    'loop__5: while ((m_len) > (255_u32)) {
                        m_len = (m_len).wrapping_sub(255_u32);
                        (*op.postfix_inc()) = 0_u8;
                    }
                    assert!(((m_len) > (0_u32)));
                    (*op.postfix_inc()) = ((m_len) as u8);
                    state = (anon_4_S_M3_M4_OFFSET as i32);
                    break 'switch;
                }
                __v if __v == (anon_4_S_M3_M4_OFFSET as i32) => {
                    (*op.postfix_inc()) = ((((m_off) & (63_isize)) << (2)) as u8);
                    (*op.postfix_inc()) = (((m_off) >> (6)) as u8);
                    state = (anon_4_S_TAIL as i32);
                    break 'switch;
                }
                __v if __v == (anon_4_S_TAIL as i32) => {
                    ii = ip;
                    if ((ip) >= (ip_end)) {
                        state = (anon_4_S_DONE as i32);
                        break 'switch;
                    }
                    dv = ((((((*(ip).offset((2) as isize)) as u32) << (5))
                        ^ ((*(ip).offset((1) as isize)) as u32))
                        << (5))
                        ^ ((*(ip).offset((0) as isize)) as u32));
                    state = (anon_4_S_HEAD as i32);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    if ((((in_end as usize - ii as usize) / ::std::mem::size_of::<u8>()) as i64) > (0_i64)) {
        let mut t: u32 =
            ((((in_end as usize - ii as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
        if ((op) == (out)) && ((t) <= (238_u32)) {
            (*op.postfix_inc()) = (((17_u32).wrapping_add(t)) as u8);
        } else {
            if ((t) <= (3_u32)) {
                (*op.offset((-2_i32) as isize)) =
                    (((*op.offset((-2_i32) as isize)) as i32) | (((t) as u8) as i32)) as u8;
            } else {
                if ((t) <= (18_u32)) {
                    (*op.postfix_inc()) = (((t).wrapping_sub(3_u32)) as u8);
                } else {
                    let mut tt: u32 = (t).wrapping_sub(18_u32);
                    (*op.postfix_inc()) = 0_u8;
                    'loop_: while ((tt) > (255_u32)) {
                        tt = (tt).wrapping_sub(255_u32);
                        (*op.postfix_inc()) = 0_u8;
                    }
                    assert!(((tt) > (0_u32)));
                    (*op.postfix_inc()) = ((tt) as u8);
                }
            }
        }
        let mut __do_while = true;
        'loop_: while __do_while || (((t.prefix_dec_deref())) > (0_u32)) {
            __do_while = false;
            (*op.postfix_inc()) = (*ii.postfix_inc());
        }
    }
    (*out_len) = ((((op as usize - out as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
    return 0;
}
pub type anon_4 = u32;
pub const anon_4_S_HEAD: anon_4 = 0;
pub const anon_4_S_MATCH: anon_4 = 1;
pub const anon_4_S_CODE_MATCH: anon_4 = 2;
pub const anon_4_S_M3_M4_LEN: anon_4 = 3;
pub const anon_4_S_M3_M4_OFFSET: anon_4 = 4;
pub const anon_4_S_TAIL: anon_4 = 5;
pub const anon_4_S_DONE: anon_4 = 6;
pub unsafe fn lzo1x_1_compress_1(
    mut in_: *const u8,
    mut in_len: u32,
    mut out: *mut u8,
    mut out_len: *mut u32,
    mut wrkmem: *mut c_void,
) -> i32 {
    let mut op: *mut u8 = out;
    let mut r: i32 = 0;
    if ((in_len) <= (0_u32)) {
        (*out_len) = 0_u32;
    } else if ((in_len) <= (((9) + (4)) as u32)) {
        (*op.postfix_inc()) = (((17_u32).wrapping_add(in_len)) as u8);
        let mut __do_while = true;
        'loop_: while __do_while || (((in_len.prefix_dec_deref())) > (0_u32)) {
            __do_while = false;
            (*op.postfix_inc()) = (*in_.postfix_inc());
        }
        (*out_len) = ((((op as usize - out as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
    } else {
        r = (unsafe { do_compress_3(in_, in_len, out, out_len, wrkmem) });
    }
    if ((r) == (0)) {
        op = out.offset((*out_len) as isize);
        (*op.postfix_inc()) = (((16) | (1)) as u8);
        (*op.postfix_inc()) = 0_u8;
        (*op.postfix_inc()) = 0_u8;
        (*out_len) = (*out_len).wrapping_add(3_u32);
    }
    return r;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn lzo1x_decompress_2(
    mut in_: *const u8,
    mut in_len: u32,
    mut out: *mut u8,
    mut out_len: *mut u32,
    mut _a4: *mut c_void,
) -> i32 {
    let mut op: *mut u8 = std::ptr::null_mut();
    let mut ip: *const u8 = std::ptr::null();
    let mut t: u32 = 0_u32;
    let mut m_pos: *const u8 = std::ptr::null();
    let ip_end: *const u8 = in_.offset((in_len) as isize);
    let mut state: i32 = (anon_5_S_START as i32);
    (*out_len) = 0_u32;
    op = out;
    ip = in_;
    'loop_: while ((state) != (anon_5_S_EOF_FOUND as i32)) {
        'switch: {
            match { state } {
                __v if __v == (anon_5_S_START as i32) => {
                    if (((*ip) as i32) > (17)) {
                        t = ((((*ip.postfix_inc()) as i32) - (17)) as u32);
                        state = (anon_5_S_FIRST_LITERAL_RUN as i32);
                    } else {
                        state = (anon_5_S_OUTER_HEAD as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_OUTER_HEAD as i32) => {
                    {
                        t = ((*ip.postfix_inc()) as u32);
                        if ((t) >= (16_u32)) {
                            state = (anon_5_S_MATCH as i32);
                            break 'switch;
                        }
                        if ((t) == (0_u32)) {
                            t = 15_u32;
                            'loop__6: while (((*ip) as i32) == (0)) {
                                {
                                    t = (t).wrapping_add(255_u32);
                                    ip.postfix_inc()
                                };
                            }
                            t = (t).wrapping_add(((*ip.postfix_inc()) as u32));
                        }
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                        state = (anon_5_S_FIRST_LITERAL_RUN as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_FIRST_LITERAL_RUN as i32) => {
                    let mut __do_while = true;
                    'loop__7: while __do_while || (((t.prefix_dec_deref())) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                    }
                    t = ((*ip.postfix_inc()) as u32);
                    if ((t) >= (16_u32)) {
                        state = (anon_5_S_MATCH as i32);
                        break 'switch;
                    }
                    m_pos = (op.offset(-((1) as isize)).offset(-((2048) as isize))).cast_const();
                    m_pos = (m_pos).wrapping_sub(((t) >> (2)) as usize);
                    m_pos = (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (2)) as usize);
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    state = (anon_5_S_MATCH_DONE as i32);
                    break 'switch;
                }
                __v if __v == (anon_5_S_INNER_TEST as i32) => {
                    {
                        state = (anon_5_S_INNER_BODY as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_INNER_BODY as i32) => {
                    if ((t) < (16_u32)) {
                        m_pos = (op.offset(-((1) as isize))).cast_const();
                        m_pos = (m_pos).wrapping_sub(((t) >> (2)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (2)) as usize);
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                        state = (anon_5_S_MATCH_DONE as i32);
                    } else {
                        state = (anon_5_S_MATCH as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_MATCH as i32) => {
                    if ((t) >= (64_u32)) {
                        m_pos = (op.offset(-((1) as isize))).cast_const();
                        m_pos = (m_pos).wrapping_sub((((t) >> (2)) & (7_u32)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (3)) as usize);
                        t = ((t) >> (5)).wrapping_sub(1_u32);
                    } else if ((t) >= (32_u32)) {
                        t &= 31_u32;
                        if ((t) == (0_u32)) {
                            t = 31_u32;
                            'loop__8: while (((*ip) as i32) == (0)) {
                                {
                                    t = (t).wrapping_add(255_u32);
                                    ip.postfix_inc()
                                };
                            }
                            t = (t).wrapping_add(((*ip.postfix_inc()) as u32));
                        }
                        m_pos = (op.offset(-((1) as isize))).cast_const();
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) >> (2)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (6)) as usize);
                    } else {
                        m_pos = (op).cast_const();
                        m_pos = (m_pos).wrapping_sub((((t) & (8_u32)) << (11)) as usize);
                        t &= 7_u32;
                        if ((t) == (0_u32)) {
                            t = 7_u32;
                            'loop__9: while (((*ip) as i32) == (0)) {
                                {
                                    t = (t).wrapping_add(255_u32);
                                    ip.postfix_inc()
                                };
                            }
                            t = (t).wrapping_add(((*ip.postfix_inc()) as u32));
                        }
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) >> (2)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (6)) as usize);
                        if ((m_pos) == ((op).cast_const())) {
                            state = (anon_5_S_EOF_FOUND as i32);
                            break 'switch;
                        }
                        m_pos = (m_pos).wrapping_sub((16384 as i32) as usize);
                    }
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    let mut __do_while = true;
                    'loop__10: while __do_while || (((t.prefix_dec_deref())) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    }
                    state = (anon_5_S_MATCH_DONE as i32);
                    break 'switch;
                }
                __v if __v == (anon_5_S_MATCH_DONE as i32) => {
                    t = ((((*ip.offset((-2_i32) as isize)) as i32) & (3)) as u32);
                    if ((t) == (0_u32)) {
                        state = (anon_5_S_OUTER_HEAD as i32);
                        break 'switch;
                    }
                    let mut __do_while = true;
                    'loop__11: while __do_while || (((t.prefix_dec_deref())) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                    }
                    t = ((*ip.postfix_inc()) as u32);
                    state = (anon_5_S_INNER_TEST as i32);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    assert!(((t) == (1_u32)));
    (*out_len) = ((((op as usize - out as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
    return (if ((ip) == (ip_end)) { 0 } else { (-1_i32) });
}
pub type anon_5 = u32;
pub const anon_5_S_START: anon_5 = 0;
pub const anon_5_S_OUTER_HEAD: anon_5 = 1;
pub const anon_5_S_FIRST_LITERAL_RUN: anon_5 = 2;
pub const anon_5_S_INNER_TEST: anon_5 = 3;
pub const anon_5_S_INNER_BODY: anon_5 = 4;
pub const anon_5_S_MATCH: anon_5 = 5;
pub const anon_5_S_MATCH_DONE: anon_5 = 6;
pub const anon_5_S_EOF_FOUND: anon_5 = 7;

/// Which implementation a Pipe segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum PipeKind {
    Pipe = 0,
    LZOPipe = 1,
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
            PipeKind::LZOPipe => LZOPipe::Put_shim(&mut *(p as *mut LZOPipe), source, length),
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
            PipeKind::LZOPipe => LZOPipe::Flush_shim(&mut *(p as *mut LZOPipe)),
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

impl LZOPipe {
    /// The dispatcher's entry into the derived `Put`.
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, length: i32) -> i32 {
        LZOPipe::Put(this, source, length)
    }

    /// The dispatcher's entry into the derived `Flush`.
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        LZOPipe::Flush(this)
    }

    /// `~LZOPipe`: frees the two staging buffers the constructor allocated.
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
