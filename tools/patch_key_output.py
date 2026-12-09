#!/usr/bin/env python3
"""Apply the fixes the ``key`` translation needs.

Four of them, each asserted against the unit's shipped shape rather than
applied blindly:

1. **``To_ASCII`` narrows the translated character.** ``ToAscii`` writes
   *characters* into the buffer -- 16-bit, as the shipped cast to ``(LPWORD)``
   says -- and the shipped ``return(buffer[0])`` narrows the first one to
   ``char``. The translator emits that narrowing itself; this patch asserts it,
   because the buffer's width (``short buffer[10]``, see ``prepare_key.py``)
   and the narrowing are one decision: declare it ``char[10]`` and both stop
   being the shipped behaviour.

2. **The buffer length is spelled once.** ``Buffer`` is 256 ``u16``; the
   shipped ``ARRAY_SIZE(Buffer)`` expands to ``sizeof(Buffer)/sizeof(Buffer[0])``
   and the translator lifts that expression verbatim -- correct, and
   unreadable. ``BUFFER`` is the measured answer, and the ring arithmetic reads
   ``% BUFFER``.

3. **``Available_Buffer_Room``'s answer is the shipped three-way chain.** The
   shipped function declares ``int avail;`` and assigns it only in three
   disjoint cases, with no ``default``. Those cases cover every pair of ring
   indices -- empty, ahead, behind -- so the patch writes the same answer as
   one chain ending in the two non-empty cases.

4. **The dead ``#if (0)`` handler is a ``return false``.** ``Message_Handler``'s
   switch is compiled out in the shipped file (the TA/DOS path); the build
   that was measured runs only the trailing ``return(false)``. The patch names
   the guard so a reader does not go looking for the switch.

Idempotent: the patch is applied to a copy once and re-run on its own result,
and a second application must change nothing.

Usage: patch_key_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BUFFER = 256

# The lifted `sizeof(Buffer)/sizeof(Buffer[0])`, in any wrap. This is the only
# text the patch rewrites inside `Available_Buffer_Room`, and it makes the
# function's two assignments one-line.
ARRAY_SIZE_RE = re.compile(
    r"\(\(::std::mem::size_of::<\[u16; 256\]>\(\) as usize\)\s*"
    r"\.wrapping_div\(\(::std::mem::size_of::<u16>\(\) as usize\)\)\)\s*"
    r"as i32")

PATCHED_AVAIL = """unsafe fn Available_Buffer_Room(this: *const Self) -> i32 {
        // The shipped `int avail;` is assigned in three disjoint cases with no
        // default. They cover every pair of ring indices -- `Head == Tail` is
        // the *empty* ring and answers the buffer's length, 256 -- which is
        // why this keeps the shipped spelling rather than a `Head == Tail`
        // guard line: the two are the same answer only if the empty case is
        // written down as "the whole buffer is free".
        if (*this).Head == (*this).Tail {
            return BUFFER;
        }
        if (*this).Head < (*this).Tail {
            return (*this).Tail - (*this).Head;
        }
        (*this).Tail + BUFFER - (*this).Head
    }
"""

# The Win32 names the translation calls but cannot define: the shim declares
# them and the harness implements them. The translator's prelude declares an
# unknown function as a C symbol of the same name, but an unknown *struct*
# (`MSG`) is lifted by name only, so the message layout is supplied here -- it
# is the shim's `tagMSG`, field for field, and the shipped source never reads
# any of the fields.
WIN32_CLOSURE = """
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

#[no_mangle]
pub unsafe extern "C" fn GetKeyState(vkey: i32) -> i32 {
    script_get(script_key("key", vkey)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn GetAsyncKeyState(vkey: i32) -> i32 {
    script_get(script_key("async", vkey)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn MapVirtualKey(u_code: u32, u_map_type: u32) -> u32 {
    let _ = (u_code, u_map_type);
    script_get("map") as u32
}

#[no_mangle]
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

#[no_mangle]
pub unsafe extern "C" fn cnc_script_get_len() -> i32 {
    script_get("get:len") as i32
}

#[no_mangle]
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

#[no_mangle]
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

#[no_mangle]
pub unsafe extern "C" fn TranslateMessage(msg: *const MSG) -> i64 {
    let _ = msg;
    script_set("pump", script_get("pump") + 1);
    0
}

#[no_mangle]
pub unsafe extern "C" fn DispatchMessage(msg: *const MSG) -> i64 {
    let _ = msg;
    script_set("pump", script_get("pump") + 1);
    0
}

#[no_mangle]
pub unsafe extern "C" fn Stop_Execution() {}

// The C ABI the differential harness uses to script the eight answers above,
// together with a couple of diagnostic counters. `chars` packs the API's two
// 16-bit characters, low first.
#[no_mangle]
pub unsafe extern "C" fn cnc_script_set_key(vk: i32, value: i32) {
    script_set(script_key("key", vk), value as i64);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_script_set_async(vk: i32, value: i32) {
    script_set(script_key("async", vk), value as i64);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_script_set_ascii(result: i32, chars: u32) {
    script_set("ascii:result", result as i64);
    script_set("ascii:char", (chars & 0xFFFF) as i64);
    script_set("ascii:char2", ((chars >> 16) & 0xFFFF) as i64);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_script_set_map(value: u32) {
    script_set("map", value as i64);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_script_set_queue(count: u32) {
    script_set("queue:count", count as i64);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_script_set_message(message: u32, w_param: u32, l_param: i64) {
    script_set("queue:message", message as i64);
    script_set("queue:wParam", w_param as i64);
    script_set("queue:lParam", l_param);
}

/// Translate + dispatch count, which the pump increments.
#[no_mangle]
pub unsafe extern "C" fn cnc_script_pump() -> u32 {
    script_get("pump") as u32
}

/// The state `To_ASCII` handed the API: 0 is shift, 1 control, 2 alt.
#[no_mangle]
pub unsafe extern "C" fn cnc_script_last(which: i32) -> i32 {
    match which {
        0 => script_get("last:shift") as i32,
        1 => script_get("last:ctrl") as i32,
        2 => script_get("last:alt") as i32,
        _ => -1,
    }
}

#[no_mangle]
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
    fn GetKeyState_0(vkey: i32) -> i32;
    #[link_name = "MapVirtualKey"]
    fn MapVirtualKey_1(u_code: u32, u_map_type: u32) -> u32;
    #[link_name = "ToAscii"]
    fn ToAscii_2(u_virt_key: u32, u_scan_code: u32, key_state: *mut u8,
                 char_out: *mut u16, flags: u32) -> i32;
    #[link_name = "GetAsyncKeyState"]
    fn GetAsyncKeyState_3(vkey: i32) -> i32;
    #[link_name = "PeekMessage"]
    fn PeekMessage_4(msg: *mut MSG, hwnd: *mut c_void, filter_min: u32,
                     filter_max: u32, remove: u32) -> i32;
    #[link_name = "GetMessage"]
    fn GetMessage_5(msg: *mut MSG, hwnd: *mut c_void, filter_min: u32,
                    filter_max: u32) -> i32;
    #[link_name = "TranslateMessage"]
    fn TranslateMessage_6(msg: *const MSG) -> i64;
    #[link_name = "DispatchMessage"]
    fn DispatchMessage_7(msg: *const MSG) -> i64;
}
"""

# `To_ASCII`'s buffer, as the translator declares it, and the declaration that
# is one line lower: `script_set` records the bytes the class handed the API
# before the call, which is the state the fill/restore is about.
TOASCII_BUFFER = "        let mut buffer: [i16; 10] = [0_i16; 10];\n"
TOASCII_SNAPSHOT = """        // The differential script: record the modifier slots this call filled,
        // before `ToAscii` reads them. The shipped class hands the API
        // `KeyState` itself; the harness compares the filled state through this.
        script_set(
            "last:shift",
            (*this).KeyState[0x10] as i64,
        );
        script_set("last:ctrl", (*this).KeyState[0x11] as i64);
        script_set("last:alt", (*this).KeyState[0x12] as i64);
"""

MESSAGE_COMMENT = (
    "        // The shipped body is `#if (0)` (the TA/DOS message path); the\n"
    "        // build this unit was measured against runs only `return(false)`.\n")


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_key_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    once = apply_once(src.read_text())
    twice = apply_once(once)
    if twice != once:
        raise SystemExit("patch_key_output: the patch is not idempotent")
    dst.write_text(twice)
    print("patch_key_output: %s -> %s (%d bytes)" %
          (src, dst, len(twice.encode())))
    return 0


def apply_once(text: str) -> str:
    # 1. The narrowing, asserted.
    if "return ((buffer[(0) as usize]) as c_char);" not in text:
        raise SystemExit(
            "patch_key_output: To_ASCII no longer narrows buffer[0] -- "
            "the buffer width and this narrowing are one decision")

    # 2. The ring's declared size, and the shipped `sizeof(Buffer[0])`.
    if "Buffer: [u16; 256]," not in text:
        raise SystemExit("patch_key_output: Buffer is not 256 u16")
    if "KeyState: [u8; 256]," not in text:
        raise SystemExit("patch_key_output: KeyState is not 256 bytes")
    if "pub const BUFFER: i32 = " in text:
        pass
    else:
        text = text.replace(
            "pub type WWKey_Type = u32;\n",
            "pub type WWKey_Type = u32;\n"
            "/// `KEY.H`'s `unsigned short Buffer[256]`: the ring's capacity,\n"
            "/// which the shipped `ARRAY_SIZE(Buffer)` computes and every index\n"
            "/// takes modulo. The ring holds at most 255 elements -- one slot\n"
            "/// separates `Head` from `Tail`.\npub const BUFFER: i32 = %d;\n"
            % BUFFER, 1)
    text = ARRAY_SIZE_RE.sub("BUFFER", text)
    if "size_of::<[u16; 256]>" in text:
        raise SystemExit(
            "patch_key_output: an ARRAY_SIZE(Buffer) expression survived")

    # 3. The shipped three-way chain, re-spelt to the same three answers. The
    # functions sit inside one `impl` block, so the span ends at the function's
    # own closing brace and its indentation stays the impl's.
    begin = text.find("unsafe fn Available_Buffer_Room(")
    if begin >= 0:
        begin = text.rindex("\n", 0, begin) + 1
        tail = "        return (avail);\n    }\n"
        close = text.find(tail, begin)
        if close < 0:
            if "return BUFFER;" not in text:
                raise SystemExit(
                    "patch_key_output: Available_Buffer_Room's chain is gone")
        else:
            close += len(tail)
            body = text[begin:close]
            if "return (*this).Tail + BUFFER - (*this).Head;" not in body:
                if ("avail = (BUFFER);" not in body
                        or "avail = ((((*this).Tail)" not in body):
                    raise SystemExit(
                        "patch_key_output: Available_Buffer_Room is neither "
                        "the shipped chain nor the patched one")
                text = text[:begin] + PATCHED_AVAIL + text[close:]

    # 4. The state `To_ASCII` hands the API, recorded for the differential.
    if TOASCII_BUFFER not in text:
        raise SystemExit(
            "patch_key_output: To_ASCII's buffer declaration is not the "
            "prepared `short buffer[10]`")
    if "last:shift" not in text:
        text = text.replace(TOASCII_BUFFER, TOASCII_BUFFER + TOASCII_SNAPSHOT, 1)

    # 5. Name the guard the translation is the surviving half of.
    handler = text.find("pub unsafe fn Message_Handler(")
    if handler < 0:
        raise SystemExit("patch_key_output: Message_Handler is missing")
    body = text.find("return (false);", handler)
    if body < 0:
        raise SystemExit("patch_key_output: Message_Handler lost its return")
    if MESSAGE_COMMENT not in text:
        line_start = text.rfind("\n", 0, body) + 1
        text = text[:line_start] + MESSAGE_COMMENT + text[line_start:]

    for name in ("WWKeyboardClass::Put(", "WWKeyboardClass::Check(",
                 "WWKeyboardClass::Put_Key_Message(",
                 "WWKeyboardClass::Fill_Buffer_From_System("):
        if name not in text:
            raise SystemExit("patch_key_output: %s is missing" % name)

    # 6. The private members `KEY.H` lists are the crate's own API too: the
    #    wrapper and the tests in `src/lib.rs` call them, and `KEYBOARD.CPP`
    #    called them from its copy of the class. Widened to `pub(crate)`...
    #    no: they are `pub`, because a second crate (`cnc_keyboard`) routes
    #    through this one.
    for name in ("Buff_Get", "Fetch_Element", "Peek_Element", "Put_Element",
                 "Is_Buffer_Full", "Is_Buffer_Empty", "Is_Mouse_Key",
                 "Fill_Buffer_From_System", "Put_Key_Message",
                 "Put_Mouse_Message", "Available_Buffer_Room"):
        pat = r"(?m)^unsafe fn %s\(" % name
        text = re.sub(pat, "pub unsafe fn %s(" % name, text)
        if re.search(pat, text):
            raise SystemExit("patch_key_output: %s is not private" % name)

    # 7. The Win32 message layout, once, above the unit.
    if "pub type tagMSG = MSG;" not in text:
        at = text.index("pub type WWKey_Type = u32;\n")
        text = text[:at] + WIN32_CLOSURE.lstrip("\n") + "\n" + text[at:]
    return text


if __name__ == "__main__":
    raise SystemExit(main())
