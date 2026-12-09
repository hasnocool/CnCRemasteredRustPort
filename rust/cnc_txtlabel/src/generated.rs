use std::ffi::{c_char};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            RemapControlType {
                BrightColor: 0_u8,
                Color: 0_u8,
                RemapTable: [0_u8; 256],
                FontRemap: [0_u8; 16],
                Shadow: 0_u8,
                Background: 0_u8,
                Corners: 0_u8,
                Highlight: 0_u8,
                Box: 0_u8,
                Bright: 0_u8,
                Underline: 0_u8,
                Bar: 0_u8,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextLabelClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub UserData1: u32,
    pub UserData2: u32,
    pub Style: u16,
    pub Text: *mut c_char,
    pub Color: *mut RemapControlType,
    pub PixWidth: i32,
}
impl TextLabelClass {
pub unsafe fn construct(
        this: *mut Self,
        mut txt: *mut c_char,
        mut x: i32,
        mut y: i32,
        mut color: *mut RemapControlType,
        mut style: u16,
    ) {
        (&raw mut (*this).UserData1).write(0_u32);
        (&raw mut (*this).UserData2).write(0_u32);
        (&raw mut (*this).Style).write(0_u16);
        (&raw mut (*this).Text).write(std::ptr::null_mut());
        (&raw mut (*this).Color).write(std::ptr::null_mut());
        (&raw mut (*this).PixWidth).write(0_i32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = 1_i32;
        (*this).Height = 1_i32;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = 0_u32;
        (*this).IsDisabled = (false as u32);
        (*this).Text = txt;
        (*this).Color = color;
        (*this).Style = style;
        (*this).UserData1 = 0_u32;
        (*this).UserData2 = 0_u32;
        (*this).PixWidth = -1_i32;
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { GadgetClass::Draw_Me(&mut *((self as *mut Self) as *mut GadgetClass), forced) }) != 0) {
            if ((self.PixWidth) == (-1_i32)) {
                (unsafe {
                    let _text: *const c_char = (self.Text).cast_const();
                    let _x: u32 = (self.X as u32);
                    let _y: u32 = (self.Y as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = self.Style;
                    Simple_Text_Print_0(_text, _x, _y, _fore, 0_u32, _flag)
                });
            } else {
                (unsafe {
                    let _text: *const c_char = (self.Text).cast_const();
                    let _x: u32 = (self.X as u32);
                    let _y: u32 = (self.Y as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = self.Style;
                    let _width: i32 = self.PixWidth;
                    Conquer_Clip_Text_Print_1(_text, _x, _y, _fore, 0_u32, _flag, _width)
                });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Text(&mut self, txt: *mut c_char) {
        self.Text = txt;
    }
}

// ---------------------------------------------------------------------------
// The two renderers `Draw_Me` reaches, stood in for.
//
// `Simple_Text_Print(Text, ..., Color, TBLACK, Style)` and
// `Conquer_Clip_Text_Print(Text, ..., Color, TBLACK, Style, PixWidth)` print to
// the screen; the screen is not this unit's arithmetic. Both record the call
// and its arguments instead, and the differential harness compares the records
// on the C++ side and the Rust side. The label's own `Draw_Me` is what is under
// test; the recorder is how its choice and arguments are observed.
// ---------------------------------------------------------------------------

/// Called by the label: 0 none, 1 `Simple_Text_Print`,
/// 2 `Conquer_Clip_Text_Print`.
pub static mut CNC_TXT_CALL_KIND: i32 = 0;
pub static mut CNC_TXT_CALL_X: u32 = 0;
pub static mut CNC_TXT_CALL_Y: u32 = 0;
pub static mut CNC_TXT_CALL_FORE: *mut RemapControlType = std::ptr::null_mut();
pub static mut CNC_TXT_CALL_BACK: u32 = 0;
pub static mut CNC_TXT_CALL_FLAG: u16 = 0;
pub static mut CNC_TXT_CALL_WIDTH: i32 = 0;
pub static mut CNC_TXT_CALL_TEXT: *const c_char = std::ptr::null();

/// Reset the recorder before a `Draw_Me` call.
pub unsafe fn cnc_txtlabel_reset_call() {
    CNC_TXT_CALL_KIND = 0;
    CNC_TXT_CALL_X = 0;
    CNC_TXT_CALL_Y = 0;
    CNC_TXT_CALL_FORE = std::ptr::null_mut();
    CNC_TXT_CALL_BACK = 0;
    CNC_TXT_CALL_FLAG = 0;
    CNC_TXT_CALL_WIDTH = 0;
    CNC_TXT_CALL_TEXT = std::ptr::null();
}

unsafe fn record_call(kind: i32, text: *const c_char, x: u32, y: u32,
                      fore: *mut RemapControlType, back: u32, flag: u16,
                      width: i32) {
    CNC_TXT_CALL_KIND = kind;
    CNC_TXT_CALL_TEXT = text;
    CNC_TXT_CALL_X = x;
    CNC_TXT_CALL_Y = y;
    CNC_TXT_CALL_FORE = fore;
    CNC_TXT_CALL_BACK = back;
    CNC_TXT_CALL_FLAG = flag;
    CNC_TXT_CALL_WIDTH = width;
}

/// `FUNCTION.H:603`'s unclipped renderer. It has no varargs: the text is a
/// named parameter, which is the Red Alert contract.
pub unsafe fn Simple_Text_Print_0(text: *const c_char, x: u32, y: u32,
                                  fore: *mut RemapControlType, back: u32,
                                  flag: u16) {
    record_call(1, text, x, y, fore, back, flag, 0);
}

/// `FUNCTION.H:597`'s clipping renderer, with the width the label supplies.
pub unsafe fn Conquer_Clip_Text_Print_1(text: *const c_char, x: u32, y: u32,
                                        fore: *mut RemapControlType, back: u32,
                                        flag: u16, width: i32) {
    record_call(2, text, x, y, fore, back, flag, width);
}

pub unsafe fn __cpp2rust_init_globals() {}
