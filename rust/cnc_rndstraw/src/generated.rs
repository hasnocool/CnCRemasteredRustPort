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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
        /// Dispatch tag: which implementation actually backs this segment.
    pub Kind: StrawKind,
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
            return (unsafe { straw_dispatch_Get((self.ChainTo), source, slen) });
        }
        return (0);
}
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type anon_0 = u32;
pub const anon_0_SIGNIFICANT_BITS: anon_0 = 15;
pub type anon_1 = u32;
pub const anon_1_MULT_CONSTANT: anon_1 = 1103515245;
pub const anon_1_ADD_CONSTANT: anon_1 = 12345;
pub const anon_1_THROW_AWAY_BITS: anon_1 = 10;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RandomClass {
    pub Seed: u32,
}
impl RandomClass {
pub unsafe fn to_i32(this: *mut Self) -> i32 {
        return (unsafe { RandomClass::operator_call_3(this) });
    }
pub unsafe fn construct(this: *mut Self, mut seed: u32) {
        (&raw mut (*this).Seed).write(seed);
    }
pub unsafe fn operator_call_3(this: *mut Self) -> i32 {
        (*this).Seed = (((*this).Seed).wrapping_mul((anon_1_MULT_CONSTANT as u32)))
            .wrapping_add((anon_1_ADD_CONSTANT as u32));
        return (((((*this).Seed) >> (anon_1_THROW_AWAY_BITS as i32))
            & ((!((!0) << (anon_0_SIGNIFICANT_BITS as i32))) as u32)) as i32);
    }
pub unsafe fn operator_call_4(this: *mut Self, mut minval: i32, mut maxval: i32) -> i32 {
        if ((minval) == (maxval)) {
            return (minval);
        }
        if ((minval) > (maxval)) {
            let mut temp: i32 = minval;
            minval = maxval;
            maxval = temp;
        }
        let mut magnitude: i32 = ((maxval) - (minval));
        let mut highbit: i32 = ((anon_0_SIGNIFICANT_BITS as i32) - (1));
        'loop_: while (((magnitude) & ((1) << (highbit))) == (0)) && ((highbit) > (0)) {
            highbit.postfix_dec();
        }
        let mut mask: i32 = (!((!0_i64) << ((highbit) + (1))) as i32);
        let mut pick: i32 = ((magnitude) + (1));
        'loop_: while ((pick) > (magnitude)) {
            pick = ((unsafe { RandomClass::operator_call_3(this) }) & (mask));
        }
        return ((pick) + (minval));
    }
}
#[repr(C)]

pub struct RandomStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: StrawKind,

    SeedBits: i32,
    Current: i32,
    Random: [RandomClass; 32],
}
pub type anon_2 = u32;
pub const anon_2_SA: anon_2 = 1732584193;
pub const anon_2_SB: anon_2 = 4023233417;
pub const anon_2_SC: anon_2 = 2562383102;
pub const anon_2_SD: anon_2 = 271733878;
pub const anon_2_SE: anon_2 = 3285377520;
pub const anon_2_K1: anon_2 = 1518500249;
pub const anon_2_K2: anon_2 = 1859775393;
pub const anon_2_K3: anon_2 = 2400959708;
pub const anon_2_K4: anon_2 = 3395469782;
pub const anon_2_SRC_BLOCK_SIZE: anon_2 = 64;
pub const anon_2_PROC_BLOCK_SIZE: anon_2 = 320;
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
        (*this).Acc.Long[0] = anon_2_SA;
        (*this).Acc.Long[1] = anon_2_SB;
        (*this).Acc.Long[2] = anon_2_SC;
        (*this).Acc.Long[3] = anon_2_SD;
        (*this).Acc.Long[4] = anon_2_SE;
    }
}

pub unsafe fn Digest_Size() -> i32 {
        return ((::std::mem::size_of::<SHAEngine_SHADigest>()) as i32);
    }
unsafe fn Get_Constant(this: *const Self, mut index: i32) -> i32 {
        if ((index) < (20)) {
            return (anon_2_K1 as i32);
        }
        if ((index) < (40)) {
            return (anon_2_K2 as i32);
        }
        if ((index) < (60)) {
            return (anon_2_K3 as i32);
        }
        return (anon_2_K4 as i32);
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
        if (((*this).PartialCount) == (0)) && (((*length) as u32) >= (anon_2_SRC_BLOCK_SIZE as u32))
        {
            return;
        }
        let mut add_count: i32 = (if ((((*length) as i32) as u32)
            < ((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32))))
        {
            (((*length) as i32) as u32)
        } else {
            ((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32)))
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
        if (((*this).PartialCount as u32) == (anon_2_SRC_BLOCK_SIZE as u32)) {
            (unsafe {
                let _source: *const c_void = ((&mut (*this).Partial[(0) as usize]
                    as *mut c_char)
                    as *const c_void);
                let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                SHAEngine::Process_Block((this).cast_const(), _source, _acc)
            });
            (*this).Length += (anon_2_SRC_BLOCK_SIZE as i32);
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
            (((length as u32).wrapping_div((anon_2_SRC_BLOCK_SIZE as u32))) as i32);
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
                    (*this).Length += (anon_2_SRC_BLOCK_SIZE as i32);
                    source = (source).wrapping_add(
                        ((anon_2_SRC_BLOCK_SIZE as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))
                            as usize) as usize,
                    );
                    length -= (anon_2_SRC_BLOCK_SIZE as i32);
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
        if (((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) < (9_u32)) {
            if ((((partialcount) + (1)) as u32) < (anon_2_SRC_BLOCK_SIZE as u32)) {
                {
                    let mut __tmp_5 = {
                        ((&mut partial[((partialcount) + (1)) as usize] as *mut c_char)
                            as *mut c_void)
                    };
                    let mut byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..(((anon_2_SRC_BLOCK_SIZE as u32)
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
                0..(((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_6
        };
        (*((&mut partial[((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub(4_u32)) as usize]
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
            < ((anon_2_SRC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] = block_word(data as *const u8, index);
            }
            index.postfix_inc();
        }
        index = (((anon_2_SRC_BLOCK_SIZE as usize)
            .wrapping_div((::std::mem::size_of::<i32>() as usize))) as i32);
        'loop_: while ((index as usize)
            < ((anon_2_PROC_BLOCK_SIZE as usize)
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
            < ((anon_2_PROC_BLOCK_SIZE as usize)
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
impl RandomStraw {
pub unsafe fn Reset(this: *mut Self) {
        (*this).SeedBits = 0;
        (*this).Current = 0;
        {
            let mut __tmp_0 = { ((*this).Random.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[RandomClass; 32]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_0
        };
    }
pub unsafe fn Seed_Bits_Needed(this: *const Self) -> i32 {
        let mut total: i32 =
            (((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)) as i32);
        if (((*this).SeedBits) < (total)) {
            return ((total) - ((*this).SeedBits));
        }
        return (0);
    }
pub unsafe fn Seed_Bit(this: *mut Self, mut seed: i32) {
        let mut ptr: *mut c_char = ((&mut (*this).Random[(0) as usize] as *mut RandomClass)
            as *mut RandomClass as *mut c_char)
            .offset(
                (((((*this).SeedBits) / (8)) as usize)
                    .wrapping_rem((::std::mem::size_of::<[RandomClass; 32]>() as usize)))
                    as isize,
            );
        let mut frac: c_char = (((1) << (((*this).SeedBits) & ((8) - (1)))) as c_char);
        if (((seed) & (1)) != 0) {
            (*ptr) = (((*ptr) as i32) ^ (frac as i32)) as c_char;
        }
        (*this).SeedBits.postfix_inc();
        if (((*this).SeedBits as usize)
            == ((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)))
        {
            (unsafe { RandomStraw::Scramble_Seed(this) });
        }
    }
pub unsafe fn Seed_Byte(this: *mut Self, mut seed: c_char) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (8)) {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, (seed as i32)) });
                    seed = ((seed as i32) >> 1) as c_char;
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Seed_Short(this: *mut Self, mut seed: i16) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<i16>() as usize).wrapping_mul(8_usize)))
            {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, (seed as i32)) });
                    seed = ((seed as i32) >> 1) as i16;
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Seed_Long(this: *mut Self, mut seed: i32) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<i32>() as usize).wrapping_mul(8_usize)))
            {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, seed) });
                    seed >>= 1;
                }
                index.postfix_inc();
            }
        }
    }
unsafe fn Scramble_Seed(this: *mut Self) {
        let mut sha: SHAEngine = std::mem::zeroed();
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize) < (::std::mem::size_of::<[RandomClass; 32]>())) {
                'for_body: {
                    let mut digest: [c_char; 20] = [(0 as c_char); 20];
                    (unsafe {
                        let _data: *const c_void = ((&mut (*this).Random[(0) as usize]
                            as *mut RandomClass)
                            as *const c_void);
                        let _length: i32 = (::std::mem::size_of::<[RandomClass; 32]>() as i32);
                        SHAEngine::Hash(&raw mut sha, _data, _length)
                    });
                    (unsafe {
                        SHAEngine::Result(
                            &raw mut sha,
                            (digest.as_mut_ptr() as *mut c_void),
                        )
                    });
                    let mut tocopy: i32 = (if ((::std::mem::size_of::<[c_char; 20]>())
                        < ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize))))
                    {
                        ::std::mem::size_of::<[c_char; 20]>()
                    } else {
                        ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize)))
                    } as i32);
                    {
                        let mut __tmp_1 = {
                            (((&mut (*this).Random[(0) as usize] as *mut RandomClass)
                                as *mut RandomClass
                                as *mut c_char)
                                .offset((index) as isize)
                                as *mut c_void)
                        };
                        let mut __tmp_2 = { (digest.as_mut_ptr() as *const c_void) };
                        let mut __tmp_3 = { (tocopy as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                        }
                        __tmp_1
                    };
                }
                index.postfix_inc();
            }
        }
    }
unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        let chain: *mut Straw = unsafe { std::ptr::from_mut(self).cast::<Straw>() };

        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { Straw::Get(&mut *chain, source, slen) });
        }
        let mut total: i32 = 0;
        'loop_: while ((slen) > (0)) {
            (*(source as *mut c_char)) = ((unsafe {
                RandomClass::to_i32(&raw mut self.Random[(self.Current.postfix_inc()) as usize])
            }) as c_char);
            self.Current = (((self.Current as usize).wrapping_rem(
                (((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<RandomClass>() as usize)))
                    as usize),
            )) as i32);
            source = ((source as *mut c_char)
                .offset((::std::mem::size_of::<c_char>()) as isize)
                as *mut c_void);
            slen.postfix_dec();
            total.postfix_inc();
        }
        return (total);
    }

    /// Dispatch tag, installed by the wrapper's `new()`.
    pub unsafe fn set_kind_shim(this: *mut Self) {
        (&raw mut (*this).Kind).write(StrawKind::RandomStraw);
    }}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

pub unsafe fn _rotl_sha(mut X: u32, mut n: i32) -> u32 {
    return ((X << (n)) | (X >> (((::std::mem::size_of::<u32>() * 8) as i32 - (n)) as u32)));
}

/// Which implementation a Straw segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum StrawKind {
    Straw = 0,
    RandomStraw = 1,
}
impl Default for StrawKind {
    fn default() -> Self {
        StrawKind::Straw
    }
}

/// Virtual dispatch for `Straw::Get` through the chain.
/// Generated -- do not edit by hand.
#[allow(unused_variables)]
pub unsafe fn straw_dispatch_Get(p: *mut Straw, source: *mut c_void, length: i32) -> i32 {
    unsafe {
        match (*p).Kind {
            StrawKind::Straw => Straw::Get(&mut *(p as *mut Straw), source, length),
            StrawKind::RandomStraw => RandomStraw::Get_shim(&mut *(p as *mut RandomStraw), source, length),
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need. The generated
// `Get` is private to this module, so the shims live here where the visibility
// reaches; `RandomStraw` owns no heap, so there is no destructor to restore.
// ---------------------------------------------------------------------------

impl Straw {
    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_4`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_4(this, next)
    }
}

impl RandomStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, length: i32) -> i32 {
        RandomStraw::Get(this, source, length)
    }

    /// A view of the shuffled seed buffer, for the wrapper's `seed_buffer`.
    pub unsafe fn Random_access(this: &Self) -> *const u8 {
        (&raw const (*this).Random[0]) as *const RandomClass as *const u8
    }
}
