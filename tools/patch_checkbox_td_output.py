#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``CheckBoxClass``
translation needs.

``TIBERIANDAWN/CHECKBOX.CPP`` is the Tiberian Dawn twin of ``REDALERT/CHECKBOX.CPP``.
Measured: 15 own live lines, whose only live body is ``CheckBoxClass::Draw_Me``.
The two ``*Class`` names the unit reaches are ``CheckBoxClass`` (the module) and
``ToggleClass`` (its base). The base is supplied by ``checkboxstub.h`` as the
shipped constructor plus ``GadgetClass::Draw_Me``; the display calls the routine
makes are declared there and recorded by ``checkboxstub.cpp``, so the
differential harness can compare the painted arguments without a screen.

**The constants are the whole risk.** ``BOXSTYLE_GREEN_DOWN`` is the seventh
``BoxStyleEnum`` enumerator, so 6; ``DKGREY`` is ``COMPAT.H``'s ``GREY``, 13;
``BLACK`` is 12. The checkbox's constructor is fixed at 7 by 7. A carried-over
Red Alert value would still compile and still paint, which is why every one is
asserted here before any rewrite, and the harness pins the arguments on both
sides.

What the translation still needs:

1. **The constructor.** cpp2rust emits the inline ``CheckBoxClass`` constructor
   as an empty ``construct``; the shipped base initialisation (``ToggleClass(id,
   x, y, 7, 7)``) is restored from ``CHECKBOX.H:43-45``, which in the stub also
   runs the ``GadgetClass`` field initialisation and the toggle flags.
2. **The qualified base call.** The raw translation spells the shipped
   ``ToggleClass::Draw_Me(forced)`` as ``self.Draw_Me(forced)`` inside
   ``CheckBoxClass``'s own method -- infinite recursion once the normaliser
   flattens the base. It is rebound to the base method over the identical
   flattened layout.
3. **The display layer.** ``LogicPage->Fill_Rect``/``Draw_Line`` and the free
   ``Hide_Mouse``/``Show_Mouse``/``Draw_Box`` calls are routed onto the Rust
   recorders; the shipped arithmetic and every computed argument stay verbatim.

Usage: patch_checkbox_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsPressed", "IsOn", "IsToggleType",
    "IsToRepaint", "IsSticky", "IsDisabled",
)

CONSTRUCT_OLD = (
    "pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, "
    "mut y: i32) {}"
)
CONSTRUCT_NEW = """pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {
        // `CheckBoxClass(unsigned id, int x, int y) : ToggleClass(id, x, y, 7, 7)`
        // from `CHECKBOX.H:43-45`; the flattened layout is identical.
        ToggleClass::construct(this as *mut ToggleClass, id, x, y, 7, 7);
    }"""

BASE_CALL_OLD = "if ((unsafe { self.Draw_Me(forced) }) != 0)"
BASE_CALL_NEW = (
    "if ((unsafe { ToggleClass::Draw_Me("
    "&mut *(self as *mut CheckBoxClass as *mut ToggleClass), forced) }) != 0)"
)

PAGE_OLD = (
    "&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0)))"
)
PAGE_NEW = "checkbox_logic_page()"

APPENDIX = """
// ---------------------------------------------------------------------------
// The display layer the checkbox paints through. The addresses and arguments
// are the shipped ones; the calls are routed onto the crate's recorders, the
// way `txtlabelstub.h` routes the text label's printers.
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

    pub unsafe fn Draw_Line(_this: *mut Self, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
        crate::rec_draw_line(sx, sy, dx, dy, color);
    }
}

unsafe fn Hide_Mouse_1() {
    crate::rec_hide_mouse();
}

unsafe fn Show_Mouse_3() {
    crate::rec_show_mouse();
}

unsafe fn Draw_Box_2(x: i32, y: i32, w: i32, h: i32, style: u32, filled: bool) {
    crate::rec_draw_box(x, y, w, h, style, filled);
}
"""


def assert_shape(text: str) -> None:
    if "pub type BoxStyleEnum = u32;" not in text:
        raise SystemExit("patch_checkbox_td_output: BoxStyleEnum is missing")
    if text.count("pub struct ToggleClass {") != 1:
        raise SystemExit("patch_checkbox_td_output: the ToggleClass struct is missing or duplicated")
    if text.count("pub struct CheckBoxClass {") != 1:
        raise SystemExit("patch_checkbox_td_output: the CheckBoxClass struct is missing or duplicated")

    start = text.index("pub struct CheckBoxClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_checkbox_td_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*pub \w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_checkbox_td_output: CheckBoxClass does not carry exactly the "
            "eleven flattened fields")

    if not re.search(
            r"pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;", text):
        raise SystemExit(
            "patch_checkbox_td_output: `BOXSTYLE_GREEN_DOWN` is not the shipped 6")

    if text.count(CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_checkbox_td_output: the CheckBoxClass constructor shape changed")
    if text.count("self.Draw_Me(forced)") != 1:
        raise SystemExit(
            "patch_checkbox_td_output: the base `ToggleClass::Draw_Me` call is "
            "missing or duplicated")
    if text.count("Hide_Mouse_1") != 1 or text.count("Show_Mouse_3") != 1:
        raise SystemExit(
            "patch_checkbox_td_output: the mouse calls are missing or duplicated")
    if text.count("Draw_Box_2") != 1:
        raise SystemExit(
            "patch_checkbox_td_output: `Draw_Box` is missing or duplicated")
    if text.count("GraphicViewPortClass::Fill_Rect") != 1:
        raise SystemExit(
            "patch_checkbox_td_output: `Fill_Rect` is missing or duplicated")
    if text.count("GraphicViewPortClass::Draw_Line") != 2:
        raise SystemExit(
            "patch_checkbox_td_output: the two check diagonals are missing")
    if text.count("BoxStyleEnum_BOXSTYLE_GREEN_DOWN") != 2:
        raise SystemExit(
            "patch_checkbox_td_output: the depressed green style is missing")
    if text.count("13_u8") != 1 or text.count("12_u8") != 2:
        raise SystemExit(
            "patch_checkbox_td_output: the DKGREY fill or the BLACK diagonals "
            "do not carry the shipped 13/12")
    if text.count(PAGE_OLD) != 3:
        raise SystemExit(
            "patch_checkbox_td_output: the LogicPage call shape changed")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(CONSTRUCT_OLD, CONSTRUCT_NEW)
    text = text.replace(BASE_CALL_OLD, BASE_CALL_NEW)
    text = text.replace(PAGE_OLD, PAGE_NEW)
    text = re.sub(r"(?m)^unsafe fn Draw_Me\(", "pub unsafe fn Draw_Me(", text)

    if "self.Draw_Me(forced)" in text or "LogicPage_0" in text:
        raise SystemExit(
            "patch_checkbox_td_output: a dangling self/base or LogicPage call "
            "survived the rewrite")

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit(
            "patch_checkbox_td_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX)

    # Post-state assertions: the shipped shape plus the restored constructor.
    for needle, why in (
            ("ToggleClass::construct(this as *mut ToggleClass, id, x, y, 7, 7);",
             "the shipped 7x7 constructor is missing"),
            ("ToggleClass::Draw_Me(", "the qualified base call is missing"),
            ("checkbox_logic_page()", "the display page helper is missing"),
            ("crate::rec_fill_rect(sx, sy, dx, dy, color);",
             "the fill recorder is missing"),
            ("crate::rec_draw_line(sx, sy, dx, dy, color);",
             "the line recorder is missing")):
        if needle not in text:
            raise SystemExit("patch_checkbox_td_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_checkbox_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_checkbox_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
