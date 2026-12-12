#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``CheckListClass``
translation needs.

``TIBERIANDAWN/CHEKLIST.CPP`` is the check-mark list box. Measured: 35 own live
lines. Its live bodies are the constructor, ``Check_Item``, ``Is_Checked`` and
``Action``; the two ``*Class`` names it reaches are ``CheckListClass`` (the
module) and ``ListClass`` (its concrete base). The base is supplied by
``chekliststub.h`` as the shipped ``ControlClass``/``ListClass`` members, with
the up/down/slider gadgets and the font-derived line height flattened to the
closure the unit actually reaches.

**The shipped values are the whole risk.** ``Check_Item`` writes ``'\\3'`` and
``' '``; ``Action`` gates on ``IsReadOnly`` and toggles the *selected* entry on
``LEFTPRESS``; ``ListClass::Action`` selects by ``Get_Mouse_Y`` and
``LineHeight`` and steps on ``KN_UP``/``KN_DOWN``. A carried-over Red Alert
value would still compile, so every one is asserted here before any rewrite,
and the differential harness pins the state on both sides.

What the translation still needs:

1. **The base construction.** cpp2rust drops both base initialisers: the
   ``ListClass`` constructor must call ``ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)``, and ``CheckListClass`` must call
   ``ListClass(id, x, y, w, h, flags, up, down)``.
2. **The flattened layout.** The normaliser flattens ``ListClass`` into
   ``CheckListClass`` but drops the ``ControlClass`` prefix; the struct is
   rebuilt with the full shipped prefix (``X`` .. ``ID``), then the
   ``ListClass`` members, then ``IsReadOnly``.
3. **The qualified base calls.** The raw translation spells both the
   ``ControlClass::Action`` calls inside ``ListClass::Action`` and the
   ``ListClass::Action`` call inside ``CheckListClass::Action`` as
   ``self.Action`` -- infinite recursion once the bases are flattened. They are
   rebound over the identical flattened layouts.
4. **The closure inputs.** ``Get_Mouse_Y``, ``Bound`` and the font-derived
   ``CNC_ChekList_LineHeight`` are routed onto the crate's inputs; ``StuckOn``
   is a module static.

Usage: patch_cheklist_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

CONTROL_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled", "ID",
)
LIST_FIELDS = (
    "TextFlags", "Tabs", "List", "LineHeight", "LineCount",
    "IsScrollActive", "SelectedIndex", "CurrentTopIndex",
)

STRUCT_OLD = """#[repr(C)]
#[derive(Clone)]
pub struct CheckListClass {
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    IsReadOnly: bool,
}"""
STRUCT_RAW_FLAT = """#[repr(C)]
#[derive(Clone)]
pub struct CheckListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    IsReadOnly: bool,
}"""

STRUCT_NEW = """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CheckListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    pub IsReadOnly: bool,
}"""

LIST_CONSTRUCT_OLD = """    ) {
        (&raw mut (*this).TextFlags).write(0_u16);
"""
LIST_CONSTRUCT_NEW = """    ) {
        // `ListClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS | LEFTRELEASE | KEYBOARD, false)` from `LIST.CPP:79-80`.
        ControlClass::construct(
            this as *mut ControlClass,
            id as u32,
            x,
            y,
            w,
            h,
            (((anon_0_LEFTPRESS as i32) | (anon_0_LEFTRELEASE as i32)) | (anon_0_KEYBOARD as i32)) as u32,
            false as i32,
        );
        (&raw mut (*this).TextFlags).write(0_u16);
"""

DERIVED_CONSTRUCT_OLD = """    ) {
        (&raw mut (*this).IsReadOnly).write(false);
"""
DERIVED_CONSTRUCT_NEW = """    ) {
        // `CheckListClass(...) : ListClass(id, x, y, w, h, flags, up, down)`
        // from `CHEKLIST.CPP:64-67`; the flattened layout is identical.
        ListClass::construct(this as *mut ListClass, id, x, y, w, h, flags, up, down);
        (&raw mut (*this).IsReadOnly).write(false);
"""

LIST_BASE_LEFTRELEASE_OLD = (
    "(unsafe { self.Action(flags, key) });\n"
    "            return ((true) as i32);"
)
LIST_BASE_LEFTRELEASE_NEW = (
    "(unsafe { ControlClass::Action(&mut *(self as *mut ListClass as "
    "*mut ControlClass), flags, key) });\n"
    "            return ((true) as i32);"
)

LIST_BASE_RETURN_OLD = "return (unsafe { self.Action(flags, key) });"
LIST_BASE_RETURN_NEW = (
    "return (unsafe { ControlClass::Action(&mut *(self as *mut ListClass as "
    "*mut ControlClass), flags, key) });"
)

LIST_REDRAW_OLD = "(unsafe { self.Flag_To_Redraw() });"
LIST_REDRAW_NEW = (
    "(unsafe { ControlClass::Flag_To_Redraw(&mut *(self as *mut ListClass as "
    "*mut ControlClass)) });"
)

DERIVED_BASE_OLD = "rc = (unsafe { self.Action(flags, key) });"
DERIVED_BASE_NEW = (
    "rc = (unsafe { ListClass::Action(&mut *(self as *mut CheckListClass as "
    "*mut ListClass), flags, key) });"
)

LINE_HEIGHT_OLD = (
    "(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ChekList_LineHeight_1))"
)
LINE_HEIGHT_NEW = "crate::line_height()"

MOUSE_OLD = "Get_Mouse_Y_4()"
MOUSE_NEW = "crate::mouse_y()"

BOUND_OLD = "Bound_5("
BOUND_NEW = "crate::bound("

STUCK_OLD = "(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3))"
STUCK_NEW = "CNC_STUCK_ON"

APPENDIX = """
// ---------------------------------------------------------------------------
// The base's static sticky pointer (`GADGET.H:222`), which `Sticky_Process`
// writes. The closure inputs (`line_height`, `mouse_y`, `bound`) are the
// crate's; the shipped bodies call them where the vendor library used to.
// ---------------------------------------------------------------------------

static mut CNC_STUCK_ON: *mut ControlClass = std::ptr::null_mut();
"""


def assert_shape(text: str) -> None:
    if "pub type KeyNumType = u32;" not in text:
        raise SystemExit("patch_cheklist_td_output: KeyNumType is missing")
    for needle, why in (
            ("KeyNumType_KN_NONE: KeyNumType = 0", "KN_NONE is not the shipped 0"),
            ("KeyNumType_KN_UP: KeyNumType = 4134", "KN_UP is not the shipped 0x1026"),
            ("KeyNumType_KN_DOWN: KeyNumType = 4136", "KN_DOWN is not the shipped 0x1028"),
            ("KeyNumType_KN_BUTTON: KeyNumType = 32768", "KN_BUTTON is not the shipped 0x8000"),
            ("anon_0_LEFTPRESS: anon_0 = 1", "LEFTPRESS is not the shipped 0x0001"),
            ("anon_0_LEFTRELEASE: anon_0 = 4", "LEFTRELEASE is not the shipped 0x0004"),
            ("anon_0_KEYBOARD: anon_0 = 256", "KEYBOARD is not the shipped 0x0100"),
            ("CheckListClass_CheckListClassEnum_CHECK_CHAR: "
             "CheckListClass_CheckListClassEnum = 3",
             "CHECK_CHAR is not the shipped '\\3'"),
            ("CheckListClass_CheckListClassEnum_UNCHECK_CHAR: "
             "CheckListClass_CheckListClassEnum = 32",
             "UNCHECK_CHAR is not the shipped ' '")):
        if needle not in text:
            raise SystemExit("patch_cheklist_td_output: " + why)

    if text.count("pub struct ListClass {") != 1:
        raise SystemExit("patch_cheklist_td_output: the ListClass struct is missing or duplicated")
    if text.count("pub struct ControlClass {") != 1:
        raise SystemExit("patch_cheklist_td_output: the ControlClass struct is missing or duplicated")
    if text.count("pub struct CheckListClass {") != 1:
        raise SystemExit("patch_cheklist_td_output: the CheckListClass struct is missing or duplicated")

    # cpp2rust's physical layout varies run to run: older builds emitted the
    # derived-only struct (STRUCT_OLD); current builds already emit the flat
    # struct with derived fields inlined (STRUCT_RAW_FLAT). Both are the same
    # flattening; only reject a raw that matches neither.
    if text.count(STRUCT_OLD) + text.count(STRUCT_RAW_FLAT) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the flattened CheckListClass shape changed")
    if text.count(LIST_CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the ListClass constructor shape changed")
    if text.count(DERIVED_CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the CheckListClass constructor shape changed")
    if text.count(LIST_BASE_LEFTRELEASE_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the ListClass LEFTRELEASE base call changed")
    if text.count(LIST_BASE_RETURN_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the ListClass return base call changed")
    if text.count(LIST_REDRAW_OLD) != 2:
        raise SystemExit(
            "patch_cheklist_td_output: the ListClass redraw calls changed")
    if text.count(DERIVED_BASE_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the CheckListClass base call changed")
    if text.count(LINE_HEIGHT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the LineHeight input shape changed")
    if text.count(MOUSE_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the Get_Mouse_Y call shape changed")
    if text.count(BOUND_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_td_output: the Bound call shape changed")
    if text.count(STUCK_OLD) != 3:
        raise SystemExit(
            "patch_cheklist_td_output: the Sticky_Process static changed")
    if text.count("\nunsafe fn Action(") != 3:
        raise SystemExit(
            "patch_cheklist_td_output: the three Action bodies are not the shipped shape")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    if text.count(STRUCT_OLD) == 1:
        text = text.replace(STRUCT_OLD, STRUCT_NEW)
    else:
        text = text.replace(STRUCT_RAW_FLAT, STRUCT_NEW)
    text = text.replace(LIST_CONSTRUCT_OLD, LIST_CONSTRUCT_NEW)
    text = text.replace(DERIVED_CONSTRUCT_OLD, DERIVED_CONSTRUCT_NEW)
    text = text.replace(LIST_BASE_LEFTRELEASE_OLD, LIST_BASE_LEFTRELEASE_NEW)
    text = text.replace(LIST_BASE_RETURN_OLD, LIST_BASE_RETURN_NEW)
    text = text.replace(LIST_REDRAW_OLD, LIST_REDRAW_NEW)
    text = text.replace(DERIVED_BASE_OLD, DERIVED_BASE_NEW)
    text = text.replace(LINE_HEIGHT_OLD, LINE_HEIGHT_NEW)
    text = text.replace(MOUSE_OLD, MOUSE_NEW)
    text = text.replace(BOUND_OLD, BOUND_NEW)
    text = text.replace(STUCK_OLD, STUCK_NEW)
    text = text.replace("\nunsafe fn Action(", "\npub unsafe fn Action(")

    if "self.Action(flags, key)" in text or "self.Flag_To_Redraw()" in text:
        raise SystemExit(
            "patch_cheklist_td_output: a recursive base call survived the rewrite")
    if "LazyCell" in text:
        raise SystemExit(
            "patch_cheklist_td_output: a generated LazyCell access survived")

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit(
            "patch_cheklist_td_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX)

    for needle, why in (
            ("ControlClass::construct(", "the ControlClass initialiser is missing"),
            ("ListClass::construct(this as *mut ListClass, id, x, y, w, h, flags, up, down);",
             "the ListClass initialiser is missing"),
            ("ListClass::Action(&mut *(self as *mut CheckListClass as *mut ListClass), flags, key)",
             "the CheckListClass base call is missing"),
            ("ControlClass::Action(&mut *(self as *mut ListClass as *mut ControlClass), flags, key)",
             "the ListClass base call is missing"),
            ("ControlClass::Flag_To_Redraw(",
             "the ControlClass redraw call is missing"),
            ("crate::line_height()", "the line-height input is missing"),
            ("crate::mouse_y()", "the mouse input is missing"),
            ("crate::bound(", "the Bound closure is missing"),
            ("static mut CNC_STUCK_ON: *mut ControlClass = std::ptr::null_mut();",
             "the Sticky_Process static is missing")):
        if needle not in text:
            raise SystemExit("patch_cheklist_td_output: " + why)

    for field in CONTROL_FIELDS + LIST_FIELDS:
        if re.search(r"\n    pub %s:" % re.escape(field), STRUCT_NEW) is None:
            raise SystemExit(
                "patch_cheklist_td_output: the field `%s` is missing from the rebuild"
                % field)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_cheklist_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_cheklist_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
