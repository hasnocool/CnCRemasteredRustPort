#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ScrollClass``
translation needs.

``TIBERIANDAWN/SCROLL.CPP`` is 25 own live lines: the static counter, the
constructor, ``AI``, ``Set_Autoscroll`` and the inline ``Init_IO``. The base
``HelpClass`` is supplied by ``scrollstub.h`` de-virtualised, and the static
counter's type is the narrowed ``CountDownTimerClass`` over ``TimerClass``
(``WIN32LIB/TIMER.H``), transcribed in ``scrollstub.cpp``.

**The shipped values are the whole risk.** ``SCROLL_DELAY`` is the
unconditional **1** (``SCROLL.CPP:41``); the constructor starts autoscroll on,
arms the counter with ``Counter.Set(SCROLL_DELAY)``, clears ``Inertia`` and
calls ``Counter.Start()`` (``SCROLL.CPP:60-66``); ``Init_IO`` resets the
counter with ``Counter.Set(0)`` *before* the base call (``SCROLL.H:74``); and
``Set_Autoscroll`` returns the old flag, toggles on ``-1`` and assigns any
other value (``SCROLL.CPP:238-252``).

What cpp2rust leaves for this post-pass:

1. **The flattened private base.** ``CountDownTimerClass`` privately inherits
   ``TimerClass``; the translation emits the derived struct without the base
   storage. The shipped prefix (``Started``, ``Accumulated``, ``TickType``) is
   restored ahead of ``DelayTime``, and the base calls are rebound over that
   identical layout.
2. **The constructor.** cpp2rust dropped the ``ScrollClass`` body with
   ``DefaultConstructibleUnsafe``; the shipped body is restored as
   ``construct_0`` and wired into ``Default``.
3. **The qualified base calls.** ``HelpClass::AI`` / ``Init_IO`` /
   ``Code_Pointers`` / ``Decode_Pointers`` are spelled ``self.`` calls, which
   recurse once the base is flattened; all four are rebound.
4. **Published state and stable names.** The methods and accessors are made
   ``pub`` and stable helpers are appended for the static counter and the base
   recorder.

Usage: patch_scroll_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def matching_brace(text: str, open_brace: int) -> int:
    depth = 0
    for i in range(open_brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
    raise SystemExit("patch_scroll_td_output: unbalanced braces")


def impl_block(text: str, header: str) -> tuple[int, int]:
    start = text.find(header)
    if start == -1:
        raise SystemExit("patch_scroll_td_output: `%s` is missing" % header)
    if text.find(header, start + 1) != -1:
        raise SystemExit("patch_scroll_td_output: `%s` is duplicated" % header)
    brace = text.find("{", start)
    return start, matching_brace(text, brace)


def struct_body(text: str, name: str) -> str:
    start = text.find("pub struct %s {" % name)
    if start == -1:
        raise SystemExit(
            "patch_scroll_td_output: the `%s` struct is missing" % name)
    if text.find("pub struct %s {" % name, start + 1) != -1:
        raise SystemExit(
            "patch_scroll_td_output: the `%s` struct is duplicated" % name)
    end = text.find("\n}\n", start)
    return text[start:end]


TIMER_FIELDS = ("Started", "Accumulated", "TickType")

CDT_BODY_OLD = """pub struct CountDownTimerClass {
    pub DelayTime: i32,
}"""

CDT_BODY_NEW = """pub struct CountDownTimerClass {
    // The shipped private base `TimerClass` (`TIMER.H:64-88`), flattened ahead
    // of the derived storage exactly as the C++ layout places it.
    // cnc_long pin: long -> i32.
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
    pub DelayTime: i32,
}"""

BASE_CAST_OLD = "TimerClass::%s(this"
BASE_CAST_NEW = ("TimerClass::%s(&mut *(this as *mut CountDownTimerClass "
                 "as *mut TimerClass)")

CONSTRUCT = """
    /// `ScrollClass::ScrollClass(void)` -- `SCROLL.CPP:60-66`, restored.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, which
    /// the normaliser drops. Autoscroll starts on, the static counter is armed
    /// to `SCROLL_DELAY` (the shipped unconditional 1) and started, and
    /// inertia starts at 0.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).IsAutoScroll = (true as u32);
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*Counter_2_get_mut()),
                1_i32,
                1,
            )
        });
        (*this).Inertia = 0;
        (unsafe {
            CountDownTimerClass::Start(&raw mut (*Counter_2_get_mut()))
        });
    }
"""


def assert_shape(text: str) -> None:
    if "pub type KeyNumType = u32;" not in text:
        raise SystemExit("patch_scroll_td_output: KeyNumType changed")
    for needle, why in (
            ("pub const KeyNumType_KN_NONE: KeyNumType = 0;",
             "KN_NONE is not the shipped 0"),
            ("pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;",
             "KN_BUTTON is not the shipped 0x8000"),
            ("pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;",
             "BT_SYSTEM is not the shipped 0"),
            ("pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;",
             "BT_USER is not the shipped 1")):
        if needle not in text:
            raise SystemExit("patch_scroll_td_output: " + why)

    body = struct_body(text, "ScrollClass")
    for field, kind in (("IsAutoScroll", "u32"), ("Inertia", "i32")):
        if re.search(r"\n\s*(?:pub )?%s: %s," % (field, kind), body) is None:
            raise SystemExit(
                "patch_scroll_td_output: the scroll field `%s: %s` is missing"
                % (field, kind))
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != 2:
        raise SystemExit(
            "patch_scroll_td_output: ScrollClass does not carry exactly its two "
            "own fields")

    if text.count(CDT_BODY_OLD) != 1:
        raise SystemExit(
            "patch_scroll_td_output: CountDownTimerClass does not carry exactly "
            "the shipped DelayTime")
    if "(*this).DelayTime = value;" not in text:
        raise SystemExit(
            "patch_scroll_td_output: the timer's Set shape changed")

    if "let mut old: bool = ((*this).IsAutoScroll != 0);" not in text:
        raise SystemExit(
            "patch_scroll_td_output: Set_Autoscroll does not read the old flag first")
    if "__v == -1_i32" not in text or \
            "(*this).IsAutoScroll = (!((*this).IsAutoScroll != 0) as u32);" not in text:
        raise SystemExit(
            "patch_scroll_td_output: Set_Autoscroll(-1) no longer toggles")
    if "(*this).IsAutoScroll = (control as u32);" not in text:
        raise SystemExit(
            "patch_scroll_td_output: Set_Autoscroll's assignment branch changed")
    if "return (old);" not in text:
        raise SystemExit(
            "patch_scroll_td_output: Set_Autoscroll no longer returns the old flag")

    start, end = impl_block(text, "impl ScrollClass {")
    scroll_impl = text[start:end]
    init = re.search(
        r"unsafe fn Init_IO\(&mut self\) \{(.*?)\n    \}", scroll_impl, re.S)
    if init is None:
        raise SystemExit("patch_scroll_td_output: ScrollClass::Init_IO is missing")
    if "0," not in init.group(1):  # cnc_long pin: cpp2rust emits bare 0 for i32 arg
        raise SystemExit(
            "patch_scroll_td_output: Init_IO does not reset the counter to 0")
    if init.group(1).find("0,") > init.group(1).find("self.Init_IO()"):
        raise SystemExit(
            "patch_scroll_td_output: Init_IO calls the base before resetting")

    for call in ("self.AI(input, x, y)", "self.Init_IO()",
                 "self.Code_Pointers()", "self.Decode_Pointers()"):
        if text.count("(unsafe { %s });" % call) != 1:
            raise SystemExit(
                "patch_scroll_td_output: the base call `%s` is missing or "
                "duplicated" % call)
    if "pub unsafe fn construct_0" in text:
        raise SystemExit(
            "patch_scroll_td_output: the shipped constructor is already restored")

    start, end = impl_block(text, "impl Default for ScrollClass {")
    body = text[start:end]
    if "std::mem::zeroed()" not in body:
        raise SystemExit(
            "patch_scroll_td_output: the dropped default constructor's shape "
            "changed")


def flatten_timer(text: str) -> str:
    if text.count(CDT_BODY_OLD) != 1:
        raise SystemExit(
            "patch_scroll_td_output: the CountDownTimerClass shape changed")
    text = text.replace(CDT_BODY_OLD, CDT_BODY_NEW)
    start, end = impl_block(text, "impl CountDownTimerClass {")
    body = text[start:end]
    for method in ("Time", "Start", "Stop", "Reset"):
        pattern = r"(?<![A-Za-z_])TimerClass::%s\(this" % method
        body, count = re.subn(
            pattern,
            "TimerClass::%s(&mut *(this as *mut CountDownTimerClass "
            "as *mut TimerClass)" % method,
            body)
        if count < 1:
            raise SystemExit(
                "patch_scroll_td_output: `TimerClass::%s(this` is not the "
                "shipped call" % method)
    return text[:start] + body + text[end:]


def restore_constructor(text: str) -> str:
    start, end = impl_block(text, "impl ScrollClass {")
    brace = text.find("{", start)
    text = text[:brace + 1] + CONSTRUCT + text[brace + 1:]

    start, end = impl_block(text, "impl Default for ScrollClass {")
    replacement = """impl Default for ScrollClass {
    fn default() -> Self {
        unsafe {
            let mut __v: ScrollClass = std::mem::zeroed();
            ScrollClass::construct_0(&raw mut __v);
            __v
        }
    }
}"""
    return text[:start] + replacement + text[end:]


def rebind_base_calls(text: str) -> str:
    text = text.replace(
        "(unsafe { self.AI(input, x, y) });",
        "(unsafe { HelpClass::AI(&mut *(self as *mut ScrollClass as *mut HelpClass), input, x, y) });")
    for method in ("Init_IO", "Code_Pointers", "Decode_Pointers"):
        text = text.replace(
            "(unsafe { self.%s() });" % method,
            "(unsafe { HelpClass::%s(&mut *(self as *mut ScrollClass as *mut HelpClass)) });"
            % method)
    return text


def publish(text: str) -> str:
    for header, methods in (
            ("impl HelpClass {",
             ("AI", "Init_IO", "Code_Pointers", "Decode_Pointers")),
            ("impl ScrollClass {", ("AI", "Init_IO", "Code_Pointers", "Decode_Pointers"))):
        start, end = impl_block(text, header)
        body = text[start:end]
        for method in methods:
            body = body.replace(
                "unsafe fn %s(&mut self" % method,
                "pub unsafe fn %s(&mut self" % method)
        text = text[:start] + body + text[end:]
    return text


APPENDIX = """
// ---------------------------------------------------------------------------
// Stable names for the module's state and its closure recorder. cpp2rust
// numbers globals per translation unit; the crate wrapper must not depend on
// those numbers. The values are the shipped `SCROLL.CPP:60-66` state and the
// `scrollstub.cpp` record of the base hooks.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_scroll_td_counter() -> i32 {
    (*Counter_2_get()).DelayTime
}

pub unsafe fn cnc_scroll_td_get_auto_scroll(this: *const ScrollClass) -> bool {
    ((*this).IsAutoScroll != 0)
}

pub unsafe fn cnc_scroll_td_get_inertia(this: *const ScrollClass) -> i32 {
    (*this).Inertia
}

pub unsafe fn cnc_scroll_td_base_record() -> *const CNC_Scroll_BaseRecord {
    CNC_Scroll_Base_Record_Get_4()
}

pub unsafe fn cnc_scroll_td_base_reset() {
    CNC_Scroll_Base_Record_Reset_5()
}

pub unsafe fn cnc_scroll_td_set_ticks(ticks: i32) {
    CNC_Scroll_Set_Ticks_6(ticks);
}

pub unsafe fn cnc_scroll_td_get_ticks() -> i32 {
    CNC_Scroll_Get_Ticks_7()
}
"""


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_scroll_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    assert_shape(text)
    text = flatten_timer(text)
    text = restore_constructor(text)
    text = rebind_base_calls(text)
    text = publish(text)
    text += APPENDIX

    for needle, why in (
            ("pub unsafe fn construct_0", "the shipped constructor was not restored"),
            ("ScrollClass::construct_0(&raw mut __v);",
             "Default does not run the shipped constructor"),
            ("CountDownTimerClass::Set(\n                &raw mut (*Counter_2_get_mut()),\n                1_i32,",
             "the constructor does not arm the counter with SCROLL_DELAY"),
            ("CountDownTimerClass::Start(&raw mut (*Counter_2_get_mut()))",
             "the constructor does not start the counter"),
            ("pub unsafe fn cnc_scroll_td_counter() -> i32",
             "the stable counter accessor is missing")):
        if needle not in text:
            raise SystemExit("patch_scroll_td_output: " + why)
    if "pub Started: i32" in text:
        raise SystemExit("patch_scroll_td_output: unexpected pub base field")
    for method in ("Time", "Start", "Stop", "Reset"):
        cast = ("TimerClass::%s(&mut *(this as *mut CountDownTimerClass "
                "as *mut TimerClass)" % method)
        if cast not in text:
            raise SystemExit(
                "patch_scroll_td_output: the base `%s` call is not rebound"
                % method)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_scroll_td_output: braces unbalanced by %d" % depth)

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
