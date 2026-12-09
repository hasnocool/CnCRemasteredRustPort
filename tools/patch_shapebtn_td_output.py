#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ShapeButtonClass``
translation needs.

``TIBERIANDAWN/SHAPEBTN.CPP`` is 49 own live lines: two constructors,
``Set_Shape`` and ``Draw_Me``. The three ``*Class`` names it reaches are
``ShapeButtonClass`` (the module), ``ToggleClass`` (its immediate base) and
``ControlClass`` (the base whose ``Draw_Me`` the live body calls). The bases are
supplied by ``shapebtnstub.h`` as the shipped constructors, the gadget flag
gate, and the shape-file helpers; the shape and mouse calls are declared there
and recorded by ``shapebtnstub.cpp``, so the differential harness can compare
the painted arguments without a screen.

**The shape indices are the whole risk.** ``UP_SHAPE`` is 0, ``DOWN_SHAPE`` 1
and ``DISABLED_SHAPE`` 2 (``SHAPEBTN.H:49-51``), and ``WINDOW_MAIN`` /
``SHAPE_NORMAL`` are both 0. A carried-over Red Alert value would still
compile and still draw, which is why every one is asserted here before any
rewrite, and the harness pins the drawn index on both sides.

What the translation still needs:

1. **The base flattening.** cpp2rust treats ``ToggleClass`` as an interface and
   emits ``impl ToggleClass for ShapeButtonClass`` without duplicating the
   ``ControlClass`` data members, so the flattened structs are missing the
   eight gadget fields and neither base constructor runs. The fields are added
   to both flattening structs and the shipped ``ToggleClass(id, x, y, 0, 0)`` /
   ``ControlClass`` initialisers are restored from ``TOGGLE.CPP:62-67`` and
   ``GADGET.CPP:101-117``.
2. **The qualified base call.** The raw translation spells the shipped
   ``ControlClass::Draw_Me(forced)`` as ``self.Draw_Me(forced)`` inside
   ``ShapeButtonClass``'s own method -- infinite recursion once the base is
   flattened. It is rebound to the base method over the identical prefix
   layout.
3. **The display layer.** ``LogicPage == &SeenBuff`` and the
   ``Conditional_Hide_Mouse`` / ``Conditional_Show_Mouse`` /
   ``CC_Draw_Shape`` calls are routed onto the crate's recorders; the shipped
   arithmetic and every computed argument stay verbatim.

Usage: patch_shapebtn_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

CONTROL_FIELDS = """    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
"""

TOGGLE_FIELDS = (
    "IsPressed", "IsOn", "IsToggleType",
)
REQUIRED_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled",
    "IsPressed", "IsOn", "IsToggleType",
    "ReflectButtonState",
)

# The normalized text of the shipped `ControlClass::Draw_Me(forced)` call --
# cpp2rust drops the qualification and would recurse into the derived method.
BASE_CALL_OLD = "if ((unsafe { self.Draw_Me(forced) }) != 0)"
BASE_CALL_NEW = (
    "if ((unsafe { ControlClass::Draw_Me("
    "&mut *(self as *mut ShapeButtonClass as *mut ControlClass), forced) }) != 0)"
)

LOGIC_PAGE_OLD = re.compile(
    r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut LogicPage_2\)\)"
    r"\s*==\s*"
    r"\(&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SeenBuff_3\)\)"
    r"\s*as \*mut GraphicViewPortClass\)"
)

TOGGLE_CONSTRUCT_OLD = """    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {"""
TOGGLE_CONSTRUCT_NEW = """    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        // `ToggleClass(unsigned, int, int, int, int) : ControlClass(id, x, y,
        // w, h, LEFTPRESS|LEFTRELEASE, true)` from `TOGGLE.CPP:62-67`.
        ControlClass::construct(
            this as *mut ToggleClass as *mut ControlClass,
            id,
            x,
            y,
            w,
            h,
            5_u32,
            1_i32,
        );"""

SHAPE_CONSTRUCT_OLD = """pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut shape: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {"""
SHAPE_CONSTRUCT_NEW = """pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut shape: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {
        // `ShapeButtonClass(unsigned, void const *, int, int) :
        // ToggleClass(id, x, y, 0, 0)` from `SHAPEBTN.CPP:84-91`.
        ToggleClass::construct(
            this as *mut ShapeButtonClass as *mut ToggleClass,
            id,
            x,
            y,
            0,
            0,
        );"""

DEFAULT_OLD = """                let mut __v: ShapeButtonClass = std::mem::zeroed();
                
                __v"""
DEFAULT_NEW = """                let mut __v: ShapeButtonClass = std::mem::zeroed();
                // `ShapeButtonClass(void) : ToggleClass(0, 0, 0, 0, 0)` from
                // `SHAPEBTN.CPP:54-58`.
                ToggleClass::construct(
                    &raw mut __v as *mut ShapeButtonClass as *mut ToggleClass,
                    0,
                    0,
                    0,
                    0,
                    0,
                );
                __v"""

APPENDIX = """
// ---------------------------------------------------------------------------
// The display layer the shape button paints through. The arguments are the
// shipped ones; the calls are routed onto the crate's recorders, the way
// `checkboxstub.h` routes the checkbox's painters.
// ---------------------------------------------------------------------------

unsafe fn Conditional_Hide_Mouse_4(x1: i32, y1: i32, x2: i32, y2: i32) {
    crate::rec_hide_mouse(x1, y1, x2, y2);
}

unsafe fn Conditional_Show_Mouse_6() {
    crate::rec_show_mouse();
}

unsafe fn CC_Draw_Shape_5(
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: WindowNumberType,
    flags: ShapeFlags_Type,
) {
    crate::rec_draw_shape(shapefile, shapenum, x, y, window, flags);
}
"""


def struct_body(text: str, name: str, end: str = "\n}\n") -> str:
    start = text.index("pub struct %s {" % name)
    stop = text.index(end, start)
    return text[start:stop]


def assert_shape(text: str) -> None:
    if "pub type WindowNumberType = u32;" not in text:
        raise SystemExit("patch_shapebtn_td_output: WindowNumberType is missing")
    if not re.search(
            r"pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;", text):
        raise SystemExit(
            "patch_shapebtn_td_output: `WINDOW_MAIN` is not the shipped 0")
    if not re.search(
            r"pub const ShapeFlags_Type_SHAPE_NORMAL: ShapeFlags_Type = 0;", text):
        raise SystemExit(
            "patch_shapebtn_td_output: `SHAPE_NORMAL` is not the shipped 0")

    for name in ("UP_SHAPE", "DOWN_SHAPE", "DISABLED_SHAPE"):
        if "ShapeButtonClass_ShapeButtonClassEnums_%s" % name not in text:
            raise SystemExit(
                "patch_shapebtn_td_output: `%s` is missing" % name)
    if not re.search(
            r"ShapeButtonClassEnums_UP_SHAPE: ShapeButtonClass_ShapeButtonClassEnums =\s*0;",
            text):
        raise SystemExit(
            "patch_shapebtn_td_output: `UP_SHAPE` is not the shipped 0")
    if not re.search(
            r"ShapeButtonClassEnums_DOWN_SHAPE:\s*ShapeButtonClass_ShapeButtonClassEnums = 1;",
            text):
        raise SystemExit(
            "patch_shapebtn_td_output: `DOWN_SHAPE` is not the shipped 1")
    if not re.search(
            r"ShapeButtonClassEnums_DISABLED_SHAPE:\s*ShapeButtonClass_ShapeButtonClassEnums = 2;",
            text):
        raise SystemExit(
            "patch_shapebtn_td_output: `DISABLED_SHAPE` is not the shipped 2")

    if text.count("pub struct ControlClass {") != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: the ControlClass struct is missing or duplicated")
    if text.count("pub struct ToggleClass {") != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: the ToggleClass struct is missing or duplicated")
    if text.count("pub struct ShapeButtonClass {") != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: the ShapeButtonClass struct is missing or duplicated")

    control = struct_body(text, "ControlClass")
    for field in ("X", "Y", "Width", "Height", "Flags",
                  "IsToRepaint", "IsSticky", "IsDisabled"):
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), control) is None:
            raise SystemExit(
                "patch_shapebtn_td_output: the ControlClass field `%s` is missing"
                % field)

    toggle = struct_body(text, "ToggleClass")
    for field in TOGGLE_FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), toggle) is None:
            raise SystemExit(
                "patch_shapebtn_td_output: the ToggleClass field `%s` is missing"
                % field)

    shape = struct_body(text, "ShapeButtonClass")
    # The ControlClass prefix is exactly what cpp2rust dropped; it is asserted
    # after the flatten, below. The intermediate ToggleClass fields and the
    # module's own two members must already be present.
    for field in TOGGLE_FIELDS + ("ReflectButtonState",):
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), shape) is None:
            raise SystemExit(
                "patch_shapebtn_td_output: the field `%s` is missing" % field)
    if re.search(r"\n\s*ShapeData\s*:", shape) is None:
        raise SystemExit(
            "patch_shapebtn_td_output: the ShapeData member is missing")

    if not re.search(
            r"pub unsafe fn Get_Build_Frame_Width_0\([^)]*\) -> u16 \{.*?\.width",
            text, re.DOTALL):
        raise SystemExit(
            "patch_shapebtn_td_output: Get_Build_Frame_Width no longer reads .width")
    if not re.search(
            r"pub unsafe fn Get_Build_Frame_Height_1\([^)]*\) -> u16 \{.*?\.height",
            text, re.DOTALL):
        raise SystemExit(
            "patch_shapebtn_td_output: Get_Build_Frame_Height no longer reads .height")

    if text.count(BASE_CALL_OLD) != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: the base `ControlClass::Draw_Me` call is "
            "missing or duplicated")
    if len(LOGIC_PAGE_OLD.findall(text)) != 2:
        raise SystemExit(
            "patch_shapebtn_td_output: the `LogicPage == &SeenBuff` comparisons "
            "are missing or duplicated")
    if text.count("Conditional_Hide_Mouse_4") != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: `Conditional_Hide_Mouse` is missing")
    if text.count("Conditional_Show_Mouse_6") != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: `Conditional_Show_Mouse` is missing")
    if text.count("CC_Draw_Shape_5") != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: `CC_Draw_Shape` is missing")
    for name in ("DISABLED_SHAPE", "DOWN_SHAPE", "UP_SHAPE"):
        used = "ShapeButtonClass_ShapeButtonClassEnums_%s as i32" % name
        if text.count(used) != 1:
            raise SystemExit(
                "patch_shapebtn_td_output: the `%s` draw index is missing or "
                "duplicated" % name)

    if text.count(TOGGLE_CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: the ToggleClass constructor shape changed")
    if text.count(SHAPE_CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: the ShapeButtonClass constructor shape changed")
    if text.count(DEFAULT_OLD) != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: the default constructor shape changed")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # Flatten the two base levels cpp2rust left as interface markers: the
    # ControlClass data members are a prefix of both derived layouts.
    text = text.replace(
        "pub struct ToggleClass {\n",
        "pub struct ToggleClass {\n" + CONTROL_FIELDS, 1)
    text = text.replace(
        "pub struct ShapeButtonClass {\n",
        "pub struct ShapeButtonClass {\n" + CONTROL_FIELDS, 1)

    text = text.replace(TOGGLE_CONSTRUCT_OLD, TOGGLE_CONSTRUCT_NEW)
    text = text.replace(SHAPE_CONSTRUCT_OLD, SHAPE_CONSTRUCT_NEW)
    text = text.replace(DEFAULT_OLD, DEFAULT_NEW)
    text = text.replace(BASE_CALL_OLD, BASE_CALL_NEW)
    text = LOGIC_PAGE_OLD.sub("crate::logic_page_is_seen_buff()", text)
    text = re.sub(r"(?m)^unsafe fn Draw_Me\(", "pub unsafe fn Draw_Me(", text)
    text = re.sub(r"(?m)^unsafe fn Set_Shape\(", "pub unsafe fn Set_Shape(", text)

    if "self.Draw_Me(forced)" in text:
        raise SystemExit(
            "patch_shapebtn_td_output: the recursive self call survived")
    if "LogicPage_2" in text or "SeenBuff_3" in text:
        raise SystemExit(
            "patch_shapebtn_td_output: a dangling LogicPage/SeenBuff global "
            "survived the rewrite")

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit(
            "patch_shapebtn_td_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX)

    # Post-state assertions: the shipped shape plus both restored constructors.
    for needle, why in (
            ("ControlClass::construct(\n            this as *mut ToggleClass",
             "the shipped ToggleClass base initialisation is missing"),
            ("ToggleClass::construct(\n            this as *mut ShapeButtonClass",
             "the shipped 0x0 base constructor is missing"),
            ("ControlClass::Draw_Me(", "the qualified base call is missing"),
            ("crate::logic_page_is_seen_buff()",
             "the LogicPage == &SeenBuff helper is missing"),
            ("crate::rec_hide_mouse", "the hide recorder is missing"),
            ("crate::rec_show_mouse", "the show recorder is missing"),
            ("crate::rec_draw_shape", "the shape recorder is missing"),
            ("5_u32", "the sticky press/release flags are missing")):
        if needle not in text:
            raise SystemExit("patch_shapebtn_td_output: " + why)

    for name in ("X", "Y", "Width", "Height", "Flags", "IsToRepaint",
                 "IsSticky", "IsDisabled", "IsPressed", "IsOn", "IsToggleType"):
        if len(re.findall(r"\n\s*pub %s\s*:" % re.escape(name), text)) < 2:
            raise SystemExit(
                "patch_shapebtn_td_output: `%s` is not flattened onto the "
                "derived layouts" % name)
    if len(re.findall(r"\n\s*pub ReflectButtonState\s*:", text)) != 1:
        raise SystemExit(
            "patch_shapebtn_td_output: `ReflectButtonState` is missing or "
            "duplicated")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_shapebtn_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_shapebtn_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
