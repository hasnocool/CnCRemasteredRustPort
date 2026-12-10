use std::ffi::{c_char, c_void};
#[repr(C)]

pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
        /// Dispatch tag: which implementation actually backs this segment.
    pub Kind: PipeKind,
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
pub type Base64Pipe_CodeControl = u32;
pub const Base64Pipe_CodeControl_ENCODE: Base64Pipe_CodeControl = 0;
pub const Base64Pipe_CodeControl_DECODE: Base64Pipe_CodeControl = 1;
#[repr(C)]
#[derive(Default)]
pub struct Base64Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: PipeKind,

    Control: Base64Pipe_CodeControl,
    Counter: i32,
    CBuffer: [c_char; 4],
    PBuffer: [c_char; 3],
}
impl Base64Pipe {    pub unsafe fn put_shim_link(this: *mut Self, next: *mut Self) {
        let chain: &mut Pipe = unsafe { &mut *this.cast::<Pipe>() };
        let other: *mut Pipe = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Pipe>()
        };
        Pipe::Put_To_5(chain, other)
    }
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, slen: i32) -> i32 {
        Self::Put(this, source, slen)
    }
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        Self::Flush(this)
    }

pub unsafe fn construct(this: *mut Self, mut control: Base64Pipe_CodeControl) {
        (&raw mut (*this).Kind).write(PipeKind::Base64Pipe);
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).CBuffer).write([(0 as c_char); 4]);
        (&raw mut (*this).PBuffer).write([(0 as c_char); 3]);
    }
unsafe fn Flush(&mut self) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };
        
        let mut len: i32 = 0;
        if (self.Counter != 0) {
            if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                let chars: i32 = (unsafe {
                    let _source: *const c_void =
                        (self.PBuffer.as_mut_ptr() as *const c_void);
                    let _slen: i32 = self.Counter;
                    let _dest: *mut c_void =
                        (self.CBuffer.as_mut_ptr() as *mut c_void);
                    let _dlen: i32 = (::std::mem::size_of::<[c_char; 4]>() as i32);
                    Base64_Encode_0(_source, _slen, _dest, _dlen)
                });
                len += (unsafe {
                    let _source: *const c_void =
                        (self.CBuffer.as_mut_ptr() as *const c_void);
                    Pipe::Put(&mut *chain, _source, chars)
                });
            } else {
                let chars: i32 = (unsafe {
                    let _source: *const c_void =
                        (self.CBuffer.as_mut_ptr() as *const c_void);
                    let _slen: i32 = self.Counter;
                    let _dest: *mut c_void =
                        (self.PBuffer.as_mut_ptr() as *mut c_void);
                    let _dlen: i32 = (::std::mem::size_of::<[c_char; 3]>() as i32);
                    Base64_Decode_1(_source, _slen, _dest, _dlen)
                });
                len += (unsafe {
                    let _source: *const c_void =
                        (self.PBuffer.as_mut_ptr() as *const c_void);
                    Pipe::Put(&mut *chain, _source, chars)
                });
            }
            self.Counter = 0;
        }
        len += (unsafe { Pipe::Flush(&mut *chain, ) });
        return (len);
    }
unsafe fn Put(&mut self, mut source: *const c_void, mut slen: i32) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };
        
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { Pipe::Put(&mut *chain, source, slen) });
        }
        let mut total: i32 = 0;
        let mut from: *mut c_char = std::ptr::null_mut();
        let mut fromsize: i32 = 0_i32;
        let mut to: *mut c_char = std::ptr::null_mut();
        let mut tosize: i32 = 0_i32;
        if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
            from = self.PBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[c_char; 3]>() as i32);
            to = self.CBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[c_char; 4]>() as i32);
        } else {
            from = self.CBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[c_char; 4]>() as i32);
            to = self.PBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[c_char; 3]>() as i32);
        }
        if ((self.Counter) > (0)) {
            let mut len: i32 = if ((slen) < ((fromsize) - (self.Counter))) {
                slen
            } else {
                ((fromsize) - (self.Counter))
            };
            {
                let mut __tmp_4 = {
                    ((&mut (*from.offset((self.Counter) as isize)) as *mut c_char)
                        as *mut c_void)
                };
                let mut __tmp_5 = { (len as usize) };
                if __tmp_5 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_4, __tmp_5)
                }
                __tmp_4
            };
            self.Counter += len;
            slen -= len;
            source =
                ((source as *mut c_char).offset((len) as isize) as *const c_void);
            if ((self.Counter) == (fromsize)) {
                let mut outcount: i32 = 0_i32;
                if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                    outcount = (unsafe {
                        Base64_Encode_0(
                            (from as *const c_void),
                            fromsize,
                            (to as *mut c_void),
                            tosize,
                        )
                    });
                } else {
                    outcount = (unsafe {
                        Base64_Decode_1(
                            (from as *const c_void),
                            fromsize,
                            (to as *mut c_void),
                            tosize,
                        )
                    });
                }
                total += (unsafe { Pipe::Put(&mut *chain, (to as *const c_void), outcount) });
                self.Counter = 0;
            }
        }
        'loop_: while ((slen) >= (fromsize)) {
            let mut outcount: i32 = 0_i32;
            if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                outcount = (unsafe {
                    Base64_Encode_0(source, fromsize, (to as *mut c_void), tosize)
                });
            } else {
                outcount = (unsafe {
                    Base64_Decode_1(source, fromsize, (to as *mut c_void), tosize)
                });
            }
            source = ((source as *mut c_char).offset((fromsize) as isize)
                as *const c_void);
            total += (unsafe { Pipe::Put(&mut *chain, (to as *const c_void), outcount) });
            slen -= fromsize;
        }
        if ((slen) > (0)) {
            {
                let mut __tmp_6 = { (from as *mut c_void) };
                let mut __tmp_7 = { (slen as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_6, __tmp_7)
                }
                __tmp_6
            };
            self.Counter = slen;
        }
        return (total);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _pad_2_SyncCell<T>(T);
impl<T> std::ops::Deref for _pad_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _pad_2_SyncCell<T> {}
unsafe impl<T> Send for _pad_2_SyncCell<T> {}

unsafe fn __static_init__pad_2() -> _pad_2_SyncCell<*const c_char> {
    _pad_2_SyncCell(unsafe {  c"=".as_ptr() 
    })
}

/// The static, initialised exactly once.
pub static _pad_2: std::sync::OnceLock<_pad_2_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _pad_2_get() -> &'static *const c_char {
    &_pad_2.get_or_init(|| unsafe { __static_init__pad_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _pad_2_get_mut() -> &'static mut *const c_char {
    let cell = _pad_2.get_or_init(|| unsafe { __static_init__pad_2() });
    &mut (*(cell as *const _pad_2_SyncCell<*const c_char> as *mut _pad_2_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _encoder_3_SyncCell<T>(T);
impl<T> std::ops::Deref for _encoder_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _encoder_3_SyncCell<T> {}
unsafe impl<T> Send for _encoder_3_SyncCell<T> {}

unsafe fn __static_init__encoder_3() -> _encoder_3_SyncCell<*const c_char> {
    _encoder_3_SyncCell(unsafe { 
        c"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_ptr()
    
    })
}

/// The static, initialised exactly once.
pub static _encoder_3: std::sync::OnceLock<_encoder_3_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _encoder_3_get() -> &'static *const c_char {
    &_encoder_3.get_or_init(|| unsafe { __static_init__encoder_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _encoder_3_get_mut() -> &'static mut *const c_char {
    let cell = _encoder_3.get_or_init(|| unsafe { __static_init__encoder_3() });
    &mut (*(cell as *const _encoder_3_SyncCell<*const c_char> as *mut _encoder_3_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _decoder_4_SyncCell<T>(T);
impl<T> std::ops::Deref for _decoder_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _decoder_4_SyncCell<T> {}
unsafe impl<T> Send for _decoder_4_SyncCell<T> {}

unsafe fn __static_init__decoder_4() -> _decoder_4_SyncCell<[u8; 256]> {
    _decoder_4_SyncCell(unsafe { 
    [
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 62_u8,
        254_u8, 254_u8, 254_u8, 63_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8,
        60_u8, 61_u8, 254_u8, 254_u8, 254_u8, 255_u8, 254_u8, 254_u8, 254_u8, 0_u8, 1_u8, 2_u8,
        3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8, 14_u8, 15_u8, 16_u8,
        17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8,
        35_u8, 36_u8, 37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8,
        48_u8, 49_u8, 50_u8, 51_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _decoder_4: std::sync::OnceLock<_decoder_4_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _decoder_4_get() -> &'static [u8; 256] {
    &_decoder_4.get_or_init(|| unsafe { __static_init__decoder_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _decoder_4_get_mut() -> &'static mut [u8; 256] {
    let cell = _decoder_4.get_or_init(|| unsafe { __static_init__decoder_4() });
    &mut (*(cell as *const _decoder_4_SyncCell<[u8; 256]> as *mut _decoder_4_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PacketChars_5_SyncCell<T>(T);
impl<T> std::ops::Deref for PacketChars_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PacketChars_5_SyncCell<T> {}
unsafe impl<T> Send for PacketChars_5_SyncCell<T> {}

unsafe fn __static_init_PacketChars_5() -> PacketChars_5_SyncCell<i32> {
    PacketChars_5_SyncCell(unsafe {  4 
    })
}

/// The static, initialised exactly once.
pub static PacketChars_5: std::sync::OnceLock<PacketChars_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PacketChars_5_get() -> &'static i32 {
    &PacketChars_5.get_or_init(|| unsafe { __static_init_PacketChars_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PacketChars_5_get_mut() -> &'static mut i32 {
    let cell = PacketChars_5.get_or_init(|| unsafe { __static_init_PacketChars_5() });
    &mut (*(cell as *const PacketChars_5_SyncCell<i32> as *mut PacketChars_5_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_6 {
    pub C3: u8,
    pub C2: u8,
    pub C1: u8,
    pub pad: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union PacketType {
    pub Char: anon_6,
    pub Raw: u32,
}
impl Default for PacketType {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Base64_Encode_0(
    mut source: *const c_void,
    mut slen: i32,
    mut dest: *mut c_void,
    mut dlen: i32,
) -> i32 {
    if ((((source).is_null()) || ((slen) == (0))) || ((dest).is_null())) || ((dlen) == (0)) {
        return (0);
    }
    let mut total: i32 = 0;
    let mut sptr: *const u8 = (source as *const u8);
    let mut dptr: *mut u8 = (dest as *mut u8);
    'loop_: while ((slen) > (0))
        && ((dlen) >= (*PacketChars_5_get_mut()))
    {
        let mut packet: PacketType = <PacketType>::default();
        let mut pad: i32 = 0;
        packet.Raw = 0_u32;
        packet.Char.C1 = (*sptr.postfix_inc());
        slen.postfix_dec();
        if (slen != 0) {
            packet.Char.C2 = (*sptr.postfix_inc());
            slen.postfix_dec();
        } else {
            pad.postfix_inc();
        }
        if (slen != 0) {
            packet.Char.C3 = (*sptr.postfix_inc());
            slen.postfix_dec();
        } else {
            pad.postfix_inc();
        }
        (*dptr.postfix_inc()) = ((*(*_encoder_3_get_mut())
            .offset((((packet.Raw) >> (18)) & (63_u32)) as isize))
            as u8);
        (*dptr.postfix_inc()) = ((*(*_encoder_3_get_mut())
            .offset((((packet.Raw) >> (12)) & (63_u32)) as isize))
            as u8);
        if ((pad) < (2)) {
            (*dptr.postfix_inc()) = ((*(*_encoder_3_get_mut())
                .offset((((packet.Raw) >> (6)) & (63_u32)) as isize))
                as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*_pad_2_get_mut())
                .offset((0) as isize)) as u8);
        }
        if ((pad) < (1)) {
            (*dptr.postfix_inc()) = ((*(*_encoder_3_get_mut())
                .offset(((packet.Raw) & (63_u32)) as isize))
                as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*_pad_2_get_mut())
                .offset((0) as isize)) as u8);
        }
        dlen -= (*PacketChars_5_get_mut());
        total += (*PacketChars_5_get_mut());
    }
    if ((dlen) > (0)) {
        (*dptr) = (('\0' as c_char) as u8);
    }
    return (total);
}
pub unsafe fn Base64_Decode_1(
    mut source: *const c_void,
    mut slen: i32,
    mut dest: *mut c_void,
    mut dlen: i32,
) -> i32 {
    if ((((source).is_null()) || ((slen) == (0))) || ((dest).is_null())) || ((dlen) == (0)) {
        return (0);
    }
    let mut total: i32 = 0;
    let mut sptr: *const u8 = (source as *const u8);
    let mut dptr: *mut u8 = (dest as *mut u8);
    'loop_: while ((slen) > (0)) && ((dlen) > (0)) {
        let mut packet: PacketType = <PacketType>::default();
        packet.Raw = 0_u32;
        let mut pcount: i32 = 0;
        'loop__2: while ((pcount) < (*PacketChars_5_get_mut()))
            && ((slen) > (0))
        {
            let mut c: u8 = (*sptr.postfix_inc());
            slen.postfix_dec();
            let mut code: u8 =
                (*_decoder_4_get_mut())[(c) as usize];
            if ((code as i32) == (254)) {
                continue 'loop__2;
            }
            if ((code as i32) == (255)) {
                slen = 0;
                break;
            }
            'switch: {
                match { pcount } {
                    __v if __v == 0 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (18));
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (12));
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (6));
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        packet.Raw |= ((code as u32) & (63_u32));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            pcount.postfix_inc();
        }
        (*dptr.postfix_inc()) = packet.Char.C1;
        dlen.postfix_dec();
        total.postfix_inc();
        if ((dlen) > (0)) && ((pcount) > (2)) {
            (*dptr.postfix_inc()) = packet.Char.C2;
            dlen.postfix_dec();
            total.postfix_inc();
        }
        if ((dlen) > (0)) && ((pcount) > (3)) {
            (*dptr.postfix_inc()) = packet.Char.C3;
            dlen.postfix_dec();
            total.postfix_inc();
        }
    }
    return (total);
}

/// Which implementation a Pipe segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum PipeKind {
    Pipe = 0,
    Base64Pipe = 1,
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
            PipeKind::Base64Pipe => Base64Pipe::Put_shim(&mut *(p as *mut Base64Pipe), source, length),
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
            PipeKind::Base64Pipe => Base64Pipe::Flush_shim(&mut *(p as *mut Base64Pipe)),
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *_pad_2_get();
    *_encoder_3_get();
    *_decoder_4_get();
    *PacketChars_5_get();
}
