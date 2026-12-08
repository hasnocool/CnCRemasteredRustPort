extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
}
impl DefaultConstructibleUnsafe for SHAEngine {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCached).write(false);
        (&raw mut (*this).FinalResult).write(<SHAEngine_SHADigest>::default());
        (&raw mut (*this).Acc).write(<SHAEngine_SHADigest>::default());
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).PartialCount).write(0);
        (&raw mut (*this).Partial).write([(0 as libc::c_char); 64]);
        (*this).Acc.Long[(0) as usize] = (anon_0_SA as u32);
        (*this).Acc.Long[(1) as usize] = (anon_0_SB as u32);
        (*this).Acc.Long[(2) as usize] = (anon_0_SC as u32);
        (*this).Acc.Long[(3) as usize] = (anon_0_SD as u32);
        (*this).Acc.Long[(4) as usize] = (anon_0_SE as u32);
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
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MoveAssignableUnsafe)]
pub struct SHAStraw {
    SHA: SHAEngine,
}
impl SHAStraw {}
impl DefaultConstructibleUnsafe for SHAStraw {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SHA);
    }
}
impl Default for SHAStraw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SHAStraw = <SHAStraw>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl SHAStraw {
    pub unsafe fn Result(this: *const Self, mut result: *mut ::libc::c_void) -> i32 {
        return (unsafe { SHAEngine::Result(&raw const (*this).SHA, result) });
    }
}
impl SHAEngine {
    unsafe fn Process_Partial(this: *mut Self, data: *mut *const ::libc::c_void, length: *mut i32) {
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
        if (((*this).PartialCount as u32) == (anon_0_SRC_BLOCK_SIZE as u32)) {
            (unsafe {
                let _source: *const ::libc::c_void = ((&mut (*this).Partial[(0) as usize]
                    as *mut libc::c_char)
                    as *const ::libc::c_void);
                let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                SHAEngine::Process_Block((this).cast_const(), _source, _acc)
            });
            (*this).Length += (anon_0_SRC_BLOCK_SIZE as i32);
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
                            (source as *const ::libc::c_void),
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
        if (((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) < (9_u32)) {
            if ((((partialcount) + (1)) as u32) < (anon_0_SRC_BLOCK_SIZE as u32)) {
                {
                    let mut __tmp_5 = {
                        ((&mut partial[((partialcount) + (1)) as usize] as *mut libc::c_char)
                            as *mut ::libc::c_void)
                    };
                    let byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..(((anon_0_SRC_BLOCK_SIZE as u32)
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
                0..(((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_6
        };
        (*((&mut partial[((anon_0_SRC_BLOCK_SIZE as u32).wrapping_sub(4_u32)) as usize]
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
pub unsafe fn _rotl_1(mut X: i32, mut n: i32) -> i32 {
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
            < ((anon_0_SRC_BLOCK_SIZE as usize)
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
        index = (((anon_0_SRC_BLOCK_SIZE as usize)
            .wrapping_div((::std::mem::size_of::<i32>() as usize))) as i32);
        'loop_: while ((index as usize)
            < ((anon_0_PROC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] = (unsafe {
                    _rotl_1(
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
                let mut temp: i32 = ((((((unsafe { _rotl_2(alt.Long[(0) as usize], 5) })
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
                alt.Long[(2) as usize] = (unsafe { _rotl_2(alt.Long[(1) as usize], 30) });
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
impl CopyAssignableUnsafe for SHAStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("SHAStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Straw for SHAStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (0);
        }
        let counter: i32 = (unsafe { self.Get(source, slen) });
        (unsafe { SHAEngine::Hash(&raw mut self.SHA, (source).cast_const(), counter) });
        return (counter);
    }
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (0);
        }
        let counter: i32 = (unsafe { self.Get(source, slen) });
        (unsafe { SHAEngine::Hash(&raw mut self.SHA, (source).cast_const(), counter) });
        return (counter);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
