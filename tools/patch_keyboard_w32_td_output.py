#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/KEYBOARD.CPP (cnc_keyboard_w32_td).

Stable names for suffixed recorder controls and unit functions. Restores the
default constructor the normaliser dropped (its Default impl only zeroes
fields): it sets _Kbd=this and builds VKRemap/AsciiRemap via VkKeyScan and
ToggleKeys, exactly as shipped. Defines the cnc_isprint/cnc_isalpha/
cnc_isupper/cnc_tolower ctype helpers the normaliser renames to but
cnc_support::libcshim does not provide (C-locale ASCII semantics, matching
the shipped calls on byte values).
"""
import re, sys
from pathlib import Path
NAMES = ("VkKeyScan", "GetKeyState", "GetAsyncKeyState", "PeekMessage", "GetMessage",
         "TranslateMessage", "DispatchMessage", "Message_Loop", "Check_Key_Num",
         "Get_Key_Num", "Clear_KeyBuffer", "Check_Key", "KN_To_KA", "KN_To_VK",
         "Key_Down", "Get_Key")
POSTLUDE = '''
// `windows.h`'s `MSG`, as `cpp/win32shim/windows.h` declares it (the shipped
// source never reads its fields; PeekMessage always reports no message).
pub type tagMSG = MSG;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSG {
    pub hwnd: *mut c_void,
    pub message: u32,
    pub wParam: u32,
    pub lParam: i64,
    pub time: u32,
    pub pt: POINT,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn cnc_isprint(c: i32) -> i32 { ((c >= 0x20) && (c <= 0x7e)) as i32 }
pub unsafe fn cnc_isalpha(c: i32) -> i32 {
    (((c >= 65) && (c <= 90)) || ((c >= 97) && (c <= 122))) as i32
}
pub unsafe fn cnc_isupper(c: i32) -> i32 { ((c >= 65) && (c <= 90)) as i32 }
pub unsafe fn cnc_tolower(c: i32) -> i32 {
    if (c >= 65) && (c <= 90) { c + 32 } else { c }
}
impl WWKeyboardClass {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0_i32);
        (&raw mut (*this).MouseQY).write(0_i32);
        (&raw mut (*this).VKRemap).write([0_u8; 256]);
        (&raw mut (*this).AsciiRemap).write([0_u8; 2048]);
        (&raw mut (*this).Buffer).write([0_u16; 256]);
        (&raw mut (*this).ToggleKeys).write([0_u8; 256]);
        (&raw mut (*this).Head).write(0_i64);
        (&raw mut (*this).Tail).write(0_i64);
        (&raw mut (*this).MState).write(0_i32);
        (&raw mut (*this).Conditional).write(0_i32);
        (&raw mut (*this).CurrentCursor).write(std::ptr::null_mut());
        *_Kbd_1_get_mut() = this;
        let mut lp: i16 = 31_i16;
        while (lp as i32) < 255 {
            if (unsafe { cnc_isprint(lp as i32) }) != 0 {
                let vk_key: i32 = (unsafe { VkKeyScan((lp as u8) as i32) }) as i32;
                if (vk_key > 0) && (vk_key < 2048) {
                    (*this).AsciiRemap[vk_key as usize] = lp as u8;
                    (*this).VKRemap[lp as usize] = ((vk_key) & (255)) as u8;
                }
            }
            lp += 1;
        }
        lp = 0_i16;
        while (lp as i32) < 255 {
            if ((unsafe { cnc_isalpha(lp as i32) }) != 0)
                && ((unsafe { cnc_isupper(lp as i32) }) != 0)
            {
                (*this).ToggleKeys[lp as usize] = 1_u8;
            }
            if ((lp as i32) >= (96)) && ((lp as i32) <= (111)) {
                (*this).ToggleKeys[lp as usize] = 2_u8;
            }
            lp += 1;
        }
        (*this).Head = 0_i64;
        (*this).Tail = 0_i64;
        (*this).MouseQX = 0;
        (*this).MouseQY = 0;
        (*this).MState = 0;
        (*this).Conditional = 0;
        (*this).CurrentCursor = std::ptr::null_mut();
    }
}
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "WWKeyboardClass" in text, "WWKeyboardClass missing"
    assert "CNC_KEYBOARD_W32_TD_Reset" in text, "recorder missing"
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    text = re.sub(r"\b(CNC_KEYBOARD_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    assert "pub unsafe fn construct" not in text, "construct already present"
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
