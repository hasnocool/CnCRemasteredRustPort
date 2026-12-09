#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``GadgetClass`` translation
needs.

``REDALERT/GADGET.CPP`` owns the whole gadget system: the two constructors,
the click/redraw/input methods, the focus and sticky bookkeeping, the list
sweeps, ``Set_Position`` and the ``{15}`` grey colour scheme. ``LinkClass`` is
the stub's de-virtualised base, its ``Next``/``Prev`` flattened into
``GadgetClass`` by the normaliser. This post-pass asserts the shipped shape,
then:

1. publishes every translated member and the flattened link fields;
2. rebinds the qualified ``LinkClass`` calls onto the flattened layout;
3. routes the input closure (the ``KeyboardClass`` interface object and the
   mouse position) onto the crate's recorders;
4. appends stable names for the lowered class statics and the colour scheme.

The shipped values this build carries are pinned before the writes:

* this extraction compiles the non-`WIN32` Red Alert headers, so
  ``KN_LMOUSE`` is ``KA_LMOUSE`` = ``VK_LBUTTON`` = **0x01** and
  ``KN_RMOUSE`` = **0x02** (``KEYBOARD.H:518-519,587-588``), which is why
  ``Input`` masks the key with ``0xFF`` = **255**;
* ``KN_RLSE_BIT`` is ``WWKEY_RLS_BIT`` = **0x800** and ``KN_BUTTON`` is
  ``WWKEY_BTN_BIT`` = **0x8000** (``:56-63,641-643``);
* the sticky mask in the constructor is ``LEFTPRESS|LEFTRELEASE`` = **5**;
* the event bits are ``LEFTPRESS`` 1, ``LEFTHELD`` 2, ``LEFTRELEASE`` 4,
  ``LEFTUP`` 8, ``RIGHTPRESS`` 16, ``RIGHTHELD`` 32, ``RIGHTRELEASE`` 64,
  ``RIGHTUP`` 128 and ``KEYBOARD`` 256 (``GADGET.H:101-109``);
* the grey scheme's first colour is 15 (`GADGET.CPP:82`).

Usage: patch_gadget_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The `KeyboardClass` interface object, as cpp2rust spells one member call.
_KEYBOARD = (
    r"&raw mut \(\*\(&raw mut \(\*std::cell::LazyCell::force_mut\("
    r"\s*&mut \*&raw mut CNC_Keyboard_Instance_0,\s*\)\) as \*mut "
    r"KeyboardClass\)\),?"
)
CALL_PATTERN = (
    r"KeyboardClass::(Check|Get)\(\s*" + _KEYBOARD + r"\s*\)"
)
DOWN_PATTERN = (
    r"KeyboardClass::Down\(\s*" + _KEYBOARD + r"\s*(\d+),\s*\)"
)
MOUSE_PATTERN = (
    r"\(\*\(&raw mut \(\*std::cell::LazyCell::force_mut\("
    r"\s*&mut \*&raw mut CNC_Keyboard_Instance_0,\s*\)\) as \*mut "
    r"KeyboardClass\)\)\s*\.MouseQ([XY])"
)

APPENDIX = """
// ---------------------------------------------------------------------------
// Stable names for the lowered C++ statics. cpp2rust numbers globals per
// translation unit, and the crate wrapper must not depend on those numbers.
// The state is the three shipped class pointers plus the grey scheme:
//
//   * `StuckOn`    (`GADGET.CPP:64`) -- the gadget input is stuck on;
//   * `LastList`   (`GADGET.CPP:70`) -- the last list passed to `Input`;
//   * `Focused`    (`GADGET.CPP:76`) -- the gadget that intercepts the keyboard;
//   * `ColorScheme`(`GADGET.CPP:84`) -- the grey `{15}` scheme.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_gadget_stuck() -> *mut GadgetClass {
    *StuckOn_3_get()
}

pub unsafe fn cnc_gadget_stuck_set(value: *mut GadgetClass) {
    *StuckOn_3_get_mut() = value;
}

pub unsafe fn cnc_gadget_focused() -> *mut GadgetClass {
    *Focused_2_get()
}

pub unsafe fn cnc_gadget_focused_set(value: *mut GadgetClass) {
    *Focused_2_get_mut() = value;
}

pub unsafe fn cnc_gadget_last_list() -> *mut GadgetClass {
    *LastList_1_get()
}

pub unsafe fn cnc_gadget_last_list_reset() {
    *LastList_1_get_mut() = std::ptr::null_mut();
}

pub unsafe fn cnc_gadget_scheme_bright() -> u8 {
    _GreyScheme_10_get().BrightColor
}

pub unsafe fn cnc_gadget_scheme() -> *mut RemapControlType {
    *ColorScheme_4_get()
}

/// The packed flags `Input` derives from a key (`GADGET.CPP:466-497`). The
/// harness compares this against the same mapping on the C++ side.
pub unsafe fn cnc_gadget_input_flags(key: i32) -> u32 {
    let mut flags = 0_u32;
    if key != 0 {
        if key == 0x01 {
            flags |= GadgetClass_FlagEnum_LEFTPRESS as u32;
        }
        if key == 0x02 {
            flags |= GadgetClass_FlagEnum_RIGHTPRESS as u32;
        }
        if key == (0x01 | 0x0800) {
            flags |= GadgetClass_FlagEnum_LEFTRELEASE as u32;
        }
        if key == (0x02 | 0x0800) {
            flags |= GadgetClass_FlagEnum_RIGHTRELEASE as u32;
        }
    }
    if key != 0 && flags == 0 {
        flags |= GadgetClass_FlagEnum_KEYBOARD as u32;
    }
    flags
}
"""


def require(text: str, needle: str, what: str) -> None:
    if needle not in text:
        raise SystemExit("patch_gadget: the translation lost %s" % what)


def main() -> int:
    source = Path(sys.argv[1])
    target = Path(sys.argv[2])
    text = source.read_text()

    # --- assert the shipped shape before any write -------------------------
    for member in (
        "pub struct GadgetClass",
        "pub unsafe fn construct_2",
        "unsafe fn Clicked_On",
        "unsafe fn Delete_List",
        "unsafe fn Draw_All",
        "unsafe fn Input",
        "unsafe fn Extract_Gadget",
        "unsafe fn Sticky_Process",
        "unsafe fn Set_Focus",
        "unsafe fn Clear_Focus",
        "unsafe fn Is_List_To_Redraw",
        "unsafe fn Set_Position",
        "unsafe fn Get_ID",
        "pub unsafe fn Set_Color_Scheme",
        "pub unsafe fn Get_Color_Scheme",
    ):
        require(text, member, member)
    require(text, "    Next: *mut LinkClass,", "the flattened link pointer")
    require(text, "    Prev: *mut LinkClass,", "the flattened link pointer")
    require(text, "(255)", "the 0xFF mouse-key mask")
    require(text, "== (1)", "KN_LMOUSE (0x01)")
    require(text, "== (2)", "KN_RMOUSE (0x02)")
    require(text, "(2048)", "KN_RLSE_BIT (0x800)")
    require(text, "KeyboardClass::Check", "the scripted key check")
    require(text, "KeyboardClass::Get", "the scripted key fetch")
    require(text, "KeyboardClass::Down", "the button state query")
    require(text, "LinkClass::Remove(", "the LinkClass::Remove base call")
    require(text, "LinkClass::Get_Next(", "the LinkClass::Get_Next base call")
    require(text, "LinkClass::Get_Prev(", "the LinkClass::Get_Prev base call")
    require(text, "BrightColor: 15_u8", "the grey scheme's {15}")

    # --- rebind the qualified base calls onto the flattened layout ----------
    text = text.replace(
        "LinkClass::Remove((self as *mut GadgetClass))",
        "LinkClass::Remove((self as *mut GadgetClass) as *mut LinkClass)")
    text = text.replace(
        "LinkClass::Get_Next((self as *const GadgetClass).cast_const())",
        "LinkClass::Get_Next((self as *const GadgetClass) as *const LinkClass)")
    text = text.replace(
        "LinkClass::Get_Prev((self as *const GadgetClass).cast_const())",
        "LinkClass::Get_Prev((self as *const GadgetClass) as *const LinkClass)")

    # --- route the scripted input closure ----------------------------------
    def call(match: re.Match) -> str:
        which = match.group(1)
        return "crate::keyboard_check()" if which == "Check" else "crate::keyboard_get()"

    text = re.sub(CALL_PATTERN, call, text, flags=re.S)
    text = re.sub(DOWN_PATTERN, r"crate::keyboard_down(\1)", text, flags=re.S)
    text = re.sub(MOUSE_PATTERN,
                  lambda m: "crate::mouse_queue_%s()" % m.group(1).lower(),
                  text, flags=re.S)
    text = re.sub(r"Get_Mouse_X_(\d+)\(\)", "crate::mouse_x()", text)
    text = re.sub(r"Get_Mouse_Y_(\d+)\(\)", "crate::mouse_y()", text)

    if "CNC_Keyboard_Instance" in text or "Get_Mouse_X_" in text:
        raise SystemExit(
            "patch_gadget: an input-closure reference survived the routing")

    # --- publish the translated surface ------------------------------------
    text = re.sub(r"(?m)^unsafe fn ", "pub unsafe fn ", text)
    for field in ("Next: *mut LinkClass,", "Prev: *mut LinkClass,"):
        text = text.replace("    " + field, "    pub " + field)
    for field in ("IsToRepaint: u32,", "IsDisabled: u32,", "Flags: u32,"):
        text = text.replace("    " + field, "    pub " + field)

    text = text.rstrip() + "\n" + APPENDIX
    target.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
