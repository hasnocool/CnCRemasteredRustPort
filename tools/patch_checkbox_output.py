#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``CheckBoxClass``
translation needs.

``REDALERT/CHECKBOX.CPP`` measured: 25 own live lines, whose two live bodies are
``CheckBoxClass::Draw_Me`` and ``CheckBoxClass::Action``. The two ``*Class``
names the unit reaches are ``CheckBoxClass`` (the module) and ``ToggleClass``
(its base). The base is supplied by ``checkboxstub.h`` as the shipped
constructor, ``Turn_On``/``Turn_Off``, the overridden ``Action``, and
``GadgetClass::Draw_Me``; the display calls the routines make are declared there
and recorded by ``checkboxstub.cpp``, so the differential harness can compare
the painted arguments without a screen.

**The constants are the whole risk.** ``BOXSTYLE_DOWN`` is the first
``BoxStyleEnum`` enumerator, so 0; ``DKGREY`` is ``COMPAT.H``'s ``GREY``, 13;
``LTGREEN`` is 4; the checkbox's constructor is fixed at 7 by 7; the left
release is 4 and ``KN_BUTTON`` is 0x8000. A carried-over Tiberian Dawn value
would still compile and still paint, which is why every one is asserted here
before any rewrite, and the harness pins the arguments on both sides.

What the translation still needs:

1. **The flattened layout.** cpp2rust emits ``ToggleClass`` with its own three
   bits and ``CheckBoxClass`` with none; the base ``ControlClass`` fields the
   reached code reads are restored into both structs.
2. **The constructors.** the base constructor bodies are separate items, so
   ``ToggleClass::construct`` is restored to call the shipped
   ``ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)`` and
   ``CheckBoxClass::construct`` to call ``ToggleClass(id, x, y, 7, 7)``.
3. **The qualified base calls.** the raw translation passes ``*mut
   ToggleClass`` where ``*mut ControlClass`` is required, and ``*mut
   CheckBoxClass`` where ``*mut ToggleClass`` is required. The explicit base
   casts are restored.
4. **The display layer and cursor.** ``LogicPage->Fill_Rect`` and the free
   ``Hide_Mouse``/``Show_Mouse``/``Draw_Box``/``Get_Mouse_X``/``Get_Mouse_Y``
   calls are routed onto the crate's recorders; the shipped arithmetic and
   every computed argument stay verbatim.

Usage: patch_checkbox_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled",
    "ID", "Peer",
)
OWN_FIELDS = ("IsPressed", "IsOn", "IsToggleType")

TOGGLE_STRUCT_OLD = """pub struct ToggleClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}"""
CHECKBOX_STRUCT_OLD = """pub struct CheckBoxClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}"""
FLATTENED_STRUCT = """pub struct %s {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut ControlClass,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}"""

TOGGLE_CONSTRUCT_OLD = """        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));"""
TOGGLE_CONSTRUCT_NEW = """        ControlClass::construct(
            this as *mut ToggleClass as *mut ControlClass,
            id,
            x,
            y,
            w,
            h,
            ((anon_0_LEFTPRESS as u32) | (anon_0_LEFTRELEASE as u32)),
            (true) as i32,
        );
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));"""

CHECKBOX_CONSTRUCT_OLD = (
    "pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, "
    "mut y: i32) {}"
)
CHECKBOX_CONSTRUCT_NEW = """pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {
        // `CheckBoxClass(unsigned id, int x, int y) : ToggleClass(id, x, y, 7, 7)`
        // from `CHECKBOX.H:40-48`; the flattened layout is identical.
        ToggleClass::construct(this as *mut CheckBoxClass as *mut ToggleClass, id, x, y, 7, 7);
    }"""

PAGE_OLD = "&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1)))"
PAGE_NEW = "checkbox_logic_page()"

APPENDIX = """
// ---------------------------------------------------------------------------
// The display layer and cursor the checkbox paints and decides through. The
// addresses and arguments are the shipped ones; the calls are routed onto the
// crate's recorders, the way `togglestub.h` routes the toggle's cursor.
// ---------------------------------------------------------------------------

unsafe fn checkbox_logic_page() -> *mut GraphicViewPortClass {
    // The shipped `LogicPage` global is a `GraphicViewPortClass *`; the member
    // calls need a valid address, and nothing reads the object itself.
    static mut PAGE: GraphicViewPortClass = GraphicViewPortClass {};
    &raw mut PAGE
}

impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(_this: *mut Self, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
        crate::rec_fill_rect(sx, sy, dx, dy, color);
    }
}

unsafe fn Hide_Mouse_5() {
    crate::rec_hide_mouse();
}

unsafe fn Show_Mouse_7() {
    crate::rec_show_mouse();
}

unsafe fn Draw_Box_6(x: i32, y: i32, w: i32, h: i32, style: u32, filled: bool) {
    crate::rec_draw_box(x, y, w, h, style, filled);
}
"""


def fail(what: str) -> None:
    raise SystemExit("patch_checkbox_output: " + what)


def require(text: str, needle: str, what: str, times: int = 1) -> None:
    found = text.count(needle)
    if found != times:
        fail("%s appears %d times, expected %d" % (what, found, times))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # --- The shipped values, read off the stub and the headers. -------------
    for constant in (
        "pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;",
        "pub const anon_0_LEFTPRESS: anon_0 = 1;",
        "pub const anon_0_LEFTRELEASE: anon_0 = 4;",
        "pub const KeyNumType_KN_NONE: KeyNumType = 0;",
        "pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;",
    ):
        require(text, constant, repr(constant))

    # --- The layouts. -------------------------------------------------------
    if text.count("pub struct ToggleClass {") != 1:
        fail("the ToggleClass struct is missing or duplicated")
    if text.count("pub struct CheckBoxClass {") != 1:
        fail("the CheckBoxClass struct is missing or duplicated")
    require(text, TOGGLE_STRUCT_OLD, "the raw ToggleClass own fields")
    require(text, CHECKBOX_STRUCT_OLD, "the raw CheckBoxClass own fields")

    # --- The shipped Action and Draw_Me, branch by branch. ------------------
    for shipped in (
        "let mut overbutton: bool = ((((unsafe { Get_Mouse_X_3() }) - ((*this).X))",
        "&& (((unsafe { Get_Mouse_Y_4() }) - ((*this).Y)) < ((*this).Height)));",
        "if !(flags != 0) {",
        "(*this).IsPressed = (true as u32);",
        "(*this).IsPressed = (false as u32);",
        "flags &= (!(anon_0_LEFTPRESS as i32) as u32);",
        "flags &= (!(anon_0_LEFTRELEASE as i32) as u32);",
        "(*key) = KeyNumType_KN_NONE;",
        "(*this).IsOn = ((((*this).IsOn) == (false as u32)) as u32);",
        "return ((true) as i32);",
        "return ((false) as i32);",
        "if (forced != 0) || ((*this).IsToRepaint != 0) {",
    ):
        if shipped not in text:
            fail("the shipped body text %r is missing" % shipped)

    for call, times in (
            ("ControlClass::Flag_To_Redraw(this)", 6),
            ("ControlClass::Sticky_Process(this, flags)", 2),
            ("ControlClass::Action(this, flags, key)", 2),
            ("(self as *mut CheckBoxClass)", 4),
            ("Hide_Mouse_5", 1),
            ("Show_Mouse_7", 1),
            ("Draw_Box_6", 1),
            ("13_u8", 1),
            ("4_u8", 1),
    ):
        require(text, call, call, times)

    # 1. Flatten the base fields into both structs.
    text = text.replace(TOGGLE_STRUCT_OLD, FLATTENED_STRUCT % "ToggleClass", 1)
    text = text.replace(CHECKBOX_STRUCT_OLD, FLATTENED_STRUCT % "CheckBoxClass", 1)

    # 2a. Restore the base constructor inside ToggleClass::construct.
    require(text, TOGGLE_CONSTRUCT_OLD, "the ToggleClass own-bit initialisation")
    text = text.replace(TOGGLE_CONSTRUCT_OLD, TOGGLE_CONSTRUCT_NEW, 1)

    # 2b. Restore the shipped CheckBoxClass constructor.
    require(text, CHECKBOX_CONSTRUCT_OLD, "the CheckBoxClass constructor shape")
    text = text.replace(CHECKBOX_CONSTRUCT_OLD, CHECKBOX_CONSTRUCT_NEW, 1)

    # 3. Restore the explicit base pointer casts.
    text = text.replace(
        "ControlClass::Flag_To_Redraw(this)",
        "ControlClass::Flag_To_Redraw(this as *mut ControlClass)")
    text = text.replace(
        "ControlClass::Sticky_Process(this, flags)",
        "ControlClass::Sticky_Process(this as *mut ControlClass, flags)")
    text = text.replace(
        "ControlClass::Action(this, flags, key)",
        "ControlClass::Action(this as *mut ControlClass, flags, key)")
    text = text.replace(
        "(self as *mut CheckBoxClass)",
        "(self as *mut CheckBoxClass as *mut ToggleClass)")

    # 3b. Peer_To_Peer takes the peer pointer, not a pointer to a dereference.
    require(text,
            "ControlClass::Peer_To_Peer(&raw mut (*(*this).Peer), flags, key, _arg2)",
            "the peer call")
    text = text.replace(
        "ControlClass::Peer_To_Peer(&raw mut (*(*this).Peer), flags, key, _arg2)",
        "ControlClass::Peer_To_Peer((*this).Peer, flags, key, _arg2)", 1)

    # 4. Define the sticky pointer and drop the lazy-initialiser wrapper.
    replace = "(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_2))"
    require(text, replace, "the StuckOn_2 lazy initialiser", 3)
    text = text.replace(replace, "StuckOn_2")
    marker = "pub type KeyNumType = u32;"
    require(text, marker, "the KeyNumType alias")
    text = text.replace(
        marker,
        marker + "\npub static mut StuckOn_2: *mut ControlClass = std::ptr::null_mut();",
        1)

    # 5. Route the display surface and the cursor onto the recorders.
    require(text, PAGE_OLD, "the LogicPage call shape", 2)
    text = text.replace(PAGE_OLD, PAGE_NEW)
    for call, routed in (("Get_Mouse_X_3()", "crate::get_mouse_x()"),
                         ("Get_Mouse_Y_4()", "crate::get_mouse_y()")):
        require(text, call, "the %s call" % call)
        text = text.replace(call, routed, 1)

    # 6. The wrapper and the C ABI call these.
    text = re.sub(r"(?m)^unsafe fn Draw_Me\(", "pub unsafe fn Draw_Me(", text)
    text = re.sub(r"(?m)^unsafe fn Action\(", "pub unsafe fn Action(", text)

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    require(text, marker, "the global initialiser")
    text = text.replace(marker, marker + "\n" + APPENDIX, 1)

    # --- No debris survives. ------------------------------------------------
    for banned in ("LazyCell", "Get_Mouse_X_3", "Get_Mouse_Y_4",
                   "self.Draw_Me(forced)", "self.Action(flags, key)",
                   "LogicPage_1", "(&raw mut (*(*this).Peer))"):
        if banned in text:
            fail("%s survived the post-pass" % banned)
    if text.count("pub unsafe fn Draw_Me(") != 3:
        fail("Draw_Me is not exactly three public methods")
    if text.count("pub unsafe fn Action(") != 3:
        fail("Action is not exactly three public methods")
    if text.count("ToggleClass::construct(this as *mut CheckBoxClass") != 1:
        fail("the restored 7x7 constructor is missing")
    if text.count("ControlClass::construct(") != 1:
        fail("the restored base constructor call is missing")
    if text.count("pub struct ToggleClass {") != 1:
        fail("the flattened ToggleClass is missing or duplicated")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_checkbox_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
