#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``GadgetClass``
translation needs.

``TIBERIANDAWN/GADGET.CPP`` owns the whole gadget system: the constructor, the
click/redraw/input methods, the focus and sticky bookkeeping and the list
sweeps. ``LinkClass`` is the stub's de-virtualised base, its ``Next``/``Prev``
flattened into ``GadgetClass`` by the normaliser. This post-pass asserts the
shipped shape, then:

1. publishes every translated member and the flattened link fields, so the
   crate wrapper and the parity tests can drive them;
2. routes the input closure (the scripted key source and the mouse position)
   onto the crate's recorders;
3. appends stable names for the three lowered class statics.

The shipped values the translation must carry are pinned before the writes:

* ``KN_LMOUSE`` is ``VK_LBUTTON | WWKEY_VK_BIT`` = **0x1001** and
  ``KN_RMOUSE`` = **0x1002** (``WIN32LIB/KEYBOARD.H:38-44,587-588``), which is
  why ``Input`` masks the key with ``0x10FF`` = **4351**;
* ``KN_RLSE_BIT`` is ``WWKEY_RLS_BIT`` = **0x800** (``:41,654``);
* the sticky mask in the constructor is ``LEFTPRESS|LEFTRELEASE`` = **5**;
* ``Input``'s per-event flags are ``LEFTPRESS`` 1, ``LEFTHELD`` 2,
  ``LEFTRELEASE`` 4, ``LEFTUP`` 8, ``RIGHTPRESS`` 16, ``RIGHTHELD`` 32,
  ``RIGHTRELEASE`` 64, ``RIGHTUP`` 128 and ``KEYBOARD`` 256
  (``GADGET.H:100-108``).

Usage: patch_gadget_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The scripted-key recorders, in the order cpp2rust numbered them.
RECORDER_REPLACEMENTS = (
    (r"CNC_Keyboard_Get_(\d+)", "crate::keyboard_get"),
    (r"CNC_Keyboard_Check_(\d+)", "crate::keyboard_check"),
    (r"CNC_Keyboard_Down_(\d+)", "crate::keyboard_down"),
    (r"Get_Mouse_X_(\d+)\(\)", "crate::mouse_x()"),
    (r"Get_Mouse_Y_(\d+)\(\)", "crate::mouse_y()"),
)

MOUSE_QUEUE_X = (
    "(*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_3))).MouseQX")
MOUSE_QUEUE_Y = (
    "(*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_3))).MouseQY")

APPENDIX = """
// ---------------------------------------------------------------------------
// Stable names for the lowered C++ statics. cpp2rust numbers globals per
// translation unit, and the crate wrapper must not depend on those numbers.
// The state is the three shipped class pointers:
//
//   * `StuckOn`  (`GADGET.CPP:64`) -- the gadget the input system is stuck on;
//   * `LastList` (`GADGET.CPP:70`) -- the last list passed to `Input`;
//   * `Focused`  (`GADGET.CPP:76`) -- the gadget that intercepts the keyboard.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_gadget_stuck() -> *mut GadgetClass {
    *StuckOn_4_get()
}

pub unsafe fn cnc_gadget_stuck_set(value: *mut GadgetClass) {
    *StuckOn_4_get_mut() = value;
}

pub unsafe fn cnc_gadget_focused() -> *mut GadgetClass {
    *Focused_6_get()
}

pub unsafe fn cnc_gadget_focused_set(value: *mut GadgetClass) {
    *Focused_6_get_mut() = value;
}

pub unsafe fn cnc_gadget_last_list() -> *mut GadgetClass {
    *LastList_5_get()
}

pub unsafe fn cnc_gadget_last_list_reset() {
    *LastList_5_get_mut() = std::ptr::null_mut();
}

/// The packed `KeyNumType` flags `Input` derives: the four button states and
/// the keyboard bit. The harness compares this against the C++ side.
pub unsafe fn cnc_gadget_input_flags(key: i32) -> u32 {
    let mut flags = 0_u32;
    if key != 0 {
        if key == 0x1001 {
            flags |= GadgetClass_FlagEnum_LEFTPRESS as u32;
        }
        if key == 0x1002 {
            flags |= GadgetClass_FlagEnum_RIGHTPRESS as u32;
        }
        if key == (0x1001 | 0x0800) {
            flags |= GadgetClass_FlagEnum_LEFTRELEASE as u32;
        }
        if key == (0x1002 | 0x0800) {
            flags |= GadgetClass_FlagEnum_RIGHTRELEASE as u32;
        }
    }
    if key != 0 && flags == 0 {
        flags |= GadgetClass_FlagEnum_KEYBOARD as u32;
    }
    flags
}
"""


def replace_all(text: str, pattern: str, replacement: str) -> str:
    return re.sub(pattern, replacement, text)


def require(text: str, needle: str, what: str) -> None:
    if needle not in text:
        raise SystemExit("patch_gadget_td: the translation lost %s" % what)


def main() -> int:
    source = Path(sys.argv[1])
    target = Path(sys.argv[2])
    text = source.read_text()

    # --- assert the shipped shape before any write -------------------------
    for member in (
        "pub struct GadgetClass",
        "pub unsafe fn construct_1",
        "unsafe fn Clicked_On",
        "unsafe fn Delete_List",
        "unsafe fn Draw_All",
        "unsafe fn Input",
        "unsafe fn Extract_Gadget",
        "unsafe fn Sticky_Process",
        "unsafe fn Set_Focus",
        "unsafe fn Clear_Focus",
        "unsafe fn Is_List_To_Redraw",
        "unsafe fn Get_ID",
    ):
        require(text, member, member)
    require(text, "    Next: *mut LinkClass,", "the flattened link pointer")
    require(text, "    Prev: *mut LinkClass,", "the flattened link pointer")
    require(text, "(4351)", "the 0x10FF mouse-key mask")
    require(text, "(4097)", "KN_LMOUSE (0x1001)")
    require(text, "(4098)", "KN_RMOUSE (0x1002)")
    require(text, "(2048)", "KN_RLSE_BIT (0x800)")
    require(text, "Keyboard::Check()", "the scripted key check")
    require(text, "Keyboard::Get()", "the scripted key fetch")
    require(text, "Keyboard::Down(4097)", "the left-button state query")
    require(text, "Keyboard::Down(4098)", "the right-button state query")
    require(text, "LinkClass::Remove(", "the LinkClass::Remove base call")
    require(text, "LinkClass::Get_Next(", "the LinkClass::Get_Next base call")
    require(text, "LinkClass::Get_Prev(", "the LinkClass::Get_Prev base call")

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

    # --- publish the translated surface ------------------------------------
    text = replace_all(text, r"(?m)^unsafe fn ", "pub unsafe fn ")
    for field in ("Next: *mut LinkClass,", "Prev: *mut LinkClass,"):
        text = text.replace("    " + field, "    pub " + field)
    for field in ("IsToRepaint: u32,", "IsDisabled: u32,", "Flags: u32,"):
        text = text.replace("    " + field, "    pub " + field)

    # --- route the scripted input closure ----------------------------------
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = replace_all(text, pattern, replacement)
    text = text.replace(MOUSE_QUEUE_X, "crate::mouse_queue_x()")
    text = text.replace(MOUSE_QUEUE_Y, "crate::mouse_queue_y()")

    if "CNC_Keyboard_" in text or "Get_Mouse_X_" in text or "_Kbd_3" in text:
        raise SystemExit(
            "patch_gadget_td: an input-closure reference survived the routing")

    text = text.rstrip() + "\n" + APPENDIX
    target.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
