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
pub unsafe fn Cardinal_To_Fixed_0(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return ((65535) as u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_1(mut base: u32, mut fixed: u32) -> u32 {
    let mut result: u32 = (base).wrapping_mul(fixed);
    result = (result).wrapping_add(128_u32);
    if (((result) & (4278190080_u32)) != 0) {
        return ((65535) as u32);
    }
    return ((result) >> (8));
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    Name: *const libc::c_char,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).Name).write(std::ptr::null());
        (unsafe { CCFileClass::Set_Name(this, name) });
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write(std::ptr::null());
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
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
pub struct SpecialClass {
    pub IsNamed: u8,
    pub IsThreePoint: u8,
    pub IsSeparate: u8,
    pub IsMCVDeploy: u8,
    pub IsRoad: u8,
    pub IsTreeTarget: u8,
    pub IsDefenderAdvantage: u8,
    pub IsVariation: u8,
    pub IsSmartDefense: u8,
    pub IsScatter: u8,
    pub IsGross: u8,
    pub IsJuvenile: u8,
    pub IsScrollMod: u8,
}
pub type anon_10 = u32;
pub const anon_10_MAX_SCROLL_SETTING: anon_10 = 7;
pub const anon_10_MAX_SPEED_SETTING: anon_10 = 7;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OptionsClass {
    pub GameSpeed: u32,
    pub ScrollRate: i32,
    pub Brightness: u8,
    pub Volume: u8,
    pub ScoreVolume: u8,
    pub Contrast: u8,
    pub Color: u8,
    pub Tint: u8,
    pub AutoScroll: u32,
    pub IsScoreRepeat: u32,
    pub IsScoreShuffle: u32,
    pub IsDeathAnnounce: u32,
    pub IsFreeScroll: u32,
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameSpeed).write(0_u32);
        (&raw mut (*this).ScrollRate).write(0_i32);
        (&raw mut (*this).Brightness).write(0_u8);
        (&raw mut (*this).Volume).write(0_u8);
        (&raw mut (*this).ScoreVolume).write(0_u8);
        (&raw mut (*this).Contrast).write(0_u8);
        (&raw mut (*this).Color).write(0_u8);
        (&raw mut (*this).Tint).write(0_u8);
        (&raw mut (*this).AutoScroll).write(0_u32);
        (&raw mut (*this).IsScoreRepeat).write(0_u32);
        (&raw mut (*this).IsScoreShuffle).write(0_u32);
        (&raw mut (*this).IsDeathAnnounce).write(0_u32);
        (&raw mut (*this).IsFreeScroll).write(0_u32);
        (*this).GameSpeed = (((60) / (15)) as u32);
        (*this).ScrollRate = ((60) / (15));
        (*this).Volume = 224_u8;
        (*this).ScoreVolume = 144_u8;
        (*this).Contrast = 128_u8;
        (*this).Color = 128_u8;
        (*this).Contrast = 128_u8;
        (*this).Tint = 128_u8;
        (*this).Brightness = 128_u8;
        (*this).AutoScroll = (true as u32);
        (*this).IsDeathAnnounce = (false as u32);
        (*this).IsScoreRepeat = (false as u32);
        (*this).IsScoreShuffle = (false as u32);
        (*this).IsFreeScroll = (false as u32);
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl OptionsClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { Set_Score_Vol_11(((*this).ScoreVolume as i32)) });
    }
}
impl OptionsClass {
    pub unsafe fn Process(this: *mut Self) {}
}
impl OptionsClass {
    pub unsafe fn Set_Shuffle(this: *mut Self, mut on: i32) {
        (*this).IsScoreShuffle = (on as u32);
    }
}
impl OptionsClass {
    pub unsafe fn Set_Repeat(this: *mut Self, mut on: i32) {
        (*this).IsScoreRepeat = (on as u32);
    }
}
impl OptionsClass {
    pub unsafe fn Set_Score_Volume(this: *mut Self, mut volume: i32) {
        volume = (if ((volume) < (0)) {
            (0)
        } else {
            (if ((volume) > (255)) { (255) } else { (volume) })
        });
        (*this).ScoreVolume = (volume as u8);
        (unsafe { Set_Score_Vol_11(((*this).ScoreVolume as i32)) });
    }
}
impl OptionsClass {
    pub unsafe fn Set_Sound_Volume(this: *mut Self, mut volume: i32, mut feedback: i32) {
        volume = (if ((volume) < (0)) {
            (0)
        } else {
            (if ((volume) > (255)) { (255) } else { (volume) })
        });
        (*this).Volume = (volume as u8);
        if (feedback != 0) {
            (unsafe { Sound_Effect_12(5, std::ptr::null_mut()) });
        }
    }
}
impl OptionsClass {
    pub unsafe fn Set_Brightness(this: *mut Self, mut brightness: i32) {
        (*this).Brightness = (((64_u32)
            .wrapping_add((unsafe { Fixed_To_Cardinal_1(128_u32, (brightness as u32)) })))
            as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)).as_mut_ptr()
                    as *mut ::libc::c_void),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                    as *mut ::libc::c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_2)) != 0) {
            (unsafe {
                Set_Palette_13(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                        as *mut ::libc::c_void),
                )
            });
        }
    }
}
impl OptionsClass {
    pub unsafe fn Get_Brightness(this: *const Self) -> i32 {
        return ((unsafe {
            Cardinal_To_Fixed_0(128_u32, ((((*this).Brightness as i32) - (64)) as u32))
        }) as i32);
    }
}
impl OptionsClass {
    pub unsafe fn Set_Color(this: *mut Self, mut color: i32) {
        (*this).Color = (color as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)).as_mut_ptr()
                    as *mut ::libc::c_void),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                    as *mut ::libc::c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_2)) != 0) {
            (unsafe {
                Set_Palette_13(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                        as *mut ::libc::c_void),
                )
            });
        }
    }
}
impl OptionsClass {
    pub unsafe fn Get_Color(this: *const Self) -> i32 {
        return (((*this).Color) as i32);
    }
}
impl OptionsClass {
    pub unsafe fn Set_Contrast(this: *mut Self, mut contrast: i32) {
        (*this).Contrast = (((64_u32)
            .wrapping_add((unsafe { Fixed_To_Cardinal_1(128_u32, (contrast as u32)) })))
            as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)).as_mut_ptr()
                    as *mut ::libc::c_void),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                    as *mut ::libc::c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_2)) != 0) {
            (unsafe {
                Set_Palette_13(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                        as *mut ::libc::c_void),
                )
            });
        }
    }
}
impl OptionsClass {
    pub unsafe fn Get_Contrast(this: *const Self) -> i32 {
        return ((unsafe {
            Cardinal_To_Fixed_0(128_u32, ((((*this).Contrast as i32) - (64)) as u32))
        }) as i32);
    }
}
impl OptionsClass {
    pub unsafe fn Set_Tint(this: *mut Self, mut tint: i32) {
        (*this).Tint = (tint as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)).as_mut_ptr()
                    as *mut ::libc::c_void),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                    as *mut ::libc::c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_2)) != 0) {
            (unsafe {
                Set_Palette_13(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                        as *mut ::libc::c_void),
                )
            });
        }
    }
}
impl OptionsClass {
    pub unsafe fn Get_Tint(this: *const Self) -> i32 {
        return (((*this).Tint) as i32);
    }
}
impl OptionsClass {
    unsafe fn Adjust_Palette(
        this: *const Self,
        mut oldpal: *mut ::libc::c_void,
        mut newpal: *mut ::libc::c_void,
        mut brightness: u8,
        mut color: u8,
        mut tint: u8,
        mut contrast: u8,
    ) {
    }
}
impl OptionsClass {
    pub unsafe fn Load_Settings(this: *mut Self) {
        let mut buffer: *mut libc::c_char = std::ptr::null_mut();
        buffer = (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_5)).as_mut_ptr();
        {
            let mut __tmp_0 = { (buffer as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in
                0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_6)) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
        object_unsafe!(file, CCFileClass::construct_1(c"CONQUER.INI".as_ptr()));
        if !((unsafe { CCFileClass::Is_Available(&raw mut file) }) != 0) {
            return;
        } else {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (buffer as *mut ::libc::c_void),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_6)) - (1)),
                )
            });
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        (*this).GameSpeed = ((unsafe {
            WWGetPrivateProfileInt_14(
                c"Options".as_ptr(),
                c"GameSpeed".as_ptr(),
                4,
                (buffer).cast_const(),
            )
        }) as u32);
        (*this).ScrollRate = (unsafe {
            WWGetPrivateProfileInt_14(
                c"Options".as_ptr(),
                c"ScrollRate".as_ptr(),
                4,
                (buffer).cast_const(),
            )
        });
        (unsafe {
            OptionsClass::Set_Brightness(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"Brightness".as_ptr(),
                        128,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (unsafe {
            OptionsClass::Set_Sound_Volume(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"Volume".as_ptr(),
                        160,
                        (buffer).cast_const(),
                    )
                }),
                (false as i32),
            )
        });
        (unsafe {
            OptionsClass::Set_Score_Volume(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"ScoreVolume".as_ptr(),
                        255,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (unsafe {
            OptionsClass::Set_Contrast(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"Contrast".as_ptr(),
                        128,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (unsafe {
            OptionsClass::Set_Color(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"Color".as_ptr(),
                        128,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (unsafe {
            OptionsClass::Set_Tint(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"Tint".as_ptr(),
                        128,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (*this).AutoScroll = ((unsafe {
            WWGetPrivateProfileInt_14(
                c"Options".as_ptr(),
                c"AutoScroll".as_ptr(),
                1,
                (buffer).cast_const(),
            )
        }) as u32);
        (unsafe {
            OptionsClass::Set_Repeat(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"IsScoreRepeat".as_ptr(),
                        0,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (unsafe {
            OptionsClass::Set_Shuffle(
                this,
                (unsafe {
                    WWGetPrivateProfileInt_14(
                        c"Options".as_ptr(),
                        c"IsScoreShuffle".as_ptr(),
                        0,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (*this).IsDeathAnnounce = ((unsafe {
            WWGetPrivateProfileInt_14(
                c"Options".as_ptr(),
                c"DeathAnnounce".as_ptr(),
                0,
                (buffer).cast_const(),
            )
        }) as u32);
        (*this).IsFreeScroll = ((unsafe {
            WWGetPrivateProfileInt_14(
                c"Options".as_ptr(),
                c"FreeScrolling".as_ptr(),
                0,
                (buffer).cast_const(),
            )
        }) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SlowPalette_9)) = (unsafe {
            WWGetPrivateProfileInt_14(
                c"Options".as_ptr(),
                c"SlowPalette".as_ptr(),
                1,
                (buffer).cast_const(),
            )
        });
        let mut workbuf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"TrueNames".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2980267061_u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsNamed = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Players".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2628766011_u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_8)) = 6;
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Rotation".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) == (55912596)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsThreePoint = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Helipad".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) == (1407970492)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsSeparate = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"MCV".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) == (273543439)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsMCVDeploy = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Bibs".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (4152785904_u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsRoad = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"TreeTarget".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) == (11234287)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsTreeTarget = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Combat".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (3696739506_u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsDefenderAdvantage =
                (false as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Scores".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) == (2145266739)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsVariation = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"CombatIQ".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2654503352_u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsSmartDefense =
                (true as u8);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsScatter = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Overrun".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) == (1319304159)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsGross = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Sounds".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2897579873_u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsJuvenile = (true as u8);
        }
        (unsafe {
            let _output: *mut libc::c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            WWGetPrivateProfileString_15(
                c"Options".as_ptr(),
                c"Scrolling".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { Obfuscate_16((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (3229920898_u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_7)).IsScrollMod = (true as u8);
        }
    }
}
impl OptionsClass {
    pub unsafe fn Save_Settings(this: *mut Self) {
        let mut buffer: *mut libc::c_char = std::ptr::null_mut();
        object_unsafe!(file, CCFileClass);
        buffer = (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_5)).as_mut_ptr();
        {
            let mut __tmp_1 = { (buffer as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in
                0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_6)) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_1
        };
        (unsafe { CCFileClass::Set_Name(&raw mut file, c"CONQUER.INI".as_ptr()) });
        if ((unsafe { CCFileClass::Is_Available(&raw mut file) }) != 0) {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (buffer as *mut ::libc::c_void),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_6)) - (1)),
                )
            });
        }
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"GameSpeed".as_ptr(),
                ((*this).GameSpeed as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"ScrollRate".as_ptr(),
                (*this).ScrollRate,
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"Brightness".as_ptr(),
                ((*this).Brightness as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"Volume".as_ptr(),
                ((*this).Volume as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"ScoreVolume".as_ptr(),
                ((*this).ScoreVolume as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"Contrast".as_ptr(),
                ((*this).Contrast as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"Color".as_ptr(),
                ((*this).Color as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"Tint".as_ptr(),
                ((*this).Tint as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"AutoScroll".as_ptr(),
                ((*this).AutoScroll as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"IsScoreRepeat".as_ptr(),
                ((*this).IsScoreRepeat as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"IsScoreShuffle".as_ptr(),
                ((*this).IsScoreShuffle as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"DeathAnnounce".as_ptr(),
                ((*this).IsDeathAnnounce as i32),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_17(
                c"Options".as_ptr(),
                c"FreeScrolling".as_ptr(),
                ((*this).IsFreeScroll as i32),
                buffer,
            )
        });
        (unsafe {
            let _buffer: *mut ::libc::c_void = (buffer as *mut ::libc::c_void);
            let _size: i32 = ((libc::strlen((buffer).cast_const())) as i32);
            CCFileClass::Write(&raw mut file, _buffer, _size)
        });
    }
}
impl OptionsClass {
    pub unsafe fn Set(this: *mut Self) {
        (unsafe {
            let _brightness: i32 = ((*this).Brightness as i32);
            OptionsClass::Set_Brightness(this, _brightness)
        });
        (unsafe {
            let _contrast: i32 = ((*this).Contrast as i32);
            OptionsClass::Set_Contrast(this, _contrast)
        });
        (unsafe {
            let _color: i32 = ((*this).Color as i32);
            OptionsClass::Set_Color(this, _color)
        });
        (unsafe {
            let _tint: i32 = ((*this).Tint as i32);
            OptionsClass::Set_Tint(this, _tint)
        });
        (unsafe {
            let _volume: i32 = ((*this).Volume as i32);
            OptionsClass::Set_Sound_Volume(this, _volume, (false as i32))
        });
        (unsafe {
            let _volume: i32 = ((*this).ScoreVolume as i32);
            OptionsClass::Set_Score_Volume(this, _volume)
        });
        (unsafe {
            let _on: i32 = ((*this).IsScoreRepeat as i32);
            OptionsClass::Set_Repeat(this, _on)
        });
        (unsafe {
            let _on: i32 = ((*this).IsScoreShuffle as i32);
            OptionsClass::Set_Shuffle(this, _on)
        });
    }
}
impl OptionsClass {
    pub unsafe fn Normalize_Delay(this: *const Self, mut delay: i32) -> i32 {
        if (delay != 0) {
            if ((delay) < (5)) {
                delay = (*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_18))
                    [((delay) - (1)) as usize][((*this).GameSpeed) as usize];
            } else {
                delay = (((((delay) * (8)) as u32)
                    .wrapping_div((((*this).GameSpeed).wrapping_add(1_u32))))
                    as i32);
            }
        }
        return (delay);
    }
}
static mut _adjust_18: std::cell::LazyCell<[[i32; 8]; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        [2, 2, 1, 1, 1, 1, 1, 1],
        [3, 3, 3, 2, 2, 2, 1, 1],
        [5, 4, 4, 3, 3, 2, 2, 1],
        [7, 6, 5, 4, 4, 4, 3, 2],
    ]
});
impl OptionsClass {
    pub unsafe fn Fixup_Palette(this: *const Self) {
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                this,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)).as_mut_ptr()
                    as *mut ::libc::c_void),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_4)).as_mut_ptr()
                    as *mut ::libc::c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
    }
}
impl OptionsClass {
    pub unsafe fn Normalize_Sound(this: *const Self, mut volume: i32) -> i32 {
        return ((unsafe { Fixed_To_Cardinal_1((volume as u32), ((*this).Volume as u32)) }) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
