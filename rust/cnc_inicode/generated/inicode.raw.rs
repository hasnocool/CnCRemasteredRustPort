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
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct BigInt {
    pub Limb: [u64; 4],
}
impl BigInt {
    pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).Limb).write([0_u64; 4]);
        (*this).Limb[(0) as usize] = (v as u64);
        (*this).Limb[(1) as usize] = {
            (*this).Limb[(2) as usize] = {
                (*this).Limb[(3) as usize] = 0_u64;
                (*this).Limb[(3) as usize]
            };
            (*this).Limb[(2) as usize]
        };
    }
}
impl DefaultConstructibleUnsafe for BigInt {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Limb).write([0_u64; 4]);
        (*this).Limb[(0) as usize] = {
            (*this).Limb[(1) as usize] = {
                (*this).Limb[(2) as usize] = {
                    (*this).Limb[(3) as usize] = 0_u64;
                    (*this).Limb[(3) as usize]
                };
                (*this).Limb[(2) as usize]
            };
            (*this).Limb[(1) as usize]
        };
    }
}
impl Default for BigInt {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BigInt = <BigInt>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SHAEngine {
    pub HashValue: u64,
}
impl DefaultConstructibleUnsafe for SHAEngine {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).HashValue).write(5381_u64);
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct WWMessageBoxClass {}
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
)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct CCFileClass {
    pub FileName: [libc::c_char; 256],
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*this).FileName[(0) as usize] = ('\0' as libc::c_char);
        if !(filename).is_null() {
            (unsafe {
                libc::snprintf(
                    (*this).FileName.as_mut_ptr() as *mut libc::c_char,
                    ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (filename),
                )
            });
        }
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe { <CCFileClass>::zero_init() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub IntroMovie: [libc::c_char; 32],
    pub BriefMovie: [libc::c_char; 32],
    pub WinMovie: [libc::c_char; 32],
    pub LoseMovie: [libc::c_char; 32],
    pub ActionMovie: [libc::c_char; 32],
    pub BriefingText: [libc::c_char; 1024],
    pub TransitTheme: i32,
    pub PlayerHouse: i32,
    pub CarryOverPercent: i32,
    pub CarryOverMoney: i32,
    pub CarryOverCap: i32,
    pub Percent: i32,
    pub IsToCarryOver: i32,
    pub IsToInherit: i32,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IntroMovie).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).BriefMovie).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).WinMovie).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).LoseMovie).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).ActionMovie).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).BriefingText).write([(0 as libc::c_char); 1024]);
        (&raw mut (*this).TransitTheme).write(0_i32);
        (&raw mut (*this).PlayerHouse).write(0_i32);
        (&raw mut (*this).CarryOverPercent).write(0_i32);
        (&raw mut (*this).CarryOverMoney).write(0_i32);
        (&raw mut (*this).CarryOverCap).write(0_i32);
        (&raw mut (*this).Percent).write(0_i32);
        (&raw mut (*this).IsToCarryOver).write(0_i32);
        (&raw mut (*this).IsToInherit).write(0_i32);
        {
            let mut __tmp_0 = { (this as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<ScenarioClass>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct HouseTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_5 {
    pub InitialCredits: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub IsHuman: bool,
    pub Credits: i32,
    pub Control: anon_5,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Control).write(<anon_5>::default());
        (*this).Control.InitialCredits = 0;
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TeamTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TriggerClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TerrainClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct UnitClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct VesselClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SmudgeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MapClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BaseClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct InicodeStubRecord {
    pub GetStringCalls: i32,
    pub GetIntCalls: i32,
    pub MessageBoxCalls: i32,
    pub LastMsg1: i32,
    pub LastMsg2: i32,
    pub ReadINICalls: [i32; 13],
    pub CallBackCalls: i32,
    pub AssignHousesCalls: i32,
    pub CRCCalls: i32,
    pub FileReadCalls: i32,
    pub FileWriteCalls: i32,
    pub FileOpenCalls: i32,
    pub FileCloseCalls: i32,
    pub FileCacheCalls: i32,
    pub SetNameCalls: i32,
    pub LastFileName: [libc::c_char; 256],
    pub FileContent: [libc::c_char; 8192],
    pub FileContentLen: i32,
    pub Written: [u8; 8192],
    pub WrittenLen: i32,
    pub BinLengthFail: i32,
    pub MapBinaryCalls: i32,
    pub MapBinaryResult: i32,
    pub AllocCalls: i32,
    pub ThemeValue: i32,
    pub ThemeCalls: i32,
    pub LastThemeNameHash: i64,
    pub HouseValue: i32,
    pub HouseFromNameCalls: i32,
    pub LastHouseNameHash: i64,
    pub IniVersion: u32,
    pub PlayerHouseIdx: i32,
    pub ErrorExitCalls: i32,
    pub LastErrorHash: i64,
}
impl Default for InicodeStubRecord {
    fn default() -> Self {
        unsafe {
            InicodeStubRecord {
                GetStringCalls: 0_i32,
                GetIntCalls: 0_i32,
                MessageBoxCalls: 0_i32,
                LastMsg1: 0_i32,
                LastMsg2: 0_i32,
                ReadINICalls: [0_i32; 13],
                CallBackCalls: 0_i32,
                AssignHousesCalls: 0_i32,
                CRCCalls: 0_i32,
                FileReadCalls: 0_i32,
                FileWriteCalls: 0_i32,
                FileOpenCalls: 0_i32,
                FileCloseCalls: 0_i32,
                FileCacheCalls: 0_i32,
                SetNameCalls: 0_i32,
                LastFileName: [(0 as libc::c_char); 256],
                FileContent: [(0 as libc::c_char); 8192],
                FileContentLen: 0_i32,
                Written: [0_u8; 8192],
                WrittenLen: 0_i32,
                BinLengthFail: 0_i32,
                MapBinaryCalls: 0_i32,
                MapBinaryResult: 0_i32,
                AllocCalls: 0_i32,
                ThemeValue: 0_i32,
                ThemeCalls: 0_i32,
                LastThemeNameHash: 0_i64,
                HouseValue: 0_i32,
                HouseFromNameCalls: 0_i32,
                LastHouseNameHash: 0_i64,
                IniVersion: 0_u32,
                PlayerHouseIdx: 0_i32,
                ErrorExitCalls: 0_i32,
                LastErrorHash: 0_i64,
            }
        }
    }
}
pub static mut record_9: std::cell::LazyCell<InicodeStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <InicodeStubRecord>::default() });
pub static mut messageBox_10: std::cell::LazyCell<WWMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <WWMessageBoxClass>::default() });
pub static mut HouseTable_11: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut _staging_buffer_0: std::cell::LazyCell<[libc::c_char; 32000]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32000] });
pub static mut ScenarioCRC_1: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Scen_2: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Theme_3: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut Session_4: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionClass = <SessionClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut PlayerPtr_6: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_7: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut Base_8: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { <BaseClass>::default() });
pub unsafe fn hash_cstr_12(mut s: *const libc::c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}
impl BigInt {
    pub unsafe fn DERDecode(this: *mut Self, mut data: *mut u8) {
        (*this).Limb[(0) as usize] = {
            (*this).Limb[(1) as usize] = {
                (*this).Limb[(2) as usize] = {
                    (*this).Limb[(3) as usize] = 0_u64;
                    (*this).Limb[(3) as usize]
                };
                (*this).Limb[(2) as usize]
            };
            (*this).Limb[(1) as usize]
        };
        if !(!(data).is_null()) {
            return;
        }
        let mut n: u32 = ((*data.offset((0) as isize)) as u32);
        if ((n) > (8_u32)) {
            n = 8_u32;
        }
        {
            let mut i: u32 = 0_u32;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*this).Limb[(0) as usize] |=
                        (((*data.offset(((1_u32).wrapping_add(i)) as isize)) as u64)
                            << ((8_u32).wrapping_mul(i)));
                }
                i.postfix_inc();
            }
        }
    }
}
impl BigInt {
    pub unsafe fn Decode_ASCII(this: *mut Self, mut text: *const libc::c_char) -> BigInt {
        object_unsafe!(r, BigInt);
        if !(text).is_null() {
            {
                let mut p: *const libc::c_char = text;
                'loop_: while (((*p) as i32) >= (('0' as libc::c_char) as i32))
                    && (((*p) as i32) <= (('9' as libc::c_char) as i32))
                {
                    'for_body: {
                        r.Limb[(0) as usize] = ((r.Limb[(0) as usize]).wrapping_mul(10_u64))
                            .wrapping_add(
                                ((((*p) as i32) - (('0' as libc::c_char) as i32)) as u64),
                            );
                    }
                    p.postfix_inc();
                }
            }
        }
        return r;
    }
}
impl BigInt {
    pub unsafe fn exp_b_mod_c(this: *mut Self, exp: *const BigInt, mod_: *const BigInt) -> BigInt {
        object_unsafe!(r, BigInt);
        let mut m: u64 = (*mod_).Limb[(0) as usize];
        if ((m) == (0_u64)) {
            return r;
        }
        let mut base: u64 = ((*this).Limb[(0) as usize]).wrapping_rem(m);
        let mut e: u64 = (*exp).Limb[(0) as usize];
        let mut acc: u64 = (1_u64).wrapping_rem(m);
        'loop_: while (e != 0) {
            if (((e) & (1_u64)) != 0) {
                acc = ((((acc as u128).wrapping_mul((base as u128))).wrapping_rem((m as u128)))
                    as u64);
            }
            base =
                ((((base as u128).wrapping_mul((base as u128))).wrapping_rem((m as u128))) as u64);
            e >>= 1;
        }
        r.Limb[(0) as usize] = acc;
        return r;
    }
}
impl SHAEngine {
    pub unsafe fn Hash(this: *mut Self, mut data: *const ::libc::c_void, mut length: i32) {
        let mut p: *const u8 = (data as *const u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (length)) {
                'for_body: {
                    (*this).HashValue = (((*this).HashValue).wrapping_mul(33_u64))
                        .wrapping_add(((*p.offset((i) as isize)) as u64));
                }
                i.postfix_inc();
            }
        }
    }
}
impl SHAEngine {
    pub unsafe fn Result(this: *const Self, mut result: *mut ::libc::c_void) -> i32 {
        let mut out: *mut u8 = (result as *mut u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    (*out.offset((i) as isize)) = (((((*this).HashValue) >> ((8) * ((i) & (3))))
                        .wrapping_add((((i) * (7)) as u64)))
                        as u8);
                }
                i.postfix_inc();
            }
        }
        return 20;
    }
}
pub unsafe fn ci_equal_13(
    mut a: *const libc::c_char,
    mut b: *const libc::c_char,
    mut n: i32,
) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                if ((unsafe { tolower_14((((*a.offset((i) as isize)) as u8) as i32)) })
                    != (unsafe { tolower_14((((*b.offset((i) as isize)) as u8) as i32)) }))
                {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub unsafe fn ini_find_value_15(
    mut ini: *const libc::c_char,
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut value_out: *mut libc::c_char,
    mut size: u32,
) -> bool {
    if ((!(!(ini).is_null())) || (!(!(section).is_null()))) || (!(!(key).is_null())) {
        return false;
    }
    let mut seclen: i32 = ((libc::strlen(section)) as i32);
    let mut p: *const libc::c_char = ini;
    let mut in_section: bool = false;
    'loop_: while ((*p) != 0) {
        let mut eol: *const libc::c_char =
            (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
        let mut linelen: i32 = if !(eol).is_null() {
            ((((eol as usize - p as usize) / ::std::mem::size_of::<libc::c_char>()) as i64) as i32)
        } else {
            ((libc::strlen(p)) as i32)
        };
        'loop_: while ((linelen) > (0))
            && (((((*p.offset(((linelen) - (1)) as isize)) as i32)
                == (('\r' as libc::c_char) as i32))
                || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                    == ((' ' as libc::c_char) as i32)))
                || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                    == (('\t' as libc::c_char) as i32)))
        {
            linelen.postfix_dec();
        }
        let mut s: *const libc::c_char = p;
        'loop_: while ((s) < (p.offset((linelen) as isize)))
            && ((((*s) as i32) == ((' ' as libc::c_char) as i32))
                || (((*s) as i32) == (('\t' as libc::c_char) as i32)))
        {
            s.postfix_inc();
        }
        let mut slen: i32 = ((((p.offset((linelen) as isize) as usize - s as usize)
            / ::std::mem::size_of::<libc::c_char>()) as i64) as i32);
        if ((slen) > (0)) && (((*s) as i32) == (('[' as libc::c_char) as i32)) {
            in_section = (((slen) > ((seclen) + (1)))
                && (unsafe { ci_equal_13(s.offset((1) as isize), section, seclen) }))
                && (((*s.offset(((1) + (seclen)) as isize)) as i32)
                    == ((']' as libc::c_char) as i32));
        } else if (in_section) && ((slen) > (0)) {
            let mut eq: *const libc::c_char = std::ptr::null();
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (slen)) {
                    'for_body: {
                        if (((*s.offset((i) as isize)) as i32) == (('=' as libc::c_char) as i32)) {
                            eq = s.offset((i) as isize);
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ke: *const libc::c_char = eq;
                'loop_: while ((ke) > (s))
                    && ((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as libc::c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as libc::c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                let mut klen: i32 = ((((ke as usize - s as usize)
                    / ::std::mem::size_of::<libc::c_char>())
                    as i64) as i32);
                if ((klen) == ((libc::strlen(key)) as i32))
                    && (unsafe { ci_equal_13(s, key, klen) })
                {
                    let mut v: *const libc::c_char = eq.offset((1) as isize);
                    'loop_: while ((v) < (s.offset((slen) as isize)))
                        && ((((*v) as i32) == ((' ' as libc::c_char) as i32))
                            || (((*v) as i32) == (('\t' as libc::c_char) as i32)))
                    {
                        v.postfix_inc();
                    }
                    let mut vlen: i32 = ((((s.offset((slen) as isize) as usize - v as usize)
                        / ::std::mem::size_of::<libc::c_char>())
                        as i64) as i32);
                    let mut n: u32 = if ((vlen as u32) < ((size).wrapping_sub(1_u32))) {
                        (vlen as u32)
                    } else {
                        (size).wrapping_sub(1_u32)
                    };
                    {
                        let mut __tmp_1 = { (value_out as *mut ::libc::c_void) };
                        let mut __tmp_2 = { (v as *const ::libc::c_void) };
                        let mut __tmp_3 = { (n as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                        }
                        __tmp_1
                    };
                    (*value_out.offset((n) as isize)) = ('\0' as libc::c_char);
                    return true;
                }
            }
        }
        if !(!(eol).is_null()) {
            break;
        }
        p = eol.offset((1) as isize);
    }
    return false;
}
pub unsafe fn WWGetPrivateProfileString_16(
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut def: *const libc::c_char,
    mut buffer: *mut libc::c_char,
    mut size: u32,
    mut ini: *const libc::c_char,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        .GetStringCalls
        .postfix_inc();
    if (!(!(buffer).is_null())) || ((size) == (0_u32)) {
        return 0;
    }
    (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
    if !(!(key).is_null()) {
        if (!(section).is_null()) && (!(ini).is_null()) {
            let mut seclen: i32 = ((libc::strlen(section)) as i32);
            let mut used: u32 = 0_u32;
            let mut in_section: bool = false;
            let mut p: *const libc::c_char = ini;
            'loop_: while ((*p) != 0) {
                let mut eol: *const libc::c_char =
                    (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
                let mut linelen: i32 = if !(eol).is_null() {
                    ((((eol as usize - p as usize) / ::std::mem::size_of::<libc::c_char>()) as i64)
                        as i32)
                } else {
                    ((libc::strlen(p)) as i32)
                };
                'loop_: while ((linelen) > (0))
                    && (((((*p.offset(((linelen) - (1)) as isize)) as i32)
                        == (('\r' as libc::c_char) as i32))
                        || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                            == ((' ' as libc::c_char) as i32)))
                        || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                            == (('\t' as libc::c_char) as i32)))
                {
                    linelen.postfix_dec();
                }
                let mut s: *const libc::c_char = p;
                'loop_: while ((s) < (p.offset((linelen) as isize)))
                    && ((((*s) as i32) == ((' ' as libc::c_char) as i32))
                        || (((*s) as i32) == (('\t' as libc::c_char) as i32)))
                {
                    s.postfix_inc();
                }
                let mut slen: i32 = ((((p.offset((linelen) as isize) as usize - s as usize)
                    / ::std::mem::size_of::<libc::c_char>())
                    as i64) as i32);
                if ((slen) > (0)) && (((*s) as i32) == (('[' as libc::c_char) as i32)) {
                    in_section = (((slen) > ((seclen) + (1)))
                        && (unsafe { ci_equal_13(s.offset((1) as isize), section, seclen) }))
                        && (((*s.offset(((1) + (seclen)) as isize)) as i32)
                            == ((']' as libc::c_char) as i32));
                } else if (in_section) && ((slen) > (0)) {
                    let mut eq: *const libc::c_char = std::ptr::null();
                    {
                        let mut i: i32 = 0;
                        'loop_: while ((i) < (slen)) {
                            'for_body: {
                                if (((*s.offset((i) as isize)) as i32)
                                    == (('=' as libc::c_char) as i32))
                                {
                                    eq = s.offset((i) as isize);
                                    break 'loop_;
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                    if !(eq).is_null() {
                        let mut ke: *const libc::c_char = eq;
                        'loop_: while ((ke) > (s))
                            && ((((*ke.offset((-1_i32) as isize)) as i32)
                                == ((' ' as libc::c_char) as i32))
                                || (((*ke.offset((-1_i32) as isize)) as i32)
                                    == (('\t' as libc::c_char) as i32)))
                        {
                            ke.postfix_dec();
                        }
                        let mut klen: i32 = ((((ke as usize - s as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as i32);
                        if ((((used).wrapping_add((klen as u32))).wrapping_add(1_u32)) < (size)) {
                            {
                                let mut __tmp_4 =
                                    { (buffer.offset((used) as isize) as *mut ::libc::c_void) };
                                let mut __tmp_5 = { (s as *const ::libc::c_void) };
                                let mut __tmp_6 = { (klen as usize) };
                                if __tmp_6 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, __tmp_6)
                                }
                                __tmp_4
                            };
                            used = (used).wrapping_add((klen as u32));
                            (*buffer.offset((used.postfix_inc()) as isize)) =
                                ('\0' as libc::c_char);
                        }
                    }
                }
                if !(!(eol).is_null()) {
                    break;
                }
                p = eol.offset((1) as isize);
            }
            if ((used) < (size)) {
                (*buffer.offset((used) as isize)) = ('\0' as libc::c_char);
            }
        }
        return ((libc::strlen((buffer).cast_const())) as i32);
    }
    let mut tmp: [libc::c_char; 1024] = [(0 as libc::c_char); 1024];
    if (unsafe {
        let _value_out: *mut libc::c_char = tmp.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 1024]>() as u32);
        ini_find_value_15(ini, section, key, _value_out, _size)
    }) {
        (unsafe {
            libc::snprintf(
                buffer as *mut libc::c_char,
                (size as usize) as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (tmp.as_mut_ptr()),
            )
        });
    } else if !(def).is_null() {
        (unsafe {
            libc::snprintf(
                buffer as *mut libc::c_char,
                (size as usize) as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (def),
            )
        });
    }
    return ((libc::strlen((buffer).cast_const())) as i32);
}
pub unsafe fn WWGetPrivateProfileInt_17(
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut def: i32,
    mut ini: *const libc::c_char,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        .GetIntCalls
        .postfix_inc();
    let mut tmp: [libc::c_char; 1024] = [(0 as libc::c_char); 1024];
    if (unsafe {
        let _value_out: *mut libc::c_char = tmp.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 1024]>() as u32);
        ini_find_value_15(ini, section, key, _value_out, _size)
    }) {
        return (unsafe { atoi_18((tmp.as_mut_ptr()).cast_const()) });
    }
    return def;
}
impl WWMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: i32, mut button: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .MessageBoxCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).LastMsg1 = message;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).LastMsg2 = button;
    }
}
pub unsafe fn WWMessageBox_19() -> *mut WWMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut messageBox_10));
}
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .FileReadCalls
            .postfix_inc();
        let mut n: i32 = if ((size)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).FileContentLen))
        {
            size
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).FileContentLen
        };
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_7 = { (n as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
                            .FileContent
                            .as_mut_ptr() as *const ::libc::c_void),
                        buffer,
                        __tmp_7,
                    )
                }
                buffer
            };
        }
        return n;
    }
}
impl CCFileClass {
    pub unsafe fn Set_Name(this: *mut Self, mut filename: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .SetNameCalls
            .postfix_inc();
        (*this).FileName[(0) as usize] = ('\0' as libc::c_char);
        if !(filename).is_null() {
            (unsafe {
                libc::snprintf(
                    (*this).FileName.as_mut_ptr() as *mut libc::c_char,
                    ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (filename),
                )
            });
        }
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
                    .LastFileName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                ((*this).FileName.as_mut_ptr()),
            )
        });
    }
}
impl CCFileClass {
    pub unsafe fn Cache(this: *mut Self, mut size: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .FileCacheCalls
            .postfix_inc();
    }
}
impl CCFileClass {
    pub unsafe fn Open(this: *mut Self, mut mode: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .FileOpenCalls
            .postfix_inc();
    }
}
impl CCFileClass {
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .FileWriteCalls
            .postfix_inc();
        if (!(buffer).is_null()) && ((size) > (0)) {
            let mut room: i32 = ((::std::mem::size_of::<[u8; 8192]>() as i32)
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).WrittenLen));
            let mut n: i32 = if ((size) < (room)) { size } else { room };
            if ((n) > (0)) {
                {
                    let mut __tmp_8 = {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
                            .Written
                            .as_mut_ptr()
                            .offset(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
                                    .WrittenLen) as isize,
                            ) as *mut ::libc::c_void)
                    };
                    let mut __tmp_9 = { (n as usize) };
                    if __tmp_9 != 0 {
                        ::std::ptr::copy_nonoverlapping(buffer, __tmp_8, __tmp_9)
                    }
                    __tmp_8
                };
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).WrittenLen += (n as i32);
            return n;
        }
        return 0;
    }
}
impl CCFileClass {
    pub unsafe fn Close(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .FileCloseCalls
            .postfix_inc();
    }
}
pub unsafe fn Add_CRC_20(mut crc: *mut u32, mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        .CRCCalls
        .postfix_inc();
    if !(crc).is_null() {
        (*crc) = (((*crc).wrapping_mul(33_u32)).wrapping_add(value)).wrapping_add(1_u32);
    }
}
pub unsafe fn Ini_Binary_Version_21() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).IniVersion;
}
pub unsafe fn Alloc_22(mut size: u32, mut flags: i32) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        .AllocCalls
        .postfix_inc();
    return libcc2rs::malloc_unsafe((size as usize));
}
pub unsafe fn Free_23(mut ptr: *mut ::libc::c_void) {
    libcc2rs::free_unsafe(ptr);
}
pub unsafe fn Print_Error_End_Exit_24(mut message: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        .ErrorExitCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).LastErrorHash =
        (unsafe { hash_cstr_12(message) });
}
pub unsafe fn bin_cursor_25(mut buffer: *mut libc::c_char) -> u32 {
    let mut n: u32 = 0_u32;
    {
        let mut __tmp_10 = { ((&mut n as *mut u32) as *mut ::libc::c_void) };
        let mut __tmp_11 = { (buffer as *const ::libc::c_void) };
        if ::std::mem::size_of::<u32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, ::std::mem::size_of::<u32>())
        }
        __tmp_10
    };
    return n;
}
pub unsafe fn bin_set_cursor_26(mut buffer: *mut libc::c_char, mut n: u32) {
    {
        let mut __tmp_12 = { (buffer as *mut ::libc::c_void) };
        let mut __tmp_13 = { ((&mut n as *mut u32) as *const ::libc::c_void) };
        if ::std::mem::size_of::<u32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, ::std::mem::size_of::<u32>())
        }
        __tmp_12
    };
}
pub unsafe fn Write_Bin_Init_27(mut buffer: *mut libc::c_char, mut size: u32) {
    if !(buffer).is_null() {
        (unsafe { bin_set_cursor_26(buffer, 0_u32) });
    }
}
pub unsafe fn Write_Bin_String_28(
    mut str: *const libc::c_char,
    mut len: i32,
    mut buffer: *mut libc::c_char,
) {
    if ((!(!(buffer).is_null())) || (!(!(str).is_null()))) || ((len) <= (0)) {
        return;
    }
    let mut cur: u32 = (unsafe { bin_cursor_25(buffer) });
    {
        let mut __tmp_14 =
            { (buffer.offset((4) as isize).offset((cur) as isize) as *mut ::libc::c_void) };
        let mut __tmp_15 = { (str as *const ::libc::c_void) };
        let mut __tmp_16 = { (len as usize) };
        if __tmp_16 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_15, __tmp_14, __tmp_16)
        }
        __tmp_14
    };
    (unsafe { bin_set_cursor_26(buffer, (cur).wrapping_add((len as u32))) });
}
pub unsafe fn Write_Bin_Num_29(
    mut ptr: *mut ::libc::c_void,
    mut size: i32,
    mut buffer: *mut libc::c_char,
) {
    if ((!(!(buffer).is_null())) || (!(!(ptr).is_null()))) || ((size) <= (0)) {
        return;
    }
    let mut cur: u32 = (unsafe { bin_cursor_25(buffer) });
    {
        let mut __tmp_17 =
            { (buffer.offset((4) as isize).offset((cur) as isize) as *mut ::libc::c_void) };
        let mut __tmp_18 = { (ptr).cast_const() };
        let mut __tmp_19 = { (size as usize) };
        if __tmp_19 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_18, __tmp_17, __tmp_19)
        }
        __tmp_17
    };
    (unsafe { bin_set_cursor_26(buffer, (cur).wrapping_add((size as u32))) });
}
pub unsafe fn Write_Bin_Length_30(mut buffer: *mut libc::c_char) -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).BinLengthFail != 0) {
        return -1_i32;
    }
    if !(!(buffer).is_null()) {
        return -1_i32;
    }
    return (((4_u32).wrapping_add((unsafe { bin_cursor_25(buffer) }))) as i32);
}
impl ThemeClass {
    pub unsafe fn From_Name(this: *mut Self, mut name: *const libc::c_char) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .ThemeCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).LastThemeNameHash =
            (unsafe { hash_cstr_12(name) });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ThemeValue;
    }
}
impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .HouseFromNameCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).LastHouseNameHash =
            (unsafe { hash_cstr_12(name) });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).HouseValue;
    }
}
impl HouseClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(0) as usize]
            .postfix_inc();
    }
}
impl TeamTypeClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(1) as usize]
            .postfix_inc();
    }
}
impl TriggerClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(2) as usize]
            .postfix_inc();
    }
}
impl TerrainClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(4) as usize]
            .postfix_inc();
    }
}
impl UnitClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(5) as usize]
            .postfix_inc();
    }
}
impl AircraftClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(6) as usize]
            .postfix_inc();
    }
}
impl VesselClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(7) as usize]
            .postfix_inc();
    }
}
impl InfantryClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(8) as usize]
            .postfix_inc();
    }
}
impl BuildingClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(9) as usize]
            .postfix_inc();
    }
}
impl OverlayClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(11) as usize]
            .postfix_inc();
    }
}
impl SmudgeClass {
    pub unsafe fn Read_INI(mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(12) as usize]
            .postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).PlayerHouseIdx = house;
        let mut idx: i32 = house;
        if ((idx) < (0)) || ((idx) >= (16)) {
            idx = 0;
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_11))[(idx) as usize]
            as *mut HouseClass);
    }
}
impl MapClass {
    pub unsafe fn Read_INI(this: *mut Self, mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(3) as usize]
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Read_Binary(
        this: *mut Self,
        mut root: *mut libc::c_char,
        mut crc: *mut u32,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            .MapBinaryCalls
            .postfix_inc();
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).MapBinaryResult)
            != (0));
    }
}
impl BaseClass {
    pub unsafe fn Read_INI(this: *mut Self, mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ReadINICalls[(10) as usize]
            .postfix_inc();
    }
}
pub unsafe fn Call_Back_31() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Assign_Houses_32() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        .AssignHousesCalls
        .postfix_inc();
}
pub unsafe fn Cardinal_To_Fixed_33(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return cardinal;
    }
    return ((cardinal) << (8)).wrapping_div(base);
}
pub unsafe fn Fixed_To_Cardinal_34(mut base: u32, mut fixed: u32) -> u32 {
    let mut eax: u32 = ((base).wrapping_mul(fixed)).wrapping_add(128_u32);
    if (((eax) & (4278190080_u32)) != 0) {
        eax = 16777215_u32;
    }
    return ((eax) >> (8));
}
pub unsafe fn CNC_INICODE_Record_Get_35() -> *mut InicodeStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
        as *mut InicodeStubRecord);
}
pub unsafe fn CNC_INICODE_Record_Reset_36() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            as *mut InicodeStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<InicodeStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
            as *mut InicodeStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_11)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_11)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_0))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 32000]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_0)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            as *mut ScenarioClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<ScenarioClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)) as *mut ScenarioClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_4))
            as *mut SessionClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_4)) as *mut SessionClass)
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_1)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)) = std::ptr::null_mut();
}
pub unsafe fn CNC_INICODE_File_Set_37(mut content: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).FileContentLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).FileContent[(0) as usize] =
        ('\0' as libc::c_char);
    if !(content).is_null() {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
                    .FileContent
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 8192]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (content),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).FileContentLen = ((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_9))
                .FileContent
                .as_mut_ptr())
            .cast_const(),
        ))
            as i32);
    }
}
pub unsafe fn CNC_INICODE_IniVersion_Set_38(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).IniVersion = value;
}
pub unsafe fn CNC_INICODE_Theme_Set_39(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).ThemeValue = value;
}
pub unsafe fn CNC_INICODE_House_Set_40(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).HouseValue = value;
}
pub unsafe fn CNC_INICODE_MapBinary_Set_41(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).MapBinaryResult = result;
}
pub unsafe fn CNC_INICODE_BinLengthFail_Set_42(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_9)).BinLengthFail = value;
}
pub unsafe fn CNC_INICODE_HouseCredits_Set_43(mut index: i32, mut credits: i32, mut initial: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_11))[(index) as usize].Credits =
            credits;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_11))[(index) as usize]
            .Control
            .InitialCredits = initial;
    }
}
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
pub unsafe fn Get_Scenario_Digest_44(mut digest: *mut libc::c_char, mut buffer: *mut libc::c_char) {
    let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    let mut stage: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut stage_ptr: *mut libc::c_char = (&mut stage[(0) as usize] as *mut libc::c_char);
    let mut len: i32 = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
    let mut tbuffer: *mut libc::c_char = buffer.offset((len) as isize);
    (unsafe {
        WWGetPrivateProfileString_16(
            c"DIGEST".as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            tbuffer,
            (((::std::mem::size_of::<[libc::c_char; 32000]>() as usize)
                .wrapping_sub((len as usize))) as u32),
            (buffer).cast_const(),
        )
    });
    stage[(0) as usize] = ('\0' as libc::c_char);
    'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
        (unsafe {
            let _buffer: *mut libc::c_char = buf.as_mut_ptr();
            let _size: u32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                .wrapping_sub(1_usize)) as u32);
            WWGetPrivateProfileString_16(
                c"DIGEST".as_ptr(),
                (tbuffer).cast_const(),
                std::ptr::null(),
                _buffer,
                _size,
                (buffer).cast_const(),
            )
        });
        (unsafe { strcat_45(stage.as_mut_ptr(), (buf.as_mut_ptr()).cast_const()) });
        tbuffer = (tbuffer)
            .wrapping_add((libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize);
    }
    len = ((libc::strlen((stage.as_mut_ptr()).cast_const())) as i32);
    let mut dbuffer: *mut libc::c_char = (&mut stage[(0) as usize] as *mut libc::c_char);
    tbuffer = (&mut stage[(0) as usize] as *mut libc::c_char);
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < ((len) / (2))) {
            'for_body: {
                let mut c: i32 = 0_i32;
                if ((unsafe { isdigit_46(((*tbuffer) as i32)) }) != 0) {
                    c = (((*tbuffer) as i32) - (('0' as libc::c_char) as i32));
                } else {
                    c = ((10)
                        + (({
                            let mut __tmp_0 = { ((*tbuffer) as i32) };
                            if (0..=255).contains(&__tmp_0) {
                                (__tmp_0 as u8).to_ascii_uppercase() as i32
                            } else {
                                __tmp_0
                            }
                        }) - (('A' as libc::c_char) as i32)));
                }
                tbuffer.postfix_inc();
                c <<= 4;
                if ((unsafe { isdigit_46(((*tbuffer) as i32)) }) != 0) {
                    c |= (((*tbuffer) as i32) - (('0' as libc::c_char) as i32));
                } else {
                    c |= ((10)
                        + (({
                            let mut __tmp_1 = { ((*tbuffer) as i32) };
                            if (0..=255).contains(&__tmp_1) {
                                (__tmp_1 as u8).to_ascii_uppercase() as i32
                            } else {
                                __tmp_1
                            }
                        }) - (('A' as libc::c_char) as i32)));
                }
                tbuffer.postfix_inc();
                (*dbuffer.postfix_inc()) = (c as libc::c_char);
            }
            index.postfix_inc();
        }
    }
    let mut hash: BigInt = {
        let mut __v: BigInt = <BigInt>::zero_init();
        BigInt::construct_1(&raw mut __v, 0);
        __v
    };
    (unsafe { BigInt::DERDecode(&raw mut hash, (stage.as_mut_ptr() as *mut u8)) });
    object_unsafe!(d, BigInt);
    d = (unsafe { BigInt::Decode_ASCII(&raw mut d, c"65537".as_ptr()) });
    object_unsafe!(n, BigInt);
    n = (unsafe { BigInt::Decode_ASCII(&raw mut n, c"100000007".as_ptr()) });
    hash = (unsafe { BigInt::exp_b_mod_c(&raw mut hash, &d, &n) });
    {
        let mut __tmp_2 = { (digest as *mut ::libc::c_void) };
        let mut __tmp_3 = { ((&mut hash as *mut BigInt) as *const ::libc::c_void) };
        if 20_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 20_usize)
        }
        __tmp_2
    };
    buffer = libc::strstr(buffer, c"[DIGEST]".as_ptr());
    if !(buffer).is_null() {
        (*buffer) = ('\0' as libc::c_char);
    }
}
pub unsafe fn Read_Scenario_INI_Write_INB_47(mut root: *mut libc::c_char, mut fresh: bool) -> bool {
    let mut buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut binbuf: *mut libc::c_char = std::ptr::null_mut();
    let mut fname: [libc::c_char; 84] = [(0 as libc::c_char); 84];
    let mut buf: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    let mut scenarioname: [libc::c_char; 40] = [(0 as libc::c_char); 40];
    let mut len: i32 = 0_i32;
    let mut val: u8 = 0_u8;
    buffer = (*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_0)).as_mut_ptr();
    {
        let mut __tmp_4 = { (buffer as *mut ::libc::c_void) };
        let byte_0 = __tmp_4 as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 32000]>() {
            *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
        }
        __tmp_4
    };
    (unsafe {
        sprintf_48(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([(root).into()]),
        )
    });
    object_unsafe!(file, CCFileClass((fname.as_mut_ptr()).cast_const()));
    (unsafe {
        CCFileClass::Read(
            &raw mut file,
            (buffer as *mut ::libc::c_void),
            (((::std::mem::size_of::<[libc::c_char; 32000]>() as usize).wrapping_sub(1_usize))
                as i32),
        )
    });
    let mut digest: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    (unsafe { Get_Scenario_Digest_44(digest.as_mut_ptr(), buffer) });
    let mut real_digest: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    object_unsafe!(digest_engine, SHAEngine);
    (unsafe {
        let _data: *const ::libc::c_void = (buffer as *const ::libc::c_void);
        let _length: i32 = ((libc::strlen((buffer).cast_const())) as i32);
        SHAEngine::Hash(&raw mut digest_engine, _data, _length)
    });
    (unsafe {
        SHAEngine::Result(
            &raw const digest_engine,
            (real_digest.as_mut_ptr() as *mut ::libc::c_void),
        )
    });
    if (({
        let sa = core::slice::from_raw_parts(
            (digest.as_mut_ptr() as *const ::libc::c_void) as *const u8,
            ::std::mem::size_of::<[libc::c_char; 20]>(),
        );
        let sb = core::slice::from_raw_parts(
            (real_digest.as_mut_ptr() as *const ::libc::c_void) as *const u8,
            ::std::mem::size_of::<[libc::c_char; 20]>(),
        );
        let mut diff = 0_i32;
        for (x, y) in sa.iter().zip(sb.iter()) {
            if x != y {
                diff = (*x as i32) - (*y as i32);
                break;
            }
        }
        diff
    }) != (0))
    {
        (unsafe {
            WWMessageBoxClass::Process(&raw mut (*(unsafe { WWMessageBox_19() })), 9001, 9002)
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_1)) = 0_u32;
    len = ((libc::strlen((buffer).cast_const())) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (len)) {
            'for_body: {
                val = ((*buffer.offset((i) as isize)) as u8);
                (unsafe {
                    Add_CRC_20(
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_1))
                            as *mut u32),
                        (val as u32),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        sprintf_48(
            fname.as_mut_ptr(),
            c"%s.INB".as_ptr(),
            Box::new([(root).into()]),
        )
    });
    (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
    (unsafe { CCFileClass::Cache(&raw mut file, 16384) });
    (unsafe { CCFileClass::Open(&raw mut file, 1) });
    let mut crc: u32 = (unsafe { Ini_Binary_Version_21() });
    (unsafe {
        let _buffer: *const ::libc::c_void =
            (((&mut crc as *mut u32) as *mut libc::c_char) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        CCFileClass::Write(&raw mut file, _buffer, _size)
    });
    binbuf = ((unsafe { Alloc_22((::std::mem::size_of::<[libc::c_char; 32000]>() as u32), 0) })
        as *mut libc::c_char);
    if !(binbuf).is_null() {
        (unsafe {
            Write_Bin_Init_27(
                binbuf,
                (::std::mem::size_of::<[libc::c_char; 32000]>() as u32),
            )
        });
    } else {
        (unsafe { Print_Error_End_Exit_24(c"Unable to alloc space for writing INB".as_ptr()) });
    }
    (unsafe {
        let _buffer: *mut libc::c_char = scenarioname.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 40]>() as u32);
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Name".as_ptr(),
            c"".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .IntroMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 32]>() as u32);
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Intro".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .BriefMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 32]>() as u32);
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Brief".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .WinMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 32]>() as u32);
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Win".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .LoseMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 32]>() as u32);
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Lose".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .ActionMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 32]>() as u32);
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Action".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).IsToCarryOver = (unsafe {
        WWGetPrivateProfileInt_17(
            c"Basic".as_ptr(),
            c"ToCarryOver".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).IsToInherit = (unsafe {
        WWGetPrivateProfileInt_17(
            c"Basic".as_ptr(),
            c"ToInherit".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _str: *const libc::c_char = (scenarioname.as_mut_ptr()).cast_const();
        let _len: i32 = ((libc::strlen((scenarioname.as_mut_ptr()).cast_const())) as i32);
        Write_Bin_String_28(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const libc::c_char = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .IntroMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                .IntroMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String_28(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const libc::c_char = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .BriefMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                .BriefMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String_28(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const libc::c_char = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .WinMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                .WinMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String_28(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const libc::c_char = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .LoseMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                .LoseMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String_28(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const libc::c_char = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
            .ActionMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                .ActionMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String_28(_str, _len, binbuf)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).TransitTheme = (-1_i32);
    (unsafe {
        let _buffer: *mut libc::c_char = buf.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 256]>() as u32);
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Theme".as_ptr(),
            c"No Theme".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).TransitTheme = (unsafe {
        ThemeClass::From_Name(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_3)),
            (buf.as_mut_ptr()).cast_const(),
        )
    });
    (unsafe {
        WWGetPrivateProfileString_16(
            c"Basic".as_ptr(),
            c"Player".as_ptr(),
            c"Greece".as_ptr(),
            buf.as_mut_ptr(),
            127_u32,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).PlayerHouse =
        (unsafe { HouseTypeClass::From_Name((buf.as_mut_ptr()).cast_const()) });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).PlayerHouse) >= (12)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).PlayerHouse = 1;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).CarryOverCap = (unsafe {
        WWGetPrivateProfileInt_17(
            c"Basic".as_ptr(),
            c"CarryOverCap".as_ptr(),
            -1_i32,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).Percent = (unsafe {
        WWGetPrivateProfileInt_17(
            c"Basic".as_ptr(),
            c"Percent".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _ptr: *mut ::libc::c_void =
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).TransitTheme
                as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Write_Bin_Num_29(_ptr, _size, binbuf)
    });
    (unsafe {
        let _ptr: *mut ::libc::c_void = ((&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut Scen_2,
        ))
        .PlayerHouse as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Write_Bin_Num_29(_ptr, _size, binbuf)
    });
    (unsafe {
        Write_Bin_Num_29(
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).CarryOverPercent
                as *mut i32) as *mut ::libc::c_void),
            1,
            binbuf,
        )
    });
    (unsafe {
        Write_Bin_Num_29(
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).CarryOverCap
                as *mut i32) as *mut ::libc::c_void),
            2,
            binbuf,
        )
    });
    (unsafe {
        Write_Bin_Num_29(
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).Percent as *mut i32)
                as *mut ::libc::c_void),
            1,
            binbuf,
        )
    });
    (unsafe { HouseClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe { TeamTypeClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_4)).Type) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).CarryOverPercent = ((unsafe {
            Cardinal_To_Fixed_33(
                100_u32,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).CarryOverPercent as u32),
            )
        })
            as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)) = (unsafe {
            HouseClass::As_Pointer(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).PlayerHouse,
            )
        });
        assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)).is_null()));
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6))).IsHuman = true;
        let mut carryover: i32 = 0_i32;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).CarryOverCap) != (-1_i32)) {
            carryover = ((if ((unsafe {
                let _base: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                    .CarryOverMoney as u32);
                let _fixed: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                    .CarryOverPercent as u32);
                Fixed_To_Cardinal_34(_base, _fixed)
            }) < ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                .CarryOverCap)
                * (100)) as u32))
            {
                (unsafe {
                    let _base: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                        .CarryOverMoney as u32);
                    let _fixed: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                        .CarryOverPercent as u32);
                    Fixed_To_Cardinal_34(_base, _fixed)
                })
            } else {
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).CarryOverCap) * (100))
                    as u32)
            }) as i32);
        } else {
            carryover = ((unsafe {
                let _base: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                    .CarryOverMoney as u32);
                let _fixed: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2))
                    .CarryOverPercent as u32);
                Fixed_To_Cardinal_34(_base, _fixed)
            }) as i32);
        }
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6))).Credits += carryover;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
            .Control
            .InitialCredits += carryover;
    } else {
        (unsafe { Assign_Houses_32() });
    }
    (unsafe { TriggerClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
            buffer,
        )
    });
    (unsafe { Call_Back_31() });
    if fresh {
        if !(unsafe {
            MapClass::Read_Binary(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
                root,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_1))
                    as *mut u32),
            )
        }) {
            return (false);
        }
    }
    (unsafe { Call_Back_31() });
    (unsafe { TerrainClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe { UnitClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe { AircraftClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe { VesselClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe { InfantryClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe { BuildingClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe {
        BaseClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_8)),
            buffer,
        )
    });
    (unsafe { Call_Back_31() });
    (unsafe { OverlayClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    (unsafe { SmudgeClass::Read_INI(buffer) });
    (unsafe { Call_Back_31() });
    let mut stage: *mut libc::c_char =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_2)).BriefingText[(0) as usize]
            as *mut libc::c_char);
    (*stage) = ('\0' as libc::c_char);
    let mut index: i32 = 1;
    'loop_: while true {
        let mut buff: [libc::c_char; 16] = [(0 as libc::c_char); 16];
        (unsafe {
            sprintf_48(
                buff.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(index.postfix_inc()).into()]),
            )
        });
        (*stage) = ('\0' as libc::c_char);
        (unsafe {
            WWGetPrivateProfileString_16(
                c"Briefing".as_ptr(),
                (buff.as_mut_ptr()).cast_const(),
                c"".as_ptr(),
                stage,
                255_u32,
                (buffer).cast_const(),
            )
        });
        if ((libc::strlen((stage).cast_const())) == (0_usize)) {
            break;
        }
        (unsafe { strcat_45(stage, c" ".as_ptr()) });
        stage = (stage).wrapping_add(libc::strlen((stage).cast_const()) as usize);
    }
    len = (unsafe { Write_Bin_Length_30(binbuf) });
    if ((len) != (-1_i32)) {
        (unsafe { CCFileClass::Write(&raw mut file, (binbuf as *const ::libc::c_void), len) });
    }
    (unsafe { Free_23((binbuf as *mut ::libc::c_void)) });
    (unsafe { CCFileClass::Close(&raw mut file) });
    return (true);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_9);
    std::cell::LazyCell::force(&*&raw const messageBox_10);
    std::cell::LazyCell::force(&*&raw const HouseTable_11);
    std::cell::LazyCell::force(&*&raw const _staging_buffer_0);
    std::cell::LazyCell::force(&*&raw const ScenarioCRC_1);
    std::cell::LazyCell::force(&*&raw const Scen_2);
    std::cell::LazyCell::force(&*&raw const Theme_3);
    std::cell::LazyCell::force(&*&raw const Session_4);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_6);
    std::cell::LazyCell::force(&*&raw const Map_7);
    std::cell::LazyCell::force(&*&raw const Base_8);
}
