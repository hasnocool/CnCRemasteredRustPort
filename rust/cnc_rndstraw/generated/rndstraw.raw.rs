extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
    pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(i32, to_i32, mut_ptr)]
pub struct RandomClass {
    pub Seed: u32,
}
impl RandomClass {
    pub unsafe fn to_i32(this: *mut Self) -> i32 {
        return (unsafe { RandomClass::operator_call_3(this) });
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct RandomStraw {
    SeedBits: i32,
    Current: i32,
    Random: [RandomClass; 32],
}
impl RandomStraw {}
impl DefaultConstructibleUnsafe for RandomStraw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SeedBits).write(0);
        (&raw mut (*this).Current).write(0);
        (&raw mut (*this).Random).write(std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: RandomClass = <RandomClass>::zero_init();
            RandomClass::construct(&raw mut __v, 0_u32);
            __v
        }));
        (unsafe { RandomStraw::Reset(this) });
    }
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
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SHAEngine {
    IsCached: bool,
    FinalResult: SHAEngine_SHADigest,
    Acc: SHAEngine_SHADigest,
    Length: i32,
    PartialCount: i32,
    Partial: [libc::c_char; 64],
}
impl SHAEngine {
    pub unsafe fn Init(this: *mut Self) {
        {
            let __p: *mut SHAEngine = Box::leak(Box::new(<SHAEngine>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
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
}
impl DefaultConstructibleUnsafe for SHAEngine {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCached).write(false);
        (&raw mut (*this).FinalResult).write(<SHAEngine_SHADigest>::default());
        (&raw mut (*this).Acc).write(<SHAEngine_SHADigest>::default());
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).PartialCount).write(0);
        (&raw mut (*this).Partial).write([(0 as libc::c_char); 64]);
        (*this).Acc.Long[(0) as usize] = (anon_2_SA as u32);
        (*this).Acc.Long[(1) as usize] = (anon_2_SB as u32);
        (*this).Acc.Long[(2) as usize] = (anon_2_SC as u32);
        (*this).Acc.Long[(3) as usize] = (anon_2_SD as u32);
        (*this).Acc.Long[(4) as usize] = (anon_2_SE as u32);
    }
}
impl Default for SHAEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SHAEngine = <SHAEngine>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl DestructibleUnsafe for RandomStraw {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { RandomStraw::Reset(this) });
    }
}
impl RandomStraw {
    pub unsafe fn Reset(this: *mut Self) {
        (*this).SeedBits = 0;
        (*this).Current = 0;
        {
            let mut __tmp_0 = { ((*this).Random.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[RandomClass; 32]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Bits_Needed(this: *const Self) -> i32 {
        let total: i32 =
            (((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)) as i32);
        if (((*this).SeedBits) < (total)) {
            return ((total) - ((*this).SeedBits));
        }
        return (0);
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Bit(this: *mut Self, mut seed: i32) {
        let mut ptr: *mut libc::c_char = ((&mut (*this).Random[(0) as usize] as *mut RandomClass)
            as *mut RandomClass as *mut libc::c_char)
            .offset(
                (((((*this).SeedBits) / (8)) as usize)
                    .wrapping_rem((::std::mem::size_of::<[RandomClass; 32]>() as usize)))
                    as isize,
            );
        let mut frac: libc::c_char = (((1) << (((*this).SeedBits) & ((8) - (1)))) as libc::c_char);
        if (((seed) & (1)) != 0) {
            (*ptr) = (((*ptr) as i32) ^ (frac as i32)) as libc::c_char;
        }
        (*this).SeedBits.postfix_inc();
        if (((*this).SeedBits as usize)
            == ((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)))
        {
            (unsafe { RandomStraw::Scramble_Seed(this) });
        }
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Byte(this: *mut Self, mut seed: libc::c_char) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (8)) {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, (seed as i32)) });
                    seed = ((seed as i32) >> 1) as libc::c_char;
                }
                index.postfix_inc();
            }
        }
    }
}
impl RandomStraw {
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
}
impl RandomStraw {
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
}
impl RandomStraw {
    unsafe fn Scramble_Seed(this: *mut Self) {
        object_unsafe!(sha, SHAEngine);
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize) < (::std::mem::size_of::<[RandomClass; 32]>())) {
                'for_body: {
                    let mut digest: [libc::c_char; 20] = [(0 as libc::c_char); 20];
                    (unsafe {
                        let _data: *const ::libc::c_void = ((&mut (*this).Random[(0) as usize]
                            as *mut RandomClass)
                            as *const ::libc::c_void);
                        let _length: i32 = (::std::mem::size_of::<[RandomClass; 32]>() as i32);
                        SHAEngine::Hash(&raw mut sha, _data, _length)
                    });
                    (unsafe {
                        SHAEngine::Result(
                            &raw const sha,
                            (digest.as_mut_ptr() as *mut ::libc::c_void),
                        )
                    });
                    let mut tocopy: i32 = (if ((::std::mem::size_of::<[libc::c_char; 20]>())
                        < ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize))))
                    {
                        ::std::mem::size_of::<[libc::c_char; 20]>()
                    } else {
                        ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize)))
                    } as i32);
                    {
                        let mut __tmp_1 = {
                            (((&mut (*this).Random[(0) as usize] as *mut RandomClass)
                                as *mut RandomClass
                                as *mut libc::c_char)
                                .offset((index) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_2 = { (digest.as_mut_ptr() as *const ::libc::c_void) };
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
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl RandomClass {
    pub unsafe fn construct(this: *mut Self, mut seed: u32) {
        (&raw mut (*this).Seed).write(seed);
    }
}
impl RandomClass {}
impl RandomClass {
    pub unsafe fn operator_call_3(this: *mut Self) -> i32 {
        (*this).Seed = (((*this).Seed).wrapping_mul((anon_1_MULT_CONSTANT as u32)))
            .wrapping_add((anon_1_ADD_CONSTANT as u32));
        return (((((*this).Seed) >> (anon_1_THROW_AWAY_BITS as i32))
            & ((!((!0) << (anon_0_SIGNIFICANT_BITS as i32))) as u32)) as i32);
    }
}
impl RandomClass {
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
impl SHAEngine {
    unsafe fn Process_Partial(this: *mut Self, data: *mut *const ::libc::c_void, length: *mut i32) {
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
                ((&mut (*this).Partial[((*this).PartialCount) as usize] as *mut libc::c_char)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_1 = { (add_count as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping((*data), __tmp_0, __tmp_1)
            }
            __tmp_0
        };
        (*data) = ((*data).offset((add_count) as isize) as *const ::libc::c_void);
        (*this).PartialCount += add_count;
        (*length) -= add_count;
        if (((*this).PartialCount as u32) == (anon_2_SRC_BLOCK_SIZE as u32)) {
            (unsafe {
                let _source: *const ::libc::c_void = ((&mut (*this).Partial[(0) as usize]
                    as *mut libc::c_char)
                    as *const ::libc::c_void);
                let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                SHAEngine::Process_Block((this).cast_const(), _source, _acc)
            });
            (*this).Length += (anon_2_SRC_BLOCK_SIZE as i32);
            (*this).PartialCount = 0;
        }
    }
}
impl SHAEngine {
    pub unsafe fn Hash(this: *mut Self, mut data: *const ::libc::c_void, mut length: i32) {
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
                            (source as *const ::libc::c_void),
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
        data = (source as *const ::libc::c_void);
        (unsafe { SHAEngine::Process_Partial(this, &mut data, &mut length) });
    }
}
impl SHAEngine {
    pub unsafe fn Result(this: *const Self, mut result: *mut ::libc::c_void) -> i32 {
        if (*this).IsCached {
            {
                let mut __tmp_2 = {
                    ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const ::libc::c_void)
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
        let mut partial: [libc::c_char; 64] = [(0 as libc::c_char); 64];
        {
            let mut __tmp_3 = { (partial.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_4 = { ((*this).Partial.as_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[libc::c_char; 64]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_4,
                    __tmp_3,
                    ::std::mem::size_of::<[libc::c_char; 64]>(),
                )
            }
            __tmp_3
        };
        partial[(partialcount) as usize] = (-128 as libc::c_char);
        let mut acc: SHAEngine_SHADigest = (*this).Acc;
        if (((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) < (9_u32)) {
            if ((((partialcount) + (1)) as u32) < (anon_2_SRC_BLOCK_SIZE as u32)) {
                {
                    let mut __tmp_5 = {
                        ((&mut partial[((partialcount) + (1)) as usize] as *mut libc::c_char)
                            as *mut ::libc::c_void)
                    };
                    let byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..(((anon_2_SRC_BLOCK_SIZE as u32)
                        .wrapping_sub((((partialcount) + (1)) as u32)))
                        as usize)
                    {
                        *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
                    }
                    __tmp_5
                };
            }
            (unsafe {
                SHAEngine::Process_Block(
                    this,
                    ((&mut partial[(0) as usize] as *mut libc::c_char) as *const ::libc::c_void),
                    &mut acc,
                )
            });
            partialcount = 0;
        } else {
            partialcount.postfix_inc();
        }
        {
            let mut __tmp_6 = {
                ((&mut partial[(partialcount) as usize] as *mut libc::c_char)
                    as *mut ::libc::c_void)
            };
            let byte_0 = __tmp_6 as *mut u8;
            for offset in
                0..(((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_6
        };
        (*((&mut partial[((anon_2_SRC_BLOCK_SIZE as u32).wrapping_sub(4_u32)) as usize]
            as *mut libc::c_char) as *mut i32)) =
            (((((((((length) * (8)) >> (24)) as i64) & (255_i64))
                | (((((length) * (8)) >> (8)) as i64) & (65280_i64)))
                | (((((length) * (8)) << (8)) as i64) & (16711680_i64)))
                | (((((length) * (8)) << (24)) as i64) & (4278190080_i64))) as i32);
        (unsafe {
            SHAEngine::Process_Block(
                this,
                ((&mut partial[(0) as usize] as *mut libc::c_char) as *const ::libc::c_void),
                &mut acc,
            )
        });
        {
            let mut __tmp_7 = {
                (((&(*this).FinalResult as *const SHAEngine_SHADigest) as *mut libc::c_char)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_8 = { ((&mut acc as *mut SHAEngine_SHADigest) as *const ::libc::c_void) };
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
                    (*this).FinalResult.Long[(index) as usize] =
                        (((((((((*this).FinalResult.Long[(index) as usize]) >> (24)) as i64)
                            & (255_i64))
                            | (((((*this).FinalResult.Long[(index) as usize]) >> (8)) as i64)
                                & (65280_i64)))
                            | (((((*this).FinalResult.Long[(index) as usize]) << (8)) as i64)
                                & (16711680_i64)))
                            | (((((*this).FinalResult.Long[(index) as usize]) << (24)) as i64)
                                & (4278190080_i64))) as i32);
                }
                index.postfix_inc();
            }
        }
        (*(&raw const (*this).IsCached).cast_mut()) = true;
        {
            let mut __tmp_9 =
                { ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const ::libc::c_void) };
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
}
pub unsafe fn _rotl_3(mut X: i32, mut n: i32) -> i32 {
    return (((((X) << (n)) as u32)
        | ((X as u32)
            >> ((((::std::mem::size_of::<i32>() as usize).wrapping_mul(8_usize)) as usize)
                .wrapping_sub((n as usize))))) as i32);
}
impl SHAEngine {
    unsafe fn Process_Block(
        this: *const Self,
        mut source: *const ::libc::c_void,
        acc: *mut SHAEngine_SHADigest,
    ) {
        let mut block: [i32; 80] = [0_i32; 80];
        let mut data: *const i32 = (source as *const i32);
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index as usize)
            < ((anon_2_SRC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] =
                    ((((((((*data.offset((index) as isize)) >> (24)) as i64) & (255_i64))
                        | ((((*data.offset((index) as isize)) >> (8)) as i64) & (65280_i64)))
                        | ((((*data.offset((index) as isize)) << (8)) as i64) & (16711680_i64)))
                        | ((((*data.offset((index) as isize)) << (24)) as i64) & (4278190080_i64)))
                        as i32);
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
                    _rotl_3(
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
                let mut temp: i32 = ((((((unsafe { _rotl_4(alt.Long[(0) as usize], 5) })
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
                alt.Long[(2) as usize] = (unsafe { _rotl_4(alt.Long[(1) as usize], 30) });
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
impl DestructibleUnsafe for Straw {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Straw = (*this).ChainTo;
                (*(*this).ChainFrom).Get_From_3(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Straw {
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
}
impl Straw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}
impl CopyAssignableUnsafe for RandomStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("RandomStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Straw for RandomStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Get(source, slen) });
        }
        let total: i32 = 0;
        'loop_: while ((slen) > (0)) {
            (*(source as *mut libc::c_char)) = ((unsafe {
                RandomClass::to_i32(&raw mut self.Random[(self.Current.postfix_inc()) as usize])
            }) as libc::c_char);
            self.Current = (((self.Current as usize).wrapping_rem(
                (((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<RandomClass>() as usize)))
                    as usize),
            )) as i32);
            source = ((source as *mut libc::c_char)
                .offset((::std::mem::size_of::<libc::c_char>()) as isize)
                as *mut ::libc::c_void);
            slen.postfix_dec();
            total.postfix_inc();
        }
        return (total);
    }
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Get(source, slen) });
        }
        let total: i32 = 0;
        'loop_: while ((slen) > (0)) {
            (*(source as *mut libc::c_char)) = ((unsafe {
                RandomClass::to_i32(&raw mut self.Random[(self.Current.postfix_inc()) as usize])
            }) as libc::c_char);
            self.Current = (((self.Current as usize).wrapping_rem(
                (((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<RandomClass>() as usize)))
                    as usize),
            )) as i32);
            source = ((source as *mut libc::c_char)
                .offset((::std::mem::size_of::<libc::c_char>()) as isize)
                as *mut ::libc::c_void);
            slen.postfix_dec();
            total.postfix_inc();
        }
        return (total);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
