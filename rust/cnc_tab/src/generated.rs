use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type MouseType = u8;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_METAL12: TextPrintType = 8;
pub const TextPrintType_TPF_CENTER: TextPrintType = 256;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type anon_1 = u32;
pub const anon_1_SHAPE_NORMAL: anon_1 = 0;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 4097;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub Color: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RawFileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CreditClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {
    pub MoneyFlashTimer: u32,
    pub FlasherTimer: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionTimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScenarioClass {
    pub MissionTimer: MissionTimerClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RulesClass {
    pub TimerWarning: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TabClass {
    pub Credits: CreditClass,
    pub FlasherTimer: u32,
    pub IsToRedraw: u32,
    pub MoneyFlashTimer: u32,
}
impl TabClass {
pub unsafe fn Redraw_Tab(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        crate::rec_flag_to_redraw(false);
    }
pub unsafe fn Draw_It(&mut self, complete: bool) {
        crate::rec_base_draw_it(complete);
        if crate::debug_map() != 0 {
            return;
        }
        self.IsToRedraw = (false as u32);
    }
pub unsafe fn Draw_Credits_Tab() {
        (unsafe {
            crate::rec_draw_shape(if (crate::map_money_flash_timer()
                    > (1_u32))
                {
                    8
                } else {
                    6
                },
                (((320) - (80)) * (2)),
                0,
                WindowNumberType_WINDOW_MAIN as u8,
                anon_1_SHAPE_NORMAL as u32,
            )
        });
        if crate::mission_timer_active() {
            let mut light: bool = ((crate::mission_timer_value() as i32)
                < (((15) * (60))
                    * crate::timer_warning()))
                || (crate::map_flasher_timer()
                    > (0_u32));
            (unsafe {
                crate::rec_draw_shape(if light { 4 } else { 2 },
                    320,
                    0,
                    WindowNumberType_WINDOW_MAIN as u8,
                anon_1_SHAPE_NORMAL as u32,
                )
            });
        }
    }
pub unsafe fn Hilite_Tab(mut tab: i32) {
        let mut xpos: i32 = 0;
        let mut text: i32 = 142;
        let mut textx: i32 = (((80) / (2)) * (2));
        if (tab != 0) {
            xpos = (((320) - (80)) * (2));
            text = 141;
            textx = (((320) - ((80) / (2))) * (2));
        }
        (unsafe {
            crate::rec_draw_shape(1,
                xpos,
                0,
                WindowNumberType_WINDOW_MAIN as u8,
                anon_1_SHAPE_NORMAL as u32,
            )
        });
        crate::set_metal_scheme_color(134);
        (unsafe {
            crate::rec_fancy_text_print(
                142,
                ((((80) / (2)) * (2)) as u32),
                0_u32,
                crate::metal_scheme_color() as u32,
                0_u32,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        operator_bitor_0(TextPrintType_TPF_METAL12, TextPrintType_TPF_CENTER)
                    });
                    operator_bitor_0(_a, TextPrintType_TPF_USE_GRAD_PAL)
                }),
            )
        });
        crate::set_metal_scheme_color(128);
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        if ((((y) >= (0)) && ((y) < ((8) * (2))))
            && ((x)
                < ((unsafe {
                    crate::seen_buff_width()
                }) - (1))))
            && ((x) > (0))
        {
            let mut ok: bool = false;
            let width: i32 = (unsafe {
                crate::seen_buff_width()
            });
            if ((y) > (0)) {
                ok = true;
            }
            if ok {
                if (((*input) as i32) == (KeyNumType_KN_LMOUSE as i32)) {
                    let mut sel: i32 = -1_i32;
                    if ((x) < ((80) * (2))) {
                        sel = 0;
                    }
                    if ((sel) >= (0)) {
                        (unsafe { TabClass::Set_Active((self as *mut TabClass), sel) });
                        (*input) = KeyNumType_KN_NONE;
                    }
                }
                (unsafe { crate::rec_override_mouse_shape(MouseType_MOUSE_NORMAL as i32, false) });
            }
        }
        if ((self.MoneyFlashTimer) == (1_u32)) {
            self.IsToRedraw = (true as u32);
            crate::rec_flag_to_redraw(false);
        }
        crate::rec_credits_ai();
        crate::rec_base_ai(*input, x, y);
    }
pub unsafe fn Set_Active(this: *mut Self, mut select: i32) {
        'switch: {
            match { select } {
                __v if __v == 0 => {
                    (unsafe { crate::rec_queue_options() });
                    break 'switch;
                }
                __v if __v == 1 => {
                    (unsafe {
                        crate::rec_activate(-1_i32)
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn One_Time(&mut self) {
        crate::rec_one_time();
        crate::rec_raw_file();
        (*TabShape_8_get_mut()) =
            (unsafe { crate::rec_mfcd_retrieve() });
    }
pub unsafe fn Flash_Money(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        crate::rec_flag_to_redraw(false);
        (*this).MoneyFlashTimer = 7_u32;
    }
}
impl Default for TabClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TabClass = std::mem::zeroed();
                // `TabClass::TabClass` (`TAB.CPP:60-65`) clears the
                // redraw flag and zeroes both flash counters.
                __v.FlasherTimer = 0;
                __v.IsToRedraw = (false as u32);
                __v.MoneyFlashTimer = 0;
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TabShape_8_SyncCell<T>(T);
impl<T> std::ops::Deref for TabShape_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TabShape_8_SyncCell<T> {}
unsafe impl<T> Send for TabShape_8_SyncCell<T> {}

unsafe fn __static_init_TabShape_8() -> TabShape_8_SyncCell<*const c_void> {
    TabShape_8_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static TabShape_8: std::sync::OnceLock<TabShape_8_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TabShape_8_get() -> &'static *const c_void {
    &TabShape_8.get_or_init(|| unsafe { __static_init_TabShape_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TabShape_8_get_mut() -> &'static mut *const c_void {
    let cell = TabShape_8.get_or_init(|| unsafe { __static_init_TabShape_8() });
    &mut (*(cell as *const TabShape_8_SyncCell<*const c_void> as *mut TabShape_8_SyncCell<*const c_void>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *TabShape_8_get();
}
