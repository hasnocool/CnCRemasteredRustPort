extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type WWKey_Type = u32;
pub const WWKey_Type_WWKEY_SHIFT_BIT: WWKey_Type = 256;
pub const WWKey_Type_WWKEY_CTRL_BIT: WWKey_Type = 512;
pub const WWKey_Type_WWKEY_ALT_BIT: WWKey_Type = 1024;
pub const WWKey_Type_WWKEY_RLS_BIT: WWKey_Type = 2048;
pub const WWKey_Type_WWKEY_VK_BIT: WWKey_Type = 4096;
pub const WWKey_Type_WWKEY_DBL_BIT: WWKey_Type = 8192;
pub const WWKey_Type_WWKEY_BTN_BIT: WWKey_Type = 32768;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
    KeyState: [u8; 256],
    Buffer: [u16; 256],
    Head: i32,
    Tail: i32,
}
impl DefaultConstructibleUnsafe for WWKeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0);
        (&raw mut (*this).MouseQY).write(0);
        (&raw mut (*this).KeyState).write([0_u8; 256]);
        (&raw mut (*this).Buffer).write([0_u16; 256]);
        (&raw mut (*this).Head).write(0);
        (&raw mut (*this).Tail).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_0)) = this;
        {
            let mut __tmp_0 = { ((*this).KeyState.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 256]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
    }
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWKeyboardClass = <WWKeyboardClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_1 = u32;
pub const anon_1_KA_NONE: anon_1 = 0;
pub const anon_1_KA_MORE: anon_1 = 1;
pub const anon_1_KA_SETBKGDCOL: anon_1 = 2;
pub const anon_1_KA_SETFORECOL: anon_1 = 6;
pub const anon_1_KA_FORMFEED: anon_1 = 12;
pub const anon_1_KA_SPCTAB: anon_1 = 20;
pub const anon_1_KA_SETX: anon_1 = 25;
pub const anon_1_KA_SETY: anon_1 = 26;
pub const anon_1_KA_SPACE: anon_1 = 32;
pub const anon_1_KA_EXCLAMATION: anon_1 = 33;
pub const anon_1_KA_DQUOTE: anon_1 = 34;
pub const anon_1_KA_POUND: anon_1 = 35;
pub const anon_1_KA_DOLLAR: anon_1 = 36;
pub const anon_1_KA_PERCENT: anon_1 = 37;
pub const anon_1_KA_AMPER: anon_1 = 38;
pub const anon_1_KA_SQUOTE: anon_1 = 39;
pub const anon_1_KA_LPAREN: anon_1 = 40;
pub const anon_1_KA_RPAREN: anon_1 = 41;
pub const anon_1_KA_ASTERISK: anon_1 = 42;
pub const anon_1_KA_PLUS: anon_1 = 43;
pub const anon_1_KA_COMMA: anon_1 = 44;
pub const anon_1_KA_MINUS: anon_1 = 45;
pub const anon_1_KA_PERIOD: anon_1 = 46;
pub const anon_1_KA_SLASH: anon_1 = 47;
pub const anon_1_KA_0: anon_1 = 48;
pub const anon_1_KA_1: anon_1 = 49;
pub const anon_1_KA_2: anon_1 = 50;
pub const anon_1_KA_3: anon_1 = 51;
pub const anon_1_KA_4: anon_1 = 52;
pub const anon_1_KA_5: anon_1 = 53;
pub const anon_1_KA_6: anon_1 = 54;
pub const anon_1_KA_7: anon_1 = 55;
pub const anon_1_KA_8: anon_1 = 56;
pub const anon_1_KA_9: anon_1 = 57;
pub const anon_1_KA_COLON: anon_1 = 58;
pub const anon_1_KA_SEMICOLON: anon_1 = 59;
pub const anon_1_KA_LESS_THAN: anon_1 = 60;
pub const anon_1_KA_EQUAL: anon_1 = 61;
pub const anon_1_KA_GREATER_THAN: anon_1 = 62;
pub const anon_1_KA_QUESTION: anon_1 = 63;
pub const anon_1_KA_AT: anon_1 = 64;
pub const anon_1_KA_A: anon_1 = 65;
pub const anon_1_KA_B: anon_1 = 66;
pub const anon_1_KA_C: anon_1 = 67;
pub const anon_1_KA_D: anon_1 = 68;
pub const anon_1_KA_E: anon_1 = 69;
pub const anon_1_KA_F: anon_1 = 70;
pub const anon_1_KA_G: anon_1 = 71;
pub const anon_1_KA_H: anon_1 = 72;
pub const anon_1_KA_I: anon_1 = 73;
pub const anon_1_KA_J: anon_1 = 74;
pub const anon_1_KA_K: anon_1 = 75;
pub const anon_1_KA_L: anon_1 = 76;
pub const anon_1_KA_M: anon_1 = 77;
pub const anon_1_KA_N: anon_1 = 78;
pub const anon_1_KA_O: anon_1 = 79;
pub const anon_1_KA_P: anon_1 = 80;
pub const anon_1_KA_Q: anon_1 = 81;
pub const anon_1_KA_R: anon_1 = 82;
pub const anon_1_KA_S: anon_1 = 83;
pub const anon_1_KA_T: anon_1 = 84;
pub const anon_1_KA_U: anon_1 = 85;
pub const anon_1_KA_V: anon_1 = 86;
pub const anon_1_KA_W: anon_1 = 87;
pub const anon_1_KA_X: anon_1 = 88;
pub const anon_1_KA_Y: anon_1 = 89;
pub const anon_1_KA_Z: anon_1 = 90;
pub const anon_1_KA_LBRACKET: anon_1 = 91;
pub const anon_1_KA_BACKSLASH: anon_1 = 92;
pub const anon_1_KA_RBRACKET: anon_1 = 93;
pub const anon_1_KA_CARROT: anon_1 = 94;
pub const anon_1_KA_UNDERLINE: anon_1 = 95;
pub const anon_1_KA_GRAVE: anon_1 = 96;
pub const anon_1_KA_a: anon_1 = 97;
pub const anon_1_KA_b: anon_1 = 98;
pub const anon_1_KA_c: anon_1 = 99;
pub const anon_1_KA_d: anon_1 = 100;
pub const anon_1_KA_e: anon_1 = 101;
pub const anon_1_KA_f: anon_1 = 102;
pub const anon_1_KA_g: anon_1 = 103;
pub const anon_1_KA_h: anon_1 = 104;
pub const anon_1_KA_i: anon_1 = 105;
pub const anon_1_KA_j: anon_1 = 106;
pub const anon_1_KA_k: anon_1 = 107;
pub const anon_1_KA_l: anon_1 = 108;
pub const anon_1_KA_m: anon_1 = 109;
pub const anon_1_KA_n: anon_1 = 110;
pub const anon_1_KA_o: anon_1 = 111;
pub const anon_1_KA_p: anon_1 = 112;
pub const anon_1_KA_q: anon_1 = 113;
pub const anon_1_KA_r: anon_1 = 114;
pub const anon_1_KA_s: anon_1 = 115;
pub const anon_1_KA_t: anon_1 = 116;
pub const anon_1_KA_u: anon_1 = 117;
pub const anon_1_KA_v: anon_1 = 118;
pub const anon_1_KA_w: anon_1 = 119;
pub const anon_1_KA_x: anon_1 = 120;
pub const anon_1_KA_y: anon_1 = 121;
pub const anon_1_KA_z: anon_1 = 122;
pub const anon_1_KA_LBRACE: anon_1 = 123;
pub const anon_1_KA_BAR: anon_1 = 124;
pub const anon_1_KA_RBRACE: anon_1 = 125;
pub const anon_1_KA_TILDA: anon_1 = 126;
pub const anon_1_KA_ESC: anon_1 = 27;
pub const anon_1_KA_EXTEND: anon_1 = 27;
pub const anon_1_KA_RETURN: anon_1 = 13;
pub const anon_1_KA_BACKSPACE: anon_1 = 8;
pub const anon_1_KA_TAB: anon_1 = 9;
pub const anon_1_KA_DELETE: anon_1 = 46;
pub const anon_1_KA_INSERT: anon_1 = 45;
pub const anon_1_KA_PGDN: anon_1 = 34;
pub const anon_1_KA_DOWNRIGHT: anon_1 = 34;
pub const anon_1_KA_DOWN: anon_1 = 40;
pub const anon_1_KA_END: anon_1 = 35;
pub const anon_1_KA_DOWNLEFT: anon_1 = 35;
pub const anon_1_KA_RIGHT: anon_1 = 39;
pub const anon_1_KA_KEYPAD5: anon_1 = 41;
pub const anon_1_KA_LEFT: anon_1 = 37;
pub const anon_1_KA_PGUP: anon_1 = 33;
pub const anon_1_KA_UPRIGHT: anon_1 = 33;
pub const anon_1_KA_UP: anon_1 = 38;
pub const anon_1_KA_HOME: anon_1 = 36;
pub const anon_1_KA_UPLEFT: anon_1 = 36;
pub const anon_1_KA_F12: anon_1 = 123;
pub const anon_1_KA_F11: anon_1 = 122;
pub const anon_1_KA_F10: anon_1 = 121;
pub const anon_1_KA_F9: anon_1 = 120;
pub const anon_1_KA_F8: anon_1 = 119;
pub const anon_1_KA_F7: anon_1 = 118;
pub const anon_1_KA_F6: anon_1 = 117;
pub const anon_1_KA_F5: anon_1 = 116;
pub const anon_1_KA_F4: anon_1 = 115;
pub const anon_1_KA_F3: anon_1 = 114;
pub const anon_1_KA_F2: anon_1 = 113;
pub const anon_1_KA_F1: anon_1 = 112;
pub const anon_1_KA_LMOUSE: anon_1 = 1;
pub const anon_1_KA_RMOUSE: anon_1 = 2;
pub const anon_1_KA_SHIFT_BIT: anon_1 = 256;
pub const anon_1_KA_CTRL_BIT: anon_1 = 512;
pub const anon_1_KA_ALT_BIT: anon_1 = 1024;
pub const anon_1_KA_RLSE_BIT: anon_1 = 2048;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_0: KeyNumType = 48;
pub const KeyNumType_KN_1: KeyNumType = 49;
pub const KeyNumType_KN_2: KeyNumType = 50;
pub const KeyNumType_KN_3: KeyNumType = 51;
pub const KeyNumType_KN_4: KeyNumType = 52;
pub const KeyNumType_KN_5: KeyNumType = 53;
pub const KeyNumType_KN_6: KeyNumType = 54;
pub const KeyNumType_KN_7: KeyNumType = 55;
pub const KeyNumType_KN_8: KeyNumType = 56;
pub const KeyNumType_KN_9: KeyNumType = 57;
pub const KeyNumType_KN_A: KeyNumType = 65;
pub const KeyNumType_KN_B: KeyNumType = 66;
pub const KeyNumType_KN_BACKSLASH: KeyNumType = 220;
pub const KeyNumType_KN_BACKSPACE: KeyNumType = 8;
pub const KeyNumType_KN_C: KeyNumType = 67;
pub const KeyNumType_KN_CAPSLOCK: KeyNumType = 20;
pub const KeyNumType_KN_CENTER: KeyNumType = 12;
pub const KeyNumType_KN_COMMA: KeyNumType = 188;
pub const KeyNumType_KN_D: KeyNumType = 68;
pub const KeyNumType_KN_DELETE: KeyNumType = 46;
pub const KeyNumType_KN_DOWN: KeyNumType = 40;
pub const KeyNumType_KN_DOWNLEFT: KeyNumType = 35;
pub const KeyNumType_KN_DOWNRIGHT: KeyNumType = 34;
pub const KeyNumType_KN_E: KeyNumType = 69;
pub const KeyNumType_KN_END: KeyNumType = 35;
pub const KeyNumType_KN_EQUAL: KeyNumType = 187;
pub const KeyNumType_KN_ESC: KeyNumType = 27;
pub const KeyNumType_KN_E_DELETE: KeyNumType = 46;
pub const KeyNumType_KN_E_DOWN: KeyNumType = 98;
pub const KeyNumType_KN_E_END: KeyNumType = 97;
pub const KeyNumType_KN_E_HOME: KeyNumType = 103;
pub const KeyNumType_KN_E_INSERT: KeyNumType = 45;
pub const KeyNumType_KN_E_LEFT: KeyNumType = 100;
pub const KeyNumType_KN_E_PGDN: KeyNumType = 99;
pub const KeyNumType_KN_E_PGUP: KeyNumType = 105;
pub const KeyNumType_KN_E_RIGHT: KeyNumType = 102;
pub const KeyNumType_KN_E_UP: KeyNumType = 104;
pub const KeyNumType_KN_F: KeyNumType = 70;
pub const KeyNumType_KN_F1: KeyNumType = 112;
pub const KeyNumType_KN_F10: KeyNumType = 121;
pub const KeyNumType_KN_F11: KeyNumType = 122;
pub const KeyNumType_KN_F12: KeyNumType = 123;
pub const KeyNumType_KN_F2: KeyNumType = 113;
pub const KeyNumType_KN_F3: KeyNumType = 114;
pub const KeyNumType_KN_F4: KeyNumType = 115;
pub const KeyNumType_KN_F5: KeyNumType = 116;
pub const KeyNumType_KN_F6: KeyNumType = 117;
pub const KeyNumType_KN_F7: KeyNumType = 118;
pub const KeyNumType_KN_F8: KeyNumType = 119;
pub const KeyNumType_KN_F9: KeyNumType = 120;
pub const KeyNumType_KN_G: KeyNumType = 71;
pub const KeyNumType_KN_GRAVE: KeyNumType = 192;
pub const KeyNumType_KN_H: KeyNumType = 72;
pub const KeyNumType_KN_HOME: KeyNumType = 36;
pub const KeyNumType_KN_I: KeyNumType = 73;
pub const KeyNumType_KN_INSERT: KeyNumType = 45;
pub const KeyNumType_KN_J: KeyNumType = 74;
pub const KeyNumType_KN_K: KeyNumType = 75;
pub const KeyNumType_KN_KEYPAD_ASTERISK: KeyNumType = 106;
pub const KeyNumType_KN_KEYPAD_MINUS: KeyNumType = 109;
pub const KeyNumType_KN_KEYPAD_PLUS: KeyNumType = 107;
pub const KeyNumType_KN_KEYPAD_RETURN: KeyNumType = 13;
pub const KeyNumType_KN_KEYPAD_SLASH: KeyNumType = 111;
pub const KeyNumType_KN_L: KeyNumType = 76;
pub const KeyNumType_KN_LALT: KeyNumType = 18;
pub const KeyNumType_KN_LBRACKET: KeyNumType = 219;
pub const KeyNumType_KN_LCTRL: KeyNumType = 17;
pub const KeyNumType_KN_LEFT: KeyNumType = 37;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 1;
pub const KeyNumType_KN_LSHIFT: KeyNumType = 16;
pub const KeyNumType_KN_M: KeyNumType = 77;
pub const KeyNumType_KN_MINUS: KeyNumType = 189;
pub const KeyNumType_KN_N: KeyNumType = 78;
pub const KeyNumType_KN_NUMLOCK: KeyNumType = 144;
pub const KeyNumType_KN_O: KeyNumType = 79;
pub const KeyNumType_KN_P: KeyNumType = 80;
pub const KeyNumType_KN_PAUSE: KeyNumType = 19;
pub const KeyNumType_KN_PERIOD: KeyNumType = 190;
pub const KeyNumType_KN_PGDN: KeyNumType = 34;
pub const KeyNumType_KN_PGUP: KeyNumType = 33;
pub const KeyNumType_KN_PRNTSCRN: KeyNumType = 42;
pub const KeyNumType_KN_Q: KeyNumType = 81;
pub const KeyNumType_KN_R: KeyNumType = 82;
pub const KeyNumType_KN_RALT: KeyNumType = 18;
pub const KeyNumType_KN_RBRACKET: KeyNumType = 221;
pub const KeyNumType_KN_RCTRL: KeyNumType = 17;
pub const KeyNumType_KN_RETURN: KeyNumType = 13;
pub const KeyNumType_KN_RIGHT: KeyNumType = 39;
pub const KeyNumType_KN_RMOUSE: KeyNumType = 2;
pub const KeyNumType_KN_RSHIFT: KeyNumType = 16;
pub const KeyNumType_KN_S: KeyNumType = 83;
pub const KeyNumType_KN_SCROLLLOCK: KeyNumType = 145;
pub const KeyNumType_KN_SEMICOLON: KeyNumType = 186;
pub const KeyNumType_KN_SLASH: KeyNumType = 191;
pub const KeyNumType_KN_SPACE: KeyNumType = 32;
pub const KeyNumType_KN_SQUOTE: KeyNumType = 222;
pub const KeyNumType_KN_T: KeyNumType = 84;
pub const KeyNumType_KN_TAB: KeyNumType = 9;
pub const KeyNumType_KN_U: KeyNumType = 85;
pub const KeyNumType_KN_UP: KeyNumType = 38;
pub const KeyNumType_KN_UPLEFT: KeyNumType = 36;
pub const KeyNumType_KN_UPRIGHT: KeyNumType = 33;
pub const KeyNumType_KN_V: KeyNumType = 86;
pub const KeyNumType_KN_W: KeyNumType = 87;
pub const KeyNumType_KN_X: KeyNumType = 88;
pub const KeyNumType_KN_Y: KeyNumType = 89;
pub const KeyNumType_KN_Z: KeyNumType = 90;
pub const KeyNumType_KN_SHIFT_BIT: KeyNumType = 256;
pub const KeyNumType_KN_CTRL_BIT: KeyNumType = 512;
pub const KeyNumType_KN_ALT_BIT: KeyNumType = 1024;
pub const KeyNumType_KN_RLSE_BIT: KeyNumType = 2048;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type MonoClass_MonoClassPageEnums = u32;
pub const MonoClass_MonoClassPageEnums_COLUMNS: MonoClass_MonoClassPageEnums = 80;
pub const MonoClass_MonoClassPageEnums_LINES: MonoClass_MonoClassPageEnums = 25;
pub const MonoClass_MonoClassPageEnums_MAX_MONO_PAGES: MonoClass_MonoClassPageEnums = 16;
pub type MonoClass_MonoAttribute = u32;
pub const MonoClass_MonoAttribute_INVISIBLE: MonoClass_MonoAttribute = 0;
pub const MonoClass_MonoAttribute_UNDERLINE: MonoClass_MonoAttribute = 1;
pub const MonoClass_MonoAttribute_BLINKING: MonoClass_MonoAttribute = 144;
pub const MonoClass_MonoAttribute_NORMAL: MonoClass_MonoAttribute = 2;
pub const MonoClass_MonoAttribute_INVERSE: MonoClass_MonoAttribute = 112;
pub type MonoClass_BoxStyleType = u32;
pub const MonoClass_BoxStyleType_SINGLE: MonoClass_BoxStyleType = 0;
pub const MonoClass_BoxStyleType_DOUBLE_HORZ: MonoClass_BoxStyleType = 1;
pub const MonoClass_BoxStyleType_DOUBLE_VERT: MonoClass_BoxStyleType = 2;
pub const MonoClass_BoxStyleType_DOUBLE: MonoClass_BoxStyleType = 3;
pub const MonoClass_BoxStyleType_COUNT: MonoClass_BoxStyleType = 4;
pub type MonoClass_MonoClassPortEnums = u32;
pub const MonoClass_MonoClassPortEnums_CONTROL_PORT: MonoClass_MonoClassPortEnums = 948;
pub const MonoClass_MonoClassPortEnums_DATA_PORT: MonoClass_MonoClassPortEnums = 949;
pub const MonoClass_MonoClassPortEnums_SIZE_OF_PAGE: MonoClass_MonoClassPortEnums = 4000;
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
struct MonoClass_BoxDataType {
    pub UpperLeft: u8,
    pub TopEdge: u8,
    pub UpperRight: u8,
    pub RightEdge: u8,
    pub BottomRight: u8,
    pub BottomEdge: u8,
    pub BottomLeft: u8,
    pub LeftEdge: u8,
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
struct MonoClass_CellType {
    pub Character: u8,
    pub Attribute: u8,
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
)]
struct MonoClass_MonoPageType {
    pub Data: [[MonoClass_CellType; 80]; 25],
}
impl Default for MonoClass_MonoPageType {
    fn default() -> Self {
        unsafe {
            MonoClass_MonoPageType {
                Data: [[<MonoClass_CellType>::default(); 80]; 25],
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct MonoClass {
    X: i32,
    Y: i32,
    Attrib: MonoClass_MonoAttribute,
    Page: i32,
    SubX: i32,
    SubY: i32,
    SubW: i32,
    SubH: i32,
}
impl MonoClass {
    pub unsafe fn Enable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_4)) = true;
    }
    pub unsafe fn Disable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_4)) = false;
    }
    pub unsafe fn Is_Enabled() -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_4));
    }
    pub unsafe fn Get_Current() -> *mut MonoClass {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_3))[(0) as usize];
    }
    pub unsafe fn Set_Default_Attribute(this: *mut Self, mut attrib: MonoClass_MonoAttribute) {
        (*this).Attrib = attrib;
    }
    pub unsafe fn Get_X(this: *const Self) -> i32 {
        return (*this).X;
    }
    pub unsafe fn Get_Y(this: *const Self) -> i32 {
        return (*this).Y;
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return ((*this).SubW);
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return ((*this).SubH);
    }
    unsafe fn Raw_Ptr(this: *const Self, mut page: i32) -> *mut MonoClass_MonoPageType {
        return (&mut (*(720896 as *mut MonoClass_MonoPageType).offset((page) as isize))
            as *mut MonoClass_MonoPageType);
    }
    unsafe fn Page_Ptr(this: *const Self) -> *mut MonoClass_MonoPageType {
        return (unsafe {
            let _page: i32 = (*this).Page;
            MonoClass::Raw_Ptr(this, _page)
        });
    }
}
pub static mut _Kbd_0: std::cell::LazyCell<*mut WWKeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl WWKeyboardClass {
    unsafe fn Buff_Get(this: *mut Self) -> u16 {
        'loop_: while !((unsafe { WWKeyboardClass::Check((this).cast_const()) }) != 0) {}
        let mut temp: u16 = (unsafe { WWKeyboardClass::Fetch_Element(this) });
        if (unsafe { WWKeyboardClass::Is_Mouse_Key(temp) }) {
            (*this).MouseQX = ((unsafe { WWKeyboardClass::Fetch_Element(this) }) as i32);
            (*this).MouseQY = ((unsafe { WWKeyboardClass::Fetch_Element(this) }) as i32);
        }
        return (temp);
    }
}
impl WWKeyboardClass {
    unsafe fn Is_Mouse_Key(mut key: u16) -> bool {
        key = ((key as i32) & 255) as u16;
        return ((((key as i32) == (1)) || ((key as i32) == (4))) || ((key as i32) == (2)));
    }
}
impl WWKeyboardClass {
    pub unsafe fn Check(this: *const Self) -> u16 {
        (unsafe {
            WWKeyboardClass::Fill_Buffer_From_System(&raw mut (*(this as *mut WWKeyboardClass)))
        });
        if (unsafe { WWKeyboardClass::Is_Buffer_Empty(this) }) {
            return ((false) as u16);
        }
        return (unsafe { WWKeyboardClass::Peek_Element(this) });
    }
}
impl WWKeyboardClass {
    pub unsafe fn Get(this: *mut Self) -> u16 {
        'loop_: while !((unsafe { WWKeyboardClass::Check((this).cast_const()) }) != 0) {}
        return (unsafe { WWKeyboardClass::Buff_Get(this) });
    }
}
impl WWKeyboardClass {
    pub unsafe fn Put(this: *mut Self, mut key: u16) -> bool {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Full((this).cast_const()) }) {
            (unsafe { WWKeyboardClass::Put_Element(this, key) });
            return (true);
        }
        return (false);
    }
}
impl WWKeyboardClass {
    unsafe fn Put_Key_Message(this: *mut Self, mut vk_key: u16, mut release: bool) -> bool {
        if !(unsafe { WWKeyboardClass::Is_Mouse_Key(vk_key) }) {
            if (((((unsafe { GetKeyState_5(16) }) as i32) & (32768)) != (0))
                || ((((unsafe { GetKeyState_5(20) }) as i32) & (8)) != (0)))
                || ((((unsafe { GetKeyState_5(144) }) as i32) & (8)) != (0))
            {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_SHIFT_BIT as i32)) as u16;
            }
            if ((((unsafe { GetKeyState_5(17) }) as i32) & (32768)) != (0)) {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_CTRL_BIT as i32)) as u16;
            }
            if ((((unsafe { GetKeyState_5(18) }) as i32) & (32768)) != (0)) {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_ALT_BIT as i32)) as u16;
            }
        }
        if release {
            vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_RLS_BIT as i32)) as u16;
        }
        return (unsafe { WWKeyboardClass::Put(this, vk_key) });
    }
}
impl WWKeyboardClass {
    pub unsafe fn To_ASCII(this: *mut Self, mut key: u16) -> libc::c_char {
        if (((key as i32) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != 0) {
            return ('\0' as libc::c_char);
        }
        if (((key as i32) & (WWKey_Type_WWKEY_SHIFT_BIT as i32)) != 0) {
            (*this).KeyState[(16) as usize] = 128_u8;
        }
        if (((key as i32) & (WWKey_Type_WWKEY_CTRL_BIT as i32)) != 0) {
            (*this).KeyState[(17) as usize] = 128_u8;
        }
        if (((key as i32) & (WWKey_Type_WWKEY_ALT_BIT as i32)) != 0) {
            (*this).KeyState[(18) as usize] = 128_u8;
        }
        let mut buffer: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut result: i32 = 1;
        let mut scancode: i32 = 0;
        let mut override_: libc::c_char = ('\0' as libc::c_char);
        'switch: {
            match { ((key as i32) & (255)) } {
                _ => {
                    scancode = ((unsafe { MapVirtualKey_6((((key as i32) & (255)) as u32), 0_u32) })
                        as i32);
                    result = (unsafe {
                        ToAscii_7(
                            (((key as i32) & (255)) as u32),
                            (scancode as u32),
                            ((*this).KeyState.as_mut_ptr() as *mut u8),
                            (buffer.as_mut_ptr() as *mut u16),
                            0_u32,
                        )
                    });
                    break 'switch;
                }
            }
        };
        if (((key as i32) & (WWKey_Type_WWKEY_SHIFT_BIT as i32)) != 0) {
            (*this).KeyState[(16) as usize] = 0_u8;
        }
        if (((key as i32) & (WWKey_Type_WWKEY_CTRL_BIT as i32)) != 0) {
            (*this).KeyState[(17) as usize] = 0_u8;
        }
        if (((key as i32) & (WWKey_Type_WWKEY_ALT_BIT as i32)) != 0) {
            (*this).KeyState[(18) as usize] = 0_u8;
        }
        if ((result) != (1)) {
            return ('\0' as libc::c_char);
        }
        if ((override_ as i32) != (0)) {
            return (override_);
        }
        return (buffer[(0) as usize]);
    }
}
impl WWKeyboardClass {
    pub unsafe fn Down(this: *mut Self, mut key: u16) -> bool {
        return (if (((unsafe { GetAsyncKeyState_8(((key as i32) & (255))) }) as i32) == (0)) {
            false
        } else {
            true
        });
    }
}
impl WWKeyboardClass {
    unsafe fn Fetch_Element(this: *mut Self) -> u16 {
        let mut val: u16 = 0_u16;
        if (((*this).Head) != ((*this).Tail)) {
            val = (*this).Buffer[((*this).Head) as usize];
            (*this).Head = ((((*this).Head) + (1))
                % (((::std::mem::size_of::<[u16; 256]>() as usize)
                    .wrapping_div((::std::mem::size_of::<u16>() as usize)))
                    as i32));
        }
        return (val);
    }
}
impl WWKeyboardClass {
    unsafe fn Peek_Element(this: *const Self) -> u16 {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Empty(this) }) {
            return ((*this).Buffer[((*this).Head) as usize]);
        }
        return ((0) as u16);
    }
}
impl WWKeyboardClass {
    unsafe fn Put_Element(this: *mut Self, mut val: u16) -> bool {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Full((this).cast_const()) }) {
            let mut temp: i32 = ((((*this).Tail) + (1))
                % (((::std::mem::size_of::<[u16; 256]>() as usize)
                    .wrapping_div((::std::mem::size_of::<u16>() as usize)))
                    as i32));
            (*this).Buffer[((*this).Tail) as usize] = val;
            (*this).Tail = temp;
            return (true);
        }
        return (false);
    }
}
impl WWKeyboardClass {
    unsafe fn Is_Buffer_Full(this: *const Self) -> bool {
        if (((((*this).Tail) + (1))
            % (((::std::mem::size_of::<[u16; 256]>() as usize)
                .wrapping_div((::std::mem::size_of::<u16>() as usize))) as i32))
            == ((*this).Head))
        {
            return (true);
        }
        return (false);
    }
}
impl WWKeyboardClass {
    unsafe fn Is_Buffer_Empty(this: *const Self) -> bool {
        if (((*this).Head) == ((*this).Tail)) {
            return (true);
        }
        return (false);
    }
}
impl WWKeyboardClass {
    unsafe fn Fill_Buffer_From_System(this: *mut Self) {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Full((this).cast_const()) }) {
            let mut msg: tagMSG = unsafe { std::mem::zeroed::<tagMSG>() };
            'loop_: while ((unsafe {
                PeekMessage_9(
                    (&mut msg as *mut tagMSG),
                    std::ptr::null_mut(),
                    0_u32,
                    0_u32,
                    0_u32,
                )
            }) != 0)
            {
                if !((unsafe {
                    GetMessage_10(
                        (&mut msg as *mut tagMSG),
                        std::ptr::null_mut(),
                        0_u32,
                        0_u32,
                    )
                }) != 0)
                {
                    return;
                }
                (unsafe { TranslateMessage_11((&mut msg as *mut tagMSG).cast_const()) });
                (unsafe { DispatchMessage_12((&mut msg as *mut tagMSG).cast_const()) });
            }
        }
    }
}
impl WWKeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Head = (*this).Tail;
    }
}
impl WWKeyboardClass {
    pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut ::libc::c_void,
        mut message: u32,
        mut wParam: u32,
        mut lParam: i64,
    ) {
        'switch: {
            match { message } {
                __v if __v == 260_u32 || __v == 256_u32 => {
                    if ((wParam) == (145_u32)) {
                        (unsafe { Stop_Execution_13() });
                    } else {
                        (unsafe { WWKeyboardClass::Put_Key_Message(this, (wParam as u16), false) });
                    }
                    break 'switch;
                }
                __v if __v == 261_u32 || __v == 257_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, (wParam as u16), true) });
                    break 'switch;
                }
                __v if __v == 513_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 1_u16, false) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 514_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 1_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 515_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 1_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 1_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 519_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 4_u16, false) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 520_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 4_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 521_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 4_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 4_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 516_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 2_u16, false) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 517_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 2_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 518_u32 => {
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 2_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    (unsafe { WWKeyboardClass::Put_Key_Message(this, 2_u16, true) });
                    (unsafe {
                        WWKeyboardClass::Put(this, ((((lParam) as u64) & (65535_u64)) as u16))
                    });
                    (unsafe {
                        WWKeyboardClass::Put(
                            this,
                            (((((lParam) as u64) >> (16)) & (65535_u64)) as u16),
                        )
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
    }
}
impl CopyAssignableUnsafe for MonoClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("MonoClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for MonoClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("MonoClass::copy_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for MonoClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("MonoClass::default_constructor is never defined")
    }
}
impl DestructibleUnsafe for MonoClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("MonoClass::destroy is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _Kbd_0);
}
