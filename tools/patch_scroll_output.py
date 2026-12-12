#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``ScrollClass`` translation
needs.

``REDALERT/SCROLL.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is **24 own live lines** -- the static
timer definition, the constructor, ``AI`` and ``Set_Autoscroll`` -- and the two
``*Class`` names it reaches are ``ScrollClass`` (the module) and ``HelpClass``
(its base). ``CDTimerClass``/``SystemTimerClass`` are the type of the static
scroll counter. The base is supplied by ``scrollstub.h`` de-virtualised: the
constructor plus the two reached members, ``AI`` (``HELP.CPP:161-196``) and
``Init_IO`` (``SIDEBAR.CPP:300-345``), recorded in ``scrollstub.cpp`` because
the help/tab/sidebar chain behind them is UI state outside this unit.

**The three pinned values are the whole risk.** ``SCROLL_DELAY`` is **1** in
the shipped Win32 build and **2** otherwise (``SCROLL.CPP:38-42``); the
constructor arms the static counter to it and clears ``Inertia``; and
``Set_Autoscroll`` returns the *old* flag, toggles on ``-1`` and assigns any
other value. A carried-over value would still compile and still scroll, which
is why every constant and the toggle shape are asserted here before any
rewrite, and pinned again by the Rust tests and the C++ harness.

What the translation still needs:

1. **The constructor.** cpp2rust emitted ``ScrollClass::ScrollClass(void)``
   inside ``DefaultConstructibleUnsafe``, and the normaliser drops that trait's
   impl. The shipped body (``IsAutoScroll`` true, ``Counter = SCROLL_DELAY``,
   ``Inertia = 0``) is restored as ``construct_0`` and wired into ``Default``.
2. **The two qualified base calls.** The raw translation spells the shipped
   ``HelpClass::AI(input, x, y)`` and ``HelpClass::Init_IO()`` as unqualified
   ``self.`` calls inside ``ScrollClass``'s own methods -- infinite recursion
   once the base is flattened. Both are rebound to the base methods over the
   identical (empty) flattened prefix, preserving the shipped order: the
   counter store precedes ``Init_IO``.
3. **Published state and stable names.** The two methods and the three
   accessors are made ``pub``, and stable helpers are appended so the crate
   wrapper can read the static counter, the base recorder and the object's
   flags without depending on cpp2rust's per-TU names.

Usage: patch_scroll_output.py IN.rs OUT.rs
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
    raise SystemExit("patch_scroll_output: unbalanced braces")


def impl_block(text: str, header: str) -> tuple[int, int]:
    start = text.find(header)
    if start == -1:
        raise SystemExit("patch_scroll_output: `%s` is missing" % header)
    if text.find(header, start + 1) != -1:
        raise SystemExit("patch_scroll_output: `%s` is duplicated" % header)
    brace = text.find("{", start)
    return start, matching_brace(text, brace)


def struct_body(text: str, name: str) -> str:
    start = text.find("pub struct %s {" % name)
    if start == -1:
        raise SystemExit("patch_scroll_output: the `%s` struct is missing" % name)
    if text.find("pub struct %s {" % name, start + 1) != -1:
        raise SystemExit(
            "patch_scroll_output: the `%s` struct is duplicated" % name)
    end = text.find("\n}\n", start)
    return text[start:end]


def assert_shape(text: str) -> None:
    if "pub type KeyNumType = u32;" not in text:
        raise SystemExit("patch_scroll_output: KeyNumType is not an integral type")
    for needle, why in (
            ("pub const KeyNumType_KN_NONE: KeyNumType = 0;",
             "KN_NONE is not the shipped 0"),
            ("pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;",
             "KN_BUTTON is not the shipped 0x8000")):
        if needle not in text:
            raise SystemExit("patch_scroll_output: " + why)

    body = struct_body(text, "ScrollClass")
    for field, kind in (("IsAutoScroll", "u32"), ("Inertia", "i32")):
        if re.search(r"\n\s*(?:pub )?%s: %s," % (field, kind), body) is None:
            raise SystemExit(
                "patch_scroll_output: the scroll field `%s: %s` is missing"
                % (field, kind))
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != 2:
        raise SystemExit(
            "patch_scroll_output: ScrollClass does not carry exactly its two "
            "own fields")

    timer = struct_body(text, "CDTimerClass_SystemTimerClass_")
    if re.search(r"\n\s*pub DelayTime: u32,", timer) is None:  # cnc_long pin: unsigned long -> u32
        raise SystemExit(
            "patch_scroll_output: the timer does not carry the shipped DelayTime")
    if "(*this).DelayTime = set;" not in text:
        raise SystemExit(
            "patch_scroll_output: the timer's integral assignment shape changed")

    if "let mut old: bool = ((*this).IsAutoScroll != 0);" not in text:
        raise SystemExit(
            "patch_scroll_output: Set_Autoscroll does not read the old flag first")
    if "__v == -1_i32" not in text or \
            "(*this).IsAutoScroll = (!((*this).IsAutoScroll != 0) as u32);" not in text:
        raise SystemExit(
            "patch_scroll_output: Set_Autoscroll(-1) no longer toggles")
    if "(*this).IsAutoScroll = (control as u32);" not in text:
        raise SystemExit(
            "patch_scroll_output: Set_Autoscroll's assignment branch changed")
    if "return (old);" not in text:
        raise SystemExit(
            "patch_scroll_output: Set_Autoscroll no longer returns the old flag")

    # `Init_IO` resets the static counter to zero *before* the base call.
    start, end = impl_block(text, "impl ScrollClass {")
    scroll_impl = text[start:end]
    init = re.search(
        r"unsafe fn Init_IO\(&mut self\) \{(.*?)\n    \}", scroll_impl, re.S)
    if init is None:
        raise SystemExit("patch_scroll_output: ScrollClass::Init_IO is missing")
    if "0_u32" not in init.group(1):
        raise SystemExit(
            "patch_scroll_output: Init_IO does not reset the counter to 0")
    if init.group(1).find("0_u32") > init.group(1).find("self.Init_IO()"):
        raise SystemExit(
            "patch_scroll_output: Init_IO calls the base before resetting")

    if text.count("(unsafe { self.AI(input, x, y) });") != 1:
        raise SystemExit(
            "patch_scroll_output: the base `HelpClass::AI` call is missing or "
            "duplicated")
    if text.count("(unsafe { self.Init_IO() });") != 1:
        raise SystemExit(
            "patch_scroll_output: the base `HelpClass::Init_IO` call is missing "
            "or duplicated")
    if "pub unsafe fn construct_0" in text:
        raise SystemExit(
            "patch_scroll_output: the shipped constructor is already restored")

    start, end = impl_block(text, "impl Default for ScrollClass {")
    body = text[start:end]
    if "std::mem::zeroed()" not in body:
        raise SystemExit(
            "patch_scroll_output: the dropped default constructor's placeholder "
            "shape changed")


def restore_constructor(text: str) -> str:
    """Put the shipped `ScrollClass::ScrollClass(void)` back, and wire it in."""
    start, end = impl_block(text, "impl ScrollClass {")
    construct = """
    /// `ScrollClass::ScrollClass(void)` -- `SCROLL.CPP:56-59`, restored.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, which
    /// the normaliser drops. Autoscroll starts on, the static counter is armed
    /// to `SCROLL_DELAY` (1 in the shipped Win32 build), inertia starts at 0.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).IsAutoScroll = (true as u32);
        (unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_3(
                &raw mut (*Counter_0_get_mut()),
                1_u32,
            )
        });
        (*this).Inertia = 0;
    }
"""
    brace = text.find("{", start)
    text = text[:brace + 1] + construct + text[brace + 1:]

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
    text = text.replace(
        "(unsafe { self.Init_IO() });",
        "(unsafe { HelpClass::Init_IO(&mut *(self as *mut ScrollClass as *mut HelpClass)) });")
    return text


def publish(text: str) -> str:
    for header in ("impl HelpClass {", "impl ScrollClass {"):
        start, end = impl_block(text, header)
        body = text[start:end]
        body = body.replace("unsafe fn AI(&mut self", "pub unsafe fn AI(&mut self")
        body = body.replace(
            "unsafe fn Init_IO(&mut self", "pub unsafe fn Init_IO(&mut self")
        text = text[:start] + body + text[end:]
    return text


APPENDIX = """
// ---------------------------------------------------------------------------
// Stable names for the module's state and its closure recorder. cpp2rust
// numbers globals per translation unit; the crate wrapper must not depend on
// those numbers. The values are the shipped `SCROLL.CPP:56-59` state and the
// `scrollstub.cpp` record of the base help/sidebar input calls.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_scroll_counter() -> u32 {
    ((*Counter_0_get()).DelayTime) as u32
}

pub unsafe fn cnc_scroll_get_auto_scroll(this: *const ScrollClass) -> bool {
    ((*this).IsAutoScroll != 0)
}

pub unsafe fn cnc_scroll_get_inertia(this: *const ScrollClass) -> i32 {
    (*this).Inertia
}

pub unsafe fn cnc_scroll_base_record() -> *const CNC_Scroll_BaseRecord {
    CNC_Scroll_Base_Record_Get_2()
}

pub unsafe fn cnc_scroll_base_reset() {
    CNC_Scroll_Base_Record_Reset_3()
}
"""


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_scroll_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    assert_shape(text)
    text = restore_constructor(text)
    text = rebind_base_calls(text)
    text = publish(text)
    text += APPENDIX

    for needle, why in (
            ("pub unsafe fn construct_0", "the shipped constructor was not restored"),
            ("ScrollClass::construct_0(&raw mut __v);",
             "Default does not run the shipped constructor"),
            ("HelpClass::AI(&mut *(self as *mut ScrollClass as *mut HelpClass)",
             "the base AI call was not rebound"),
            ("HelpClass::Init_IO(&mut *(self as *mut ScrollClass as *mut HelpClass))",
             "the base Init_IO call was not rebound"),
            ("pub unsafe fn cnc_scroll_counter() -> u32",
             "the stable counter accessor is missing")):
        if needle not in text:
            raise SystemExit("patch_scroll_output: " + why)

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
