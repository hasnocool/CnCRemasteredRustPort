use std::ffi::{c_char};
pub type ThemeType = c_char;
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
pub unsafe fn operator_inc_0(mut value: *mut ThemeType) -> ThemeType {
    (*value) = ((((*value) as i32) + (1)) as ThemeType);
    return (*value);
}
pub unsafe fn operator_post_inc_1(mut value: *mut ThemeType, mut _a1: i32) -> ThemeType {
    let mut old: ThemeType = (*value);
    (*value) = ((((*value) as i32) + (1)) as ThemeType);
    return old;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GameOptionsClass {
    pub ScoreVolume: u8,
    pub IsScoreRepeat: u32,
    pub IsScoreShuffle: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsVariation: bool,
    pub IsJurassic: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCFileClass {
    pub Name: *const c_char,
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Name).write(std::ptr::null());
        (*this).Name = filename;
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return (unsafe { crate::rec_file_available((*this).Name) });
    }
}
pub unsafe fn _makepath_10(
    mut path: *mut c_char,
    mut _a1: *const c_char,
    mut _a2: *const c_char,
    mut fname: *const c_char,
    mut ext: *const c_char,
) {
    let mut out: *mut c_char = path;
    'loop_: while ((*fname) != 0) {
        (*out.postfix_inc()) = (*fname.postfix_inc());
    }
    'loop_: while ((*ext) != 0) {
        (*out.postfix_inc()) = (*ext.postfix_inc());
    }
    (*out) = ('\0' as c_char);
}
pub unsafe fn stricmp_11(mut first: *const c_char, mut second: *const c_char) -> i32 {
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: i32 = (((*first.postfix_inc()) as u8) as i32);
        let mut b: i32 = (((*second.postfix_inc()) as u8) as i32);
        if ((a) >= (('A' as c_char) as i32)) && ((a) <= (('Z' as c_char) as i32)) {
            a += ((('a' as c_char) as i32) - (('A' as c_char) as i32));
        }
        if ((b) >= (('A' as c_char) as i32)) && ((b) <= (('Z' as c_char) as i32)) {
            b += ((('a' as c_char) as i32) - (('A' as c_char) as i32));
        }
        if ((a) != (b)) {
            return ((a) - (b));
        }
    }
    return ((((*first) as u8) as i32) - (((*second) as u8) as i32));
}
pub unsafe fn CNC_strstr_12(
    mut text: *const c_char,
    mut sub: *const c_char,
) -> *const c_char {
    if (((*sub) as i32) == (('\0' as c_char) as i32)) {
        return text;
    }
    'loop_: while ((*text) != 0) {
        let mut a: *const c_char = text;
        let mut b: *const c_char = sub;
        'loop__2: while (((*a) != 0) && ((*b) != 0)) && (((*a) as i32) == ((*b) as i32)) {
            a.postfix_inc();
            b.postfix_inc();
        }
        if (((*b) as i32) == (('\0' as c_char) as i32)) {
            return text;
        }
        text.postfix_inc();
    }
    return std::ptr::null();
}
pub unsafe fn Text_String_13(mut string: i32) -> *const c_char {
    let mut out: *mut c_char =
        (*buffer_14_get_mut()).as_mut_ptr();
    let mut value: i32 = string;
    if ((value) < (0)) {
        (*out.postfix_inc()) = ('-' as c_char);
        value = -value;
    }
    let mut digits: [c_char; 12] = [(0 as c_char); 12];
    let mut count: i32 = 0;
    if ((value) == (0)) {
        digits[(count.postfix_inc()) as usize] = ('0' as c_char);
    }
    'loop_: while (value != 0) {
        digits[(count.postfix_inc()) as usize] =
            (((('0' as c_char) as i32) + ((value) % (10))) as c_char);
        value /= 10;
    }
    'loop_: while (count != 0) {
        (*out.postfix_inc()) = digits[((count.prefix_dec_deref())) as usize];
    }
    (*out) = ('\0' as c_char);
    return ((*buffer_14_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_14_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_14_SyncCell<T> {}
unsafe impl<T> Send for buffer_14_SyncCell<T> {}

unsafe fn __static_init_buffer_14() -> buffer_14_SyncCell<[c_char; 32]> {
    buffer_14_SyncCell(unsafe {  [(0 as c_char); 32] 
    })
}

/// The static, initialised exactly once.
pub static buffer_14: std::sync::OnceLock<buffer_14_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_14_get() -> &'static [c_char; 32] {
    &buffer_14.get_or_init(|| unsafe { __static_init_buffer_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_14_get_mut() -> &'static mut [c_char; 32] {
    let cell = buffer_14.get_or_init(|| unsafe { __static_init_buffer_14() });
    &mut (*(cell as *const buffer_14_SyncCell<[c_char; 32]> as *mut buffer_14_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn CNC_Random_Pick_15(mut low: i32, mut high: i32) -> i32 {
    (*seed_16_get_mut()) =
        ((*seed_16_get_mut())
            .wrapping_mul((1103515245_u32 as u32)))
        .wrapping_add((12345_u32 as u32));
    let mut span: u32 = ((((high) - (low)) + (1)) as u32);
    return ((low)
        + ((((*seed_16_get_mut()) >> (16)).wrapping_rem(span))
            as i32));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct seed_16_SyncCell<T>(T);
impl<T> std::ops::Deref for seed_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for seed_16_SyncCell<T> {}
unsafe impl<T> Send for seed_16_SyncCell<T> {}

unsafe fn __static_init_seed_16() -> seed_16_SyncCell<u32> {
    seed_16_SyncCell(unsafe {  12345_u32 
    })
}

/// The static, initialised exactly once.
pub static seed_16: std::sync::OnceLock<seed_16_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn seed_16_get() -> &'static u32 {
    &seed_16.get_or_init(|| unsafe { __static_init_seed_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn seed_16_get_mut() -> &'static mut u32 {
    let cell = seed_16.get_or_init(|| unsafe { __static_init_seed_16() });
    &mut (*(cell as *const seed_16_SyncCell<u32> as *mut seed_16_SyncCell<u32>)).0
}
pub unsafe fn Sim_Random_Pick_17(mut a: ThemeType, mut b: ThemeType) -> ThemeType {
    return ((unsafe { CNC_Random_Pick_15((a as i32), (b as i32)) }) as ThemeType);
}
pub type anon_19 = u32;
pub const anon_19_THEME_DELAY: anon_19 = 60;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass_ThemeControl {
    pub Name: *const c_char,
    pub Fullname: i32,
    pub Scenario: i32,
    pub Duration: i32,
    pub Normal: bool,
    pub Variation: bool,
    pub Repeat: bool,
    pub Available: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ThemeClass {
    pub Current: i32,
    pub Score: ThemeType,
    pub Pending: ThemeType,
}
impl ThemeClass {
    /// `ThemeClass::ThemeClass(void)` (`THEME.CPP:138-143`): no score
    /// is playing and nothing is queued.
    pub unsafe fn construct(this: *mut Self) {
        (*this).Current = -1_i32;
        (*this).Score = ThemeType_THEME_NONE;
        (*this).Pending = ThemeType_THEME_NONE;
    }
pub unsafe fn Max_Themes(this: *mut Self) -> i32 {
        return (ThemeType_THEME_COUNT as i32);
    }
pub unsafe fn What_Is_Playing(this: *mut Self) -> ThemeType {
        return (*this).Score;
    }
pub unsafe fn Fade_Out(this: *mut Self) {
        (unsafe { ThemeClass::Queue_Song(this, ThemeType_THEME_NONE) });
    }
pub unsafe fn Base_Name(this: *const Self, mut theme: ThemeType) -> *const c_char {
        if ((theme as i32) != (ThemeType_THEME_NONE as i32)) {
            return ((*_themes_18_get_mut())
                [(theme) as usize]
                .Name);
        }
        return (c"No theme").as_ptr();
    }
pub unsafe fn Full_Name(this: *const Self, mut theme: ThemeType) -> *const c_char {
        if ((theme as i32) != (ThemeType_THEME_NONE as i32)) {
            return (unsafe {
                Text_String_13(
                    (*_themes_18_get_mut())[(theme) as usize]
                        .Fullname,
                )
            });
        }
        return std::ptr::null();
    }
pub unsafe fn AI(this: *mut Self) {
        if (crate::sample_type() != 0)
            && (!crate::debug_quiet())
        {
            if ((crate::scores_present()
                && ((*crate::options()).ScoreVolume != 0))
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
            (unsafe { crate::rec_sound_callback() });
        }
    }
pub unsafe fn Next_Song(this: *mut Self, mut theme: ThemeType) -> ThemeType {
        if ((theme as i32) == (ThemeType_THEME_NONE as i32)) {
            theme = (unsafe { ThemeClass::Next_Song(this, ThemeType_THEME_PICK_ANOTHER) });
        } else {
            if ((theme as i32) == (ThemeType_THEME_PICK_ANOTHER as i32))
                || ((!((*_themes_18_get_mut())
                    [(theme) as usize]
                    .Repeat))
                    && (!((*crate::options())
                        .IsScoreRepeat
                        != 0)))
            {
                if ((*crate::options()).IsScoreShuffle != 0)
                {
                    let mut newtheme: ThemeType = (0 as c_char);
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
pub unsafe fn Queue_Song(this: *mut Self, mut theme: ThemeType) {
        if ((crate::scores_present()
            && (crate::sample_type() != 0))
            && (!crate::debug_quiet()))
            && ((((*this).Pending as i32) == (ThemeType_THEME_NONE as i32))
                || (((*this).Pending as i32) == (ThemeType_THEME_PICK_ANOTHER as i32)))
        {
            if (!((*crate::options()).ScoreVolume != 0))
                && ((theme as i32) != (ThemeType_THEME_NONE as i32))
            {
                return;
            }
            (*this).Pending = theme;
            (unsafe { crate::rec_fade((*this).Current, (anon_19_THEME_DELAY as i32)) });
        }
    }
pub unsafe fn Play_Song(this: *mut Self, mut theme: ThemeType) -> i32 {
        if ((crate::scores_present()
            && (crate::sample_type() != 0))
            && (!crate::debug_quiet()))
            && ((*crate::options()).ScoreVolume != 0)
        {
            (unsafe { ThemeClass::Stop(this) });
            (*this).Score = theme;
            if ((theme as i32) >= (ThemeType_THEME_FIRST as i32)) {
                (*this).Current = (unsafe {
                    crate::rec_stream(
                        (unsafe { ThemeClass::Theme_File_Name(theme) }),
                        255,
                        true,
                    )
                });
            }
        }
        return ((*this).Current);
    }
unsafe fn Theme_File_Name(mut theme: ThemeType) -> *const c_char {
        if ((*_themes_18_get_mut())[(theme) as usize]
            .Variation)
            && ((*crate::special()).IsVariation)
        {
            (unsafe {
                _makepath_10(
                    (*name_23_get_mut()).as_mut_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    (*_themes_18_get_mut())[(theme) as usize]
                        .Name,
                    c".VAR".as_ptr(),
                )
            });
            let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct(&raw mut file, 
                    ((*name_23_get_mut()).as_mut_ptr())
                        .cast_const()
                );
            if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
                return ((&mut (*name_23_get_mut())
                    [(0) as usize] as *mut c_char)
                    as *const c_char);
            }
        }
        (unsafe {
            _makepath_10(
                (*name_23_get_mut()).as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                (*_themes_18_get_mut())[(theme) as usize].Name,
                c".AUD".as_ptr(),
            )
        });
        return ((&mut (*name_23_get_mut())[(0) as usize]
            as *mut c_char) as *const c_char);
    }
pub unsafe fn Track_Length(this: *mut Self, mut theme: ThemeType) -> i32 {
        if ((theme as u32) < (ThemeType_THEME_COUNT as u32)) {
            return ((*_themes_18_get_mut())
                [(theme) as usize]
                .Duration);
        }
        return (0);
    }
pub unsafe fn Stop(this: *mut Self) {
        if (crate::scores_present()
            && (crate::sample_type() != 0))
            && (!crate::debug_quiet())
        {
            if (((*this).Current) != (-1_i32)) {
                (unsafe { crate::rec_stop((*this).Current) });
                (*this).Current = -1_i32;
                (*this).Score = ThemeType_THEME_NONE;
                (*this).Pending = ThemeType_THEME_NONE;
            }
        }
    }
pub unsafe fn Still_Playing(this: *mut Self) -> i32 {
        if ((crate::scores_present()
            && (crate::sample_type() != 0))
            && (((*this).Current) != (-1_i32)))
            && (!crate::debug_quiet())
        {
            return (unsafe { crate::sample_status((*this).Current) });
        }
        return ((false) as i32);
    }
pub unsafe fn Is_Allowed(this: *const Self, mut index: ThemeType) -> bool {
        return (((*_themes_18_get_mut())[(index) as usize]
            .Available)
            && (((*_themes_18_get_mut())[(index) as usize]
                .Normal)
                || ((((((*crate::special())
                    .IsVariation)
                    && ((*_themes_18_get_mut())
                        [(index) as usize]
                        .Variation))
                    && ((index as i32) != (ThemeType_THEME_WIN1 as i32)))
                    && ((crate::game_to_play()
                        != (0))
                        || (((*_themes_18_get_mut())
                            [(index) as usize]
                            .Scenario)
                            <= (crate::scenario()
                                as i32))))
                    && (((index as i32) != (ThemeType_THEME_J1 as i32))
                        || ((*crate::special())
                            .IsJurassic)))));
    }
pub unsafe fn From_Name(this: *mut Self, mut name: *const c_char) -> ThemeType {
        if (!(name).is_null()) && ((cnc_strlen(name)) > (0_usize)) {
            let mut theme: ThemeType = (0 as c_char);
            theme = ThemeType_THEME_FIRST;
            'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_11(
                            (*_themes_18_get_mut())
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
                                    (*_themes_18_get_mut())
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
pub unsafe fn Scan() {
        {
            let mut theme: ThemeType = ThemeType_THEME_FIRST;
            'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                'for_body: {
                    {
                        let mut __tmp_0: CCFileClass = std::mem::zeroed();
                        (*_themes_18_get_mut())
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
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _themes_18_SyncCell<T>(T);
impl<T> std::ops::Deref for _themes_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _themes_18_SyncCell<T> {}
unsafe impl<T> Send for _themes_18_SyncCell<T> {}

unsafe fn __static_init__themes_18() -> _themes_18_SyncCell<[ThemeClass_ThemeControl; 37]> {
    _themes_18_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static _themes_18: std::sync::OnceLock<_themes_18_SyncCell<[ThemeClass_ThemeControl; 37]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _themes_18_get() -> &'static [ThemeClass_ThemeControl; 37] {
    &_themes_18.get_or_init(|| unsafe { __static_init__themes_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _themes_18_get_mut() -> &'static mut [ThemeClass_ThemeControl; 37] {
    let cell = _themes_18.get_or_init(|| unsafe { __static_init__themes_18() });
    &mut (*(cell as *const _themes_18_SyncCell<[ThemeClass_ThemeControl; 37]> as *mut _themes_18_SyncCell<[ThemeClass_ThemeControl; 37]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct name_23_SyncCell<T>(T);
impl<T> std::ops::Deref for name_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for name_23_SyncCell<T> {}
unsafe impl<T> Send for name_23_SyncCell<T> {}

unsafe fn __static_init_name_23() -> name_23_SyncCell<[c_char; 512]> {
    name_23_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static name_23: std::sync::OnceLock<name_23_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn name_23_get() -> &'static [c_char; 512] {
    &name_23.get_or_init(|| unsafe { __static_init_name_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn name_23_get_mut() -> &'static mut [c_char; 512] {
    let cell = name_23.get_or_init(|| unsafe { __static_init_name_23() });
    &mut (*(cell as *const name_23_SyncCell<[c_char; 512]> as *mut name_23_SyncCell<[c_char; 512]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *_themes_18_get();
}
