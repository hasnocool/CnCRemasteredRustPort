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
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub type KeyNumType = u32;
pub const KeyNumType_KN_RLSE_BIT: KeyNumType = 2048;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 4097;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct CCFileClass {
    pub Name: *const libc::c_char,
}
impl CCFileClass {}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct CountDownTimerClass {
    pub DelayTime: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut ::libc::c_void,
}
impl GraphicBufferClass {}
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
pub struct TextBlitClass {}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ScorePrintClass {}
impl ScorePrintClass {}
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
pub struct ScoreClass {}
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
pub struct Keyboard {}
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
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
pub unsafe fn GDI_Ending_17() {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut TempleIoned_9)) {
        (unsafe { Play_Movie_18(c"GDIFINB".as_ptr(), ThemeType_THEME_NONE, true) });
    } else {
        (unsafe { Play_Movie_18(c"GDIFINA".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    (unsafe {
        ScoreClass::Presentation(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_7)))
    });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut TempleIoned_9)) {
        (unsafe { Play_Movie_18(c"GDIEND2".as_ptr(), ThemeType_THEME_NONE, true) });
    } else {
        (unsafe { Play_Movie_18(c"GDIEND1".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    object_unsafe!(count, CountDownTimerClass);
    if ((unsafe {
        CCFileClass::Is_Available(
            &mut {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                CCFileClass::construct(&raw mut __v, c"TRAILER.VQA".as_ptr());
                __v
            },
            0,
        )
    }) != 0)
    {
        (unsafe {
            Fade_Palette_To_19(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                    as *mut ::libc::c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe {
            let mut _file: CCFileClass = {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
                __v
            };
            let _uncomp_buff: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
            let _dest_buff: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
            Load_Uncompress_21(
                &mut _file,
                _uncomp_buff,
                _dest_buff,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13))
                    as *mut ::libc::c_void),
            )
        });
        (unsafe {
            GraphicBufferClass::Scale(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                0,
                0,
                0,
                0,
                320,
                199,
                640,
                398,
            )
        });
        (unsafe {
            Fade_Palette_To_19(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13))
                    as *mut ::libc::c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe { Clear_KeyBuffer_22() });
        (unsafe { CountDownTimerClass::Set(&raw mut count, ((60) * (3)), 1) });
        'loop_: while ((unsafe { CountDownTimerClass::Time(&raw mut count) }) != 0) {
            (unsafe { Call_Back_20() });
        }
        (unsafe {
            Fade_Palette_To_19(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                    as *mut ::libc::c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe { Play_Movie_18(c"TRAILER".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    (unsafe {
        Fade_Palette_To_19(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                as *mut ::libc::c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = <CCFileClass>::zero_init();
            CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
            __v
        };
        let _uncomp_buff: *mut GraphicBufferClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
        let _dest_buff: *mut GraphicBufferClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
        Load_Uncompress_21(
            &mut _file,
            _uncomp_buff,
            _dest_buff,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13)) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        GraphicBufferClass::Scale(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            0,
            0,
            0,
            0,
            320,
            199,
            640,
            398,
        )
    });
    (unsafe {
        Fade_Palette_To_19(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13)) as *mut ::libc::c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe { Clear_KeyBuffer_22() });
    (unsafe { CountDownTimerClass::Set(&raw mut count, ((60) * (3)), 1) });
    'loop_: while ((unsafe { CountDownTimerClass::Time(&raw mut count) }) != 0) {
        (unsafe { Call_Back_20() });
    }
    (unsafe {
        Fade_Palette_To_19(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                as *mut ::libc::c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe { Play_Movie_18(c"CC2TEASE".as_ptr(), ThemeType_THEME_NONE, true) });
}
pub unsafe fn Nod_Ending_23() {
    let mut fname: [libc::c_char; 12] = [(0 as libc::c_char); 12];
    let mut oldfontxspacing: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_15));
    let mut oldfont: *const ::libc::c_void = std::ptr::null();
    (unsafe {
        ScoreClass::Presentation(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_7)))
    });
    oldfont =
        (unsafe { Set_Font_25((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreFontPtr_14))) })
            .cast_const();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_3)) = {
        let __p: *mut GraphicBufferClass = Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
        GraphicBufferClass::construct(__p, 320, 200, std::ptr::null_mut());
        __p
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_4)) = {
        let __p: *mut GraphicBufferClass = Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
        GraphicBufferClass::construct(
            __p,
            (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                )
            }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                )
            }),
            std::ptr::null_mut(),
        );
        __p
    };
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_4))),
        )
    });
    (unsafe {
        TextBlitClass::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_5)))
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_3))),
        )
    });
    let mut localpal: *mut ::libc::c_void = (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = <CCFileClass>::zero_init();
            CCFileClass::construct(&raw mut __v, c"SATSEL.PAL".as_ptr());
            __v
        };
        Load_Alloc_Data_26(&mut _file)
    });
    (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = <CCFileClass>::zero_init();
            CCFileClass::construct(&raw mut __v, c"SATSEL.CPS".as_ptr());
            __v
        };
        let _uncomp_buff: *mut GraphicBufferClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
        let _dest_buff: *mut GraphicBufferClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
        Load_Uncompress_27(&mut _file, _uncomp_buff, _dest_buff)
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2)),
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_3))),
        )
    });
    let mut kanefinl: *mut ::libc::c_void = (unsafe { Load_Sample_28(c"KANEFINL.AUD".as_ptr()) });
    let mut loopie6m: *mut ::libc::c_void = (unsafe { Load_Sample_28(c"LOOPIE6M.AUD".as_ptr()) });
    (unsafe { Play_Movie_18(c"NODFINAL".as_ptr(), ThemeType_THEME_NONE, false) });
    (unsafe { Hide_Mouse_29() });
    (unsafe { Wait_Vert_Blank_30() });
    (unsafe { Set_Palette_31(localpal) });
    (unsafe { Show_Mouse_32() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_10)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_11)) =
        (localpal as *mut u8);
    (unsafe {
        Increase_Palette_Luminance_33(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_11)),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe { Read_Interpolation_Palette_34(c"SATSELIN.PAL".as_ptr()) });
    (unsafe {
        Interpolate_2X_Scale_35(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_3)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0))
                as *mut GraphicBufferClass),
            c"SATSELIN.PAL".as_ptr(),
        )
    });
    (unsafe { Keyboard::Clear() });
    (unsafe { Play_Sample_36((kanefinl).cast_const(), 255, 128, 0_i16) });
    (unsafe { Play_Sample_36((loopie6m).cast_const(), 255, 128, 0_i16) });
    let mut mouseshown: bool = false;
    let mut done: bool = false;
    let mut selection: i32 = 1;
    let mut printedtext: bool = false;
    'loop_: while !(done) {
        if (!(printedtext)) && (!((unsafe { Is_Sample_Playing_37((kanefinl).cast_const()) }) != 0))
        {
            printedtext.postfix_inc();
            (unsafe {
                Alloc_Object_38({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct(
                        __p,
                        ((unsafe { Text_String_39(675) }) as *const ::libc::c_void),
                        0,
                        180,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _tanpal_24)).as_ptr()
                            as *const ::libc::c_void),
                        0,
                    );
                    __p
                })
            });
            mouseshown = true;
            (unsafe { Show_Mouse_32() });
        }
        (unsafe { Call_Back_Delay_40(1) });
        if !((unsafe { Keyboard::Check() }) != 0) {
            if !((unsafe { Is_Sample_Playing_37((loopie6m).cast_const()) }) != 0) {
                (unsafe { Play_Sample_36((loopie6m).cast_const(), 255, 128, 0_i16) });
            }
        } else {
            if ((unsafe { Is_Sample_Playing_37((kanefinl).cast_const()) }) != 0) {
                (unsafe { Clear_KeyBuffer_22() });
            } else {
                let mut key: i32 = (unsafe { Keyboard::Get() });
                if (((key) & (4351)) == (KeyNumType_KN_LMOUSE as i32))
                    && (!(((key) & (KeyNumType_KN_RLSE_BIT as i32)) != 0))
                {
                    let mut mousex: i32 =
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_8))).MouseQX;
                    let mut mousey: i32 =
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_8))).MouseQY;
                    if ((mousey) >= ((22) * (2))) && ((mousey) <= ((177) * (2))) {
                        done.postfix_inc();
                        if ((mousex) < ((160) * (2))) && ((mousey) < ((100) * (2))) {
                            selection = 2;
                        }
                        if ((mousex) < ((160) * (2))) && ((mousey) >= ((100) * (2))) {
                            selection = 3;
                        }
                        if ((mousex) >= ((160) * (2))) && ((mousey) >= ((100) * (2))) {
                            selection = 4;
                        }
                    }
                }
            }
        }
    }
    if mouseshown {
        (unsafe { Hide_Mouse_29() });
    }
    {
        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_3));
        if !__p.is_null() {
            DestructibleUnsafe::destroy(__p);
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))[(i) as usize])
                    .is_null()
                {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))
                            [(i) as usize];
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))[(i) as usize] =
                        std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        GraphicBufferClass::Fill_Rect(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            0,
            ((180) * (2)),
            ((319) * (2)),
            ((199) * (2)),
            0_u8,
        )
    });
    (unsafe {
        GraphicBufferClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_4))),
            0,
            ((180) * (2)),
            ((319) * (2)),
            ((199) * (2)),
            0_u8,
        )
    });
    (unsafe { Hide_Mouse_29() });
    (unsafe { Keyboard::Clear() });
    (unsafe { Set_Font_25(oldfont) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_15)) = oldfontxspacing;
    (unsafe { Free_Sample_41((kanefinl).cast_const()) });
    (unsafe { Free_Sample_41((loopie6m).cast_const()) });
    (unsafe {
        sprintf_42(
            fname.as_mut_ptr(),
            c"NODEND%d".as_ptr(),
            Box::new([(selection).into()]),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PreserveVQAScreen_16)) = 1;
    (unsafe {
        Play_Movie_18(
            (fname.as_mut_ptr()).cast_const(),
            ThemeType_THEME_NONE,
            true,
        )
    });
    object_unsafe!(count, CountDownTimerClass);
    if ((unsafe {
        CCFileClass::Is_Available(
            &mut {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                CCFileClass::construct(&raw mut __v, c"TRAILER.VQA".as_ptr());
                __v
            },
            0,
        )
    }) != 0)
    {
        (unsafe {
            Fade_Palette_To_19(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                    as *mut ::libc::c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe {
            let mut _file: CCFileClass = {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
                __v
            };
            let _uncomp_buff: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
            let _dest_buff: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
            Load_Uncompress_21(
                &mut _file,
                _uncomp_buff,
                _dest_buff,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13))
                    as *mut ::libc::c_void),
            )
        });
        (unsafe {
            GraphicBufferClass::Scale(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                0,
                0,
                0,
                0,
                320,
                199,
                640,
                398,
            )
        });
        (unsafe {
            Fade_Palette_To_19(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13))
                    as *mut ::libc::c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe { Clear_KeyBuffer_22() });
        (unsafe { CountDownTimerClass::Set(&raw mut count, ((60) * (3)), 1) });
        'loop_: while ((unsafe { CountDownTimerClass::Time(&raw mut count) }) != 0) {
            (unsafe { Call_Back_20() });
        }
        (unsafe {
            Fade_Palette_To_19(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                    as *mut ::libc::c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe { Play_Movie_18(c"TRAILER".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    (unsafe {
        Fade_Palette_To_19(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                as *mut ::libc::c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = <CCFileClass>::zero_init();
            CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
            __v
        };
        let _uncomp_buff: *mut GraphicBufferClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
        let _dest_buff: *mut GraphicBufferClass =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2));
        Load_Uncompress_21(
            &mut _file,
            _uncomp_buff,
            _dest_buff,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13)) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        GraphicBufferClass::Scale(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_2)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            0,
            0,
            0,
            0,
            320,
            199,
            640,
            398,
        )
    });
    (unsafe {
        Fade_Palette_To_19(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_13)) as *mut ::libc::c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe { Clear_KeyBuffer_22() });
    (unsafe { CountDownTimerClass::Set(&raw mut count, ((60) * (3)), 1) });
    'loop_: while ((unsafe { CountDownTimerClass::Time(&raw mut count) }) != 0) {
        (unsafe { Call_Back_20() });
    }
    (unsafe {
        Fade_Palette_To_19(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_12))
                as *mut ::libc::c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe { Play_Movie_18(c"CC2TEASE".as_ptr(), ThemeType_THEME_NONE, true) });
    {
        let __p = localpal;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<()>(),
            )))
        }
    };
    {
        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_4));
        if !__p.is_null() {
            DestructibleUnsafe::destroy(__p);
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (unsafe {
        TextBlitClass::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_5)))
    });
}
static mut _tanpal_24: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 237_u8, 237_u8, 44_u8, 44_u8, 251_u8, 251_u8, 253_u8, 253_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 82_u8, 0_u8,
    ]
});
impl DestructibleUnsafe for CCFileClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("CCFileClass::destroy is never defined")
    }
}
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CountDownTimerClass::default_constructor is never defined")
    }
}
impl DestructibleUnsafe for CountDownTimerClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("CountDownTimerClass::destroy is never defined")
    }
}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("GraphicBufferClass::destroy is never defined")
    }
}
impl DestructibleUnsafe for ScorePrintClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("ScorePrintClass::destroy is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
