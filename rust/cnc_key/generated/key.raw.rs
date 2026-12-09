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
pub type KeyASCIIType = u32;
pub const KeyASCIIType_KA_NONE: KeyASCIIType = 0;
pub const KeyASCIIType_KA_MORE: KeyASCIIType = 1;
pub const KeyASCIIType_KA_SETBKGDCOL: KeyASCIIType = 2;
pub const KeyASCIIType_KA_SETFORECOL: KeyASCIIType = 6;
pub const KeyASCIIType_KA_FORMFEED: KeyASCIIType = 12;
pub const KeyASCIIType_KA_SPCTAB: KeyASCIIType = 20;
pub const KeyASCIIType_KA_SETX: KeyASCIIType = 25;
pub const KeyASCIIType_KA_SETY: KeyASCIIType = 26;
pub const KeyASCIIType_KA_SPACE: KeyASCIIType = 32;
pub const KeyASCIIType_KA_EXCLAMATION: KeyASCIIType = 33;
pub const KeyASCIIType_KA_DQUOTE: KeyASCIIType = 34;
pub const KeyASCIIType_KA_POUND: KeyASCIIType = 35;
pub const KeyASCIIType_KA_DOLLAR: KeyASCIIType = 36;
pub const KeyASCIIType_KA_PERCENT: KeyASCIIType = 37;
pub const KeyASCIIType_KA_AMPER: KeyASCIIType = 38;
pub const KeyASCIIType_KA_SQUOTE: KeyASCIIType = 39;
pub const KeyASCIIType_KA_LPAREN: KeyASCIIType = 40;
pub const KeyASCIIType_KA_RPAREN: KeyASCIIType = 41;
pub const KeyASCIIType_KA_ASTERISK: KeyASCIIType = 42;
pub const KeyASCIIType_KA_PLUS: KeyASCIIType = 43;
pub const KeyASCIIType_KA_COMMA: KeyASCIIType = 44;
pub const KeyASCIIType_KA_MINUS: KeyASCIIType = 45;
pub const KeyASCIIType_KA_PERIOD: KeyASCIIType = 46;
pub const KeyASCIIType_KA_SLASH: KeyASCIIType = 47;
pub const KeyASCIIType_KA_0: KeyASCIIType = 48;
pub const KeyASCIIType_KA_1: KeyASCIIType = 49;
pub const KeyASCIIType_KA_2: KeyASCIIType = 50;
pub const KeyASCIIType_KA_3: KeyASCIIType = 51;
pub const KeyASCIIType_KA_4: KeyASCIIType = 52;
pub const KeyASCIIType_KA_5: KeyASCIIType = 53;
pub const KeyASCIIType_KA_6: KeyASCIIType = 54;
pub const KeyASCIIType_KA_7: KeyASCIIType = 55;
pub const KeyASCIIType_KA_8: KeyASCIIType = 56;
pub const KeyASCIIType_KA_9: KeyASCIIType = 57;
pub const KeyASCIIType_KA_COLON: KeyASCIIType = 58;
pub const KeyASCIIType_KA_SEMICOLON: KeyASCIIType = 59;
pub const KeyASCIIType_KA_LESS_THAN: KeyASCIIType = 60;
pub const KeyASCIIType_KA_EQUAL: KeyASCIIType = 61;
pub const KeyASCIIType_KA_GREATER_THAN: KeyASCIIType = 62;
pub const KeyASCIIType_KA_QUESTION: KeyASCIIType = 63;
pub const KeyASCIIType_KA_AT: KeyASCIIType = 64;
pub const KeyASCIIType_KA_A: KeyASCIIType = 65;
pub const KeyASCIIType_KA_B: KeyASCIIType = 66;
pub const KeyASCIIType_KA_C: KeyASCIIType = 67;
pub const KeyASCIIType_KA_D: KeyASCIIType = 68;
pub const KeyASCIIType_KA_E: KeyASCIIType = 69;
pub const KeyASCIIType_KA_F: KeyASCIIType = 70;
pub const KeyASCIIType_KA_G: KeyASCIIType = 71;
pub const KeyASCIIType_KA_H: KeyASCIIType = 72;
pub const KeyASCIIType_KA_I: KeyASCIIType = 73;
pub const KeyASCIIType_KA_J: KeyASCIIType = 74;
pub const KeyASCIIType_KA_K: KeyASCIIType = 75;
pub const KeyASCIIType_KA_L: KeyASCIIType = 76;
pub const KeyASCIIType_KA_M: KeyASCIIType = 77;
pub const KeyASCIIType_KA_N: KeyASCIIType = 78;
pub const KeyASCIIType_KA_O: KeyASCIIType = 79;
pub const KeyASCIIType_KA_P: KeyASCIIType = 80;
pub const KeyASCIIType_KA_Q: KeyASCIIType = 81;
pub const KeyASCIIType_KA_R: KeyASCIIType = 82;
pub const KeyASCIIType_KA_S: KeyASCIIType = 83;
pub const KeyASCIIType_KA_T: KeyASCIIType = 84;
pub const KeyASCIIType_KA_U: KeyASCIIType = 85;
pub const KeyASCIIType_KA_V: KeyASCIIType = 86;
pub const KeyASCIIType_KA_W: KeyASCIIType = 87;
pub const KeyASCIIType_KA_X: KeyASCIIType = 88;
pub const KeyASCIIType_KA_Y: KeyASCIIType = 89;
pub const KeyASCIIType_KA_Z: KeyASCIIType = 90;
pub const KeyASCIIType_KA_LBRACKET: KeyASCIIType = 91;
pub const KeyASCIIType_KA_BACKSLASH: KeyASCIIType = 92;
pub const KeyASCIIType_KA_RBRACKET: KeyASCIIType = 93;
pub const KeyASCIIType_KA_CARROT: KeyASCIIType = 94;
pub const KeyASCIIType_KA_UNDERLINE: KeyASCIIType = 95;
pub const KeyASCIIType_KA_GRAVE: KeyASCIIType = 96;
pub const KeyASCIIType_KA_a: KeyASCIIType = 97;
pub const KeyASCIIType_KA_b: KeyASCIIType = 98;
pub const KeyASCIIType_KA_c: KeyASCIIType = 99;
pub const KeyASCIIType_KA_d: KeyASCIIType = 100;
pub const KeyASCIIType_KA_e: KeyASCIIType = 101;
pub const KeyASCIIType_KA_f: KeyASCIIType = 102;
pub const KeyASCIIType_KA_g: KeyASCIIType = 103;
pub const KeyASCIIType_KA_h: KeyASCIIType = 104;
pub const KeyASCIIType_KA_i: KeyASCIIType = 105;
pub const KeyASCIIType_KA_j: KeyASCIIType = 106;
pub const KeyASCIIType_KA_k: KeyASCIIType = 107;
pub const KeyASCIIType_KA_l: KeyASCIIType = 108;
pub const KeyASCIIType_KA_m: KeyASCIIType = 109;
pub const KeyASCIIType_KA_n: KeyASCIIType = 110;
pub const KeyASCIIType_KA_o: KeyASCIIType = 111;
pub const KeyASCIIType_KA_p: KeyASCIIType = 112;
pub const KeyASCIIType_KA_q: KeyASCIIType = 113;
pub const KeyASCIIType_KA_r: KeyASCIIType = 114;
pub const KeyASCIIType_KA_s: KeyASCIIType = 115;
pub const KeyASCIIType_KA_t: KeyASCIIType = 116;
pub const KeyASCIIType_KA_u: KeyASCIIType = 117;
pub const KeyASCIIType_KA_v: KeyASCIIType = 118;
pub const KeyASCIIType_KA_w: KeyASCIIType = 119;
pub const KeyASCIIType_KA_x: KeyASCIIType = 120;
pub const KeyASCIIType_KA_y: KeyASCIIType = 121;
pub const KeyASCIIType_KA_z: KeyASCIIType = 122;
pub const KeyASCIIType_KA_LBRACE: KeyASCIIType = 123;
pub const KeyASCIIType_KA_BAR: KeyASCIIType = 124;
pub const KeyASCIIType_KA_RBRACE: KeyASCIIType = 125;
pub const KeyASCIIType_KA_TILDA: KeyASCIIType = 126;
pub const KeyASCIIType_KA_ESC: KeyASCIIType = 27;
pub const KeyASCIIType_KA_EXTEND: KeyASCIIType = 27;
pub const KeyASCIIType_KA_RETURN: KeyASCIIType = 13;
pub const KeyASCIIType_KA_BACKSPACE: KeyASCIIType = 8;
pub const KeyASCIIType_KA_TAB: KeyASCIIType = 9;
pub const KeyASCIIType_KA_DELETE: KeyASCIIType = 46;
pub const KeyASCIIType_KA_INSERT: KeyASCIIType = 45;
pub const KeyASCIIType_KA_PGDN: KeyASCIIType = 34;
pub const KeyASCIIType_KA_DOWNRIGHT: KeyASCIIType = 34;
pub const KeyASCIIType_KA_DOWN: KeyASCIIType = 40;
pub const KeyASCIIType_KA_END: KeyASCIIType = 35;
pub const KeyASCIIType_KA_DOWNLEFT: KeyASCIIType = 35;
pub const KeyASCIIType_KA_RIGHT: KeyASCIIType = 39;
pub const KeyASCIIType_KA_KEYPAD5: KeyASCIIType = 41;
pub const KeyASCIIType_KA_LEFT: KeyASCIIType = 37;
pub const KeyASCIIType_KA_PGUP: KeyASCIIType = 33;
pub const KeyASCIIType_KA_UPRIGHT: KeyASCIIType = 33;
pub const KeyASCIIType_KA_UP: KeyASCIIType = 38;
pub const KeyASCIIType_KA_HOME: KeyASCIIType = 36;
pub const KeyASCIIType_KA_UPLEFT: KeyASCIIType = 36;
pub const KeyASCIIType_KA_F12: KeyASCIIType = 123;
pub const KeyASCIIType_KA_F11: KeyASCIIType = 122;
pub const KeyASCIIType_KA_F10: KeyASCIIType = 121;
pub const KeyASCIIType_KA_F9: KeyASCIIType = 120;
pub const KeyASCIIType_KA_F8: KeyASCIIType = 119;
pub const KeyASCIIType_KA_F7: KeyASCIIType = 118;
pub const KeyASCIIType_KA_F6: KeyASCIIType = 117;
pub const KeyASCIIType_KA_F5: KeyASCIIType = 116;
pub const KeyASCIIType_KA_F4: KeyASCIIType = 115;
pub const KeyASCIIType_KA_F3: KeyASCIIType = 114;
pub const KeyASCIIType_KA_F2: KeyASCIIType = 113;
pub const KeyASCIIType_KA_F1: KeyASCIIType = 112;
pub const KeyASCIIType_KA_LMOUSE: KeyASCIIType = 1;
pub const KeyASCIIType_KA_RMOUSE: KeyASCIIType = 2;
pub const KeyASCIIType_KA_SHIFT_BIT: KeyASCIIType = 256;
pub const KeyASCIIType_KA_CTRL_BIT: KeyASCIIType = 512;
pub const KeyASCIIType_KA_ALT_BIT: KeyASCIIType = 1024;
pub const KeyASCIIType_KA_RLSE_BIT: KeyASCIIType = 2048;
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
            if (((((unsafe { GetKeyState_0(16) }) as i32) & (32768)) != (0))
                || ((((unsafe { GetKeyState_0(20) }) as i32) & (8)) != (0)))
                || ((((unsafe { GetKeyState_0(144) }) as i32) & (8)) != (0))
            {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_SHIFT_BIT as i32)) as u16;
            }
            if ((((unsafe { GetKeyState_0(17) }) as i32) & (32768)) != (0)) {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_CTRL_BIT as i32)) as u16;
            }
            if ((((unsafe { GetKeyState_0(18) }) as i32) & (32768)) != (0)) {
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
    unsafe fn Put_Mouse_Message(
        this: *mut Self,
        mut vk_key: u16,
        mut x: i32,
        mut y: i32,
        mut release: bool,
    ) -> bool {
        if ((unsafe { WWKeyboardClass::Available_Buffer_Room((this).cast_const()) }) >= (3))
            && (unsafe { WWKeyboardClass::Is_Mouse_Key(vk_key) })
        {
            (unsafe { WWKeyboardClass::Put_Key_Message(this, vk_key, release) });
            (unsafe { WWKeyboardClass::Put(this, (x as u16)) });
            (unsafe { WWKeyboardClass::Put(this, (y as u16)) });
            return (true);
        }
        return (false);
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
        let mut buffer: [i16; 10] = [0_i16; 10];
        let mut result: i32 = 1;
        let mut scancode: i32 = 0;
        scancode = ((unsafe { MapVirtualKey_1((((key as i32) & (255)) as u32), 0_u32) }) as i32);
        result = (unsafe {
            ToAscii_2(
                (((key as i32) & (255)) as u32),
                (scancode as u32),
                ((*this).KeyState.as_mut_ptr() as *mut u8),
                (buffer.as_mut_ptr() as *mut u16),
                0_u32,
            )
        });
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
        return ((buffer[(0) as usize]) as libc::c_char);
    }
}
impl WWKeyboardClass {
    pub unsafe fn Down(this: *mut Self, mut key: u16) -> bool {
        return (if (((unsafe { GetAsyncKeyState_3(((key as i32) & (255))) }) as i32) == (0)) {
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
                PeekMessage_4(
                    (&mut msg as *mut tagMSG),
                    std::ptr::null_mut(),
                    0_u32,
                    0_u32,
                    0_u32,
                )
            }) != 0)
            {
                if !((unsafe {
                    GetMessage_5(
                        (&mut msg as *mut tagMSG),
                        std::ptr::null_mut(),
                        0_u32,
                        0_u32,
                    )
                }) != 0)
                {
                    return;
                }
                (unsafe { TranslateMessage_6((&mut msg as *mut tagMSG).cast_const()) });
                (unsafe { DispatchMessage_7((&mut msg as *mut tagMSG).cast_const()) });
            }
        }
    }
}
impl WWKeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (unsafe { WWKeyboardClass::Fill_Buffer_From_System(this) });
        (*this).Head = (*this).Tail;
        (unsafe { WWKeyboardClass::Fill_Buffer_From_System(this) });
        (*this).Head = (*this).Tail;
    }
}
impl WWKeyboardClass {
    pub unsafe fn Message_Handler(
        this: *mut Self,
        mut window: *mut ::libc::c_void,
        mut message: u32,
        mut wParam: u32,
        mut lParam: i64,
    ) -> bool {
        return (false);
    }
}
impl WWKeyboardClass {
    unsafe fn Available_Buffer_Room(this: *const Self) -> i32 {
        let mut avail: i32 = 0_i32;
        if (((*this).Head) == ((*this).Tail)) {
            avail = (((::std::mem::size_of::<[u16; 256]>() as usize)
                .wrapping_div((::std::mem::size_of::<u16>() as usize)))
                as i32);
        }
        if (((*this).Head) < ((*this).Tail)) {
            avail = (((*this).Tail) - ((*this).Head));
        }
        if (((*this).Head) > ((*this).Tail)) {
            avail = ((((*this).Tail)
                + (((::std::mem::size_of::<[u16; 256]>() as usize)
                    .wrapping_div((::std::mem::size_of::<u16>() as usize)))
                    as i32))
                - ((*this).Head));
        }
        return (avail);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
