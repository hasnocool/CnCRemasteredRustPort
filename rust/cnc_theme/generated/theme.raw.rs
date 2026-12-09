extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_QUIET: ThemeType = -3;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_BIGF: ThemeType = 0;
pub const ThemeType_THEME_CRUS: ThemeType = 1;
pub const ThemeType_THEME_FAC1: ThemeType = 2;
pub const ThemeType_THEME_FAC2: ThemeType = 3;
pub const ThemeType_THEME_HELL: ThemeType = 4;
pub const ThemeType_THEME_RUN1: ThemeType = 5;
pub const ThemeType_THEME_SMSH: ThemeType = 6;
pub const ThemeType_THEME_TREN: ThemeType = 7;
pub const ThemeType_THEME_WORK: ThemeType = 8;
pub const ThemeType_THEME_AWAIT: ThemeType = 9;
pub const ThemeType_THEME_DENSE_R: ThemeType = 10;
pub const ThemeType_THEME_FOGGER1A: ThemeType = 11;
pub const ThemeType_THEME_MUD1A: ThemeType = 12;
pub const ThemeType_THEME_RADIO2: ThemeType = 13;
pub const ThemeType_THEME_ROLLOUT: ThemeType = 14;
pub const ThemeType_THEME_SNAKE: ThemeType = 15;
pub const ThemeType_THEME_TERMINAT: ThemeType = 16;
pub const ThemeType_THEME_TWIN: ThemeType = 17;
pub const ThemeType_THEME_VECTOR1A: ThemeType = 18;
pub const ThemeType_THEME_MAP: ThemeType = 19;
pub const ThemeType_THEME_SCORE: ThemeType = 20;
pub const ThemeType_THEME_INTRO: ThemeType = 21;
pub const ThemeType_THEME_CREDITS: ThemeType = 22;
pub const ThemeType_THEME_2ND_HAND: ThemeType = 23;
pub const ThemeType_THEME_ARAZOID: ThemeType = 24;
pub const ThemeType_THEME_BACKSTAB: ThemeType = 25;
pub const ThemeType_THEME_CHAOS2: ThemeType = 26;
pub const ThemeType_THEME_SHUT_IT: ThemeType = 27;
pub const ThemeType_THEME_TWINMIX1: ThemeType = 28;
pub const ThemeType_THEME_UNDER3: ThemeType = 29;
pub const ThemeType_THEME_VR2: ThemeType = 30;
pub const ThemeType_THEME_COUNT: ThemeType = 31;
pub const ThemeType_THEME_LAST: ThemeType = 30;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub unsafe fn operator_inc_0(value: *mut ThemeType) -> ThemeType {
    (*value) = ((((*value) as i32) + (1)) as ThemeType);
    return (*value);
}
pub unsafe fn operator_post_inc_1(value: *mut ThemeType, mut _a1: i32) -> ThemeType {
    let mut old: ThemeType = (*value);
    (*value) = ((((*value) as i32) + (1)) as ThemeType);
    return old;
}
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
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
pub struct GameOptionsClass {
    pub ScoreVolume: i32,
    pub IsScoreRepeat: u32,
    pub IsScoreShuffle: u32,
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
pub struct HouseClass {
    pub ActLike: HousesType,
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
pub struct SessionClass {
    pub Type: i32,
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
pub struct ScenarioClass {
    pub Scenario: i32,
}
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
#[cpp_from(*const libc::c_char , construct, value)]
pub struct CCFileClass {
    pub Name: *const libc::c_char,
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Name).write(std::ptr::null());
        (*this).Name = filename;
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return (unsafe { CNC_File_Available_9((*this).Name) });
    }
}
pub unsafe fn _makepath_10(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut fname: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    let mut out: *mut libc::c_char = path;
    'loop_: while ((*fname) != 0) {
        (*out.postfix_inc()) = (*fname.postfix_inc());
    }
    'loop_: while ((*ext) != 0) {
        (*out.postfix_inc()) = (*ext.postfix_inc());
    }
    (*out) = ('\0' as libc::c_char);
}
pub unsafe fn stricmp_11(mut first: *const libc::c_char, mut second: *const libc::c_char) -> i32 {
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: i32 = (((*first.postfix_inc()) as u8) as i32);
        let mut b: i32 = (((*second.postfix_inc()) as u8) as i32);
        if ((a) >= (('A' as libc::c_char) as i32)) && ((a) <= (('Z' as libc::c_char) as i32)) {
            a += ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32));
        }
        if ((b) >= (('A' as libc::c_char) as i32)) && ((b) <= (('Z' as libc::c_char) as i32)) {
            b += ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32));
        }
        if ((a) != (b)) {
            return ((a) - (b));
        }
    }
    return ((((*first) as u8) as i32) - (((*second) as u8) as i32));
}
pub unsafe fn CNC_strstr_12(
    mut text: *const libc::c_char,
    mut sub: *const libc::c_char,
) -> *const libc::c_char {
    if (((*sub) as i32) == (('\0' as libc::c_char) as i32)) {
        return text;
    }
    'loop_: while ((*text) != 0) {
        let mut a: *const libc::c_char = text;
        let mut b: *const libc::c_char = sub;
        'loop_: while (((*a) != 0) && ((*b) != 0)) && (((*a) as i32) == ((*b) as i32)) {
            a.postfix_inc();
            b.postfix_inc();
        }
        if (((*b) as i32) == (('\0' as libc::c_char) as i32)) {
            return text;
        }
        text.postfix_inc();
    }
    return std::ptr::null();
}
pub unsafe fn Text_String_13(mut string: i32) -> *const libc::c_char {
    let mut out: *mut libc::c_char =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_14)).as_mut_ptr();
    let mut value: i32 = string;
    if ((value) < (0)) {
        (*out.postfix_inc()) = ('-' as libc::c_char);
        value = -value;
    }
    let mut digits: [libc::c_char; 12] = [(0 as libc::c_char); 12];
    let mut count: i32 = 0;
    if ((value) == (0)) {
        digits[(count.postfix_inc()) as usize] = ('0' as libc::c_char);
    }
    'loop_: while (value != 0) {
        digits[(count.postfix_inc()) as usize] =
            (((('0' as libc::c_char) as i32) + ((value) % (10))) as libc::c_char);
        value /= 10;
    }
    'loop_: while (count != 0) {
        (*out.postfix_inc()) = digits[(*count.prefix_dec()) as usize];
    }
    (*out) = ('\0' as libc::c_char);
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_14)).as_mut_ptr()).cast_const();
}
static mut buffer_14: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub unsafe fn CNC_Random_Pick_15(mut low: i32, mut high: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut seed_16)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut seed_16))
            .wrapping_mul((1103515245_u32 as u32)))
        .wrapping_add((12345_u32 as u32));
    let mut span: u32 = ((((high) - (low)) + (1)) as u32);
    return ((low)
        + ((((*std::cell::LazyCell::force_mut(&mut *&raw mut seed_16)) >> (16)).wrapping_rem(span))
            as i32));
}
static mut seed_16: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 12345_u32 });
pub unsafe fn Sim_Random_Pick_17(mut a: ThemeType, mut b: ThemeType) -> ThemeType {
    return ((unsafe { CNC_Random_Pick_15((a as i32), (b as i32)) }) as ThemeType);
}
pub type anon_19 = u32;
pub const anon_19_THEME_DELAY: anon_19 = 60;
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
struct ThemeClass_ThemeControl {
    pub Name: *const libc::c_char,
    pub Fullname: i32,
    pub Scenario: i32,
    pub Duration: i32,
    pub Normal: bool,
    pub Repeat: bool,
    pub Available: bool,
    pub Owner: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ThemeClass {
    Current: i32,
    Score: ThemeType,
    Pending: ThemeType,
}
impl ThemeClass {
    pub unsafe fn What_Is_Playing(this: *const Self) -> ThemeType {
        return (*this).Score;
    }
    pub unsafe fn Is_Regular(this: *const Self, mut theme: ThemeType) -> bool {
        return (((theme as i32) != (ThemeType_THEME_NONE as i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize]
                .Normal));
    }
    pub unsafe fn Max_Themes(this: *const Self) -> i32 {
        return (ThemeType_THEME_COUNT as i32);
    }
    pub unsafe fn Fade_Out(this: *mut Self) {
        (unsafe { ThemeClass::Queue_Song(this, ThemeType_THEME_QUIET) });
    }
}
impl DefaultConstructibleUnsafe for ThemeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Current).write(-1_i32);
        (&raw mut (*this).Score).write(ThemeType_THEME_NONE);
        (&raw mut (*this).Pending).write(ThemeType_THEME_NONE);
    }
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = <ThemeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut _themes_18: std::cell::LazyCell<[ThemeClass_ThemeControl; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            ThemeClass_ThemeControl {
                Name: c"BIGF226M".as_ptr(),
                Fullname: 435,
                Scenario: 0,
                Duration: 307,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"CRUS226M".as_ptr(),
                Fullname: 436,
                Scenario: 0,
                Duration: 222,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"FAC1226M".as_ptr(),
                Fullname: 437,
                Scenario: 0,
                Duration: 271,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"FAC2226M".as_ptr(),
                Fullname: 438,
                Scenario: 0,
                Duration: 328,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"HELL226M".as_ptr(),
                Fullname: 439,
                Scenario: 0,
                Duration: 375,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"RUN1226M".as_ptr(),
                Fullname: 440,
                Scenario: 0,
                Duration: 312,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"SMSH226M".as_ptr(),
                Fullname: 441,
                Scenario: 0,
                Duration: 272,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"TREN226M".as_ptr(),
                Fullname: 442,
                Scenario: 0,
                Duration: 312,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"WORK226M".as_ptr(),
                Fullname: 443,
                Scenario: 0,
                Duration: 277,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"AWAIT".as_ptr(),
                Fullname: 444,
                Scenario: 0,
                Duration: 259,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"DENSE_R".as_ptr(),
                Fullname: 445,
                Scenario: 0,
                Duration: 294,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"FOGGER1A".as_ptr(),
                Fullname: 447,
                Scenario: 0,
                Duration: 297,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"MUD1A".as_ptr(),
                Fullname: 448,
                Scenario: 0,
                Duration: 280,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"RADIO2".as_ptr(),
                Fullname: 449,
                Scenario: 0,
                Duration: 237,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"ROLLOUT".as_ptr(),
                Fullname: 450,
                Scenario: 0,
                Duration: 227,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"SNAKE".as_ptr(),
                Fullname: 451,
                Scenario: 0,
                Duration: 277,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"TERMINAT".as_ptr(),
                Fullname: 452,
                Scenario: 0,
                Duration: 310,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"TWIN".as_ptr(),
                Fullname: 453,
                Scenario: 0,
                Duration: 229,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"VECTOR1A".as_ptr(),
                Fullname: 454,
                Scenario: 0,
                Duration: 252,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"MAP".as_ptr(),
                Fullname: 446,
                Scenario: 0,
                Duration: 63,
                Normal: false,
                Repeat: true,
                Available: true,
                Owner: 0,
            },
            ThemeClass_ThemeControl {
                Name: c"SCORE".as_ptr(),
                Fullname: 478,
                Scenario: 0,
                Duration: 106,
                Normal: false,
                Repeat: true,
                Available: true,
                Owner: 0,
            },
            ThemeClass_ThemeControl {
                Name: c"INTRO".as_ptr(),
                Fullname: 475,
                Scenario: 0,
                Duration: 205,
                Normal: false,
                Repeat: true,
                Available: true,
                Owner: 0,
            },
            ThemeClass_ThemeControl {
                Name: c"CREDITS".as_ptr(),
                Fullname: 512,
                Scenario: 0,
                Duration: 163,
                Normal: false,
                Repeat: true,
                Available: true,
                Owner: 0,
            },
            ThemeClass_ThemeControl {
                Name: c"2ND_HAND".as_ptr(),
                Fullname: 526,
                Scenario: 0,
                Duration: 268,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"ARAZOID".as_ptr(),
                Fullname: 527,
                Scenario: 0,
                Duration: 257,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"BACKSTAB".as_ptr(),
                Fullname: 528,
                Scenario: 0,
                Duration: 278,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"CHAOS2".as_ptr(),
                Fullname: 529,
                Scenario: 0,
                Duration: 250,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"SHUT_IT".as_ptr(),
                Fullname: 530,
                Scenario: 0,
                Duration: 261,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"TWINMIX1".as_ptr(),
                Fullname: 531,
                Scenario: 0,
                Duration: 222,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"UNDER3".as_ptr(),
                Fullname: 532,
                Scenario: 0,
                Duration: 246,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
            ThemeClass_ThemeControl {
                Name: c"VR2".as_ptr(),
                Fullname: 533,
                Scenario: 0,
                Duration: 255,
                Normal: true,
                Repeat: false,
                Available: true,
                Owner: ((((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32)))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32))) as i32),
            },
        ]
    });
impl ThemeClass {
    pub unsafe fn Base_Name(this: *const Self, mut theme: ThemeType) -> *const libc::c_char {
        if ((theme as i32) != (ThemeType_THEME_NONE as i32)) {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                [(theme) as usize]
                .Name);
        }
        return (c"No theme").as_ptr();
    }
}
impl ThemeClass {
    pub unsafe fn Full_Name(this: *const Self, mut theme: ThemeType) -> *const libc::c_char {
        if ((theme as i32) >= (ThemeType_THEME_FIRST as i32))
            && ((theme as i32) < (ThemeType_THEME_COUNT as i32))
        {
            return (unsafe {
                Text_String_13(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize]
                        .Fullname,
                )
            });
        }
        return std::ptr::null();
    }
}
impl ThemeClass {
    pub unsafe fn AI(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0)
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5)))
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).ScoreVolume)
                    != (0)))
                && (!((unsafe { ThemeClass::Still_Playing((this).cast_const()) }) != 0)))
                && (((*this).Pending as i32) != (ThemeType_THEME_NONE as i32))
            {
                if (((*this).Pending as i32) == (ThemeType_THEME_PICK_ANOTHER as i32)) {
                    (*this).Pending = (unsafe {
                        let _index: ThemeType = (*this).Score;
                        ThemeClass::Next_Song((this).cast_const(), _index)
                    });
                }
                (unsafe {
                    let _index: ThemeType = (*this).Pending;
                    ThemeClass::Play_Song(this, _index)
                });
                (*this).Pending = ThemeType_THEME_PICK_ANOTHER;
            }
            (unsafe { Sound_Callback_20() });
        }
    }
}
impl ThemeClass {
    pub unsafe fn Next_Song(this: *const Self, mut theme: ThemeType) -> ThemeType {
        if (((theme as i32) == (ThemeType_THEME_NONE as i32))
            || ((theme as i32) == (ThemeType_THEME_PICK_ANOTHER as i32)))
            || ((((theme as i32) != (ThemeType_THEME_QUIET as i32))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                    [(theme) as usize]
                    .Repeat)))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).IsScoreRepeat
                    != 0)))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).IsScoreShuffle != 0) {
                let mut newtheme: ThemeType = (0 as libc::c_char);
                let mut __do_while = true;
                'loop_: while __do_while
                    || (((newtheme as i32) == (theme as i32))
                        || (!(unsafe { ThemeClass::Is_Allowed(this, newtheme) })))
                {
                    __do_while = false;
                    newtheme = (unsafe {
                        Sim_Random_Pick_17(ThemeType_THEME_FIRST, ThemeType_THEME_LAST)
                    });
                }
                theme = newtheme;
            } else {
                let mut __do_while = true;
                'loop_: while __do_while || (!(unsafe { ThemeClass::Is_Allowed(this, theme) })) {
                    __do_while = false;
                    (unsafe {
                        let _value: *mut ThemeType = &mut theme;
                        operator_post_inc_1(_value, 0)
                    });
                    if ((theme as i32) > (ThemeType_THEME_LAST as i32)) {
                        theme = ThemeType_THEME_FIRST;
                    }
                }
            }
        }
        return (theme);
    }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: ThemeType) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3)) {
            return;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) == (0))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5))
        {
            return;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).ScoreVolume) == (0)) {
            return;
        }
        if (((((*this).Pending as i32) == (ThemeType_THEME_NONE as i32))
            || (((*this).Pending as i32) == (ThemeType_THEME_PICK_ANOTHER as i32)))
            || ((theme as i32) == (ThemeType_THEME_NONE as i32)))
            || ((theme as i32) == (ThemeType_THEME_QUIET as i32))
        {
            (*this).Pending = theme;
            if ((unsafe { ThemeClass::Still_Playing((this).cast_const()) }) != 0) {
                (unsafe { Fade_Sample_21((*this).Current, (anon_19_THEME_DELAY as i32)) });
            }
        }
    }
}
impl ThemeClass {
    pub unsafe fn Play_Song(this: *mut Self, mut theme: ThemeType) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5))))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).ScoreVolume) != (0))
        {
            (unsafe { ThemeClass::Stop(this) });
            (*this).Score = theme;
            if ((theme as i32) != (ThemeType_THEME_NONE as i32))
                && ((theme as i32) != (ThemeType_THEME_QUIET as i32))
            {
                (*this).Current = (unsafe {
                    File_Stream_Sample_Vol_22(
                        (unsafe { ThemeClass::Theme_File_Name(theme) }),
                        255,
                        true,
                    )
                });
            }
        }
        return ((*this).Current);
    }
}
impl ThemeClass {
    unsafe fn Theme_File_Name(mut theme: ThemeType) -> *const libc::c_char {
        if ((theme as i32) >= (ThemeType_THEME_FIRST as i32))
            && ((theme as i32) < (ThemeType_THEME_COUNT as i32))
        {
            (unsafe {
                _makepath_10(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut name_23)).as_mut_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize]
                        .Name,
                    c".AUD".as_ptr(),
                )
            });
            return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut name_23))[(0) as usize]
                as *mut libc::c_char) as *const libc::c_char);
        }
        return (c"").as_ptr();
    }
}
static mut name_23: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
impl ThemeClass {
    pub unsafe fn Track_Length(this: *const Self, mut theme: ThemeType) -> i32 {
        if ((theme as u32) < (ThemeType_THEME_COUNT as u32)) {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                [(theme) as usize]
                .Duration);
        }
        return (0);
    }
}
impl ThemeClass {
    pub unsafe fn Stop(this: *mut Self) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5))))
            && (((*this).Current) != (-1_i32))
        {
            (unsafe { Stop_Sample_24((*this).Current) });
            (*this).Current = -1_i32;
            (*this).Score = ThemeType_THEME_NONE;
            (*this).Pending = ThemeType_THEME_NONE;
        }
    }
}
impl ThemeClass {
    pub unsafe fn Suspend(this: *mut Self) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5))))
            && (((*this).Current) != (-1_i32))
        {
            (unsafe { Stop_Sample_24((*this).Current) });
            (*this).Current = -1_i32;
            (*this).Pending = (*this).Score;
            (*this).Score = ThemeType_THEME_NONE;
        }
    }
}
impl ThemeClass {
    pub unsafe fn Still_Playing(this: *const Self) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0))
            && (((*this).Current) != (-1_i32)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5)))
        {
            return (unsafe { Sample_Status_25((*this).Current) });
        }
        return ((false) as i32);
    }
}
impl ThemeClass {
    pub unsafe fn Is_Allowed(this: *const Self, mut index: ThemeType) -> bool {
        if ((index as u32) >= (ThemeType_THEME_COUNT as u32)) {
            return (true);
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(index) as usize]
            .Available)
        {
            return (false);
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(index) as usize].Normal)
        {
            return (false);
        }
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)).is_null()))
            && ((((1)
                << ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6))).ActLike
                    as i32))
                & ((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(index) as usize]
                    .Owner))
                == (0))
        {
            return (false);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_7)).Type) == (0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_8)).Scenario)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(index) as usize]
                    .Scenario))
        {
            return (false);
        }
        return (true);
    }
}
impl ThemeClass {
    pub unsafe fn From_Name(this: *const Self, mut name: *const libc::c_char) -> ThemeType {
        if (!(name).is_null()) && ((libc::strlen(name)) > (0_usize)) {
            {
                let mut theme: ThemeType = ThemeType_THEME_FIRST;
                'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_11(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                                    [(theme) as usize]
                                    .Name,
                                name,
                            )
                        }) == (0))
                        {
                            return (theme);
                        }
                    }
                    (unsafe {
                        let _value: *mut ThemeType = &mut theme;
                        operator_post_inc_1(_value, 0)
                    });
                }
            }
            {
                let mut theme: ThemeType = ThemeType_THEME_FIRST;
                'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                    'for_body: {
                        if !((unsafe {
                            CNC_strstr_12(
                                (unsafe {
                                    Text_String_13(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _themes_18,
                                        ))[(theme) as usize]
                                            .Fullname,
                                    )
                                }),
                                name,
                            )
                        })
                        .is_null())
                        {
                            return (theme);
                        }
                    }
                    (unsafe {
                        let _value: *mut ThemeType = &mut theme;
                        operator_post_inc_1(_value, 0)
                    });
                }
            }
        }
        return (ThemeType_THEME_NONE);
    }
}
impl ThemeClass {
    pub unsafe fn Scan() {
        {
            let mut theme: ThemeType = ThemeType_THEME_FIRST;
            'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                'for_body: {
                    {
                        let mut __tmp_0: CCFileClass = <CCFileClass>::zero_init();
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                            [(theme) as usize]
                            .Available = (unsafe {
                            CCFileClass::Is_Available(
                                &(*{
                                    CCFileClass::construct(
                                        &raw mut __tmp_0,
                                        (unsafe { ThemeClass::Theme_File_Name(theme) }),
                                    );
                                    &mut __tmp_0
                                }),
                            )
                        })
                    };
                }
                (unsafe {
                    let _value: *mut ThemeType = &mut theme;
                    operator_post_inc_1(_value, 0)
                });
            }
        }
    }
}
impl ThemeClass {
    pub unsafe fn Set_Theme_Data(
        this: *mut Self,
        mut theme: ThemeType,
        mut scenario: i32,
        mut owners: i32,
    ) {
        if ((theme as i32) != (ThemeType_THEME_NONE as i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize].Normal =
                true;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize]
                .Scenario = scenario;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize].Owner =
                owners;
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _themes_18);
}
