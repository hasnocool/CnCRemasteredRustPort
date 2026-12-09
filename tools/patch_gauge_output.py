#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``GaugeClass``
translation needs.

``REDALERT/GAUGE.CPP`` is measured at 204 own live lines. The unit is
``GaugeClass`` over ``ControlClass`` over ``GadgetClass``, plus
``TriColorGaugeClass`` over ``GaugeClass``, and the closure is supplied by
``gaugestub.h`` (bodies verbatim from ``CONTROL.CPP``/``GADGET.CPP``) and
``gaugestub.cpp`` (the gadget statics, the cursor and the display recorders;
that TU is translated with the module).

What the translation still needs:

1. **The multi-level flatten.** cpp2rust drops a base's fields from a derived
   struct and the normaliser hoists only one level, so ``GaugeClass`` keeps
   only ``ControlClass``'s ``ID``/``Peer`` and ``TriColorGaugeClass`` only
   ``GaugeClass``'s six. The gadget fields and (for the tri-color gauge) the
   control fields are added, exactly as ``patch_slider_td_output.py`` does.
2. **The base constructors.** cpp2rust emits the derived constructor bodies
   without the base initialiser calls; each is restored from the shipped
   source (``CONTROL.CPP:70-74``, ``GAUGE.CPP:63-75``).
3. **The qualified base and virtual calls.** The normaliser flattens
   ``ControlClass::Draw_Me``, ``GadgetClass::Action``/``Flag_To_Redraw``/
   ``Sticky_Process`` and ``GaugeClass::Value_To_Pixel``/``Draw_Thumb`` to
   ``self.X(...)`` -- infinite recursion or a missing method once flattened.
   Each is rebound to the class the shipped source names.
4. **Stable names for the ABI.** The translated record, cursor and page
   setters carry per-TU numeric suffixes; the crate wrapper must not depend on
   them, so stable aliases are appended.

Usage: patch_gauge_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GADGET_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled",
)
CONTROL_FIELDS = ("ID", "Peer")

FIELD_TYPES = {
    "X": "i32", "Y": "i32", "Width": "i32", "Height": "i32",
    "Flags": "u32", "IsToRepaint": "u32", "IsSticky": "u32",
    "IsDisabled": "u32", "ID": "u32", "Peer": "*mut GadgetClass",
}

CONTROL_CTOR = (
    "        GadgetClass::construct("
    "this as *mut ControlClass as *mut GadgetClass, x, y, w, h, flags, sticky);\n"
)
GAUGE_CTOR = (
    "        ControlClass::construct("
    "this as *mut GaugeClass as *mut ControlClass,\n"
    "            id, x, y, w, h, 7_u32, 1);\n"
)
TRICOLOR_CTOR = (
    "        GaugeClass::construct("
    "this as *mut TriColorGaugeClass as *mut GaugeClass, id, x, y, w, h);\n"
)


def block(text: str, header: str) -> tuple:
    """Return (start, end) of a brace-delimited block starting at `header`."""
    start = text.index(header)
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return start, i + 1
    raise SystemExit("patch_gauge_output: unbalanced block %s" % header)


def rewrite_block(text: str, header: str, edits) -> str:
    start, end = block(text, header)
    body = text[start:end]
    for old, new, count in edits:
        found = body.count(old)
        if found != count:
            raise SystemExit(
                "patch_gauge_output: `%s` expected %d, found %d"
                % (old.strip().splitlines()[0], count, found))
        body = body.replace(old, new)
    return text[:start] + body + text[end:]


def fields_of(body: str) -> set:
    return set(re.findall(r"(?m)^\s*(?:pub\s+)?(\w+)\s*:", body))


def add_missing_fields(text: str, struct: str, required) -> str:
    start, end = block(text, "pub struct %s {" % struct)
    body = text[start:end]
    have = fields_of(body)
    missing = [f for f in required if f not in have]
    if not missing:
        return text
    additions = "".join(
        "    pub %s: %s,\n" % (f, FIELD_TYPES[f]) for f in missing)
    at = body.index("{") + 1
    body = body[:at] + "\n" + additions.rstrip("\n") + body[at:]
    return text[:start] + body + text[end:]


def make_fields_pub(text: str, struct: str) -> str:
    start, end = block(text, "pub struct %s {" % struct)
    body = text[start:end]
    body = re.sub(r"(?m)^(\s+)(\w+)(\s*:)", r"\1pub \2\3", body)
    body = body.replace("pub pub ", "pub ")
    return text[:start] + body + text[end:]


def make_public(text: str, struct: str, names) -> str:
    start, end = block(text, "impl %s {" % struct)
    body = text[start:end]
    for name in names:
        body, n = re.subn(
            r"(?m)^(?:pub )?unsafe fn %s\(" % re.escape(name),
            "pub unsafe fn %s(" % name, body)
        if n != 1:
            raise SystemExit(
                "patch_gauge_output: `%s::%s` is missing or duplicated"
                % (struct, name))
    return text[:start] + body + text[end:]


def assert_shape(text: str) -> None:
    for struct, count in (
            ("GadgetClass", 1), ("ControlClass", 1), ("GaugeClass", 1),
            ("TriColorGaugeClass", 1), ("GraphicViewPortClass", 1)):
        if text.count("pub struct %s {" % struct) != count:
            raise SystemExit(
                "patch_gauge_output: `%s` is missing or duplicated" % struct)

    if "BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;" not in text:
        raise SystemExit(
            "patch_gauge_output: `BOXSTYLE_DOWN` is not the shipped 0")
    if "BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;" not in text:
        raise SystemExit(
            "patch_gauge_output: `BOXSTYLE_RAISED` is not the shipped 1")
    if "BOXSTYLE_GREEN" in text:
        raise SystemExit(
            "patch_gauge_output: a Tiberian Dawn green box style leaked in")
    if "Get_Color_Scheme()" not in text:
        raise SystemExit(
            "patch_gauge_output: the colorized fill lost the scheme lookup")
    if "pub struct fixed {" not in text or "PRECISION_0_get_mut" not in text:
        raise SystemExit(
            "patch_gauge_output: the shipped `fixed` class is missing")
    for needle in ("ColorType_GREEN: ColorType = 3;",
                   "ColorType_YELLOW: ColorType = 5;",
                   "ColorType_PINK: ColorType = 6;"):
        if needle not in text:
            raise SystemExit(
                "patch_gauge_output: the tri-color color is not shipped")

    for needle, count, why in (
            ("Draw_Box_8(", 5, "the four painted boxes plus the recorder"),
            ("GraphicViewPortClass::Fill_Rect(", 14, "the fourteen colorize fills"),
            ("Conditional_Hide_Mouse_7(", 3, "the two mouse hides plus the recorder"),
            ("Conditional_Show_Mouse_9(", 3, "the two mouse shows plus the recorder"),
            ("(*this).Set_Maximum(255)", 1, "the shipped gauge maximum"),
            ("(*this).Set_Value(0)", 1, "the shipped gauge value"),
            ("self.Thumb_Pixels()", 1, "the thumb width"),
            ("self.Set_Value(_value)", 1, "the gauge value set"),
            ("self.Draw_Thumb()", 2, "the two thumb draws"),
            ("if !(self.HasThumb != 0) {\n            return ((false) as i32);", 1,
             "the no-thumb early out"),
            ("flags &= (!(((2) | (4)) | (1)) as u32);", 1, "the cleared press flags"),
            ("flags &= (!2 as u32);", 1, "the cleared held flag")):
        found = text.count(needle)
        if found != count:
            raise SystemExit(
                "patch_gauge_output: %s changed (%d, expected %d)"
                % (why, found, count))


def append_stable_names(text: str) -> str:
    names = {}
    for suffix, pattern in (
            ("record_get", r"fn (CNC_Gauge_Record_Get_\d+)\("),
            ("record_reset", r"fn (CNC_Gauge_Record_Reset_\d+)\("),
            ("mouse_set", r"fn (CNC_Gauge_Mouse_Set_\d+)\("),
            ("page_set", r"fn (CNC_Gauge_Logic_Page_Set_\d+)\("),
            ("color_set", r"fn (CNC_Gauge_Color_Set_\d+)\(")):
        found = re.findall(pattern, text)
        if len(found) != 1:
            raise SystemExit(
                "patch_gauge_output: the `%s` helper is missing or duplicated"
                % suffix)
        names[suffix] = found[0]

    appendix = """
// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `gaugestub.cpp` fills, the cursor
// `Get_Mouse_X`/`Get_Mouse_Y` read, the `LogicPage == &SeenBuff` test and the
// color scheme `Draw_Me` reads.
// ---------------------------------------------------------------------------

pub unsafe fn gauge_record_get() -> *const CNC_Gauge_Record {
    %s() as *const CNC_Gauge_Record
}

pub unsafe fn gauge_record_reset() {
    %s();
}

pub unsafe fn gauge_mouse_set(x: i32, y: i32) {
    %s(x, y);
}

pub unsafe fn gauge_logic_page_set(seen: bool) {
    %s(seen as i32);
}

pub unsafe fn gauge_color_set(bright: i32) {
    %s(bright);
}
""" % (names["record_get"], names["record_reset"],
       names["mouse_set"], names["page_set"], names["color_set"])

    if "pub unsafe fn __cpp2rust_init_globals()" not in text:
        raise SystemExit(
            "patch_gauge_output: the global initialiser is missing")
    return text.rstrip("\n") + "\n" + appendix


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # 1. The multi-level flatten: fields cpp2rust dropped and the normaliser's
    #    one-level hoist did not reach.
    text = add_missing_fields(text, "GaugeClass", GADGET_FIELDS)
    text = add_missing_fields(
        text, "TriColorGaugeClass", GADGET_FIELDS + CONTROL_FIELDS)
    for struct in ("GadgetClass", "ControlClass", "GaugeClass",
                   "TriColorGaugeClass"):
        text = make_fields_pub(text, struct)

    # 2. The base constructors, restored from the shipped initialiser lists.
    text = rewrite_block(text, "impl ControlClass {", [(
        "        (&raw mut (*this).ID).write(0_u32);",
        CONTROL_CTOR + "        (&raw mut (*this).ID).write(0_u32);", 1)])
    text = rewrite_block(text, "impl GaugeClass {", [(
        "        (&raw mut (*this).IsColorized).write(0_u32);",
        GAUGE_CTOR + "        (&raw mut (*this).IsColorized).write(0_u32);", 1)])
    text = rewrite_block(text, "impl TriColorGaugeClass {", [(
        "        (&raw mut (*this).RedLimit).write(0_i32);",
        TRICOLOR_CTOR + "        (&raw mut (*this).RedLimit).write(0_i32);", 1)])

    # 3. The qualified base and virtual calls.
    text = rewrite_block(text, "impl ControlClass {", [
        ("return (unsafe { self.Draw_Me(forced) });",
         "return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });", 1),
        ("return (unsafe { self.Action(flags, key) });",
         "return (unsafe { GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });", 1),
    ])
    text = rewrite_block(text, "impl GaugeClass {", [
        ("(unsafe { self.Flag_To_Redraw() });",
         "(unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut GaugeClass as *mut GadgetClass)) });", 2),
        ("if ((unsafe { self.Draw_Me(forced) }) != 0)",
         "if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut GaugeClass as *mut ControlClass), forced) }) != 0)", 1),
        ("== (self as *mut GaugeClass)))",
         "== (self as *mut GaugeClass as *mut GadgetClass)))", 1),
        ("(unsafe { self.Sticky_Process(flags) });",
         "(unsafe { GadgetClass::Sticky_Process(&mut *(self as *mut GaugeClass as *mut GadgetClass), flags) });", 1),
        ("(unsafe { self.Action(0_u32, key) });",
         "(unsafe { ControlClass::Action(&mut *(self as *mut GaugeClass as *mut ControlClass), 0_u32, key) });", 1),
        ("return (unsafe { self.Action(flags, key) });",
         "return (unsafe { ControlClass::Action(&mut *(self as *mut GaugeClass as *mut ControlClass), flags, key) });", 1),
    ])
    text = rewrite_block(text, "impl TriColorGaugeClass {", [
        ("if ((unsafe { self.Draw_Me(forced) }) != 0)",
         "if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut TriColorGaugeClass as *mut ControlClass), forced) }) != 0)", 1),
        ("(unsafe { self.Flag_To_Redraw() });",
         "(unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut TriColorGaugeClass as *mut GadgetClass)) });", 2),
        ("self.Value_To_Pixel(_value)",
         "GaugeClass::Value_To_Pixel(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass), _value)", 3),
        ("(unsafe { self.Draw_Thumb() });",
         "(unsafe { GaugeClass::Draw_Thumb(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass)) });", 1),
    ])

    # 4. The ABI surface: the gauges' own methods.
    text = make_public(text, "GaugeClass", (
        "construct", "Set_Maximum", "Set_Value", "Pixel_To_Value",
        "Value_To_Pixel", "Draw_Me", "Action", "Draw_Thumb", "Get_Value",
        "Use_Thumb", "Thumb_Pixels"))
    text = make_public(text, "TriColorGaugeClass", (
        "construct", "Set_Red_Limit", "Set_Yellow_Limit", "Draw_Me"))

    # Post-state assertions.
    for needle, why in (
            ("GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,",
             "the control base constructor is missing"),
            ("ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,",
             "the gauge base constructor is missing"),
            ("GaugeClass::construct(this as *mut TriColorGaugeClass as *mut GaugeClass,",
             "the tri-color base constructor is missing"),
            ("GaugeClass::Value_To_Pixel(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass), _value)",
             "the tri-color pixel conversion is not rebound"),
            ("GaugeClass::Draw_Thumb(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass))",
             "the tri-color thumb draw is not rebound")):
        if needle not in text:
            raise SystemExit("patch_gauge_output: " + why)

    for leftover in ("self.Draw_Me(forced)",
                     "self.Action(0_u32, key)", "self.Action(flags, key)"):
        if leftover in text:
            raise SystemExit(
                "patch_gauge_output: a recursive base call survived: %s"
                % leftover)

    text = append_stable_names(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_gauge_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_gauge_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
