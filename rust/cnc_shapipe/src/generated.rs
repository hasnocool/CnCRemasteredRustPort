fn byte_swap_32(value: u32) -> u32 {
    (value >> 24) | ((value >> 8) & 0x0000_FF00) | ((value << 8) & 0x00FF_0000) | (value << 24)
}

// Big-endian load of one message word. `index` counts words, because the
// original walks `int32_t const * data`; the byte address is index*4.
unsafe fn block_word(data: *const u8, index: i32) -> u32 {
    let i = (index as usize) * 4;
    (unsafe { *data.add(i) } as u32) << 24
        | (unsafe { *data.add(i + 1) } as u32) << 16
        | (unsafe { *data.add(i + 2) } as u32) << 8
        | (unsafe { *data.add(i + 3) } as u32)
}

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
pub type anon_0 = u32;
pub const anon_0_SA: anon_0 = 1732584193;
pub const anon_0_SB: anon_0 = 4023233417;
pub const anon_0_SC: anon_0 = 2562383102;
pub const anon_0_SD: anon_0 = 271733878;
pub const anon_0_SE: anon_0 = 3285377520;
pub const anon_0_K1: anon_0 = 1518500249;
pub const anon_0_K2: anon_0 = 1859775393;
pub const anon_0_K3: anon_0 = 2400959708;
pub const anon_0_K4: anon_0 = 3395469782;
pub const anon_0_SRC_BLOCK_SIZE: anon_0 = 64;
pub const anon_0_PROC_BLOCK_SIZE: anon_0 = 320;
#[repr(C)]
#[derive(Copy, Clone)]
pub union SHAEngine_SHADigest {
    pub Long: [u32; 5],
    pub Char: [u8; 20],
}
impl Default for SHAEngine_SHADigest {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SHAEngine {
    IsCached: bool,
    FinalResult: SHAEngine_SHADigest,
    Acc: SHAEngine_SHADigest,
    Length: i32,
    PartialCount: i32,
    Partial: [c_char; 64],
}
impl SHAEngine {
pub unsafe fn Init(this: *mut Self) {
    if this.is_null() {
        return;
    }
    unsafe {
        (*this).IsCached = false;
        (*this).Length = 0;
        (*this).PartialCount = 0;
        (*this).Acc.Long[0] = anon_0_SA;
        (*this).Acc.Long[1] = anon_0_SB;
        (*this).Acc.Long[2] = anon_0_SC;
        (*this).Acc.Long[3] = anon_0_SD;
        (*this).Acc.Long[4] = anon_0_SE;
    }
}

pub unsafe fn Digest_Size() -> i32 {
        return ((::std::mem::size_of::<SHAEngine_SHADigest>()) as i32);
    }
unsafe fn Get_Constant(this: *const Self, mut index: i32) -> i32 {
        if ((index) < (20)) {
            return (anon_0_K1 as i32);
        }
        if ((index) < (40)) {
            return (anon_0_K2 as i32);
        }
        if ((index) < (60)) {
            return (anon_0_K3 as i32);
        }
        return (anon_0_K4 as i32);
    }
unsafe fn Function1(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return ((Z) ^ ((X) & ((Y) ^ (Z))));
    }
unsafe fn Function2(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return (((X) ^ (Y)) ^ (Z));
    }
unsafe fn Function3(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return (((X) & (Y)) | ((Z) & ((X) | (Y))));
    }
unsafe fn Function4(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return (((X) ^ (Y)) ^ (Z));
    }
unsafe fn Do_Function(
        this: *const Self,
        mut index: i32,
        mut X: i32,
        mut Y: i32,
        mut Z: i32,
    ) -> i32 {
        if ((index) < (20)) {
            return (unsafe { SHAEngine::Function1(this, X, Y, Z) });
        }
        if ((index) < (40)) {
            return (unsafe { SHAEngine::Function2(this, X, Y, Z) });
        }
        if ((index) < (60)) {
            return (unsafe { SHAEngine::Function3(this, X, Y, Z) });
        }
        return (unsafe { SHAEngine::Function4(this, X, Y, Z) });
    }
unsafe fn Process_Partial(this: *mut Self, mut data: *mut *const c_void, mut length: *mut i32) {
        if ((*length) == (0)) || ((*data).is_null()) {
            return;
        }
        if (((*this).PartialCount) == (0)) && (((*length) as u32) >= (anon_0_SRC_BLOCK_SIZE as u32))
        {
            return;
        }
        let mut add_count: i32 = (if ((((*length) as i32) as u32)
            < ((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32))))
        {
            (((*length) as i32) as u32)
        } else {
            ((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32)))
        } as i32);
        {
            let mut __tmp_0 = {
                ((&mut (*this).Partial[((*this).PartialCount) as usize] as *mut c_char)
                    as *mut c_void)
            };
            let mut __tmp_1 = { (add_count as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping((*data), __tmp_0, __tmp_1)
            }
            __tmp_0
        };
        (*data) = ((*data).offset((add_count) as isize) as *const c_void);
        (*this).PartialCount += add_count;
        (*length) -= add_count;
        if (((*this).PartialCount as u32) == (anon_0_SRC_BLOCK_SIZE as u32)) {
            (unsafe {
                let _source: *const c_void = ((&mut (*this).Partial[(0) as usize]
                    as *mut c_char)
                    as *const c_void);
                let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                SHAEngine::Process_Block((this).cast_const(), _source, _acc)
            });
            (*this).Length += (anon_0_SRC_BLOCK_SIZE as i32);
            (*this).PartialCount = 0;
        }
    }
pub unsafe fn Hash(this: *mut Self, mut data: *const c_void, mut length: i32) {
        (*this).IsCached = false;
        (unsafe { SHAEngine::Process_Partial(this, &mut data, &mut length) });
        if ((length) == (0)) {
            return;
        }
        let mut blocks: i32 =
            (((length as u32).wrapping_div((anon_0_SRC_BLOCK_SIZE as u32))) as i32);
        let mut source: *const i32 = (data as *const i32);
        {
            let mut bcount: i32 = 0;
            'loop_: while ((bcount) < (blocks)) {
                'for_body: {
                    (unsafe {
                        let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                        SHAEngine::Process_Block(
                            (this).cast_const(),
                            (source as *const c_void),
                            _acc,
                        )
                    });
                    (*this).Length += (anon_0_SRC_BLOCK_SIZE as i32);
                    source = (source).wrapping_add(
                        ((anon_0_SRC_BLOCK_SIZE as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))
                            as usize) as usize,
                    );
                    length -= (anon_0_SRC_BLOCK_SIZE as i32);
                }
                bcount.postfix_inc();
            }
        }
        data = (source as *const c_void);
        (unsafe { SHAEngine::Process_Partial(this, &mut data, &mut length) });
    }
pub unsafe fn Result(this: *mut Self, mut result: *mut c_void) -> i32 {
        if (*this).IsCached {
            {
                let mut __tmp_2 = {
                    ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const c_void)
                };
                if ::std::mem::size_of::<SHAEngine_SHADigest>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_2,
                        result,
                        ::std::mem::size_of::<SHAEngine_SHADigest>(),
                    )
                }
                result
            };
        }
        let mut length: i32 = (((*this).Length) + ((*this).PartialCount));
        let mut partialcount: i32 = (*this).PartialCount;
        let mut partial: [c_char; 64] = [(0 as c_char); 64];
        {
            let mut __tmp_3 = { (partial.as_mut_ptr() as *mut c_void) };
            let mut __tmp_4 = { ((*this).Partial.as_ptr() as *const c_void) };
            if ::std::mem::size_of::<[c_char; 64]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_4,
                    __tmp_3,
                    ::std::mem::size_of::<[c_char; 64]>(),
                )
            }
            __tmp_3
        };
        partial[(partialcount) as usize] = (-128 as c_char);
        let mut acc: SHAEngine_SHADigest = (*this).Acc;
        if (((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) < (9_u32)) {
            if ((((partialcount) + (1)) as u32) < (anon_0_SRC_BLOCK_SIZE as u32)) {
                {
                    let mut __tmp_5 = {
                        ((&mut partial[((partialcount) + (1)) as usize] as *mut c_char)
                            as *mut c_void)
                    };
                    let mut byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..(((anon_0_SRC_BLOCK_SIZE as u32)
                        .wrapping_sub((((partialcount) + (1)) as u32)))
                        as usize)
                    {
                        *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
                    }
                    __tmp_5
                };
            }
            (unsafe {
                SHAEngine::Process_Block(
                    this,
                    ((&mut partial[(0) as usize] as *mut c_char) as *const c_void),
                    &mut acc,
                )
            });
            partialcount = 0;
        } else {
            partialcount.postfix_inc();
        }
        {
            let mut __tmp_6 = {
                ((&mut partial[(partialcount) as usize] as *mut c_char)
                    as *mut c_void)
            };
            let mut byte_0 = __tmp_6 as *mut u8;
            for offset in
                0..(((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_6
        };
        (*((&mut partial[((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub(4_u32)) as usize]
            as *mut c_char) as *mut i32)) =
            (((((((((length) * (8)) >> (24)) as i64) & (255_i64))
                | (((((length) * (8)) >> (8)) as i64) & (65280_i64)))
                | (((((length) * (8)) << (8)) as i64) & (16711680_i64)))
                | (((((length) * (8)) << (24)) as i64) & (4278190080_i64))) as i32);
        (unsafe {
            SHAEngine::Process_Block(
                this,
                ((&mut partial[(0) as usize] as *mut c_char) as *const c_void),
                &mut acc,
            )
        });
        {
            let mut __tmp_7 = {
                (((&(*this).FinalResult as *const SHAEngine_SHADigest) as *mut c_char)
                    as *mut c_void)
            };
            let mut __tmp_8 = { ((&mut acc as *mut SHAEngine_SHADigest) as *const c_void) };
            if ::std::mem::size_of::<SHAEngine_SHADigest>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_8,
                    __tmp_7,
                    ::std::mem::size_of::<SHAEngine_SHADigest>(),
                )
            }
            __tmp_7
        };
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<SHAEngine_SHADigest>() as usize)
                    .wrapping_div((::std::mem::size_of::<i32>() as usize))))
            {
                'for_body: {
                    (*this).FinalResult.Long[(index) as usize] = byte_swap_32((*this).FinalResult.Long[(index) as usize]);
                }
                index.postfix_inc();
            }
        }
        (*(&raw const (*this).IsCached).cast_mut()) = true;
        {
            let mut __tmp_9 =
                { ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const c_void) };
            if ::std::mem::size_of::<SHAEngine_SHADigest>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_9,
                    result,
                    ::std::mem::size_of::<SHAEngine_SHADigest>(),
                )
            }
            result
        };
        return ((::std::mem::size_of::<SHAEngine_SHADigest>()) as i32);
    }
unsafe fn Process_Block(
        this: *const Self,
        mut source: *const c_void,
        acc: *mut SHAEngine_SHADigest,
    ) {
        let mut block: [u32; 80] = [0_u32; 80];
        let mut data: *const i32 = (source as *const i32);
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index as usize)
            < ((anon_0_SRC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] = block_word(data as *const u8, index);
            }
            index.postfix_inc();
        }
        index = (((anon_0_SRC_BLOCK_SIZE as usize)
            .wrapping_div((::std::mem::size_of::<i32>() as usize))) as i32);
        'loop_: while ((index as usize)
            < ((anon_0_PROC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] = (unsafe {
                    _rotl_sha(
                        ((((block[((index) - (3)) as usize]) ^ (block[((index) - (8)) as usize]))
                            ^ (block[((index) - (14)) as usize]))
                            ^ (block[((index) - (16)) as usize])),
                        1,
                    )
                });
            }
            index.postfix_inc();
        }
        let mut alt: SHAEngine_SHADigest = (*acc);
        index = 0;
        'loop_: while ((index as usize)
            < ((anon_0_PROC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                let mut temp: i32 = ((((((unsafe { _rotl_sha(alt.Long[(0) as usize], 5) })
                    .wrapping_add(
                        ((unsafe {
                            let _X: i32 = (alt.Long[(1) as usize] as i32);
                            let _Y: i32 = (alt.Long[(2) as usize] as i32);
                            let _Z: i32 = (alt.Long[(3) as usize] as i32);
                            SHAEngine::Do_Function(this, index, _X, _Y, _Z)
                        }) as u32),
                    ))
                .wrapping_add(alt.Long[(4) as usize]))
                .wrapping_add((block[(index) as usize] as u32)))
                .wrapping_add(((unsafe { SHAEngine::Get_Constant(this, index) }) as u32)))
                    as i32);
                alt.Long[(4) as usize] = alt.Long[(3) as usize];
                alt.Long[(3) as usize] = alt.Long[(2) as usize];
                alt.Long[(2) as usize] = (unsafe { _rotl_sha(alt.Long[(1) as usize], 30) });
                alt.Long[(1) as usize] = alt.Long[(0) as usize];
                alt.Long[(0) as usize] = (temp as u32);
            }
            index.postfix_inc();
        }
        (*acc).Long[(0) as usize] =
            ((*acc).Long[(0) as usize]).wrapping_add(alt.Long[(0) as usize]);
        (*acc).Long[(1) as usize] =
            ((*acc).Long[(1) as usize]).wrapping_add(alt.Long[(1) as usize]);
        (*acc).Long[(2) as usize] =
            ((*acc).Long[(2) as usize]).wrapping_add(alt.Long[(2) as usize]);
        (*acc).Long[(3) as usize] =
            ((*acc).Long[(3) as usize]).wrapping_add(alt.Long[(3) as usize]);
        (*acc).Long[(4) as usize] =
            ((*acc).Long[(4) as usize]).wrapping_add(alt.Long[(4) as usize]);
    }
}
impl Default for SHAEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SHAEngine = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]

pub struct SHAPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: PipeKind,

    SHA: SHAEngine,
}
impl Default for SHAPipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SHAPipe = std::mem::zeroed();

                __v
            }
        }
    }
}
impl SHAPipe {
pub unsafe fn Result(this: *mut Self, mut result: *mut c_void) -> i32 {
        return (unsafe { SHAEngine::Result(&raw mut (*this).SHA, result) });
    }
unsafe fn Put(&mut self, mut source: *const c_void, slen: i32) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };

        (unsafe { SHAEngine::Hash(&raw mut self.SHA, source, slen) });
        return (unsafe { Pipe::Put(&mut *chain, source, slen) });
    }

    /// Dispatch tag, installed by the wrapper's `new()`.
    pub unsafe fn set_kind_shim(this: *mut Self) {
        (&raw mut (*this).Kind).write(PipeKind::SHAPipe);
    }}

pub unsafe fn _rotl_sha(mut X: u32, mut n: i32) -> u32 {
    return ((X << (n)) | (X >> (((::std::mem::size_of::<u32>() * 8) as i32 - (n)) as u32)));
}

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
    /// `Buffer(void *, long)`: a borrowed pointer with a size. cpp2rust
    /// numbers the constructors per closure and emitted none here, so the
    /// derived `BufferPipe` constructor had nothing to call.
    pub unsafe fn construct_1(this: *mut Self, buffer: *mut c_void, length: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(length);
        (&raw mut (*this).IsAllocated).write(false);
    }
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
        Buffer::construct_1(&raw mut (*this).BufferPtr, buffer, length);
        (&raw mut (*this).Index).write(0);
    }
unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
unsafe fn Put(&mut self, mut source: *const c_void, slen: i32) -> i32 {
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

/// Which implementation a Pipe segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum PipeKind {
    Pipe = 0,
    SHAPipe = 1,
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
            PipeKind::SHAPipe => SHAPipe::Put_shim(&mut *(p as *mut SHAPipe), source, length),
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
            PipeKind::SHAPipe => SHAPipe::Flush_shim(&mut *(p as *mut SHAPipe)),
            PipeKind::Sink => crate::sink_flush(p),
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need.
// ---------------------------------------------------------------------------

impl Pipe {
    /// `Pipe::Put_To` through the base prefix (`Pipe::Put_To_6`).
    pub unsafe fn put_to_shim(this: *mut Self, pipe: *mut Pipe) {
        Pipe::Put_To_6(this, pipe)
    }
}

impl SHAPipe {
    /// The dispatcher's entries into the derived `Put`/`Flush`.
    pub unsafe fn Put_shim(this: *mut Self, source: *const c_void, length: i32) -> i32 {
        SHAPipe::Put(&mut *this, source, length)
    }

    pub unsafe fn Flush_shim(this: *mut Self) -> i32 {
        // SHAPipe has no Flush of its own (the C++ class defines only Put and
        // Result); the inherited `Pipe::Flush` forwards down the chain.
        Pipe::Flush(&mut *(this as *mut Self).cast::<Pipe>())
    }

    /// The constructor: `SHAPipe(void) {}` initialises its `SHAEngine` member,
    /// whose default constructor is `Init()` (the SHA accumulator). cpp2rust
    /// drops that, and a zeroed accumulator hashes wrong.
    pub unsafe fn construct(this: &mut Self) {
        SHAEngine::Init(&raw mut (*this).SHA);
    }
}
