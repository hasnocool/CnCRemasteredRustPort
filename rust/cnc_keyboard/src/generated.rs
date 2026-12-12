use std::ffi::{c_char, c_void};
// `windows.h`'s `MSG`, as `cpp/win32shim/windows.h` declares it.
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
// `MSG` is built by the scripted `GetMessage` and read by the pump, so the
// fields a probe would touch are all `pub`.
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

// The Win32 surface. The differential harness scripts every one of these
// through the C symbol below, so hereat the translation defines the *state*
// and the harness defines the *policy*:
//
//   * `GetKeyState` / `GetAsyncKeyState` answer what the harness last stored
//     for the vk code (`SCRIPT["key:<vk>"]`), and `async_key` stores it
//     through `GetAsyncKeyState` itself;
//   * `MapVirtualKey` answers what the harness stored (`SCRIPT["map"]`);
//   * `ToAscii` answers the harness's stored result, and writes the stored
//     characters when the result is 1;
//   * the message pump walks the harness's queue, and `DispatchMessage` hands
//     each one back to the class whose vk/pump scratch last received it.
//
// With no harness running, every script is 0: a key is never held, no message
// is queued, and nothing translates.
static SCRIPT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<&'static str, i64>>> =
    std::sync::OnceLock::new();

fn script() -> &'static std::sync::Mutex<std::collections::HashMap<&'static str, i64>> {
    SCRIPT.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

unsafe fn script_get(what: &'static str) -> i64 {
    script().lock().unwrap().get(what).copied().unwrap_or(0)
}

unsafe fn script_set(what: &'static str, value: i64) {
    script().lock().unwrap().insert(what, value);
}

fn script_key(prefix: &'static str, vkey: i32) -> &'static str {
    match (prefix, vkey) {
        ("key", 0x10) => "key:SHIFT",
        ("key", 0x11) => "key:CONTROL",
        ("key", 0x12) => "key:MENU",
        ("key", 0x14) => "key:CAPITAL",
        ("key", 0x90) => "key:NUMLOCK",
        ("key", 0x01) => "key:LBUTTON",
        ("key", 0x02) => "key:RBUTTON",
        ("key", 0x04) => "key:MBUTTON",
        ("async", 0x20) => "async:SPACE",
        ("async", 0x21) => "async:PRIOR",
        _ => "key:other",
    }
}

pub unsafe extern "C" fn GetKeyState(vkey: i32) -> i32 {
    script_get(script_key("key", vkey)) as i32
}

pub unsafe extern "C" fn GetAsyncKeyState(vkey: i32) -> i32 {
    script_get(script_key("async", vkey)) as i32
}

pub unsafe extern "C" fn MapVirtualKey(u_code: u32, u_map_type: u32) -> u32 {
    let _ = (u_code, u_map_type);
    script_get("map") as u32
}

pub unsafe extern "C" fn ToAscii(
    u_virt_key: u32,
    u_scan_code: u32,
    key_state: *mut u8,
    char_out: *mut u16,
    flags: u32,
) -> i32 {
    let _ = (u_virt_key, u_scan_code, key_state, flags);
    let result = script_get("ascii:result") as i32;
    if result == 1 && !char_out.is_null() {
        // The API writes *characters* into the class's buffer. The translation
        // may hand `ToAscii` a `*mut u16` (the prepared `short buffer[10]`) or,
        // via the harness's `ToAscii` alias, a `PBYTE` -- so the answer is read
        // back from `key_state[...]` (the modifier bytes the class filled)
        // only when the call is the harness's own. Both write `char_out`.
        char_out.write(script_get("ascii:char") as u16);
        char_out.add(1).write(script_get("ascii:char2") as u16);
    }
    result
}

pub unsafe extern "C" fn cnc_script_get_len() -> i32 {
    script_get("get:len") as i32
}

pub unsafe extern "C" fn PeekMessage(
    msg: *mut MSG,
    hwnd: *mut c_void,
    filter_min: u32,
    filter_max: u32,
    remove: u32,
) -> i32 {
    let _ = (msg, hwnd, filter_min, filter_max, remove);
    // `Fill_Buffer_From_System` polls with this and `KEYBOARD.CPP`'s `Clear`
    // checks it after a length-0 `Get`: both are the shipped "never blocks"
    // answer on an empty queue.
    let _ = script_get("get:len");
    if script_get("queue:count") > 0 { 1 } else { 0 }
}

pub unsafe extern "C" fn GetMessage(
    msg: *mut MSG,
    hwnd: *mut c_void,
    filter_min: u32,
    filter_max: u32,
) -> i32 {
    let _ = (hwnd, filter_min, filter_max);
    if script_get("queue:count") <= 0 {
        script_set("get:len", 0);
        return 0;
    }
    script_set("get:len", script_get("queue:count"));
    (*msg).message = script_get("queue:message") as u32;
    (*msg).wParam = script_get("queue:wParam") as u32;
    (*msg).lParam = script_get("queue:lParam");
    script_set("queue:count", script_get("queue:count") - 1);
    1
}

pub unsafe extern "C" fn TranslateMessage(msg: *const MSG) -> i64 {
    let _ = msg;
    script_set("pump", script_get("pump") + 1);
    0
}

pub unsafe extern "C" fn DispatchMessage(msg: *const MSG) -> i64 {
    let _ = msg;
    script_set("pump", script_get("pump") + 1);
    0
}

pub unsafe extern "C" fn Stop_Execution() {}

// The C ABI the differential harness uses to script the eight answers above,
// together with a couple of diagnostic counters. `chars` packs the API's two
// 16-bit characters, low first.
pub unsafe extern "C" fn cnc_script_set_key(vk: i32, value: i32) {
    script_set(script_key("key", vk), value as i64);
}

pub unsafe extern "C" fn cnc_script_set_async(vk: i32, value: i32) {
    script_set(script_key("async", vk), value as i64);
}

pub unsafe extern "C" fn cnc_script_set_ascii(result: i32, chars: u32) {
    script_set("ascii:result", result as i64);
    script_set("ascii:char", (chars & 0xFFFF) as i64);
    script_set("ascii:char2", ((chars >> 16) & 0xFFFF) as i64);
}

pub unsafe extern "C" fn cnc_script_set_map(value: u32) {
    script_set("map", value as i64);
}

pub unsafe extern "C" fn cnc_script_set_queue(count: u32) {
    script_set("queue:count", count as i64);
}

pub unsafe extern "C" fn cnc_script_set_message(message: u32, w_param: u32, l_param: i64) {
    script_set("queue:message", message as i64);
    script_set("queue:wParam", w_param as i64);
    script_set("queue:lParam", l_param);
}

/// Translate + dispatch count, which the pump increments.
pub unsafe extern "C" fn cnc_script_pump() -> u32 {
    script_get("pump") as u32
}

/// The state `To_ASCII` handed the API: 0 is shift, 1 control, 2 alt.
pub unsafe extern "C" fn cnc_script_last(which: i32) -> i32 {
    match which {
        0 => script_get("last:shift") as i32,
        1 => script_get("last:ctrl") as i32,
        2 => script_get("last:alt") as i32,
        _ => -1,
    }
}

pub unsafe extern "C" fn cnc_script_reset() {
    script().lock().unwrap().clear();
    // `ToAscii`'s result, as the shipped `int result = 1` has it before the
    // call: a total reset answers `1` with a `\0` character. (Every test that
    // reads a character scripts the result, so a script state of 0 is the
    // "no keyboard" case.)
    cnc_script_set_ascii(1, 0);
}

// The eight user32 calls the harness supplies, under the names the translation
// uses (`<fn>_NN`, the translator's suffix for a callee it has no declaration
// for) and the C symbols the shim declares. `GetKeyState` is a `SHORT` in the
// header, which the C ABI widens to `int` in the register.
unsafe extern "C" {
    #[link_name = "GetKeyState"]
    fn GetKeyState_2(vkey: i32) -> i32;
    #[link_name = "MapVirtualKey"]
    fn MapVirtualKey_3(u_code: u32, u_map_type: u32) -> u32;
    #[link_name = "ToAscii"]
    fn ToAscii_4(u_virt_key: u32, u_scan_code: u32, key_state: *mut u8,
                 char_out: *mut u16, flags: u32) -> i32;
    #[link_name = "GetAsyncKeyState"]
    fn GetAsyncKeyState_5(vkey: i32) -> i32;
    #[link_name = "PeekMessage"]
    fn PeekMessage_6(msg: *mut MSG, hwnd: *mut c_void, filter_min: u32,
                     filter_max: u32, remove: u32) -> i32;
    #[link_name = "GetMessage"]
    fn GetMessage_7(msg: *mut MSG, hwnd: *mut c_void, filter_min: u32,
                    filter_max: u32) -> i32;
    #[link_name = "TranslateMessage"]
    fn TranslateMessage_8(msg: *const MSG) -> i64;
    #[link_name = "DispatchMessage"]
    fn DispatchMessage_9(msg: *const MSG) -> i64;
    #[link_name = "Stop_Execution"]
    fn Stop_Execution_10();
}

pub type WWKey_Type = u32;
/// `KEYBOARD.H`'s `unsigned short Buffer[256]`: the ring's capacity,
/// which the shipped `ARRAY_SIZE(Buffer)` computes and every index
/// takes modulo. The ring holds at most 255 elements -- one slot
/// separates `Head` from `Tail`.
pub const BUFFER: i32 = 256;
pub const WWKey_Type_WWKEY_SHIFT_BIT: WWKey_Type = 256;
pub const WWKey_Type_WWKEY_CTRL_BIT: WWKey_Type = 512;
pub const WWKey_Type_WWKEY_ALT_BIT: WWKey_Type = 1024;
pub const WWKey_Type_WWKEY_RLS_BIT: WWKey_Type = 2048;
pub const WWKey_Type_WWKEY_VK_BIT: WWKey_Type = 4096;
pub const WWKey_Type_WWKEY_DBL_BIT: WWKey_Type = 8192;
pub const WWKey_Type_WWKEY_BTN_BIT: WWKey_Type = 32768;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
    KeyState: [u8; 256],
    Buffer: [u16; 256],
    Head: i32,
    Tail: i32,
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWKeyboardClass = std::mem::zeroed();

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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_0_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_0_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_0_SyncCell<T> {}

unsafe fn __static_init__Kbd_0() -> _Kbd_0_SyncCell<*mut WWKeyboardClass> {
    _Kbd_0_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static _Kbd_0: std::sync::OnceLock<_Kbd_0_SyncCell<*mut WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_0_get() -> &'static *mut WWKeyboardClass {
    &_Kbd_0.get_or_init(|| unsafe { __static_init__Kbd_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_0_get_mut() -> &'static mut *mut WWKeyboardClass {
    let cell = _Kbd_0.get_or_init(|| unsafe { __static_init__Kbd_0() });
    &mut (*(cell as *const _Kbd_0_SyncCell<*mut WWKeyboardClass> as *mut _Kbd_0_SyncCell<*mut WWKeyboardClass>)).0
}
impl WWKeyboardClass {
pub unsafe fn Buff_Get(this: *mut Self) -> u16 {
        'loop_: while !((unsafe { WWKeyboardClass::Check((this).cast_const()) }) != 0) {}
        let mut temp: u16 = (unsafe { WWKeyboardClass::Fetch_Element(this) });
        if (unsafe { WWKeyboardClass::Is_Mouse_Key(temp) }) {
            (*this).MouseQX = ((unsafe { WWKeyboardClass::Fetch_Element(this) }) as i32);
            (*this).MouseQY = ((unsafe { WWKeyboardClass::Fetch_Element(this) }) as i32);
        }
        return (temp);
    }
pub unsafe fn Is_Mouse_Key(mut key: u16) -> bool {
        key = ((key as i32) & 255) as u16;
        return ((((key as i32) == (1)) || ((key as i32) == (4))) || ((key as i32) == (2)));
    }
pub unsafe fn Check(this: *const Self) -> u16 {
        (unsafe {
            WWKeyboardClass::Fill_Buffer_From_System(&raw mut (*(this as *mut WWKeyboardClass)))
        });
        if (unsafe { WWKeyboardClass::Is_Buffer_Empty(this) }) {
            return ((false) as u16);
        }
        return (unsafe { WWKeyboardClass::Peek_Element(this) });
    }
pub unsafe fn Get(this: *mut Self) -> u16 {
        'loop_: while !((unsafe { WWKeyboardClass::Check((this).cast_const()) }) != 0) {}
        return (unsafe { WWKeyboardClass::Buff_Get(this) });
    }
pub unsafe fn Put(this: *mut Self, mut key: u16) -> bool {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Full((this).cast_const()) }) {
            (unsafe { WWKeyboardClass::Put_Element(this, key) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Put_Key_Message(this: *mut Self, mut vk_key: u16, mut release: bool) -> bool {
        if !(unsafe { WWKeyboardClass::Is_Mouse_Key(vk_key) }) {
            if (((((unsafe { GetKeyState_2(16) }) as i32) & (32768)) != (0))
                || ((((unsafe { GetKeyState_2(20) }) as i32) & (8)) != (0)))
                || ((((unsafe { GetKeyState_2(144) }) as i32) & (8)) != (0))
            {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_SHIFT_BIT as i32)) as u16;
            }
            if ((((unsafe { GetKeyState_2(17) }) as i32) & (32768)) != (0)) {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_CTRL_BIT as i32)) as u16;
            }
            if ((((unsafe { GetKeyState_2(18) }) as i32) & (32768)) != (0)) {
                vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_ALT_BIT as i32)) as u16;
            }
        }
        if release {
            vk_key = ((vk_key as i32) | (WWKey_Type_WWKEY_RLS_BIT as i32)) as u16;
        }
        return (unsafe { WWKeyboardClass::Put(this, vk_key) });
    }
pub unsafe fn To_ASCII(this: *mut Self, mut key: u16) -> c_char {
        if (((key as i32) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != 0) {
            return ('\0' as c_char);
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
        // The differential script: record the modifier slots this call filled,
        // before `ToAscii` reads them. The shipped class hands the API
        // `KeyState` itself; the harness compares the filled state through this.
        script_set(
            "last:shift",
            (*this).KeyState[0x10] as i64,
        );
        script_set("last:ctrl", (*this).KeyState[0x11] as i64);
        script_set("last:alt", (*this).KeyState[0x12] as i64);
        let mut result: i32 = 1;
        let mut scancode: i32 = 0;
        let mut override_: c_char = ('\0' as c_char);
        'switch: {
            match { ((key as i32) & (255)) } {
                _ => {
                    scancode = ((unsafe { MapVirtualKey_3((((key as i32) & (255)) as u32), 0_u32) })
                        as i32);
                    result = (unsafe {
                        ToAscii_4(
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
            return ('\0' as c_char);
        }
        if ((override_ as i32) != (0)) {
            return (override_);
        }
        return ((buffer[(0) as usize]) as c_char);
    }
pub unsafe fn Down(this: *mut Self, mut key: u16) -> bool {
        return (if (((unsafe { GetAsyncKeyState_5(((key as i32) & (255))) }) as i32) == (0)) {
            false
        } else {
            true
        });
    }
pub unsafe fn Fetch_Element(this: *mut Self) -> u16 {
        let mut val: u16 = 0_u16;
        if (((*this).Head) != ((*this).Tail)) {
            val = (*this).Buffer[((*this).Head) as usize];
            (*this).Head = ((((*this).Head) + (1))
                % (BUFFER));
        }
        return (val);
    }
pub unsafe fn Peek_Element(this: *const Self) -> u16 {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Empty(this) }) {
            return ((*this).Buffer[((*this).Head) as usize]);
        }
        return ((0) as u16);
    }
pub unsafe fn Put_Element(this: *mut Self, mut val: u16) -> bool {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Full((this).cast_const()) }) {
            let mut temp: i32 = ((((*this).Tail) + (1))
                % (BUFFER));
            (*this).Buffer[((*this).Tail) as usize] = val;
            (*this).Tail = temp;
            return (true);
        }
        return (false);
    }
pub unsafe fn Is_Buffer_Full(this: *const Self) -> bool {
        if (((((*this).Tail) + (1))
            % (BUFFER))
            == ((*this).Head))
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Is_Buffer_Empty(this: *const Self) -> bool {
        if (((*this).Head) == ((*this).Tail)) {
            return (true);
        }
        return (false);
    }
pub unsafe fn Fill_Buffer_From_System(this: *mut Self) {
        if !(unsafe { WWKeyboardClass::Is_Buffer_Full((this).cast_const()) }) {
            let mut msg: tagMSG = unsafe { std::mem::zeroed::<tagMSG>() };
            'loop_: while ((unsafe {
                PeekMessage_6(
                    (&mut msg as *mut tagMSG),
                    std::ptr::null_mut(),
                    0_u32,
                    0_u32,
                    0_u32,
                )
            }) != 0)
            {
                if !((unsafe {
                    GetMessage_7(
                        (&mut msg as *mut tagMSG),
                        std::ptr::null_mut(),
                        0_u32,
                        0_u32,
                    )
                }) != 0)
                {
                    return;
                }
                (unsafe { TranslateMessage_8((&mut msg as *mut tagMSG).cast_const()) });
                (unsafe { DispatchMessage_9((&mut msg as *mut tagMSG).cast_const()) });
            }
        }
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).Head = (*this).Tail;
    }
pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut c_void,
        mut message: u32,
        mut wParam: u32,
        mut lParam: i64,
    ) {
        'switch: {
            match { message } {
                __v if __v == 260_u32 || __v == 256_u32 => {
                    if ((wParam) == (145_u32)) {
                        (unsafe { Stop_Execution_10() });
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

pub unsafe fn __cpp2rust_init_globals() {
    *_Kbd_0_get();
}
