use std::ffi::{c_char, c_void};
pub type MouseType = c_char;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_GREEN12: TextPrintType = 8;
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
pub const KeyNumType_KN_LMOUSE: KeyNumType = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsScrollMod: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CreditClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TabClass {
    pub Credits: CreditClass,
    pub IsToRedraw: u32,
    pub Eva_Width: i32,
    pub Tab_Height: i32,
}
impl TabClass {
pub unsafe fn Redraw_Tab(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        crate::rec_flag_to_redraw(false);
    }
pub unsafe fn Get_Tab_Height(this: *mut Self) -> i32 {
        return ((*this).Tab_Height);
    }
pub unsafe fn Draw_It(&mut self, complete: bool) {
        crate::rec_base_draw_it(complete);
        if crate::debug_map() != 0 {
            return;
        }
        self.IsToRedraw = (false as u32);
    }
pub unsafe fn Draw_Credits_Tab() {
        crate::rec_draw_shape(0, 320, 0, WindowNumberType_WINDOW_MAIN, anon_1_SHAPE_NORMAL);
    }
pub unsafe fn Hilite_Tab(mut tab: i32) {
        let mut xpos: i32 = 0;
        let mut text: i32 = 179;
        tab = tab;
        crate::rec_draw_shape(1, xpos, 0, WindowNumberType_WINDOW_MAIN, anon_1_SHAPE_NORMAL);
        (unsafe {
            crate::rec_fancy_text_print(
                179,
                80_u32,
                0_u32,
                11_u32,
                0_u32,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        operator_bitor_0(TextPrintType_TPF_GREEN12, TextPrintType_TPF_CENTER)
                    });
                    operator_bitor_0(_a, TextPrintType_TPF_USE_GRAD_PAL)
                }),
            )
        });
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        if ((((y) >= (0)) && ((y) < (self.Tab_Height)))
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
            if ((y) > (0))
                || ((crate::special_is_scroll_mod() != 0)
                    && ((((x) > (3)) && ((x) < (self.Eva_Width)))
                        || (((x) < ((width) - (3))) && ((x) > ((width) - (self.Eva_Width))))))
            {
                ok = true;
            }
            if ok {
                if (((*input) as i32) == (KeyNumType_KN_LMOUSE as i32)) {
                    let mut sel: i32 = -1_i32;
                    if ((x) < (self.Eva_Width)) {
                        sel = 0;
                    }
                    if ((x) > ((width) - (self.Eva_Width))) {
                        sel = 1;
                    }
                    if ((sel) >= (0)) {
                        (unsafe { TabClass::Set_Active((self as *mut TabClass), sel) });
                        (*input) = KeyNumType_KN_NONE;
                    }
                }
                crate::rec_override_mouse_shape(MouseType_MOUSE_NORMAL as i32, false);
            }
        }
        crate::rec_credits_ai();
        crate::rec_base_ai(*input, x, y);
    }
unsafe fn Set_Active(this: *mut Self, mut select: i32) {
        'switch: {
            match { select } {
                __v if __v == 0 => {
                    crate::rec_queue_options();
                    break 'switch;
                }
                __v if __v == 1 => {
                    crate::rec_activate(-1_i32);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn One_Time(&mut self) {
        let factor: i32 = if ((unsafe {
            crate::seen_buff_width()
        }) == (320))
        {
            1
        } else {
            2
        };
        self.Eva_Width = ((80) * (factor));
        self.Tab_Height = 0;
        crate::rec_one_time();
        (*TabShape_6_get_mut()) =
            crate::rec_hires_retrieve();
    }
}
impl Default for TabClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TabClass = std::mem::zeroed();
                // `TabClass::TabClass` (`TAB.CPP:59-62`) clears the
                // redraw flag; `Eva_Width`/`Tab_Height` come from One_Time.
                __v.IsToRedraw = (false as u32);
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TabShape_6_SyncCell<T>(T);
impl<T> std::ops::Deref for TabShape_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TabShape_6_SyncCell<T> {}
unsafe impl<T> Send for TabShape_6_SyncCell<T> {}

unsafe fn __static_init_TabShape_6() -> TabShape_6_SyncCell<*const c_void> {
    TabShape_6_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static TabShape_6: std::sync::OnceLock<TabShape_6_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TabShape_6_get() -> &'static *const c_void {
    &TabShape_6.get_or_init(|| unsafe { __static_init_TabShape_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TabShape_6_get_mut() -> &'static mut *const c_void {
    let cell = TabShape_6.get_or_init(|| unsafe { __static_init_TabShape_6() });
    &mut (*(cell as *const TabShape_6_SyncCell<*const c_void> as *mut TabShape_6_SyncCell<*const c_void>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *TabShape_6_get();
}
