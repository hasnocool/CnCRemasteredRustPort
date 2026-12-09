extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub const ThemeType_THEME_80MX: ThemeType = 1;
pub const ThemeType_THEME_CHRG: ThemeType = 2;
pub const ThemeType_THEME_CREP: ThemeType = 3;
pub const ThemeType_THEME_DRIL: ThemeType = 4;
pub const ThemeType_THEME_DRON: ThemeType = 5;
pub const ThemeType_THEME_FIST: ThemeType = 6;
pub const ThemeType_THEME_RECON: ThemeType = 7;
pub const ThemeType_THEME_VOICE: ThemeType = 8;
pub const ThemeType_THEME_HEAVYG: ThemeType = 9;
pub const ThemeType_THEME_J1: ThemeType = 10;
pub const ThemeType_THEME_JDI_V2: ThemeType = 11;
pub const ThemeType_THEME_RADIO: ThemeType = 12;
pub const ThemeType_THEME_RAIN: ThemeType = 13;
pub const ThemeType_THEME_AOI: ThemeType = 14;
pub const ThemeType_THEME_CCTHANG: ThemeType = 15;
pub const ThemeType_THEME_DIE: ThemeType = 16;
pub const ThemeType_THEME_FWP: ThemeType = 17;
pub const ThemeType_THEME_IND: ThemeType = 18;
pub const ThemeType_THEME_IND2: ThemeType = 19;
pub const ThemeType_THEME_JUSTDOIT: ThemeType = 20;
pub const ThemeType_THEME_LINEFIRE: ThemeType = 21;
pub const ThemeType_THEME_MARCH: ThemeType = 22;
pub const ThemeType_THEME_MECHMAN: ThemeType = 23;
pub const ThemeType_THEME_NOMERCY: ThemeType = 24;
pub const ThemeType_THEME_OTP: ThemeType = 25;
pub const ThemeType_THEME_PRP: ThemeType = 26;
pub const ThemeType_THEME_ROUT: ThemeType = 27;
pub const ThemeType_THEME_HEART: ThemeType = 28;
pub const ThemeType_THEME_STOPTHEM: ThemeType = 29;
pub const ThemeType_THEME_TROUBLE: ThemeType = 30;
pub const ThemeType_THEME_WARFARE: ThemeType = 31;
pub const ThemeType_THEME_BFEARED: ThemeType = 32;
pub const ThemeType_THEME_IAM: ThemeType = 33;
pub const ThemeType_THEME_WIN1: ThemeType = 34;
pub const ThemeType_THEME_MAP1: ThemeType = 35;
pub const ThemeType_THEME_VALKYRIE: ThemeType = 36;
pub const ThemeType_THEME_COUNT: ThemeType = 37;
pub const ThemeType_THEME_LAST: ThemeType = 32;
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
    pub ScoreVolume: u8,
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
pub struct SpecialClass {
    pub IsVariation: bool,
    pub IsJurassic: bool,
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
    pub Variation: bool,
    pub Repeat: bool,
    pub Available: bool,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ThemeClass {
    Current: i32,
    Score: ThemeType,
    Pending: ThemeType,
}
impl ThemeClass {
    pub unsafe fn Max_Themes(this: *mut Self) -> i32 {
        return (ThemeType_THEME_COUNT as i32);
    }
    pub unsafe fn What_Is_Playing(this: *mut Self) -> ThemeType {
        return (*this).Score;
    }
    pub unsafe fn Fade_Out(this: *mut Self) {
        (unsafe { ThemeClass::Queue_Song(this, ThemeType_THEME_NONE) });
    }
}
impl DefaultConstructibleUnsafe for ThemeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Current).write(0_i32);
        (&raw mut (*this).Score).write((0 as libc::c_char));
        (&raw mut (*this).Pending).write((0 as libc::c_char));
        (*this).Current = -1_i32;
        (*this).Score = ThemeType_THEME_NONE;
        (*this).Pending = ThemeType_THEME_NONE;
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
static mut _themes_18: std::cell::LazyCell<[ThemeClass_ThemeControl; 37]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            ThemeClass_ThemeControl {
                Name: c"AIRSTRIK".as_ptr(),
                Fullname: 627,
                Scenario: 0,
                Duration: 200,
                Normal: false,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"80MX226M".as_ptr(),
                Fullname: 716,
                Scenario: 0,
                Duration: 248,
                Normal: false,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"CHRG226M".as_ptr(),
                Fullname: 712,
                Scenario: 0,
                Duration: 256,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"CREP226M".as_ptr(),
                Fullname: 715,
                Scenario: 0,
                Duration: 222,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"DRIL226M".as_ptr(),
                Fullname: 717,
                Scenario: 0,
                Duration: 272,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"DRON226M".as_ptr(),
                Fullname: 713,
                Scenario: 0,
                Duration: 275,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"FIST226M".as_ptr(),
                Fullname: 714,
                Scenario: 0,
                Duration: 212,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"RECN226M".as_ptr(),
                Fullname: 719,
                Scenario: 0,
                Duration: 261,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"VOIC226M".as_ptr(),
                Fullname: 720,
                Scenario: 0,
                Duration: 306,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"HEAVYG".as_ptr(),
                Fullname: 628,
                Scenario: 0,
                Duration: 180,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"J1".as_ptr(),
                Fullname: 629,
                Scenario: 4,
                Duration: 187,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"JDI_V2".as_ptr(),
                Fullname: 630,
                Scenario: 5,
                Duration: 183,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"RADIO".as_ptr(),
                Fullname: 631,
                Scenario: 6,
                Duration: 183,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"RAIN".as_ptr(),
                Fullname: 632,
                Scenario: 7,
                Duration: 156,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"AOI".as_ptr(),
                Fullname: 191,
                Scenario: 0,
                Duration: 168,
                Normal: true,
                Variation: true,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"CCTHANG".as_ptr(),
                Fullname: 201,
                Scenario: 12,
                Duration: 193,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"DIE".as_ptr(),
                Fullname: 205,
                Scenario: 11,
                Duration: 162,
                Normal: false,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"FWP".as_ptr(),
                Fullname: 204,
                Scenario: 10,
                Duration: 53,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"IND".as_ptr(),
                Fullname: 193,
                Scenario: 1,
                Duration: 175,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"IND2".as_ptr(),
                Fullname: 633,
                Scenario: 1,
                Duration: 38,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"JUSTDOIT".as_ptr(),
                Fullname: 197,
                Scenario: 9,
                Duration: 142,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"LINEFIRE".as_ptr(),
                Fullname: 198,
                Scenario: 8,
                Duration: 125,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"MARCH".as_ptr(),
                Fullname: 199,
                Scenario: 7,
                Duration: 157,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"TARGET".as_ptr(),
                Fullname: 207,
                Scenario: 0,
                Duration: 173,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"NOMERCY".as_ptr(),
                Fullname: 206,
                Scenario: 2,
                Duration: 204,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"OTP".as_ptr(),
                Fullname: 195,
                Scenario: 3,
                Duration: 182,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"PRP".as_ptr(),
                Fullname: 196,
                Scenario: 4,
                Duration: 211,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"ROUT".as_ptr(),
                Fullname: 194,
                Scenario: 12,
                Duration: 121,
                Normal: false,
                Variation: true,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"HEART".as_ptr(),
                Fullname: 634,
                Scenario: 5,
                Duration: 206,
                Normal: false,
                Variation: true,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"STOPTHEM".as_ptr(),
                Fullname: 200,
                Scenario: 0,
                Duration: 190,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"TROUBLE".as_ptr(),
                Fullname: 192,
                Scenario: 6,
                Duration: 191,
                Normal: true,
                Variation: true,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"WARFARE".as_ptr(),
                Fullname: 203,
                Scenario: 0,
                Duration: 182,
                Normal: true,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"BEFEARED".as_ptr(),
                Fullname: 202,
                Scenario: 13,
                Duration: 164,
                Normal: false,
                Variation: true,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"I_AM".as_ptr(),
                Fullname: 208,
                Scenario: 6,
                Duration: 161,
                Normal: false,
                Variation: false,
                Repeat: false,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"WIN1".as_ptr(),
                Fullname: 209,
                Scenario: 0,
                Duration: 41,
                Normal: false,
                Variation: true,
                Repeat: true,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"MAP1".as_ptr(),
                Fullname: 209,
                Scenario: 0,
                Duration: 61,
                Normal: false,
                Variation: false,
                Repeat: true,
                Available: true,
            },
            ThemeClass_ThemeControl {
                Name: c"VALKYRIE".as_ptr(),
                Fullname: 645,
                Scenario: 0,
                Duration: 306,
                Normal: false,
                Variation: false,
                Repeat: true,
                Available: true,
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
        if ((theme as i32) != (ThemeType_THEME_NONE as i32)) {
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
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).ScoreVolume != 0))
                && (!((unsafe { ThemeClass::Still_Playing(this) }) != 0)))
                && (((*this).Pending as i32) != (ThemeType_THEME_NONE as i32))
            {
                if (((*this).Pending as i32) == (ThemeType_THEME_PICK_ANOTHER as i32)) {
                    (*this).Pending = (unsafe {
                        let _index: ThemeType = (*this).Score;
                        ThemeClass::Next_Song(this, _index)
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
    pub unsafe fn Next_Song(this: *mut Self, mut theme: ThemeType) -> ThemeType {
        if ((theme as i32) == (ThemeType_THEME_NONE as i32)) {
            theme = (unsafe { ThemeClass::Next_Song(this, ThemeType_THEME_PICK_ANOTHER) });
        } else {
            if ((theme as i32) == (ThemeType_THEME_PICK_ANOTHER as i32))
                || ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                    [(theme) as usize]
                    .Repeat))
                    && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2))
                        .IsScoreRepeat
                        != 0)))
            {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).IsScoreShuffle != 0)
                {
                    let mut newtheme: ThemeType = (0 as libc::c_char);
                    let mut __do_while = true;
                    'loop_: while __do_while
                        || (((newtheme as i32) == (theme as i32))
                            || (!(unsafe {
                                ThemeClass::Is_Allowed((this).cast_const(), newtheme)
                            })))
                    {
                        __do_while = false;
                        newtheme = (unsafe {
                            Sim_Random_Pick_17(ThemeType_THEME_FIRST, ThemeType_THEME_LAST)
                        });
                    }
                    theme = newtheme;
                } else {
                    let mut __do_while = true;
                    'loop_: while __do_while
                        || (!(unsafe { ThemeClass::Is_Allowed((this).cast_const(), theme) }))
                    {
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
        }
        return (theme);
    }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: ThemeType) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5))))
            && ((((*this).Pending as i32) == (ThemeType_THEME_NONE as i32))
                || (((*this).Pending as i32) == (ThemeType_THEME_PICK_ANOTHER as i32)))
        {
            if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).ScoreVolume != 0))
                && ((theme as i32) != (ThemeType_THEME_NONE as i32))
            {
                return;
            }
            (*this).Pending = theme;
            (unsafe { Fade_Sample_21((*this).Current, (anon_19_THEME_DELAY as i32)) });
        }
    }
}
impl ThemeClass {
    pub unsafe fn Play_Song(this: *mut Self, mut theme: ThemeType) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5))))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).ScoreVolume != 0)
        {
            (unsafe { ThemeClass::Stop(this) });
            (*this).Score = theme;
            if ((theme as i32) >= (ThemeType_THEME_FIRST as i32)) {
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize]
            .Variation)
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsVariation)
        {
            (unsafe {
                _makepath_10(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut name_23)).as_mut_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize]
                        .Name,
                    c".VAR".as_ptr(),
                )
            });
            object_unsafe!(
                file,
                CCFileClass(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut name_23)).as_mut_ptr())
                        .cast_const()
                )
            );
            if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
                return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut name_23))
                    [(0) as usize] as *mut libc::c_char)
                    as *const libc::c_char);
            }
        }
        (unsafe {
            _makepath_10(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut name_23)).as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(theme) as usize].Name,
                c".AUD".as_ptr(),
            )
        });
        return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut name_23))[(0) as usize]
            as *mut libc::c_char) as *const libc::c_char);
    }
}
static mut name_23: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
impl ThemeClass {
    pub unsafe fn Track_Length(this: *mut Self, mut theme: ThemeType) -> i32 {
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_4)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5)))
        {
            if (((*this).Current) != (-1_i32)) {
                (unsafe { Stop_Sample_24((*this).Current) });
                (*this).Current = -1_i32;
                (*this).Score = ThemeType_THEME_NONE;
                (*this).Pending = ThemeType_THEME_NONE;
            }
        }
    }
}
impl ThemeClass {
    pub unsafe fn Still_Playing(this: *mut Self) -> i32 {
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
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(index) as usize]
            .Available)
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))[(index) as usize]
                .Normal)
                || ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6))
                    .IsVariation)
                    && ((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                        [(index) as usize]
                        .Variation))
                    && ((index as i32) != (ThemeType_THEME_WIN1 as i32)))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_8))
                        != (0))
                        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                            [(index) as usize]
                            .Scenario)
                            <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_7))
                                as i32))))
                    && (((index as i32) != (ThemeType_THEME_J1 as i32))
                        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6))
                            .IsJurassic)))));
    }
}
impl ThemeClass {
    pub unsafe fn From_Name(this: *mut Self, mut name: *const libc::c_char) -> ThemeType {
        if (!(name).is_null()) && ((libc::strlen(name)) > (0_usize)) {
            let mut theme: ThemeType = (0 as libc::c_char);
            theme = ThemeType_THEME_FIRST;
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
            theme = ThemeType_THEME_FIRST;
            'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                'for_body: {
                    if !((unsafe {
                        CNC_strstr_12(
                            (unsafe {
                                Text_String_13(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _themes_18))
                                        [(theme) as usize]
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _themes_18);
}
