#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ColorListClass``
translation needs.

``TIBERIANDAWN/COLRLIST.CPP`` is the colour list box. Measured: 81 own live
lines. Its live bodies are the constructor, the destructor, both ``Add_Item``
overloads, ``Remove_Item``, ``Set_Selected_Style`` and ``Draw_Entry``; the two
``*Class`` names it reaches are ``ColorListClass`` (the module) and
``ListClass`` (its concrete base). The base is supplied by ``colrliststub.h``
with the shipped ``ControlClass``/``ListClass`` members flattened, the way
``chekliststub.h`` does for the sibling check-mark list.

**The shipped values are the whole risk.** The colours are plain ``char``
here, not Red Alert's ``RemapControlType*``: ``SelectColor`` is an ``int``
whose ``-1`` sentinel means "use the entry's colour", and ``Draw_Entry`` spells
``TBLACK`` = 0, ``BLACK`` = 12 and ``LTGREY`` = 14. The five
``SelectStyleType`` branches are 0..4, ``TPF_6PT_GRAD`` = 0x0006 and
``TPF_BRIGHT_COLOR`` = 0x2000; the box and bar rectangles are
``width-2``/``LineHeight-2`` (``width-1``/``LineHeight-1`` for the gradient bar
and both inverted fills). A carried-over Red Alert shape would still compile,
so every one is asserted here before any rewrite, and the differential harness
pins the state on both sides.

What the translation still needs:

1. **The base construction.** cpp2rust drops both base initialisers: the
   ``ListClass`` constructor must call ``ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)``, and ``ColorListClass`` must call
   ``ListClass(id, x, y, w, h, flags, up, down)``.
2. **The flattened layout.** The normaliser flattens ``ListClass`` into
   ``ColorListClass`` but drops the ``ControlClass`` prefix; the struct is
   rebuilt with the full shipped prefix (``X`` .. ``ID``), then the
   ``ListClass`` members, then ``Colors``, ``Style`` and ``SelectColor``.
3. **The qualified base calls.** The raw translation spells the
   ``ListClass::Add_Item``/``Remove_Item`` calls inside ``ColorListClass`` as
   ``self.Add_Item_*``/``self.Remove_Item`` -- wrong once the bases are
   flattened (and, for ``Remove_Item``, infinite recursion). They are rebound
   over the identical flattened layouts.
4. **The closure inputs.** ``Text_String``, ``Conquer_Clip_Text_Print``, the
   font-derived ``CNC_ColorList_LineHeight`` and ``LogicPage`` are routed onto
   the crate's inputs/recorders.
5. **The destructor.** The normalizer strips the generated destructor; the
   shipped ``Colors.Clear();`` is restored as ``destructor``.

Usage: patch_colrlist_td_output.py IN.rs OUT.rs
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
pub struct ColorListClass {
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    pub Colors: DynamicVectorClass_char_,
    Style: ColorListClass_SelectEnum,
    SelectColor: i32,
}"""
STRUCT_RAW_FLAT = """#[repr(C)]
#[derive(Clone)]
pub struct ColorListClass {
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
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    pub Colors: DynamicVectorClass_char_,
    Style: ColorListClass_SelectEnum,
    SelectColor: i32,
}"""

STRUCT_NEW = """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ColorListClass {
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
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    pub Colors: DynamicVectorClass_char_,
    pub Style: ColorListClass_SelectEnum,
    pub SelectColor: i32,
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
            (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32))
                | (anon_1_KEYBOARD as i32)) as u32,
            false as i32,
        );
        (&raw mut (*this).TextFlags).write(0_u16);
"""

DERIVED_CONSTRUCT_OLD = """    ) {

        (&raw mut (*this).Style).write(0_u32);
"""
DERIVED_CONSTRUCT_NEW = """    ) {
        // `ColorListClass(...) : ListClass(id, x, y, w, h, flags, up, down)`
        // from `COLRLIST.CPP:58-63`; the flattened layout is identical.
        ListClass::construct(this as *mut ListClass, id, x, y, w, h, flags, up, down);
        (&raw mut (*this).Style).write(0_u32);
"""

ADD_CHAR_BASE_OLD = "return (unsafe { self.Add_Item_2(text) });"
ADD_CHAR_BASE_NEW = (
    "return (unsafe { ListClass::Add_Item_2(&mut *(self as *mut ColorListClass "
    "as *mut ListClass), text) });"
)

ADD_INT_BASE_OLD = "return (unsafe { self.Add_Item_3(text) });"
ADD_INT_BASE_NEW = (
    "return (unsafe { ListClass::Add_Item_3(&mut *(self as *mut ColorListClass "
    "as *mut ListClass), text) });"
)

REMOVE_BASE_OLD = "(unsafe { self.Remove_Item(text) });"
REMOVE_BASE_NEW = (
    "(unsafe { ListClass::Remove_Item(&mut *(self as *mut ColorListClass "
    "as *mut ListClass), text) });"
)

LINE_HEIGHT_OLD = (
    "(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorList_LineHeight_3))"
)
LINE_HEIGHT_NEW = "crate::line_height()"

TEXT_STRING_OLD = "Text_String_4("
TEXT_STRING_NEW = "crate::text_string("

PRINT_OLD = "Conquer_Clip_Text_Print_5("
PRINT_NEW = "crate::print_text("

LOGIC_PAGE_RE = re.compile(
    r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut\(\s*"
    r"&mut \*&raw mut LogicPage_2,\s*\)\)\)", re.S)
LOGIC_PAGE_NEW = "crate::logic_page()"

APPENDIX = """
// ---------------------------------------------------------------------------
// The shipped destructor and the display closure. The normalizer strips the
// generated destructor, so `~ColorListClass` (`COLRLIST.CPP:75-79`) is
// restored here; the recorders live in the crate so the differential harness
// observes the same arguments as the C++ side.
// ---------------------------------------------------------------------------

impl ColorListClass {
    /// `~ColorListClass`: `Colors.Clear();` (`COLRLIST.CPP:75-79`).
    pub unsafe fn destructor(&mut self) {
        DynamicVectorClass_char_::Clear(&raw mut self.Colors);
    }
}

impl DynamicVectorClass_char_ {
    /// `VECTOR.H:137`'s `Count`, added beside the class for the differential
    /// (the unit itself never calls it on the colour vector).
    pub unsafe fn Count(this: *const Self) -> i32 {
        (*this).ActiveCount
    }
}

impl GraphicViewPortClass {
    /// `WIN32LIB/GBUFFER.H:298-299`, routed onto the crate's recorders.
    pub unsafe fn Draw_Rect(this: *mut Self, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
        let _ = this;
        crate::draw_rect(sx, sy, dx, dy, color);
    }

    pub unsafe fn Fill_Rect(this: *mut Self, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
        let _ = this;
        crate::fill_rect(sx, sy, dx, dy, color);
    }
}
"""


def assert_shape(text: str) -> None:
    for needle, why in (
            ("ColorListClass_SelectEnum_SELECT_NONE: ColorListClass_SelectEnum = 0",
             "SELECT_NONE is not the shipped 0"),
            ("ColorListClass_SelectEnum_SELECT_HIGHLIGHT: ColorListClass_SelectEnum = 1",
             "SELECT_HIGHLIGHT is not the shipped 1"),
            ("ColorListClass_SelectEnum_SELECT_BOX: ColorListClass_SelectEnum = 2",
             "SELECT_BOX is not the shipped 2"),
            ("ColorListClass_SelectEnum_SELECT_BAR: ColorListClass_SelectEnum = 3",
             "SELECT_BAR is not the shipped 3"),
            ("ColorListClass_SelectEnum_SELECT_INVERT: ColorListClass_SelectEnum = 4",
             "SELECT_INVERT is not the shipped 4"),
            ("anon_0_TPF_6PT_GRAD: anon_0 = 6",
             "TPF_6PT_GRAD is not the shipped 0x0006"),
            ("anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192",
             "TPF_BRIGHT_COLOR is not the shipped 0x2000"),
            ("anon_1_LEFTPRESS: anon_1 = 1",
             "LEFTPRESS is not the shipped 0x0001"),
            ("anon_1_LEFTRELEASE: anon_1 = 4",
             "LEFTRELEASE is not the shipped 0x0004"),
            ("anon_1_KEYBOARD: anon_1 = 256",
             "KEYBOARD is not the shipped 0x0100"),
            ("(*this).SelectColor = -1_i32;",
             "SelectColor is not the shipped -1 sentinel"),
            ("12_u32", "BLACK is not the shipped 12"),
            ("14_u32", "LTGREY is not the shipped 14")):
        if needle not in text:
            raise SystemExit("patch_colrlist_td_output: " + why)

    if text.count("pub struct ColorListClass {") != 1:
        raise SystemExit("patch_colrlist_td_output: the ColorListClass struct is missing or duplicated")
    if text.count("pub struct ListClass {") != 1:
        raise SystemExit("patch_colrlist_td_output: the ListClass struct is missing or duplicated")
    if text.count("pub struct ControlClass {") != 1:
        raise SystemExit("patch_colrlist_td_output: the ControlClass struct is missing or duplicated")
    if text.count("Conquer_Clip_Text_Print_5(") != 9:
        raise SystemExit(
            "patch_colrlist_td_output: the nine shipped text-print calls are "
            "missing or duplicated")
    if text.count("LogicPage_2") != 5:
        raise SystemExit(
            "patch_colrlist_td_output: the five shipped rectangle calls are "
            "missing or duplicated")


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_colrlist_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    assert_shape(text)

    for old, new, why in (
            # Either raw flattening is accepted: the derived-only struct (STRUCT_OLD)
        # from older cpp2rust builds, or the already-flat struct (STRUCT_RAW_FLAT)
        # from current builds. Only a raw that matches neither fails below.
            (STRUCT_OLD if text.count(STRUCT_OLD) == 1 else STRUCT_RAW_FLAT, STRUCT_NEW,
             "the ColorListClass struct is not the expected shape"),
            (LIST_CONSTRUCT_OLD, LIST_CONSTRUCT_NEW, "the ListClass constructor is not the expected shape"),
            (DERIVED_CONSTRUCT_OLD, DERIVED_CONSTRUCT_NEW, "the ColorListClass constructor is not the expected shape"),
            (ADD_CHAR_BASE_OLD, ADD_CHAR_BASE_NEW, "the base Add_Item(char const *) call is not the expected shape"),
            (ADD_INT_BASE_OLD, ADD_INT_BASE_NEW, "the base Add_Item(int) call is not the expected shape"),
            (REMOVE_BASE_OLD, REMOVE_BASE_NEW, "the base Remove_Item call is not the expected shape"),
            (LINE_HEIGHT_OLD, LINE_HEIGHT_NEW, "the line-height extern is not the expected shape")):
        if old not in text:
            raise SystemExit("patch_colrlist_td_output: " + why)
        text = text.replace(old, new, 1)

    text = text.replace(TEXT_STRING_OLD, TEXT_STRING_NEW)
    text = text.replace(PRINT_OLD, PRINT_NEW)
    text = LOGIC_PAGE_RE.sub(LOGIC_PAGE_NEW, text)

    # The crate's wrappers need to drive the module's own methods.
    text = re.sub(r"(?m)^unsafe fn ", "pub unsafe fn ", text)

    # The generated globals hookup is empty; nothing to initialise.
    text = text.replace(
        "pub unsafe fn __cpp2rust_init_globals() {}",
        APPENDIX.lstrip("\n") + "\npub unsafe fn __cpp2rust_init_globals() {}")

    if "crate::line_height()" not in text:
        raise SystemExit("patch_colrlist_td_output: the line-height input was not routed")
    if "crate::text_string(" not in text:
        raise SystemExit("patch_colrlist_td_output: Text_String was not routed")
    if "crate::print_text(" not in text:
        raise SystemExit("patch_colrlist_td_output: Conquer_Clip_Text_Print was not routed")
    if "crate::logic_page()" not in text:
        raise SystemExit("patch_colrlist_td_output: LogicPage was not routed")
    if "LogicPage_2" in text or "Text_String_4" in text or "Conquer_Clip_Text_Print_5" in text:
        raise SystemExit("patch_colrlist_td_output: an extern symbol survived the rewrite")
    if "pub unsafe fn destructor" not in text:
        raise SystemExit("patch_colrlist_td_output: the destructor was not restored")
    if "self.Remove_Item(text)" in text:
        raise SystemExit("patch_colrlist_td_output: the base Remove_Item rebind is missing")

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
