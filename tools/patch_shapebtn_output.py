#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``ShapeButtonClass``
translation needs.

``REDALERT/SHAPEBTN.CPP`` is 47 own live lines: two constructors, ``Set_Shape``
and ``Draw_Me``. The three class names the unit reaches are
``ShapeButtonClass`` (the module), ``ToggleClass`` (its direct base) and
``ControlClass`` (the base whose ``Draw_Me`` the module calls by name). The
bases are supplied by ``shapebtnstub.h`` with the shipped constructors and the
``GadgetClass::Draw_Me`` flag gate; the display and shape calls are declared
there and recorded by ``shapebtnstub.cpp``, so the differential harness can
compare the painted arguments without a screen.

**The constants are the whole risk.** ``UP_SHAPE``/``DOWN_SHAPE``/
``DISABLED_SHAPE`` are the module header's enumerators 0/1/2; ``WINDOW_MAIN`` is
the first ``WindowNumberType`` (0); ``SHAPE_NORMAL`` is 0x0000. A carried-over
value would still compile and still draw, which is why every one is asserted
here before any rewrite, and the harness pins the arguments on both sides.

What the translation still needs:

1. **The flattened prefix.** cpp2rust follows only the direct base, so
   ``ShapeButtonClass`` carries the three toggle fields but not the
   ``ControlClass``/``GadgetClass`` state (``X``, ``Y``, ``Width``, ``Height``,
   ``Flags``, ``IsToRepaint``, ``IsSticky``, ``IsDisabled``, ``ID``). The full
   shipped prefix is restored, in declaration order.
2. **The constructors.** cpp2rust drops every base initialiser and emits only
   the four-argument form. The shipped chains are restored:
   ``GadgetClass`` from ``ControlClass``, ``ControlClass`` from ``ToggleClass``,
   ``ToggleClass`` from both ``ShapeButtonClass`` constructors, plus the default
   constructor (zero arguments) that the translation lost entirely.
3. **The qualified base calls.** The raw translation spells
   ``ControlClass::Draw_Me(forced)`` as ``self.Draw_Me(forced)`` -- infinite
   recursion -- and ``GadgetClass::Draw_Me`` inside ``ControlClass`` the same
   way. Both are rebound over the identical flattened layouts.
4. **The globals.** ``LogicPage`` and ``SeenBuff`` are not emitted. They are
   supplied here (the shipped initial state is the seen buffer) with a helper
   for the two ``LogicPage == &SeenBuff`` gates and a setter for the harness.
5. **The closure definitions.** ``Get_Build_Frame_Width/Height`` read the
   shipped ``KeyFrameHeaderType`` at byte offsets 6 and 8
   (``2KEYFRAM.CPP:46-54,543``); the mouse and shape calls route onto the
   crate's recorders.

Usage: patch_shapebtn_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled",
    "ID",
    "IsPressed", "IsOn", "IsToggleType",
    "ReflectButtonState", "ShapeData",
)

TOGGLE_STRUCT_OLD = """pub struct ToggleClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}"""

TOGGLE_STRUCT_NEW = """pub struct ToggleClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub ID: u32,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}"""

STRUCT_OLD = """pub struct ShapeButtonClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    pub ReflectButtonState: u32,
    ShapeData: *const c_void,
}"""

STRUCT_NEW = """pub struct ShapeButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub ID: u32,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    pub ReflectButtonState: u32,
    pub ShapeData: *const c_void,
}"""

CONTROL_CONSTRUCT_OLD = """        (&raw mut (*this).ID).write(0_u32);
        (*this).ID = id;"""
CONTROL_CONSTRUCT_NEW = """        GadgetClass::construct(
            this as *mut Self as *mut GadgetClass,
            x, y, w, h, flags, sticky,
        );
        (*this).ID = id;"""

TOGGLE_CONSTRUCT_OLD = """        (&raw mut (*this).IsPressed).write((false as u32));"""
TOGGLE_CONSTRUCT_NEW = """        ControlClass::construct(
            this as *mut Self as *mut ControlClass,
            id, x, y, w, h, ((1) | (4)), (true as i32),
        );
        (&raw mut (*this).IsPressed).write((false as u32));"""

SHAPE_CONSTRUCT_OLD = """        (&raw mut (*this).ReflectButtonState).write((false as u32));
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (unsafe { (*this).Set_Shape(shape) });"""
SHAPE_CONSTRUCT_NEW = """        ToggleClass::construct(
            this as *mut Self as *mut ToggleClass,
            id, x, y, 0, 0,
        );
        (*this).ReflectButtonState = (false as u32);
        (*this).ShapeData = std::ptr::null();
        (unsafe { (*this).Set_Shape(shape) });"""

GET_SHAPE_OLD = """pub unsafe fn Get_Shape_Data(this: *mut Self) -> *const c_void {
        return ((*this).ShapeData);
    }"""
GET_SHAPE_NEW = GET_SHAPE_OLD + """

    pub unsafe fn construct(this: *mut Self) {
        // `ShapeButtonClass() : ToggleClass(0, 0, 0, 0, 0),
        // ReflectButtonState(false)`; `ShapeData` is left uninitialised by the
        // shipped constructor and is zeroed here like every other field.
        ToggleClass::construct(this as *mut Self as *mut ToggleClass, 0, 0, 0, 0, 0);
        (*this).ReflectButtonState = (false as u32);
        (*this).ShapeData = std::ptr::null();
    }"""

CONTROL_CALL_OLD = "return (unsafe { self.Draw_Me(forced) });"
CONTROL_CALL_NEW = (
    "return (unsafe { GadgetClass::Draw_Me("
    "&mut *((self as *mut Self) as *mut GadgetClass), forced) });"
)

SHAPE_CALL_OLD = "if ((unsafe { self.Draw_Me(forced) }) != 0)"
SHAPE_CALL_NEW = (
    "if ((unsafe { ControlClass::Draw_Me("
    "&mut *((self as *mut Self) as *mut ControlClass), forced) }) != 0)"
)

PAGE_OLD = """(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                    as *mut GraphicViewPortClass)"""
PAGE_NEW = "shapebtn_logic_page_is_seen()"

APPENDIX = """
// ---------------------------------------------------------------------------
// The closure globals and definitions. `LogicPage` and `SeenBuff` are not
// emitted by the translation; the shipped initial state is the seen buffer.
// `Get_Build_Frame_Width/Height` read the shipped `KeyFrameHeaderType`
// (`2KEYFRAM.CPP:46-54`): width at byte 6, height at byte 8. The runtime calls
// route onto the crate's recorders, the way `txtlabelstub.h` routes its
// printers.
// ---------------------------------------------------------------------------

static mut SHAPEBTN_LOGIC_PAGE: *mut GraphicViewPortClass = std::ptr::null_mut();
static mut SHAPEBTN_SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut SHAPEBTN_OTHER_PAGE: GraphicViewPortClass = GraphicViewPortClass {};

/// The shipped `LogicPage == &SeenBuff` gate. A null page is the stub's
/// untouched initial state, which is the seen buffer (`shapebtnstub.cpp`).
unsafe fn shapebtn_logic_page_is_seen() -> bool {
    SHAPEBTN_LOGIC_PAGE.is_null()
        || SHAPEBTN_LOGIC_PAGE == (&raw mut SHAPEBTN_SEEN_BUFF)
}

/// `0` moves the page away from the seen buffer, anything else back to it.
pub unsafe fn shapebtn_set_logic_page_raw(on_seen: i32) {
    SHAPEBTN_LOGIC_PAGE = if on_seen != 0 {
        &raw mut SHAPEBTN_SEEN_BUFF
    } else {
        &raw mut SHAPEBTN_OTHER_PAGE
    };
}

/// `2KEYFRAM.CPP:543`, reading `KeyFrameHeaderType::width` at byte offset 6.
pub unsafe fn Get_Build_Frame_Width_5(dataptr: *const c_void) -> u16 {
    if dataptr.is_null() {
        return 0;
    }
    ((dataptr as *const u8).add(6) as *const u16).read_unaligned()
}

/// `2KEYFRAM.CPP`'s twin, reading `KeyFrameHeaderType::height` at byte 8.
pub unsafe fn Get_Build_Frame_Height_6(dataptr: *const c_void) -> u16 {
    if dataptr.is_null() {
        return 0;
    }
    ((dataptr as *const u8).add(8) as *const u16).read_unaligned()
}

pub unsafe fn Conditional_Hide_Mouse_2(x1: i32, y1: i32, x2: i32, y2: i32) {
    crate::rec_hide_mouse(x1, y1, x2, y2);
}

pub unsafe fn Conditional_Show_Mouse_4() {
    crate::rec_show_mouse();
}

pub unsafe fn CC_Draw_Shape_3(
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: u32,
    flags: u32,
) {
    crate::rec_draw_shape(shapefile, shapenum, x, y, window, flags);
}
"""


def assert_shape(text: str) -> None:
    if text.count("pub struct ShapeButtonClass {") != 1:
        raise SystemExit("patch_shapebtn_output: the ShapeButtonClass struct is missing or duplicated")
    if text.count(STRUCT_OLD) != 1:
        raise SystemExit("patch_shapebtn_output: the direct-base-only struct shape changed")
    if text.count(TOGGLE_STRUCT_OLD) != 1:
        raise SystemExit("patch_shapebtn_output: the ToggleClass struct shape changed")

    for needle, why in (
            ("pub const ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE: "
             "ShapeButtonClass_ShapeButtonClassEnums =\n    0;",
             "UP_SHAPE is not the shipped 0"),
            ("ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE:\n"
             "    ShapeButtonClass_ShapeButtonClassEnums = 1;",
             "DOWN_SHAPE is not the shipped 1"),
            ("ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE:\n"
             "    ShapeButtonClass_ShapeButtonClassEnums = 2;",
             "DISABLED_SHAPE is not the shipped 2"),
            ("pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;",
             "WINDOW_MAIN is not the shipped 0"),
            ("pub const ShapeFlags_Type_SHAPE_NORMAL: ShapeFlags_Type = 0;",
             "SHAPE_NORMAL is not the shipped 0")):
        if needle not in text:
            raise SystemExit("patch_shapebtn_output: " + why)

    for needle, count, why in (
            (CONTROL_CONSTRUCT_OLD, 1, "the ControlClass constructor shape changed"),
            (TOGGLE_CONSTRUCT_OLD, 1, "a toggle/base constructor shape changed"),
            (SHAPE_CONSTRUCT_OLD, 1, "the ShapeButtonClass constructor shape changed"),
            (GET_SHAPE_OLD, 1, "Get_Shape_Data is missing or duplicated"),
            ("self.Draw_Me(forced)", 2, "the two base draws are not both present"),
            (PAGE_OLD, 2, "the LogicPage/SeenBuff gate shape changed"),
            ("unsafe fn Set_Shape(&mut self, data: *const c_void)", 1,
             "Set_Shape is missing or duplicated"),
            ("unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {", 3,
             "the three Draw_Me bodies are not present")):
        if text.count(needle) != count:
            raise SystemExit("patch_shapebtn_output: " + why)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(TOGGLE_STRUCT_OLD, TOGGLE_STRUCT_NEW)
    text = text.replace(STRUCT_OLD, STRUCT_NEW)
    text = text.replace(CONTROL_CONSTRUCT_OLD, CONTROL_CONSTRUCT_NEW)
    text = text.replace(TOGGLE_CONSTRUCT_OLD, TOGGLE_CONSTRUCT_NEW)
    text = text.replace(SHAPE_CONSTRUCT_OLD, SHAPE_CONSTRUCT_NEW)
    text = text.replace(GET_SHAPE_OLD, GET_SHAPE_NEW)
    text = text.replace(CONTROL_CALL_OLD, CONTROL_CALL_NEW)
    text = text.replace(SHAPE_CALL_OLD, SHAPE_CALL_NEW)
    text = text.replace(PAGE_OLD, PAGE_NEW)
    text = text.replace("unsafe fn Set_Shape(&mut self, data: *const c_void)",
                        "pub unsafe fn Set_Shape(&mut self, data: *const c_void)")
    text = text.replace("unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {",
                        "pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {")

    if "self.Draw_Me(forced)" in text or "LogicPage_0" in text or "SeenBuff_1" in text:
        raise SystemExit(
            "patch_shapebtn_output: a dangling self/base or global call survived")

    # The struct now carries exactly the shipped flattened prefix plus its own
    # two members, in declaration order.
    start = text.index("pub struct ShapeButtonClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    names = re.findall(r"\n\s*pub (\w+)\s*:", body)
    if tuple(names) != FIELDS:
        raise SystemExit(
            "patch_shapebtn_output: the flattened fields are %s, not %s"
            % (names, FIELDS))

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit("patch_shapebtn_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX)

    for needle, why in (
            ("            id, x, y, 0, 0,",
             "the parameterised constructor chain is missing"),
            ("0, 0, 0, 0, 0);", "the default constructor chain is missing"),
            ("GadgetClass::construct(", "the GadgetClass constructor chain is missing"),
            ("ControlClass::construct(", "the ControlClass constructor chain is missing"),
            ("GadgetClass::Draw_Me(", "the qualified GadgetClass draw is missing"),
            ("ControlClass::Draw_Me(", "the qualified ControlClass draw is missing"),
            ("shapebtn_logic_page_is_seen()", "the page gate helper is missing"),
            ("(dataptr as *const u8).add(6)", "the width offset is not the shipped 6"),
            ("(dataptr as *const u8).add(8)", "the height offset is not the shipped 8")):
        if needle not in text:
            raise SystemExit("patch_shapebtn_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_shapebtn_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_shapebtn_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
