#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``SliderClass``
translation needs.

``TIBERIANDAWN/SLIDER.CPP`` is measured at 150 own live lines. The unit is
``SliderClass`` over ``GaugeClass`` over ``ControlClass`` over ``GadgetClass``,
and the closure is supplied by ``sliderstub.h`` (bodies verbatim from
``GAUGE.CPP``/``CONTROL.CPP``/``GADGET.CPP``) and ``sliderstub.cpp`` (the
gadget statics, the two shape-button peers, the shape lookup and the display
recorders; that TU is translated with the module).

What the translation still needs:

1. **The multi-level flatten.** cpp2rust drops a base's fields from a derived
   struct and the normaliser hoists only one level, so ``GaugeClass`` keeps the
   control fields it got hoisted and ``SliderClass`` gets only ``GaugeClass``'s
   own six. The gadget fields and (for the slider) the control fields are
   added, exactly as ``patch_shapebtn_td_output.py`` does for its flattened
   ``ShapeButtonClass``.
2. **The base constructors.** cpp2rust emits the derived constructor bodies
   without the base initialiser calls; each is restored from the shipped
   source (``CONTROL.CPP:70-74``, ``GAUGE.CPP:63-75``, ``SLIDER.CPP:63-90``,
   ``SHAPEBTN.CPP:84-91``).
3. **The qualified base and virtual calls.** The normaliser flattens
   ``GaugeClass::Set_Maximum``, ``ControlClass::Draw_Me``, ``GaugeClass::Action``
   and friends to ``self.X(...)`` -- infinite recursion once flattened. Each is
   rebound to the class the shipped source names, and the three virtual calls
   the slider inherits (``Draw_Thumb`` from ``Draw_Me``, ``Thumb_Pixels`` and
   ``Set_Value`` from ``GaugeClass::Action``) are rebound to the slider's
   override, which is the dynamic dispatch the C++ side performs.
4. **Stable names for the ABI.** The translated record, cursor and page
   setters carry per-TU numeric suffixes; the crate wrapper must not depend on
   them, so stable aliases are appended.

Usage: patch_slider_td_output.py IN.rs OUT.rs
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

GAUGE_CTOR = (
    "        ControlClass::construct("
    "this as *mut GaugeClass as *mut ControlClass,\n"
    "            id, x, y, w, h, 7_u32, 1);\n"
)
SLIDER_CTOR = (
    "        GaugeClass::construct("
    "this as *mut SliderClass as *mut GaugeClass, id, x, y, w, h);\n"
)
CONTROL_CTOR = (
    "        GadgetClass::construct("
    "this as *mut ControlClass as *mut GadgetClass, x, y, w, h, flags, sticky);\n"
)
SHAPE_CTOR = (
    "        ControlClass::construct("
    "this as *mut ShapeButtonClass as *mut ControlClass,\n"
    "            id, x, y, 0, 0, 5_u32, 1);\n"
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
    raise SystemExit("patch_slider_td_output: unbalanced block %s" % header)


def rewrite_block(text: str, header: str, edits) -> str:
    start, end = block(text, header)
    body = text[start:end]
    for old, new, count in edits:
        found = body.count(old)
        if found != count:
            raise SystemExit(
                "patch_slider_td_output: `%s` expected %d, found %d"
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
    # Insert after the opening brace, keeping the shipped field order stable.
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
                "patch_slider_td_output: `%s::%s` is missing or duplicated"
                % (struct, name))
    return text[:start] + body + text[end:]


def assert_shape(text: str) -> None:
    for struct, count in (
            ("GadgetClass", 1), ("ControlClass", 1), ("GaugeClass", 1),
            ("SliderClass", 1), ("ShapeButtonClass", 1), ("MixFileClass", 1)):
        if text.count("pub struct %s {" % struct) != count:
            raise SystemExit(
                "patch_slider_td_output: `%s` is missing or duplicated" % struct)

    if text.count("= 6;") == 0 or "BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;" not in text:
        raise SystemExit(
            "patch_slider_td_output: `BOXSTYLE_GREEN_DOWN` is not the shipped 6")
    if "BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;" not in text:
        raise SystemExit(
            "patch_slider_td_output: `BOXSTYLE_GREEN_RAISED` is not the shipped 7")
    if "let color: i32 = 167;" not in text:
        raise SystemExit(
            "patch_slider_td_output: `CC_BRIGHT_GREEN` is not the shipped 167")

    for needle, count, why in (
            ("MixFileClass::Retrieve", 2, "the two shape lookups"),
            ("ShapeButtonClass::construct", 2, "the two shape-button peers"),
            (".Make_Peer(", 2, "the two peer assignments"),
            (".Add(_object)", 2, "the two gadget-list additions"),
            ("Draw_Box_8(", 7, "the six painted boxes plus the recorder"),
            ("GraphicViewPortClass::Fill_Rect(", 2, "the two colorize fills"),
            ("CNC_Slider_Gadget_Built_", 2, "the gadget-built recorder"),
            ("(*this).Set_Maximum(255)", 1, "the shipped gauge maximum"),
            ("(*this).Set_Value(0)", 1, "the shipped gauge value"),
            ("(*this).Set_Thumb_Size(1)", 1, "the shipped thumb size"),
            ("SliderClass::Recalc_Thumb(", 4, "the four thumb recalculations"),
            ("self.Thumb_Pixels()", 1, "the virtual thumb width"),
            ("self.Draw_Thumb()", 2, "the two virtual thumb draws"),
            ("+ ((*this).Width)) + (2)", 1, "the plus-button X"),
            ("(*this).X) - (6)", 1, "the minus-button X")):
        found = text.count(needle)
        if found != count:
            raise SystemExit(
                "patch_slider_td_output: %s changed (%d, expected %d)"
                % (why, found, count))


def append_stable_names(text: str) -> str:
    names = {}
    for suffix, pattern in (
            ("record_get", r"fn (CNC_Slider_Record_Get_\d+)\("),
            ("record_reset", r"fn (CNC_Slider_Record_Reset_\d+)\("),
            ("mouse_set", r"fn (CNC_Slider_Mouse_Set_\d+)\("),
            ("page_set", r"fn (CNC_Slider_Logic_Page_Set_\d+)\(")):
        found = re.findall(pattern, text)
        if len(found) != 1:
            raise SystemExit(
                "patch_slider_td_output: the `%s` helper is missing or duplicated"
                % suffix)
        names[suffix] = found[0]

    appendix = """
// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `sliderstub.cpp` fills, the cursor
// `Get_Mouse_X`/`Get_Mouse_Y` read, and the `LogicPage == &SeenBuff` test.
// ---------------------------------------------------------------------------

pub unsafe fn slider_record_get() -> *const CNC_Slider_Record {
    %s() as *const CNC_Slider_Record
}

pub unsafe fn slider_record_reset() {
    %s();
}

pub unsafe fn slider_mouse_set(x: i32, y: i32) {
    %s(x, y);
}

pub unsafe fn slider_logic_page_set(seen: bool) {
    %s(seen as i32);
}
""" % (names["record_get"], names["record_reset"],
       names["mouse_set"], names["page_set"])

    if "pub unsafe fn __cpp2rust_init_globals()" not in text:
        raise SystemExit(
            "patch_slider_td_output: the global initialiser is missing")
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
        text, "SliderClass", GADGET_FIELDS + CONTROL_FIELDS)
    text = add_missing_fields(
        text, "ShapeButtonClass", GADGET_FIELDS + CONTROL_FIELDS)
    for struct in ("GadgetClass", "ControlClass", "GaugeClass", "SliderClass",
                   "ShapeButtonClass"):
        text = make_fields_pub(text, struct)

    # 2. The base constructors, restored from the shipped initialiser lists.
    text = rewrite_block(text, "impl ControlClass {", [(
        "        (&raw mut (*this).ID).write(0_u32);",
        CONTROL_CTOR + "        (&raw mut (*this).ID).write(0_u32);", 1)])
    text = rewrite_block(text, "impl GaugeClass {", [(
        "        (&raw mut (*this).IsColorized).write(0_u32);",
        GAUGE_CTOR + "        (&raw mut (*this).IsColorized).write(0_u32);", 1)])
    text = rewrite_block(text, "impl SliderClass {", [(
        "        (&raw mut (*this).PlusGadget).write(std::ptr::null_mut());",
        SLIDER_CTOR
        + "        (&raw mut (*this).PlusGadget).write(std::ptr::null_mut());", 1)])
    text = re.sub(
        r"(?m)^(\s+)(\(unsafe \{ CNC_Slider_Gadget_Built_\d+\()",
        lambda m: SHAPE_CTOR + m.group(1) + m.group(2), text, count=1)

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
        ("(unsafe { self.Draw_Thumb() });",
         "(unsafe { SliderClass::Draw_Thumb(&mut *(self as *mut GaugeClass as *mut SliderClass)) });", 1),
        ("== (self as *mut GaugeClass)))",
         "== (self as *mut GaugeClass as *mut GadgetClass)))", 1),
        ("(unsafe { self.Sticky_Process(flags) });",
         "(unsafe { GadgetClass::Sticky_Process(&mut *(self as *mut GaugeClass as *mut GadgetClass), flags) });", 1),
        ("self.Thumb_Pixels()",
         "SliderClass::Thumb_Pixels(&mut *(self as *mut GaugeClass as *mut SliderClass))", 1),
        ("                self.Set_Value(_value)",
         "                SliderClass::Set_Value(&mut *(self as *mut GaugeClass as *mut SliderClass), _value)", 1),
        ("(unsafe { self.Action(0_u32, key) });",
         "(unsafe { ControlClass::Action(&mut *(self as *mut GaugeClass as *mut ControlClass), 0_u32, key) });", 1),
        ("return (unsafe { self.Action(flags, key) });",
         "return (unsafe { ControlClass::Action(&mut *(self as *mut GaugeClass as *mut ControlClass), flags, key) });", 1),
    ])
    text = rewrite_block(text, "impl SliderClass {", [
        ("let _gadget: *mut GadgetClass = &mut (*this);",
         "let _gadget: *mut GadgetClass = &mut (*this) as *mut SliderClass as *mut GadgetClass;", 2),
        ("let _object: *mut ControlClass = &mut (*this);",
         "let _object: *mut ControlClass = &mut (*this) as *mut SliderClass as *mut ControlClass;", 2),
        ("(*(*this).PlusGadget).Make_Peer(_gadget)",
         "ControlClass::Make_Peer(&mut *((*this).PlusGadget as *mut ShapeButtonClass as *mut ControlClass), _gadget)", 1),
        ("(*(*this).MinusGadget).Make_Peer(_gadget)",
         "ControlClass::Make_Peer(&mut *((*this).MinusGadget as *mut ShapeButtonClass as *mut ControlClass), _gadget)", 1),
        ("(*(*this).PlusGadget).Add(_object)",
         "GadgetClass::Add(&mut *((*this).PlusGadget as *mut ShapeButtonClass as *mut GadgetClass), _object)", 1),
        ("(*(*this).MinusGadget).Add(_object)",
         "GadgetClass::Add(&mut *((*this).MinusGadget as *mut ShapeButtonClass as *mut GadgetClass), _object)", 1),
        ("(unsafe { (*(*this).PlusGadget).Flag_To_Redraw() });",
         "(unsafe { GadgetClass::Flag_To_Redraw(&mut *((*this).PlusGadget as *mut ShapeButtonClass as *mut GadgetClass)) });", 1),
        ("(unsafe { (*(*this).MinusGadget).Flag_To_Redraw() });",
         "(unsafe { GadgetClass::Flag_To_Redraw(&mut *((*this).MinusGadget as *mut ShapeButtonClass as *mut GadgetClass)) });", 1),
        ("if ((whom) == (self.PlusGadget)) {",
         "if ((whom) == ((self.PlusGadget) as *mut ShapeButtonClass as *mut ControlClass)) {", 1),
        ("if ((whom) == (self.MinusGadget)) {",
         "if ((whom) == ((self.MinusGadget) as *mut ShapeButtonClass as *mut ControlClass)) {", 1),
        ("(unsafe { self.Flag_To_Redraw() });",
         "(unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut SliderClass as *mut GadgetClass)) });", 1),
        ("if ((unsafe { self.Set_Maximum(value) }) != 0)",
         "if ((unsafe { GaugeClass::Set_Maximum(&mut *(self as *mut SliderClass as *mut GaugeClass), value) }) != 0)", 1),
        ("if ((unsafe { self.Set_Value(value) }) != 0)",
         "if ((unsafe { GaugeClass::Set_Value(&mut *(self as *mut SliderClass as *mut GaugeClass), value) }) != 0)", 1),
        ("if ((unsafe { self.Draw_Me(forced) }) != 0)",
         "if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut SliderClass as *mut ControlClass), forced) }) != 0)", 1),
        ("return (unsafe { self.Draw_Me(forced) });",
         "return (unsafe { GaugeClass::Draw_Me(&mut *(self as *mut SliderClass as *mut GaugeClass), forced) });", 1),
        ("(unsafe { self.Action(0_u32, key) });",
         "(unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), 0_u32, key) });", 2),
        ("(unsafe { self.Action(flags, key) });",
         "(unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), flags, key) });", 2),
    ])

    # 4. The ABI surface: the slider's own methods.
    text = make_public(text, "SliderClass", (
        "construct", "Set_Thumb_Size", "Bump", "Step", "Peer_To_Peer",
        "Set_Maximum", "Set_Value", "Draw_Me", "Thumb_Pixels", "Action",
        "Draw_Thumb", "Recalc_Thumb"))

    # Post-state assertions.
    for needle, why in (
            ("GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,",
             "the control base constructor is missing"),
            ("ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,",
             "the gauge base constructor is missing"),
            ("GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,",
             "the slider base constructor is missing"),
            ("ControlClass::construct(this as *mut ShapeButtonClass as *mut ControlClass,",
             "the shape-button base constructor is missing"),
            ("SliderClass::Draw_Thumb(&mut *(self as *mut GaugeClass as *mut SliderClass))",
             "the virtual thumb draw is not rebound"),
            ("SliderClass::Thumb_Pixels(&mut *(self as *mut GaugeClass as *mut SliderClass))",
             "the virtual thumb width is not rebound"),
            ("SliderClass::Set_Value(&mut *(self as *mut GaugeClass as *mut SliderClass), _value)",
             "the virtual set-value is not rebound")):
        if needle not in text:
            raise SystemExit("patch_slider_td_output: " + why)

    for leftover in ("self.Draw_Me(forced)", "self.Set_Maximum(value)",
                     "self.Set_Value(value)", "self.Action(0_u32, key)",
                     "self.Action(flags, key)"):
        if leftover in text:
            raise SystemExit(
                "patch_slider_td_output: a recursive base call survived: %s"
                % leftover)

    text = append_stable_names(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_slider_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_slider_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
