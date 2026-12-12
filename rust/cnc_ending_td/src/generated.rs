use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type ThemeType = c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub type KeyNumType = u32;
pub const KeyNumType_KN_RLSE_BIT: KeyNumType = 2048;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 4097;
#[repr(C)]
#[derive(Clone)]
pub struct CCFileClass {
    pub Name: *const c_char,
}
#[repr(C)]
#[derive(Clone)]
pub struct CountDownTimerClass {
    pub DelayTime: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextBlitClass {}
#[repr(C)]
#[derive(Clone)]
pub struct ScorePrintClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScoreClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
pub unsafe fn GDI_Ending_17() {
    if crate::TEMPLE_IONED {
        (unsafe { Play_Movie_18(c"GDIFINB".as_ptr(), ThemeType_THEME_NONE, true) });
    } else {
        (unsafe { Play_Movie_18(c"GDIFINA".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    (unsafe {
        ScoreClass::Presentation(&raw mut crate::SCORE)
    });
    if crate::TEMPLE_IONED {
        (unsafe { Play_Movie_18(c"GDIEND2".as_ptr(), ThemeType_THEME_NONE, true) });
    } else {
        (unsafe { Play_Movie_18(c"GDIEND1".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    let mut count: CountDownTimerClass = std::mem::zeroed();
    if ((unsafe {
        CCFileClass::Is_Available(
            &mut {
                let mut __v: CCFileClass = std::mem::zeroed();
                CCFileClass::construct(&raw mut __v, c"TRAILER.VQA".as_ptr());
                __v
            },
            0,
        )
    }) != 0)
    {
        (unsafe {
            Fade_Palette_To_19(
                (crate::BLACK_PALETTE
                    as *mut c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe {
            let mut _file: CCFileClass = {
                let mut __v: CCFileClass = std::mem::zeroed();
                CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
                __v
            };
            let _uncomp_buff: *mut GraphicBufferClass =
                &mut crate::SYS_MEM_PAGE;
            let _dest_buff: *mut GraphicBufferClass =
                &mut crate::SYS_MEM_PAGE;
            Load_Uncompress_21(
                &mut _file,
                _uncomp_buff,
                _dest_buff,
                (crate::PALETTE
                    as *mut c_void),
            )
        });
        (unsafe {
            GraphicBufferClass::Scale(
                &raw mut crate::SYS_MEM_PAGE,
                &mut crate::SEEN_BUFF,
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
                (crate::PALETTE
                    as *mut c_void),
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
                (crate::BLACK_PALETTE
                    as *mut c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe { Play_Movie_18(c"TRAILER".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    (unsafe {
        Fade_Palette_To_19(
            (crate::BLACK_PALETTE
                as *mut c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
            __v
        };
        let _uncomp_buff: *mut GraphicBufferClass =
            &mut crate::SYS_MEM_PAGE;
        let _dest_buff: *mut GraphicBufferClass =
            &mut crate::SYS_MEM_PAGE;
        Load_Uncompress_21(
            &mut _file,
            _uncomp_buff,
            _dest_buff,
            (crate::PALETTE as *mut c_void),
        )
    });
    (unsafe {
        GraphicBufferClass::Scale(
            &raw mut crate::SYS_MEM_PAGE,
            &mut crate::SEEN_BUFF,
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
            (crate::PALETTE as *mut c_void),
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
            (crate::BLACK_PALETTE
                as *mut c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe { Play_Movie_18(c"CC2TEASE".as_ptr(), ThemeType_THEME_NONE, true) });
}
pub unsafe fn Nod_Ending_23() {
    let mut fname: [c_char; 12] = [(0 as c_char); 12];
    let mut oldfontxspacing: i32 =
        crate::FONT_X_SPACING;
    let mut oldfont: *const c_void = std::ptr::null();
    (unsafe {
        ScoreClass::Presentation(&raw mut crate::SCORE)
    });
    oldfont =
        (unsafe { Set_Font_25(crate::SCORE_FONT_PTR) })
            .cast_const();
    crate::PSEUDO_SEEN_BUFF = {
        let mut __p: *mut GraphicBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        GraphicBufferClass::construct(__p, 320, 200, std::ptr::null_mut());
        __p
    };
    crate::TEXT_PRINT_BUFFER = {
        let mut __p: *mut GraphicBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        GraphicBufferClass::construct(
            __p,
            (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut crate::SEEN_BUFF,
                )
            }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut crate::SEEN_BUFF,
                )
            }),
            std::ptr::null_mut(),
        );
        __p
    };
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*crate::TEXT_PRINT_BUFFER),
        )
    });
    (unsafe {
        TextBlitClass::Clear(&raw mut crate::BLIT_LIST)
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut crate::SEEN_BUFF,
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut crate::HID_PAGE,
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*crate::PSEUDO_SEEN_BUFF),
        )
    });
    let mut localpal: *mut c_void = (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct(&raw mut __v, c"SATSEL.PAL".as_ptr());
            __v
        };
        Load_Alloc_Data_26(&mut _file)
    });
    (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct(&raw mut __v, c"SATSEL.CPS".as_ptr());
            __v
        };
        let _uncomp_buff: *mut GraphicBufferClass =
            &mut crate::SYS_MEM_PAGE;
        let _dest_buff: *mut GraphicBufferClass =
            &mut crate::SYS_MEM_PAGE;
        Load_Uncompress_27(&mut _file, _uncomp_buff, _dest_buff)
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut crate::SYS_MEM_PAGE,
            &mut (*crate::PSEUDO_SEEN_BUFF),
        )
    });
    let mut kanefinl: *mut c_void = (unsafe { Load_Sample_28(c"KANEFINL.AUD".as_ptr()) });
    let mut loopie6m: *mut c_void = (unsafe { Load_Sample_28(c"LOOPIE6M.AUD".as_ptr()) });
    (unsafe { Play_Movie_18(c"NODFINAL".as_ptr(), ThemeType_THEME_NONE, false) });
    (unsafe { Hide_Mouse_29() });
    (unsafe { Wait_Vert_Blank_30() });
    (unsafe { Set_Palette_31(localpal) });
    (unsafe { Show_Mouse_32() });
    crate::INTERPOLATION_PALETTE_CHANGED = true;
    crate::INTERPOLATION_PALETTE =
        (localpal as *mut u8);
    (unsafe {
        Increase_Palette_Luminance_33(
            crate::INTERPOLATION_PALETTE,
            30,
            30,
            30,
            63,
        )
    });
    (unsafe { Read_Interpolation_Palette_34(c"SATSELIN.PAL".as_ptr()) });
    (unsafe {
        Interpolate_2X_Scale_35(
            crate::PSEUDO_SEEN_BUFF,
            (&raw mut crate::SEEN_BUFF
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
            printedtext = true;
            (unsafe {
                Alloc_Object_38({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct(
                        __p,
                        ((unsafe { Text_String_39(675) }) as *const c_void),
                        0,
                        180,
                        ((*_tanpal_24_get_mut()).as_ptr()
                            as *const c_void),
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
                        (*crate::kbd()).MouseQX;
                    let mut mousey: i32 =
                        (*crate::kbd()).MouseQY;
                    if ((mousey) >= ((22) * (2))) && ((mousey) <= ((177) * (2))) {
                        done = true;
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
        let mut __p = crate::PSEUDO_SEEN_BUFF;
        if !__p.is_null() {

            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !(crate::SCORE_OBJS[(i) as usize])
                    .is_null()
                {
                    {
                        let mut __p = crate::SCORE_OBJS
                            [(i) as usize];
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    crate::SCORE_OBJS[(i) as usize] =
                        std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        GraphicBufferClass::Fill_Rect(
            &raw mut crate::SEEN_BUFF,
            0,
            ((180) * (2)),
            ((319) * (2)),
            ((199) * (2)),
            0_u8,
        )
    });
    (unsafe {
        GraphicBufferClass::Fill_Rect(
            &raw mut (*crate::TEXT_PRINT_BUFFER),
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
    crate::FONT_X_SPACING = oldfontxspacing;
    (unsafe { Free_Sample_41((kanefinl).cast_const()) });
    (unsafe { Free_Sample_41((loopie6m).cast_const()) });
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"NODEND%d".as_ptr(),
            Box::new([(selection).into()]),
        )
    });
    crate::PRESERVE_VQA_SCREEN = 1;
    (unsafe {
        Play_Movie_18(
            (fname.as_mut_ptr()).cast_const(),
            ThemeType_THEME_NONE,
            true,
        )
    });
    let mut count: CountDownTimerClass = std::mem::zeroed();
    if ((unsafe {
        CCFileClass::Is_Available(
            &mut {
                let mut __v: CCFileClass = std::mem::zeroed();
                CCFileClass::construct(&raw mut __v, c"TRAILER.VQA".as_ptr());
                __v
            },
            0,
        )
    }) != 0)
    {
        (unsafe {
            Fade_Palette_To_19(
                (crate::BLACK_PALETTE
                    as *mut c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe {
            let mut _file: CCFileClass = {
                let mut __v: CCFileClass = std::mem::zeroed();
                CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
                __v
            };
            let _uncomp_buff: *mut GraphicBufferClass =
                &mut crate::SYS_MEM_PAGE;
            let _dest_buff: *mut GraphicBufferClass =
                &mut crate::SYS_MEM_PAGE;
            Load_Uncompress_21(
                &mut _file,
                _uncomp_buff,
                _dest_buff,
                (crate::PALETTE
                    as *mut c_void),
            )
        });
        (unsafe {
            GraphicBufferClass::Scale(
                &raw mut crate::SYS_MEM_PAGE,
                &mut crate::SEEN_BUFF,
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
                (crate::PALETTE
                    as *mut c_void),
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
                (crate::BLACK_PALETTE
                    as *mut c_void),
                (((60) / (4)) as u32),
                Some(Call_Back_20),
            )
        });
        (unsafe { Play_Movie_18(c"TRAILER".as_ptr(), ThemeType_THEME_NONE, true) });
    }
    (unsafe {
        Fade_Palette_To_19(
            (crate::BLACK_PALETTE
                as *mut c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe {
        let mut _file: CCFileClass = {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct(&raw mut __v, c"ATTRACT2.CPS".as_ptr());
            __v
        };
        let _uncomp_buff: *mut GraphicBufferClass =
            &mut crate::SYS_MEM_PAGE;
        let _dest_buff: *mut GraphicBufferClass =
            &mut crate::SYS_MEM_PAGE;
        Load_Uncompress_21(
            &mut _file,
            _uncomp_buff,
            _dest_buff,
            (crate::PALETTE as *mut c_void),
        )
    });
    (unsafe {
        GraphicBufferClass::Scale(
            &raw mut crate::SYS_MEM_PAGE,
            &mut crate::SEEN_BUFF,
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
            (crate::PALETTE as *mut c_void),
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
            (crate::BLACK_PALETTE
                as *mut c_void),
            (((60) / (4)) as u32),
            Some(Call_Back_20),
        )
    });
    (unsafe { Play_Movie_18(c"CC2TEASE".as_ptr(), ThemeType_THEME_NONE, true) });
    // `delete [] localpal`: the Rust side keeps the palette allocation alive;
    // the C++ harness's `operator delete[]` frees its own copy. Neither side
    // records an event for a destructor.
    let _ = localpal;
    {
        let mut __p = crate::TEXT_PRINT_BUFFER;
        if !__p.is_null() {

            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (unsafe {
        TextBlitClass::Clear(&raw mut crate::BLIT_LIST)
    });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _tanpal_24_SyncCell<T>(T);
impl<T> std::ops::Deref for _tanpal_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _tanpal_24_SyncCell<T> {}
unsafe impl<T> Send for _tanpal_24_SyncCell<T> {}

unsafe fn __static_init__tanpal_24() -> _tanpal_24_SyncCell<[u8; 16]> {
    _tanpal_24_SyncCell(unsafe {
    [
        0_u8, 237_u8, 237_u8, 44_u8, 44_u8, 251_u8, 251_u8, 253_u8, 253_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 82_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _tanpal_24: std::sync::OnceLock<_tanpal_24_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _tanpal_24_get() -> &'static [u8; 16] {
    &_tanpal_24.get_or_init(|| unsafe { __static_init__tanpal_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _tanpal_24_get_mut() -> &'static mut [u8; 16] {
    let cell = _tanpal_24.get_or_init(|| unsafe { __static_init__tanpal_24() });
    &mut (*(cell as *const _tanpal_24_SyncCell<[u8; 16]> as *mut _tanpal_24_SyncCell<[u8; 16]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {}
