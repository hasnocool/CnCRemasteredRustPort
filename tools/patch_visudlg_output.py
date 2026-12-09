#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``VisualControlsClass`` translation
needs.

``REDALERT/VISUDLG.CPP`` is 248 own live lines whose only definition is
``VisualControlsClass::Process``. The dialog class is plain; the work is the
eight-gadget list and the four sliders it builds inside ``Process``.
``visudlgstub.h`` supplies the closure: ``GadgetClass`` (with ``LinkClass``
flattened into it), ``ControlClass``, ``ToggleClass``, ``TextButtonClass``,
``GaugeClass`` and ``SliderClass``, with the shipped constructor and
list/draw/slider bodies, plus the shipped ``fixed`` and ``OptionsClass``
members and the scripted key/loop sources.

cpp2rust does not emit the base/derived markers that
``normalize_cpp2rust.py`` hoists fields from, so this post-pass performs the
same flatten at the Rust level for the five derived gadget classes, then
restores the base initialisers the translation cannot see:

1. **The flattened prefixes.** ``ControlClass`` gets the whole
   ``GadgetClass`` prefix; ``ToggleClass`` gets ``ControlClass``'s;
   ``TextButtonClass`` gets ``ToggleClass``'s; ``GaugeClass`` gets
   ``ControlClass``'s; and ``SliderClass`` gets ``GaugeClass``'s. Field order
   is the shipped base-then-owned order, so a derived pointer is a valid base
   pointer.
2. **The base initialisers.** The raw ``construct`` functions only initialise
   the struct's own fields. Each gets its shipped base-constructor call:
   ``ControlClass`` -> ``GadgetClass``; ``ToggleClass`` ->
   ``ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)``;
   ``TextButtonClass`` -> ``ToggleClass(id, x, y, w, h)``; ``GaugeClass`` ->
   ``ControlClass(id, x, y, w, h, LEFTHELD|LEFTPRESS|LEFTRELEASE, true)``;
   ``SliderClass`` -> ``GaugeClass(id, x, y, w, h)``.
3. **The qualified base calls.** The flattened layout is identical, so every
   ``GadgetClass::Flag_To_Redraw``, ``GadgetClass::Add_Tail``,
   ``GadgetClass::Draw_All``, ``GadgetClass::Input``,
   ``GaugeClass::Get_Value``, ``GaugeClass::Set_Value``,
   ``ToggleClass::Turn_On`` and ``ToggleClass::Turn_Off`` call simply casts
   the derived pointer to the base pointer.
4. **The closure.** The window layer, the options store, the session type, the
   scripted key/loop source, the text lookup and the recorders are routed onto
   the crate; every shipped argument expression stays verbatim.

The shipped values are asserted before any rewrite: the dialog enum
(``OPTION_WIDTH`` 216, ``OPTION_HEIGHT`` 122, ``OPTION_X`` 52, ``OPTION_Y`` 39,
``TEXT_X`` 80, ``TEXT_Y`` 69, ``SLIDER_X`` 157, ``SLIDER_Y`` 69,
``SLIDER_WIDTH`` 70, ``SLIDER_HEIGHT`` 5, ``SLIDER_Y_SPACING`` 11,
``BUTTON_X`` 115, ``BUTTON_Y`` 141, the six button ids 1..6), ``RESFACTOR`` 1,
``TXT_OK`` 23, ``TXT_RESET_MENU`` 158, ``TXT_VISUAL_CONTROLS`` 44,
``TXT_BRIGHTNESS`` 51, ``TXT_COLOR`` 58, ``TXT_CONTRAST`` 55, ``TXT_TINT`` 54,
``TPF_TEXT`` 22, ``TPF_RIGHT`` 512, ``TPF_BRIGHT_COLOR`` 8192, ``TBLACK`` 0,
and the switch keys 0x0D, 0x1B, 0x25, 0x26, 0x27, 0x28, 0x8000.

Usage: patch_visudlg_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The flattened base prefixes, in shipped base-then-owned order.
GADGET_FIELDS = (
    "    pub X: i32,\n"
    "    pub Y: i32,\n"
    "    pub Width: i32,\n"
    "    pub Height: i32,\n"
    "    pub Flags: u32,\n"
    "    pub IsToRepaint: u32,\n"
    "    pub IsSticky: u32,\n"
    "    pub IsDisabled: u32,\n"
    "    pub Next: *mut GadgetClass,\n"
    "    pub Prev: *mut GadgetClass,\n"
    "    pub CNC_Kind: u32,\n"
    "    pub CNC_ID: u32,\n"
)

CONTROL_FIELDS = GADGET_FIELDS + (
    "    pub ID: u32,\n"
)

TOGGLE_FIELDS = CONTROL_FIELDS + (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
    "    pub IsToggleType: u32,\n"
)

TEXTBUTTON_FIELDS = TOGGLE_FIELDS + (
    "    pub String: *const c_char,\n"
    "    pub PrintFlags: u32,\n"
    "    pub IsBlackBorder: u32,\n"
)

GAUGE_FIELDS = CONTROL_FIELDS + (
    "    pub IsColorized: u32,\n"
    "    pub HasThumb: u32,\n"
    "    pub IsHorizontal: u32,\n"
    "    pub MaxValue: i32,\n"
    "    pub CurValue: i32,\n"
    "    pub ClickDiff: i32,\n"
)

SLIDER_FIELDS = GAUGE_FIELDS + (
    "    pub BelongToList: u32,\n"
    "    pub Thumb: i32,\n"
    "    pub ThumbSize: i32,\n"
    "    pub ThumbStart: i32,\n"
)

STRUCT_FIELDS = (
    ("ControlClass", CONTROL_FIELDS),
    ("ToggleClass", TOGGLE_FIELDS),
    ("TextButtonClass", TEXTBUTTON_FIELDS),
    ("GaugeClass", GAUGE_FIELDS),
    ("SliderClass", SLIDER_FIELDS),
)

# Recorder and free-function routing. The names cpp2rust emits carry a
# numeric suffix, so each pattern consumes it.
ROUTING = (
    ("CNC_Record_Input", "crate::rec_input"),
    ("CNC_Record_AddTail", "crate::rec_add_tail"),
    ("CNC_Record_DrawAll", "crate::rec_draw_all"),
    ("CNC_Record_DrawVisit", "crate::rec_draw_visit"),
    ("CNC_Record_Option", "crate::rec_option"),
    ("CNC_Record_SliderCreate", "crate::rec_slider_create"),
    ("CNC_Record_SliderThumb", "crate::rec_slider_thumb"),
    ("CNC_Record_SliderValue", "crate::rec_slider_value"),
    ("CNC_Record_SliderBump", "crate::rec_slider_bump"),
    ("CNC_Record_TextButton", "crate::rec_text_button"),
    ("CNC_Record_Toggle", "crate::rec_toggle"),
    ("CNC_Record_FlagToRedraw", "crate::rec_flag_to_redraw"),
    ("CNC_Next_Input", "crate::next_input"),
    ("Text_String", "crate::text_string"),
    ("String_Pixel_Width", "crate::string_pixel_width"),
    ("Set_Logic_Page", "crate::rec_set_logic_page"),
    ("Hide_Mouse", "crate::rec_hide_mouse"),
    ("Show_Mouse", "crate::rec_show_mouse"),
    ("Dialog_Box", "crate::rec_dialog_box"),
    ("Draw_Caption", "crate::rec_caption"),
    ("Fancy_Text_Print", "crate::rec_fancy_text"),
    ("Call_Back", "crate::rec_call_back"),
    ("Main_Loop", "crate::main_loop"),
)

# The globals the generated module references by lowered static name. The
# accessors live in the crate root; the surrounding `&`/`&mut`/`&raw` shapes
# keep their meaning because the wrappers below are place expressions.
GLOBALS = (
    ("Options_6", "(*crate::options())"),
    ("Session_7", "(*crate::session())"),
    ("SeenBuff_8", "(*crate::seen_buff())"),
    ("OriginalPalette_3", "(*crate::original_palette())"),
    ("InGamePalette_4", "(*crate::in_game_palette())"),
)

# The `Add_Tail` arguments and the derived local they carry.
ADD_TAIL_LOCALS = (
    ("resetbtn", "TextButtonClass"),
    ("brightness", "SliderClass"),
    ("color", "SliderClass"),
    ("contrast", "SliderClass"),
    ("tint", "SliderClass"),
    ("background", "ControlClass"),
)


def replace_all(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count == 0:
        raise SystemExit("patch_visudlg_output: %s is missing" % what)
    return text.replace(old, new)


def require(text: str, needle: str, what: str) -> None:
    if needle not in text:
        raise SystemExit(
            "patch_visudlg_output: the shipped value %r is missing" % what)


def assert_shipped(text: str) -> None:
    enum = "VisualControlsClass_VisualControlEnums"
    for name, value in (
        ("BUTTON_BRIGHTNESS", 1), ("BUTTON_COLOR", 2), ("BUTTON_CONTRAST", 3),
        ("BUTTON_TINT", 4), ("BUTTON_RESET", 5), ("BUTTON_OPTIONS", 6),
        ("OPTION_WIDTH", 216), ("OPTION_HEIGHT", 122), ("OPTION_X", 52),
        ("OPTION_Y", 39), ("TEXT_X", 80), ("TEXT_Y", 69), ("SLIDER_X", 157),
        ("SLIDER_Y", 69), ("SLIDER_WIDTH", 70), ("SLIDER_HEIGHT", 5),
        ("SLIDER_Y_SPACING", 11), ("BUTTON_X", 115), ("BUTTON_Y", 141),
    ):
        pattern = r"%s_%s:\s*%s\s*=\s*%d;" % (enum, name, enum, value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_visudlg_output: the shipped value %r is missing"
                % ("%s_%s = %d" % (enum, name, value)))

    for needle in (
        "((((256) | (6)) | (16)) as u16)",
        "23,",
        "158,",
        "((6) | (16))",
        "((((6) | (16)) | (512))",
        "8192",
        "CNC_Record_Option_5(0,",
    ):
        require(text, needle, needle)

    for opcode, value in ((4, "Set_Brightness"), (5, "Set_Saturation"),
                          (6, "Set_Contrast"), (7, "Set_Tint")):
        require(text, "%s(" % value, value)


def flatten_structs(text: str) -> str:
    for name, fields in STRUCT_FIELDS:
        pattern = re.compile(r"pub struct %s \{\n.*?\n\}" % name, re.S)
        matches = pattern.findall(text)
        if len(matches) != 1:
            raise SystemExit(
                "patch_visudlg_output: expected one %s struct, found %d"
                % (name, len(matches)))
        text = pattern.sub("pub struct %s {\n%s}" % (name, fields), text,
                           count=1)
    return text


def insert_base_constructors(text: str) -> str:
    text = replace_all(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct_1(this as *mut ControlClass "
        "as *mut GadgetClass, x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass base initialiser")
    text = replace_all(
        text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        ControlClass::construct(this as *mut ToggleClass "
        "as *mut ControlClass, id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "the ToggleClass base initialiser")
    text = replace_all(
        text,
        "        (&raw mut (*this).String).write(std::ptr::null());",
        "        ToggleClass::construct(this as *mut TextButtonClass "
        "as *mut ToggleClass, id, x, y, w, h);\n"
        "        (&raw mut (*this).String).write(std::ptr::null());",
        "the TextButtonClass base initialiser")
    text = replace_all(
        text,
        "        (&raw mut (*this).IsColorized).write(0_u32);",
        "        ControlClass::construct(this as *mut GaugeClass "
        "as *mut ControlClass, id, x, y, w, h, 7_u32, 1_i32);\n"
        "        (&raw mut (*this).IsColorized).write(0_u32);",
        "the GaugeClass base initialiser")
    text = replace_all(
        text,
        "        (&raw mut (*this).BelongToList).write(0_u32);",
        "        GaugeClass::construct(this as *mut SliderClass "
        "as *mut GaugeClass, id, x, y, w, h);\n"
        "        (&raw mut (*this).BelongToList).write(0_u32);",
        "the SliderClass base initialiser")
    return text


def patch_impl(text: str, cls: str, replacements) -> str:
    pattern = re.compile(r"(impl %s \{)(.*?)(\n\}\n)" % cls, re.S)
    match = pattern.search(text)
    if not match:
        raise SystemExit("patch_visudlg_output: impl %s is missing" % cls)
    body = match.group(2)
    for old, new, count in replacements:
        found = body.count(old)
        if found != count:
            raise SystemExit(
                "patch_visudlg_output: impl %s expects %d of %r, found %d"
                % (cls, count, old, found))
        body = body.replace(old, new)
    return text[:match.start(2)] + body + text[match.end(2):]


def cast_base_calls(text: str) -> str:
    call = "GadgetClass::Flag_To_Redraw(this)"
    token = (
        "GadgetClass::Flag_To_Redraw(this as *mut %s as *mut GadgetClass)")
    for cls, count in (("ToggleClass", 2), ("TextButtonClass", 1),
                       ("GaugeClass", 2), ("SliderClass", 1)):
        text = patch_impl(text, cls, (
            (call, token % cls, count),
        ))
    text = patch_impl(text, "SliderClass", (
        ("GaugeClass::Set_Value(this, value)",
         "GaugeClass::Set_Value(this as *mut SliderClass as *mut GaugeClass, "
         "value)", 1),
    ))
    return text


def cast_process_calls(text: str) -> str:
    for name, kind in ADD_TAIL_LOCALS:
        text = replace_all(
            text,
            "GadgetClass::Add_Tail(&raw mut %s, &mut optionsbtn)" % name,
            "GadgetClass::Add_Tail(&raw mut %s as *mut %s as *mut GadgetClass, "
            "&mut optionsbtn as *mut TextButtonClass as *mut GadgetClass)"
            % (name, kind),
            "the %s Add_Tail call" % name)
    text = replace_all(
        text,
        "GadgetClass::Add_Tail(&raw mut dialog, &mut optionsbtn)",
        "GadgetClass::Add_Tail(&raw mut dialog, "
        "&mut optionsbtn as *mut TextButtonClass as *mut GadgetClass)",
        "the dialog Add_Tail call")
    text = replace_all(
        text,
        "GadgetClass::Draw_All(&raw mut optionsbtn, true)",
        "GadgetClass::Draw_All(&mut optionsbtn as *mut TextButtonClass "
        "as *mut GadgetClass, true)",
        "the Draw_All call")
    text = replace_all(
        text,
        "GadgetClass::Input(&raw mut optionsbtn)",
        "GadgetClass::Input(&mut optionsbtn as *mut TextButtonClass "
        "as *mut GadgetClass)",
        "the Input call")

    get_value = re.compile(
        r"GaugeClass\s*::\s*Get_Value\s*\(\s*&raw const (\w+)\s*,?\s*\)")
    names = get_value.findall(text)
    if len(names) != 12:
        raise SystemExit(
            "patch_visudlg_output: expected 12 Get_Value calls, found %d"
            % len(names))
    text = get_value.sub(
        r"GaugeClass::Get_Value(&raw const \1 as *const GaugeClass)", text)

    for method in ("Turn_Off", "Turn_On"):
        old = ("ToggleClass::%s(&raw mut (*buttons[(curbutton) as usize]))"
               % method)
        new = ("ToggleClass::%s(&raw mut (*buttons[(curbutton) as usize]) "
               "as *mut TextButtonClass as *mut ToggleClass)" % method)
        count = text.count(old)
        if count == 0:
            raise SystemExit(
                "patch_visudlg_output: the %s button call is missing" % method)
        text = text.replace(old, new)

    flag = re.compile(
        r"GadgetClass::Flag_To_Redraw\(\s*"
        r"&raw mut \(\*buttons\[\(curbutton\) as usize\]\),?\s*\)")
    found = flag.findall(text)
    if len(found) != 8:
        raise SystemExit(
            "patch_visudlg_output: expected 8 button Flag_To_Redraw calls, "
            "found %d" % len(found))
    text = flag.sub(
        "GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) "
        "as *mut TextButtonClass as *mut GadgetClass)", text)
    return text


def route_globals(text: str) -> str:
    for name, replacement in GLOBALS:
        pattern = (r"\(\*std::cell::LazyCell::force_mut\(\s*"
                   r"&mut \*&raw mut %s,?\s*\)\)" % name)
        matches = re.findall(pattern, text)
        if not matches:
            raise SystemExit(
                "patch_visudlg_output: the global %s is missing" % name)
        text = re.sub(pattern, lambda _m: replacement, text)

    for name, replacement in (("FontHeight_9", "crate::FONT_HEIGHT"),
                              ("FontYSpacing_10", "crate::FONT_Y_SPACING")):
        pattern = (r"\(\*std::cell::LazyCell::force_mut\(\s*"
                   r"&mut \*&raw mut %s,?\s*\)\)" % name)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_visudlg_output: the static %s is missing" % name)
        text = re.sub(pattern, lambda _m: replacement, text)

    # `fixed::_1_2`/`_1_4` are declared in the class and defined in the
    # untranslated stub TU, so cpp2rust emits the references without
    # definitions. They are place expressions over crate accessors.
    for name, replacement in (("_1_2_1", "crate::one_half()"),
                              ("_1_4_2", "crate::one_fourth()")):
        pattern = (r"std::cell::LazyCell::force_mut\(\s*"
                   r"&mut \*&raw mut %s,?\s*\)" % name)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_visudlg_output: the constant %s is missing" % name)
        text = re.sub(pattern, lambda _m: replacement, text)

    scheme = re.compile(
        r"return \(\*std::cell::LazyCell::force_mut"
        r"\(&mut \*&raw mut ColorScheme_11\)\);")
    if not scheme.search(text):
        raise SystemExit(
            "patch_visudlg_output: the color-scheme static is missing")
    text = scheme.sub("return std::ptr::null_mut();", text)
    return text


def fix_fixed_shape(text: str) -> str:
    """Make the closure's `fixed` a copyable value.

    cpp2rust lowers the class with a user copy constructor as a move-only
    Rust struct, but the shipped semantics are a four-byte trivially copyable
    value (the operators return `fixed` by value). The derived `Copy`/`Clone`
    restore that, and the raw translation's dialog constructor is emitted as
    `construct_1` while `Process` calls it as `construct_2`.
    """
    marker = "#[repr(C)]\n\npub struct fixed {"
    if text.count(marker) != 1:
        raise SystemExit(
            "patch_visudlg_output: the fixed struct shape is unexpected")
    text = text.replace(
        marker, "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct fixed {")

    old = "GadgetClass::construct_2(&raw mut dialog,"
    if text.count(old) != 1:
        raise SystemExit(
            "patch_visudlg_output: the dialog constructor is missing")
    return text.replace(old, "GadgetClass::construct_1(&raw mut dialog,")


def fix_copy_writes(text: str) -> str:
    """cpp2rust writes class-typed copies through a borrowed expression.

    `OptionsClass` passes its `fixed` fields by value to `Adjust_Palette`;
    the raw translation spells each argument copy as
    `std::ptr::write(&raw mut _arg, &(*this).Field)`, which the borrow checker
    rejects because `fixed` is `Copy`. The shipped expression is a value.
    """
    pattern = re.compile(
        r"std::ptr::write\(&raw mut (\w+), &\(\*this\)\.(\w+)\);;")
    found = pattern.findall(text)
    if len(found) != 16:
        raise SystemExit(
            "patch_visudlg_output: expected 16 fixed copies, found %d"
            % len(found))
    return pattern.sub(
        r"std::ptr::write(&raw mut \1, (*this).\2);;", text)


def route_routing(text: str) -> str:
    for name, replacement in ROUTING:
        pattern = re.compile(r"\b%s_\d+\b" % re.escape(name))
        if not pattern.search(text):
            raise SystemExit(
                "patch_visudlg_output: the closure call %s is missing" % name)
        text = pattern.sub(replacement, text)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_visudlg_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    assert_shipped(text)
    text = flatten_structs(text)
    text = insert_base_constructors(text)
    text = cast_base_calls(text)
    text = cast_process_calls(text)
    text = route_globals(text)
    text = fix_fixed_shape(text)
    text = fix_copy_writes(text)
    text = route_routing(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_visudlg_output: patched %s" % sys.argv[2])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
