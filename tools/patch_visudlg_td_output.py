#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``VisualControlsClass`` translation
needs.

``TIBERIANDAWN/VISUDLG.CPP`` is 264 own live lines whose two definitions are
``VisualControlsClass::Init`` and ``VisualControlsClass::Process``. The dialog
class carries the resolved geometry; the work is the eight-gadget list and the
four sliders it builds inside ``Process``. ``visudlgstub.h`` supplies the
closure: ``GadgetClass`` (with ``LinkClass`` flattened into it),
``ControlClass``, ``ToggleClass``, ``TextButtonClass``, ``GaugeClass`` and
``SliderClass``, with the shipped constructor and list/draw/slider bodies,
plus the shipped ``OptionsClass`` members, the fixed-point helpers and the
scripted key/loop sources.

cpp2rust does not emit the base/derived markers that
``normalize_cpp2rust.py`` hoists fields from, so this post-pass performs the
same flatten at the Rust level for the five derived gadget classes, then
restores the base initialisers the translation cannot see:

1. **The flattened prefixes.** ``ControlClass`` gets the whole
   ``GadgetClass`` prefix; ``ToggleClass`` gets ``ControlClass``'s;
   ``TextButtonClass`` gets ``ToggleClass``'s; ``GaugeClass`` gets
   ``ControlClass``'s; and ``SliderClass`` gets ``GaugeClass``'s. Field order
   is the shipped base-then-owned order.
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
4. **The closure.** The window layer, the options store, the game type, the
   surface monitor, the scripted key/loop source, the text lookup and the
   recorders are routed onto the crate; every shipped argument expression
   stays verbatim.

The shipped values are asserted before any rewrite: the dialog enum
(``BUTTON_BRIGHTNESS`` 1 ... ``BUTTON_OPTIONS`` 6, ``OPTION_WIDTH`` 216,
``OPTION_HEIGHT`` 122, ``OPTION_X`` 52, ``OPTION_Y`` 39, ``TEXT_X`` 80,
``TEXT_Y`` 69, ``SLIDER_X`` 157, ``SLIDER_Y`` 69, ``SLIDER_WIDTH`` 70,
``SLIDER_HEIGHT`` 5, ``SLIDER_Y_SPACING`` 11, ``BUTTON_X`` 115,
``BUTTON_Y`` 141), the kind/colour arguments (``59``/``214``/``3``/``16384``/
``8192``), and the switch keys 4109 (``KN_RETURN``), 4123 (``KN_ESC``), 4133
(``KN_LEFT``), 4134 (``KN_UP``), 4135 (``KN_RIGHT``), 4136 (``KN_DOWN``), and
32768 (``KN_BUTTON``).

Usage: patch_visudlg_td_output.py IN.rs OUT.rs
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

# Recorder routing. The names cpp2rust emits carry a numeric suffix, so each
# pattern consumes it.
ROUTING = (
    ("CNC_Record_Input", "crate::rec_input"),
    ("CNC_Record_AddTail", "crate::rec_add_tail"),
    ("CNC_Record_DrawAll", "crate::rec_draw_all"),
    ("CNC_Record_DrawVisit", "crate::rec_draw_visit"),
    ("CNC_Record_Option", "crate::rec_option"),
    ("CNC_Record_SliderCreate", "crate::rec_slider_create"),
    ("CNC_Record_SliderShape", "crate::rec_slider_shape"),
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
    ("Call_Back", "crate::rec_call_back"),
    ("Main_Loop", "crate::main_loop"),
    ("Set_Palette", "crate::rec_set_palette"),
)

# The globals the generated module references by lowered static name. The
# accessors live in the crate root; the surrounding `&`/`&mut`/`&raw` shapes
# keep their meaning because the wrappers below are place expressions.
GLOBALS = (
    ("SeenBuff_0", "(*crate::seen_buff())"),
    ("AllSurfaces_1", "(*crate::all_surfaces())"),
    ("GameToPlay_2", "(*crate::game_to_play())"),
    ("OriginalPalette_3", "(*crate::original_palette())"),
    ("InGamePalette_4", "(*crate::in_game_palette())"),
    ("InMainLoop_5", "(*crate::in_main_loop())"),
    ("Options_11", "(*crate::options())"),
    ("FontHeight_12", "crate::FONT_HEIGHT"),
    ("FontYSpacing_13", "crate::FONT_Y_SPACING"),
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

# The variadic renderer's translated call carries an empty varargs box; the
# wrapper appended below drops it and hands the six shipped arguments to the
# recorder.
FANCY_TEXT_WRAPPER = '''
/// `FUNCTION.H:449`'s renderer, routed onto the recorder. The shipped `fore`
/// is the colour index, an `unsigned`, not a scheme pointer. The call has no
/// varargs at this site; the translation passes an empty array.
pub unsafe fn Fancy_Text_Print_38(
    text: i32,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    _varargs: Box<[c_char; 0]>,
) {
    crate::rec_fancy_text(text, x as i32, y as i32, fore as i32, back as i32, flag as i32);
}
'''


def replace_all(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count == 0:
        raise SystemExit("patch_visudlg_td_output: %s is missing" % what)
    return text.replace(old, new)


def require(text: str, needle: str, what: str) -> None:
    if needle not in text:
        raise SystemExit(
            "patch_visudlg_td_output: the shipped value %r is missing" % what)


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
                "patch_visudlg_td_output: the shipped value %r is missing"
                % ("%s_%s = %d" % (enum, name, value)))

    for needle in (
        "(((6) | (16)) as u16)",
        "59,",
        "214,",
        "3_u32",
        "8192",
        "16384",
        "(64_u32)",
    ):
        require(text, needle, needle)

    for opcode, value in ((4, "Set_Brightness"), (5, "Set_Color"),
                          (6, "Set_Contrast"), (7, "Set_Tint")):
        require(text, "%s(" % value, value)
        require(text, "CNC_Record_Option_10(%d," % opcode,
                "the %s recorder" % value)

    for key in (4109, 4123, 4133, 4134, 4135, 4136):
        require(text, "%d" % key, "the key %d" % key)
    require(text, "| (32768)", "the button key")


def flatten_structs(text: str) -> str:
    for name, fields in STRUCT_FIELDS:
        pattern = re.compile(r"pub struct %s \{\n.*?\n\}" % name, re.S)
        matches = pattern.findall(text)
        if len(matches) != 1:
            raise SystemExit(
                "patch_visudlg_td_output: expected one %s struct, found %d"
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


def cast_base_calls(text: str) -> str:
    text = replace_all(
        text,
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this as *mut GadgetClass)",
        "the base Flag_To_Redraw calls")
    text = replace_all(
        text,
        "GaugeClass::Set_Value(this, value)",
        "GaugeClass::Set_Value(this as *mut SliderClass as *mut GaugeClass, "
        "value)",
        "the SliderClass base Set_Value call")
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
            "patch_visudlg_td_output: expected 12 Get_Value calls, found %d"
            % len(names))
    text = get_value.sub(
        r"GaugeClass::Get_Value(&raw const \1 as *const GaugeClass)", text)

    for method in ("Turn_Off", "Turn_On"):
        pattern = re.compile(
            r"ToggleClass\s*::\s*%s\s*\(\s*&raw mut "
            r"\(\*buttons\[\(curbutton\) as usize\]\)\s*,?\s*\)" % method)
        found = pattern.findall(text)
        if len(found) != 4:
            raise SystemExit(
                "patch_visudlg_td_output: expected 4 %s button calls, found %d"
                % (method, len(found)))
        text = pattern.sub(
            "ToggleClass::%s(&raw mut (*buttons[(curbutton) as usize]) "
            "as *mut TextButtonClass as *mut ToggleClass)" % method, text)

    flag = re.compile(
        r"GadgetClass::Flag_To_Redraw\(\s*"
        r"&raw mut \(\*buttons\[\(curbutton\) as usize\]\),?\s*\)")
    found = flag.findall(text)
    if len(found) != 8:
        raise SystemExit(
            "patch_visudlg_td_output: expected 8 button Flag_To_Redraw calls, "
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
                "patch_visudlg_td_output: the global %s is missing" % name)
        text = re.sub(pattern, lambda _m: replacement, text)
    return text


def fix_constructor_name(text: str) -> str:
    old = "GadgetClass::construct_2(&raw mut dialog,"
    if text.count(old) != 1:
        raise SystemExit(
            "patch_visudlg_td_output: the dialog constructor is missing")
    return text.replace(old, "GadgetClass::construct_1(&raw mut dialog,")


def route_routing(text: str) -> str:
    for name, replacement in ROUTING:
        pattern = re.compile(r"\b%s_\d+\b" % re.escape(name))
        if not pattern.search(text):
            raise SystemExit(
                "patch_visudlg_td_output: the closure call %s is missing" % name)
        text = pattern.sub(replacement, text)
    if "Fancy_Text_Print_38" not in text:
        raise SystemExit(
            "patch_visudlg_td_output: the Fancy_Text_Print call is missing")
    return text


def append_fancy_text(text: str) -> str:
    return text + FANCY_TEXT_WRAPPER


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_visudlg_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    assert_shipped(text)
    text = flatten_structs(text)
    text = insert_base_constructors(text)
    text = cast_base_calls(text)
    text = cast_process_calls(text)
    text = route_globals(text)
    text = fix_constructor_name(text)
    text = route_routing(text)
    text = append_fancy_text(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_visudlg_td_output: patched %s" % sys.argv[2])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
