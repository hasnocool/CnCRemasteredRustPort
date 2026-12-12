use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: *const c_char,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).Name).write(std::ptr::null());
        (unsafe { crate::file_set_name(this, name) });
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
pub struct OptionsClass {
    pub GameSpeed: u32,
    pub ScrollRate: i32,
    pub Brightness: u8,
    pub Volume: u8,
    pub ScoreVolume: u8,
    pub Contrast: u8,
    pub Color: u8,
    pub Tint: u8,
    /// Packed bitfields: AutoScroll bits 0..1, IsScoreRepeat bits 1..2, IsScoreShuffle bits 2..3, IsDeathAnnounce bits 3..4, IsFreeScroll bits 4..5.
    pub Bits: u32,
}
impl OptionsClass {
    #[inline]
    pub fn get_AutoScroll(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_AutoScroll(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsScoreRepeat(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScoreRepeat(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsScoreShuffle(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScoreShuffle(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeathAnnounce(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeathAnnounce(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFreeScroll(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFreeScroll(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = std::mem::zeroed();

                __v
            }
        }
    }
}
impl OptionsClass {
pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { crate::set_score_vol(((*this).ScoreVolume as i32)) });
    }
pub unsafe fn Process(this: *mut Self) {}
pub unsafe fn Set_Shuffle(this: *mut Self, mut on: i32) {
        (*this).set_IsScoreShuffle( (on as u32));
    }
pub unsafe fn Set_Repeat(this: *mut Self, mut on: i32) {
        (*this).set_IsScoreRepeat( (on as u32));
    }
pub unsafe fn Set_Score_Volume(this: *mut Self, mut volume: i32) {
        volume = (if ((volume) < (0)) {
            (0)
        } else {
            (if ((volume) > (255)) { (255) } else { (volume) })
        });
        (*this).ScoreVolume = (volume as u8);
        (unsafe { crate::set_score_vol(((*this).ScoreVolume as i32)) });
    }
pub unsafe fn Set_Sound_Volume(this: *mut Self, mut volume: i32, mut feedback: i32) {
        volume = (if ((volume) < (0)) {
            (0)
        } else {
            (if ((volume) > (255)) { (255) } else { (volume) })
        });
        (*this).Volume = (volume as u8);
        if (feedback != 0) {
            (unsafe { crate::sound_effect(5, std::ptr::null_mut()) });
        }
    }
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
                crate::original_palette_ptr(),
                crate::game_palette_ptr(),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (crate::in_main_loop() != 0) {
            (unsafe {
                crate::set_palette(
                    crate::game_palette_ptr(),
                )
            });
        }
    }
pub unsafe fn Get_Brightness(this: *const Self) -> i32 {
        return ((unsafe {
            Cardinal_To_Fixed_0(128_u32, ((((*this).Brightness as i32) - (64)) as u32))
        }) as i32);
    }
pub unsafe fn Set_Color(this: *mut Self, mut color: i32) {
        (*this).Color = (color as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                crate::original_palette_ptr(),
                crate::game_palette_ptr(),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (crate::in_main_loop() != 0) {
            (unsafe {
                crate::set_palette(
                    crate::game_palette_ptr(),
                )
            });
        }
    }
pub unsafe fn Get_Color(this: *const Self) -> i32 {
        return (((*this).Color) as i32);
    }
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
                crate::original_palette_ptr(),
                crate::game_palette_ptr(),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (crate::in_main_loop() != 0) {
            (unsafe {
                crate::set_palette(
                    crate::game_palette_ptr(),
                )
            });
        }
    }
pub unsafe fn Get_Contrast(this: *const Self) -> i32 {
        return ((unsafe {
            Cardinal_To_Fixed_0(128_u32, ((((*this).Contrast as i32) - (64)) as u32))
        }) as i32);
    }
pub unsafe fn Set_Tint(this: *mut Self, mut tint: i32) {
        (*this).Tint = (tint as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                crate::original_palette_ptr(),
                crate::game_palette_ptr(),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (crate::in_main_loop() != 0) {
            (unsafe {
                crate::set_palette(
                    crate::game_palette_ptr(),
                )
            });
        }
    }
pub unsafe fn Get_Tint(this: *const Self) -> i32 {
        return (((*this).Tint) as i32);
    }
pub unsafe fn Adjust_Palette(
        this: *const Self,
        mut oldpal: *mut c_void,
        mut newpal: *mut c_void,
        mut brightness: u8,
        mut color: u8,
        mut tint: u8,
        mut contrast: u8,
    ) {
    }
pub unsafe fn Load_Settings(this: *mut Self) {
        let mut buffer: *mut c_char = std::ptr::null_mut();
        buffer = crate::shape_buffer_ptr();
        {
            let mut __tmp_0 = { (buffer as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in
                0..(crate::shape_buffer_size() as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_0
        };
        let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, c"CONQUER.INI".as_ptr());
        if !((unsafe { crate::file_is_available(&raw mut file) }) != 0) {
            return;
        } else {
            (unsafe {
                crate::file_read(
                    &raw mut file,
                    (buffer as *mut c_void),
                    (crate::shape_buffer_size() - (1)),
                )
            });
        }
        (unsafe { crate::file_close(&raw mut file) });
        (*this).GameSpeed = ((unsafe {
            crate::ini_get_int(
                c"Options".as_ptr(),
                c"GameSpeed".as_ptr(),
                4,
                (buffer).cast_const(),
            )
        }) as u32);
        (*this).ScrollRate = (unsafe {
            crate::ini_get_int(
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
                    crate::ini_get_int(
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
                    crate::ini_get_int(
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
                    crate::ini_get_int(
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
                    crate::ini_get_int(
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
                    crate::ini_get_int(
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
                    crate::ini_get_int(
                        c"Options".as_ptr(),
                        c"Tint".as_ptr(),
                        128,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (*this).set_AutoScroll( ((unsafe {
            crate::ini_get_int(
                c"Options".as_ptr(),
                c"AutoScroll".as_ptr(),
                1,
                (buffer).cast_const(),
            )
        }) as u32));
        (unsafe {
            OptionsClass::Set_Repeat(
                this,
                (unsafe {
                    crate::ini_get_int(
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
                    crate::ini_get_int(
                        c"Options".as_ptr(),
                        c"IsScoreShuffle".as_ptr(),
                        0,
                        (buffer).cast_const(),
                    )
                }),
            )
        });
        (*this).set_IsDeathAnnounce( ((unsafe {
            crate::ini_get_int(
                c"Options".as_ptr(),
                c"DeathAnnounce".as_ptr(),
                0,
                (buffer).cast_const(),
            )
        }) as u32));
        (*this).set_IsFreeScroll( ((unsafe {
            crate::ini_get_int(
                c"Options".as_ptr(),
                c"FreeScrolling".as_ptr(),
                0,
                (buffer).cast_const(),
            )
        }) as u32));
        (*crate::slow_palette_mut()) = (unsafe {
            crate::ini_get_int(
                c"Options".as_ptr(),
                c"SlowPalette".as_ptr(),
                1,
                (buffer).cast_const(),
            )
        });
        let mut workbuf: [c_char; 128] = [(0 as c_char); 128];
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"TrueNames".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2980267061_u32))
        {
            (*crate::special_mut()).IsNamed = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Players".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2628766011_u32))
        {
            (*crate::mplayer_max_mut()) = 6;
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Rotation".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) == (55912596)) {
            (*crate::special_mut()).IsThreePoint = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Helipad".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) == (1407970492)) {
            (*crate::special_mut()).IsSeparate = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"MCV".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) == (273543439)) {
            (*crate::special_mut()).IsMCVDeploy = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Bibs".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (4152785904_u32))
        {
            (*crate::special_mut()).IsRoad = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"TreeTarget".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) == (11234287)) {
            (*crate::special_mut()).IsTreeTarget = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Combat".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (3696739506_u32))
        {
            (*crate::special_mut()).IsDefenderAdvantage =
                (false as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Scores".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) == (2145266739)) {
            (*crate::special_mut()).IsVariation = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"CombatIQ".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2654503352_u32))
        {
            (*crate::special_mut()).IsSmartDefense =
                (true as u8);
            (*crate::special_mut()).IsScatter = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Overrun".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if ((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) == (1319304159)) {
            (*crate::special_mut()).IsGross = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Sounds".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (2897579873_u32))
        {
            (*crate::special_mut()).IsJuvenile = (true as u8);
        }
        (unsafe {
            let _output: *mut c_char = workbuf.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            crate::ini_get_string(
                c"Options".as_ptr(),
                c"Scrolling".as_ptr(),
                c"".as_ptr(),
                _output,
                _size,
                (buffer).cast_const(),
            )
        });
        if (((unsafe { crate::obfuscate((workbuf.as_mut_ptr()).cast_const()) }) as u32)
            == (3229920898_u32))
        {
            (*crate::special_mut()).IsScrollMod = (true as u8);
        }
    }
pub unsafe fn Save_Settings(this: *mut Self) {
        let mut buffer: *mut c_char = std::ptr::null_mut();
        let mut file: CCFileClass = std::mem::zeroed();
        buffer = crate::shape_buffer_ptr();
        {
            let mut __tmp_1 = { (buffer as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in
                0..(crate::shape_buffer_size() as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_1
        };
        (unsafe { crate::file_set_name(&raw mut file, c"CONQUER.INI".as_ptr()) });
        if ((unsafe { crate::file_is_available(&raw mut file) }) != 0) {
            (unsafe {
                crate::file_read(
                    &raw mut file,
                    (buffer as *mut c_void),
                    (crate::shape_buffer_size() - (1)),
                )
            });
        }
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"GameSpeed".as_ptr(),
                ((*this).GameSpeed as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"ScrollRate".as_ptr(),
                (*this).ScrollRate,
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"Brightness".as_ptr(),
                ((*this).Brightness as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"Volume".as_ptr(),
                ((*this).Volume as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"ScoreVolume".as_ptr(),
                ((*this).ScoreVolume as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"Contrast".as_ptr(),
                ((*this).Contrast as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"Color".as_ptr(),
                ((*this).Color as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"Tint".as_ptr(),
                ((*this).Tint as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"AutoScroll".as_ptr(),
                ((*this).get_AutoScroll() as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"IsScoreRepeat".as_ptr(),
                ((*this).get_IsScoreRepeat() as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"IsScoreShuffle".as_ptr(),
                ((*this).get_IsScoreShuffle() as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"DeathAnnounce".as_ptr(),
                ((*this).get_IsDeathAnnounce() as i32),
                buffer,
            )
        });
        (unsafe {
            crate::ini_write_int(
                c"Options".as_ptr(),
                c"FreeScrolling".as_ptr(),
                ((*this).get_IsFreeScroll() as i32),
                buffer,
            )
        });
        (unsafe {
            let _buffer: *mut c_void = (buffer as *mut c_void);
            let _size: i32 = ((cnc_strlen((buffer).cast_const())) as i32);
            crate::file_write(&raw mut file, _buffer, _size)
        });
    }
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
            let _on: i32 = ((*this).get_IsScoreRepeat() as i32);
            OptionsClass::Set_Repeat(this, _on)
        });
        (unsafe {
            let _on: i32 = ((*this).get_IsScoreShuffle() as i32);
            OptionsClass::Set_Shuffle(this, _on)
        });
    }
pub unsafe fn Normalize_Delay(this: *const Self, mut delay: i32) -> i32 {
        if (delay != 0) {
            if ((delay) < (5)) {
                delay = (*_adjust_18_get_mut())
                    [((delay) - (1)) as usize][((*this).GameSpeed) as usize];
            } else {
                delay = (((((delay) * (8)) as u32)
                    .wrapping_div((((*this).GameSpeed).wrapping_add(1_u32))))
                    as i32);
            }
        }
        return (delay);
    }
pub unsafe fn Fixup_Palette(this: *const Self) {
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                this,
                crate::original_palette_ptr(),
                crate::game_palette_ptr(),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
    }
pub unsafe fn Normalize_Sound(this: *const Self, mut volume: i32) -> i32 {
        return ((unsafe { Fixed_To_Cardinal_1((volume as u32), ((*this).Volume as u32)) }) as i32);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _adjust_18_SyncCell<T>(T);
impl<T> std::ops::Deref for _adjust_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _adjust_18_SyncCell<T> {}
unsafe impl<T> Send for _adjust_18_SyncCell<T> {}

pub unsafe fn __static_init__adjust_18() -> _adjust_18_SyncCell<[[i32; 8]; 4]> {
    _adjust_18_SyncCell(unsafe {
    [
        [2, 2, 1, 1, 1, 1, 1, 1],
        [3, 3, 3, 2, 2, 2, 1, 1],
        [5, 4, 4, 3, 3, 2, 2, 1],
        [7, 6, 5, 4, 4, 4, 3, 2],
    ]

    })
}

/// The static, initialised exactly once.
pub static _adjust_18: std::sync::OnceLock<_adjust_18_SyncCell<[[i32; 8]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _adjust_18_get() -> &'static [[i32; 8]; 4] {
    &_adjust_18.get_or_init(|| unsafe { __static_init__adjust_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _adjust_18_get_mut() -> &'static mut [[i32; 8]; 4] {
    let cell = _adjust_18.get_or_init(|| unsafe { __static_init__adjust_18() });
    &mut (*(cell as *const _adjust_18_SyncCell<[[i32; 8]; 4]> as *mut _adjust_18_SyncCell<[[i32; 8]; 4]>)).0
}

impl OptionsClass {
    // `OPTIONS.CPP:78-100`, body verbatim. The translator emitted it as
    // `DefaultConstructibleUnsafe::default_constructor`, which the normaliser
    // dropped; the default values are the shipped state and are restored here.
    pub unsafe fn default_constructor(this: *mut Self) {
        (*this).GameSpeed = (((60) / (15)) as u32);
        (*this).ScrollRate = ((60) / (15));
        (*this).Volume = 224_u8;
        (*this).ScoreVolume = 144_u8;
        (*this).Contrast = 128_u8;
        (*this).Color = 128_u8;
        (*this).Contrast = 128_u8;
        (*this).Tint = 128_u8;
        (*this).Brightness = 128_u8;
        // `OPTIONS.H:88-92`'s five flags live in one packed `Bits` word
        // (see the --bitfields manifest in prepare_options_td.py), so the
        // constructor writes them through the generated setters. The
        // struct is zeroed before this runs and the constructor sets all
        // five flags, so the packed word ends up with exactly the same
        // bits the original five separate `unsigned` members carried.
        (*this).set_AutoScroll(true as u32);
        (*this).set_IsDeathAnnounce(false as u32);
        (*this).set_IsScoreRepeat(false as u32);
        (*this).set_IsScoreShuffle(false as u32);
        (*this).set_IsFreeScroll(false as u32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
