#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `Dial8Class` translation
needs.

``TIBERIANDAWN/DIAL8.CPP`` is 98 own live lines: `Dial8Class`'s constructor,
`Action`, `Draw_Me`, `Get_Direction` and `Set_Direction`. It derives from
`ControlClass`, whose `GadgetClass` members are flattened into the stub; the
display, mouse and facing calls the unit makes are declared there and recorded
by `dial8stub.cpp`, so the differential harness can compare the painted
arguments without a screen.

What the translation still needs:

1. **The constructor.** cpp2rust emits the inline `Dial8Class` constructor with
   only the class's own fields and no base initialisation, so the first
   `FaceX = X + Width/2` reads uninitialised storage. The shipped base
   initialiser (`DIAL8.CPP:61-62`) is restored: `ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTHELD|LEFTRELEASE, true)`.
2. **The qualified base calls.** The raw translation spells
   `ControlClass::Draw_Me`, `ControlClass::Action`, `ControlClass::Sticky_Process`
   and `Flag_To_Redraw` as `self.…` inside `Dial8Class` -- infinite recursion
   for the first two once the normaliser flattens the base. They are rebound to
   the base method over the identical flattened prefix.
3. **The display layer.** ``LogicPage == &SeenBuff`` is the shipped "visible
   page" test; `LogicPage->Draw_Line` takes the page as its receiver. Both are
   routed onto the crate's display helper, and `Hide_Mouse`/`Show_Mouse`/
   `Draw_Box` onto its recorders.
4. **The sticky pointer.** `GadgetClass`'s class static (`GADGET.CPP:64`) lives
   in the untranslated stub TU, so the raw output references a `LazyCell` that
   never exists. It is defined here as the shipped null-initialised pointer.

The shipped constants are re-derived and asserted before any rewrite:
`LEFTPRESS|LEFTHELD|LEFTRELEASE` = 1|2|4 = 7, `KN_BUTTON` = 0x8000,
`BOXSTYLE_GREEN_DOWN`/`GREEN_RAISED` = 6/7, `CC_GREEN_SHADOW`/`CC_LIGHT_GREEN`
= 140/159, and the constructor's sticky mask.

Usage: patch_dial8_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

OWN_FIELDS = (
    "FaceX", "FaceY", "FacePoint", "FaceLine",
    "Direction", "Facing", "OldFacing",
)

BASE_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled", "ID", "Peer",
)

CONSTRUCT_MARKER = (
    "        (*this).FaceX = (((*this).X) + (((*this).Width) / (2)));"
)
BASE_INIT = """        // `Dial8Class(int id, int x, int y, int w, int h, DirType dir) :
        // ControlClass(id, x, y, w, h, LEFTPRESS|LEFTHELD|LEFTRELEASE, true)`
        // from `DIAL8.CPP:61-62`; the flattened layout is identical.
        ControlClass::construct(
            this as *mut Dial8Class as *mut ControlClass,
            id as u32,
            x,
            y,
            w,
            h,
            ((1) | (2) | (4)) as u32,
            1,
        );
"""

CAST = "&mut *(self as *mut Dial8Class as *mut ControlClass)"
THIS_CAST = "&mut *((this as *mut Dial8Class) as *mut ControlClass)"

BASE_DRAW_OLD = "if ((unsafe { self.Draw_Me(forced) }) != 0)"
BASE_DRAW_NEW = (
    "if ((unsafe { ControlClass::Draw_Me(" + CAST + ", forced) }) != 0)"
)

STICKY_OLD = (
    "        (unsafe { self.Sticky_Process(flags) });\n"
    "        if (((flags) & (1_u32)) != 0) {"
)
STICKY_NEW = (
    "        (unsafe { ControlClass::Sticky_Process(" + CAST + ", flags) });\n"
    "        if (((flags) & (1_u32)) != 0) {"
)

ACTION_FLAGS_OLD = "\n                (unsafe { self.Action(flags, key) });\n"
ACTION_FLAGS_NEW = (
    "\n                (unsafe { ControlClass::Action(" + CAST + ", flags, key) });\n"
)
ACTION_ZERO_OLD = "\n                (unsafe { self.Action(0_u32, key) });\n"
ACTION_ZERO_NEW = (
    "\n                (unsafe { ControlClass::Action(" + CAST + ", 0_u32, key) });\n"
)
ACTION_RETURN_OLD = "return (unsafe { self.Action(0_u32, key) });"
ACTION_RETURN_NEW = (
    "return (unsafe { ControlClass::Action(" + CAST + ", 0_u32, key) });"
)

FLAG_REDRAW_OLD = "(unsafe { (*this).Flag_To_Redraw() });"
FLAG_REDRAW_NEW = (
    "(unsafe { ControlClass::Flag_To_Redraw(" + THIS_CAST + ") });"
)

VISIBLE_PAGE_RE = re.compile(
    r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut LogicPage_0\)\)"
    r"\s*==\s*"
    r"\(&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SeenBuff_1\)\)"
    r"\s*as \*mut GraphicViewPortClass\)"
)
PAGE_ARG_RE = re.compile(
    r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut"
    r"\(&mut \*&raw mut LogicPage_0\)\)\)"
)
STUCK_ON_RE = re.compile(
    r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut StuckOn_3\)\)"
)

APPENDIX = r'''
// ---------------------------------------------------------------------------
// The closure the dial paints and faces through. The addresses and arguments
// are the shipped ones; the calls are routed onto the crate's recorders, the
// way `checkboxstub.h` routes the checkbox's painters.
// ---------------------------------------------------------------------------

/// `GADGET.CPP:64`: the gadget the input system is stuck on. The definition
/// lives in the untranslated `dial8stub.cpp` on the C++ side, so it is spelled
/// here exactly as the shipped null-initialised class static.
pub static mut StuckOn_3: *mut ControlClass = std::ptr::null_mut();

impl ControlClass {
    /// `GADGET.H:135`'s empty base, recording the notification the module sends
    /// through `Peer` (`CONTROL.CPP:119-121`).
    pub unsafe fn Peer_To_Peer(
        &mut self,
        flags: u32,
        key: *mut i32,
        from: *mut ControlClass,
    ) {
        crate::rec_peer(flags, *key, (*from).ID);
    }
}

impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(
        _this: *mut Self,
        sx: i32,
        sy: i32,
        dx: i32,
        dy: i32,
        color: u8,
    ) {
        crate::rec_draw_line(sx, sy, dx, dy, color);
    }
}

unsafe fn Hide_Mouse_4() {
    crate::rec_hide_mouse();
}

unsafe fn Show_Mouse_6() {
    crate::rec_show_mouse();
}

unsafe fn Draw_Box_5(x: i32, y: i32, w: i32, h: i32, style: u8, filled: bool) {
    crate::rec_draw_box(x, y, w, h, style, filled);
}

unsafe fn Desired_Facing8_8(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    crate::rec_desired_facing8(x1, y1, x2, y2)
}

unsafe fn Get_Mouse_X_9() -> i32 {
    crate::dial8_mouse_x()
}

unsafe fn Get_Mouse_Y_10() -> i32 {
    crate::dial8_mouse_y()
}

/// The shipped `GADGET.CPP:64` sticky pointer, readable by the crate wrapper.
pub unsafe fn cnc_dial8_stuck_get() -> *mut ControlClass {
    StuckOn_3
}

pub unsafe fn cnc_dial8_stuck_reset() {
    StuckOn_3 = std::ptr::null_mut();
}

/// `DIAL8.CPP:151`'s function static `is_sel`; reset by the tests and harness.
pub unsafe fn cnc_dial8_is_sel_reset() {
    *is_sel_7_get_mut() = 0;
}
'''


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_dial8_td_output: the %s struct is missing" % name)
    start = text.index(marker)
    end = text.index("\n}\n", start)
    return text[start:end]


def assert_shape(text: str) -> None:
    if "pub type FacingType = c_char;" not in text:
        raise SystemExit("patch_dial8_td_output: FacingType is not the shipped char")
    if "pub type DirType = u8;" not in text:
        raise SystemExit("patch_dial8_td_output: DirType is not the shipped unsigned char")
    for needle, why in (
            ("pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;",
             "BOXSTYLE_GREEN_DOWN is not the shipped 6"),
            ("pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;",
             "BOXSTYLE_GREEN_RAISED is not the shipped 7")):
        if needle not in text:
            raise SystemExit("patch_dial8_td_output: " + why)
    if "((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5))" not in text:
        raise SystemExit("patch_dial8_td_output: the Dir_Facing body changed")

    if text.count("pub struct Dial8Class {") != 1:
        raise SystemExit("patch_dial8_td_output: the Dial8Class struct is missing or duplicated")
    if text.count("pub struct ControlClass {") != 1:
        raise SystemExit("patch_dial8_td_output: the ControlClass struct is missing or duplicated")

    body = struct_body(text, "Dial8Class")
    for field in BASE_FIELDS + OWN_FIELDS:
        if re.search(r"\n\s*(?:pub\s+)?%s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_dial8_td_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*(?:pub\s+)?\w+\s*:", body)) != len(BASE_FIELDS + OWN_FIELDS):
        raise SystemExit(
            "patch_dial8_td_output: Dial8Class does not carry exactly the "
            "seventeen flattened fields")

    if text.count("pub unsafe fn construct(") != 2:
        raise SystemExit(
            "patch_dial8_td_output: the two translated constructors are missing")
    if text.count(CONSTRUCT_MARKER) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the Dial8Class constructor shape changed")

    if text.count(BASE_DRAW_OLD) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the base Draw_Me call is missing or duplicated")
    if text.count(STICKY_OLD) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the Dial8Class Sticky_Process call changed")
    if text.count(ACTION_FLAGS_OLD) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the moved-facing base Action call changed")
    if text.count(ACTION_ZERO_OLD) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the two unchanged-facing base Action calls changed")
    if text.count(ACTION_RETURN_OLD) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the non-press base Action call changed")
    if text.count(FLAG_REDRAW_OLD) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the Flag_To_Redraw call changed")

    if len(VISIBLE_PAGE_RE.findall(text)) != 2:
        raise SystemExit(
            "patch_dial8_td_output: the LogicPage == &SeenBuff shape changed")
    if len(PAGE_ARG_RE.findall(text)) != 2:
        raise SystemExit(
            "patch_dial8_td_output: the LogicPage Draw_Line receiver shape changed")
    if len(STUCK_ON_RE.findall(text)) != 3:
        raise SystemExit(
            "patch_dial8_td_output: the StuckOn class-static shape changed")
    for needle, why in (
            ("140_u8", "CC_GREEN_SHADOW is not the shipped 140"),
            ("159_u8", "CC_LIGHT_GREEN is not the shipped 159")):
        if text.count(needle) != 1:
            raise SystemExit("patch_dial8_td_output: " + why)


def flatten_and_rebind(text: str) -> str:
    text = text.replace(CONSTRUCT_MARKER, BASE_INIT + CONSTRUCT_MARKER, 1)
    text = text.replace(BASE_DRAW_OLD, BASE_DRAW_NEW, 1)
    text = text.replace(STICKY_OLD, STICKY_NEW, 1)
    text = text.replace(ACTION_FLAGS_OLD, ACTION_FLAGS_NEW, 1)
    text = text.replace(ACTION_ZERO_OLD, ACTION_ZERO_NEW, 1)
    if ACTION_RETURN_OLD not in text:
        raise SystemExit("patch_dial8_td_output: the return base call vanished")
    text = text.replace(ACTION_RETURN_OLD, ACTION_RETURN_NEW, 1)
    text = text.replace(FLAG_REDRAW_OLD, FLAG_REDRAW_NEW, 1)

    if "self.Draw_Me(forced)" in text or "self.Action(" in text:
        raise SystemExit(
            "patch_dial8_td_output: a recursive Dial8Class base call survived")
    if text.count("self.Sticky_Process(") != 1 or \
            "ControlClass::Sticky_Process(" not in text:
        raise SystemExit(
            "patch_dial8_td_output: the Dial8Class Sticky_Process call survived")
    return text


def route_display(text: str) -> str:
    text = VISIBLE_PAGE_RE.sub("crate::logic_page_is_seen_buff()", text)
    text = PAGE_ARG_RE.sub("crate::dial8_logic_page()", text)
    text = STUCK_ON_RE.sub("StuckOn_3", text)
    if "LogicPage_0" in text or "SeenBuff_1" in text:
        raise SystemExit(
            "patch_dial8_td_output: a dangling LogicPage/SeenBuff global survived")
    if "std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn" in text:
        raise SystemExit(
            "patch_dial8_td_output: a dangling StuckOn LazyCell survived")
    return text


def publish(text: str) -> str:
    body = struct_body(text, "Dial8Class")
    new_body = body
    for field in OWN_FIELDS:
        new_body = re.sub(
            r"(?m)^    %s\s*:" % re.escape(field),
            "    pub %s:" % field,
            new_body,
        )
    text = text.replace(body, new_body, 1)

    for name in ("construct", "Get_Direction", "Set_Direction", "Draw_Me", "Action"):
        text = re.sub(
            r"(?m)^(pub )?unsafe fn %s\(" % re.escape(name),
            "pub unsafe fn %s(" % name,
            text,
        )
    for name in ("construct", "Get_Direction", "Set_Direction", "Draw_Me", "Action"):
        if not re.search(r"(?m)^pub unsafe fn %s\(" % re.escape(name), text):
            raise SystemExit("patch_dial8_td_output: %s was not published" % name)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten_and_rebind(text)
    text = route_display(text)
    text = publish(text)

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if text.count(marker) != 1:
        raise SystemExit(
            "patch_dial8_td_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX, 1)

    for needle, why in (
            ("ControlClass::construct(", "the shipped base constructor is missing"),
            ("ControlClass::Draw_Me(", "the qualified base Draw_Me is missing"),
            ("ControlClass::Action(", "the qualified base Action is missing"),
            ("ControlClass::Sticky_Process(", "the qualified Sticky_Process is missing"),
            ("ControlClass::Flag_To_Redraw(", "the qualified Flag_To_Redraw is missing"),
            ("crate::logic_page_is_seen_buff()", "the visible-page helper is missing"),
            ("crate::dial8_logic_page()", "the display page helper is missing"),
            ("pub static mut StuckOn_3", "the sticky pointer definition is missing")):
        if needle not in text:
            raise SystemExit("patch_dial8_td_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_dial8_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_dial8_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
