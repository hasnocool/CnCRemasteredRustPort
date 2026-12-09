#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert game-controls translation
needs.

``REDALERT/GAMEDLG.CPP`` is the dialog's arithmetic: the fixed 232x141
window at ``RESFACTOR`` 1, the two sliders and three text buttons, the
``Map.Flag_To_Redraw``/``Map.Render`` redraw pass, the scheme-coloured labels,
the input switch, the ``Session.Type`` save rule and the visual/sound
launches -- 238 own live lines. The gadget/base classes and the inline shipped
bodies come from ``gamedlgstub.h``; the recorders are ``gamedlgstub.cpp``.

cpp2rust translates the inline closure bodies too, so this post-pass only:

1. asserts the shipped Red Alert values before any rewrite: the dialog
   geometry at ``RESFACTOR`` 1, the button ids 100..=105, the text ids, the
   ``TPF_BUTTON``/``TPF_TEXT`` styles, ``GAME_NORMAL`` 0 / ``GAME_SKIRMISH`` 5,
   the key codes, and the call counts;
2. consumes the lowered extern globals (``SeenBuff``, ``Options``,
   ``OutList``, ``Session``, ``Map``, ``FontHeight``, ``FontYSpacing``,
   ``SoundType``) onto the crate statics;
3. routes the stub-defined extern calls (the ``CNC_Record_*`` observers, the
   window layer, the text printer/lookup/metric, the colour scheme, the
   ``Map`` members and ``WWMessageBox::Process``) onto the crate's recorders.

Usage: patch_gamedlg_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

RECORDER_NAMES = {
    "Save_Settings": "save_settings",
    "Event": "event",
    "Visual": "visual",
    "Sound": "sound",
    "MessageBox": "message_box",
    "AddTail": "add_tail",
    "DrawAll": "draw_all",
    "DrawVisit": "draw_visit",
    "Input": "input",
    "Toggle": "toggle",
    "Slider": "slider",
}


def replace_all(text, pattern, replacement, what, expected):
    new, count = re.subn(pattern, replacement, text)
    if count != expected:
        raise SystemExit(
            "patch_gamedlg_output: %s routed %d times, expected %d"
            % (what, count, expected))
    return new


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
    "    pub Peer: *mut GadgetClass,\n"
)

TOGGLE_FIELDS = CONTROL_FIELDS + (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
    "    pub IsToggleType: u32,\n"
)

TEXTBUTTON_FIELDS = TOGGLE_FIELDS + (
    "    pub IsBlackBorder: u32,\n"
    "    pub String: *const c_char,\n"
    "    pub PrintFlags: u16,\n"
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
    "    pub Thumb: i32,\n"
    "    pub ThumbSize: i32,\n"
    "    pub ThumbStart: i32,\n"
    "    pub BelongToList: u32,\n"
)

LEFTPRESS = 1
LEFTHELD = 2
LEFTRELEASE = 4
TOGGLE_FLAGS = LEFTPRESS | LEFTRELEASE
GAUGE_FLAGS = LEFTHELD | LEFTPRESS | LEFTRELEASE


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_gamedlg_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_gamedlg_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"anon_6_MAX_SPEED_SETTING: anon_6 = 7;",
        r"anon_6_MAX_SCROLL_SETTING: anon_6 = 7;",
        r"anon_27_BUTTON_SPEED: anon_27 = 100;",
        r"anon_27_BUTTON_SCROLLRATE: anon_27 = 101;",
        r"anon_27_BUTTON_VISUAL: anon_27 = 102;",
        r"anon_27_BUTTON_SOUND: anon_27 = 103;",
        r"anon_27_BUTTON_OK: anon_27 = 104;",
        r"anon_27_BUTTON_COUNT: anon_27 = 105;",
        r"EventClass_EventType_GAMESPEED: EventClass_EventType = 9;",
        r"232", r"141",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_gamedlg_output: the shipped value %r is missing"
                % pattern)

    call_shape = (
        ("speed dialog width", re.compile(r"let mut d_dialog_w: i32 = \(\(232\) \* \(factor\)\)")),
        ("dialog height", re.compile(r"let mut d_dialog_h: i32 = \(\(141\) \* \(factor\)\)")),
        ("speed text id", re.compile(r"\b77,")),
        ("scroll rate text id", re.compile(r"\b78,")),
        ("visual text id", re.compile(r"\b62,")),
        ("sound text id", re.compile(r"\b60,")),
        ("options menu text id", re.compile(r"\b182,")),
        ("caption text id", re.compile(r"Draw_Caption_33\(\s*59,")),
        ("escape key", re.compile(r"__v == \(4123\)")),
        ("return key", re.compile(r"__v == \(4109\)")),
        ("left key", re.compile(r"__v == \(4133\)")),
        ("right key", re.compile(r"__v == \(4135\)")),
        ("up key", re.compile(r"__v == \(4134\)")),
        ("down key", re.compile(r"__v == \(4136\)")),
        ("button bit", re.compile(r"\| \(32768\)")),
        ("green fore", re.compile(r"\b3_u32,\s*\n\s*0_u32,")),
        ("surface restore", re.compile(r"AllSurfaces_5")),
        ("display width", re.compile(r"GraphicViewPortClass::Get_Width")),
        ("display height", re.compile(r"GraphicViewPortClass::Get_Height")),
        ("game speed event", re.compile(r"EventClass_EventType_GAMESPEED")),
        ("no sound card message", re.compile(r"Text_String_25\(690\)")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_gamedlg_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 4:
        raise SystemExit(
            "patch_gamedlg_output: expected exactly four Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_gamedlg_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_gamedlg_output: expected exactly one Input call")


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "GaugeClass", GAUGE_FIELDS)
    text = replace_struct(text, "SliderClass", SLIDER_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    # `ControlClass::construct` -> `GadgetClass(x,y,w,h,flags,sticky)`.
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass field initialisers")

    # `ToggleClass::construct` -> `ControlClass(id,x,y,w,h,
    # LEFTPRESS|LEFTRELEASE, true)` (`TOGGLE.CPP:62-67`).
    text = replace_once(
        text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,\n"
        "            id, x, y, w, h, %d_u32, 1_i32);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));" % TOGGLE_FLAGS,
        "the ToggleClass field initialisers")

    # `TextButtonClass::construct` -> `ToggleClass(id,x,y,w,h)`
    # (`TEXTBTN.CPP:140-158`).
    text = replace_once(
        text,
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass field initialisers")

    # `GaugeClass::construct` -> `ControlClass(id,x,y,w,h,
    # LEFTHELD|LEFTPRESS|LEFTRELEASE, true)` (`GAUGE.CPP:59-64`).
    text = replace_once(
        text,
        "        (&raw mut (*this).IsColorized).write(0_u32);",
        "        ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,\n"
        "            id, x, y, w, h, %d_u32, 1_i32);\n"
        "        (&raw mut (*this).IsColorized).write(0_u32);" % GAUGE_FLAGS,
        "the GaugeClass field initialisers")

    # `SliderClass::construct` -> `GaugeClass(id,x,y,w,h)` (`SLIDER.CPP:62-64`).
    text = replace_once(
        text,
        "        (&raw mut (*this).Thumb).write(0_i32);",
        "        GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).Thumb).write(0_i32);",
        "the SliderClass field initialisers")
    return text


def flatten_calls(text: str) -> str:
    # Every flattened base call: the derived pointer is the base pointer.
    text = text.replace(
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this.cast::<GadgetClass>())")
    text = text.replace(
        "GaugeClass::Set_Maximum(this, value)",
        "GaugeClass::Set_Maximum(this.cast::<GaugeClass>(), value)")
    text = text.replace(
        "GaugeClass::Set_Value(this, value)",
        "GaugeClass::Set_Value(this.cast::<GaugeClass>(), value)")
    text = text.replace(
        "GaugeClass::Set_Maximum(this, 255)",
        "GaugeClass::Set_Maximum(this.cast::<GaugeClass>(), 255)")
    text = text.replace(
        "GaugeClass::Set_Value(this, 0)",
        "GaugeClass::Set_Value(this.cast::<GaugeClass>(), 0)")

    text = replace_once(
        text,
        "commands = (&mut okbtn as *mut TextButtonClass);",
        "commands = (&mut okbtn as *mut TextButtonClass as *mut GadgetClass);",
        "the flattened commands pointer")

    pairs = (
        ("GadgetClass::Add_Tail(&raw mut gspeed_btn, &mut (*commands))",
         "GadgetClass::Add_Tail((&raw mut gspeed_btn).cast::<GadgetClass>(),"
         " &mut (*commands))"),
        ("GadgetClass::Add_Tail(&raw mut scrate_btn, &mut (*commands))",
         "GadgetClass::Add_Tail((&raw mut scrate_btn).cast::<GadgetClass>(),"
         " &mut (*commands))"),
        ("GadgetClass::Add_Tail(&raw mut visual_btn, &mut (*commands))",
         "GadgetClass::Add_Tail((&raw mut visual_btn).cast::<GadgetClass>(),"
         " &mut (*commands))"),
        ("GadgetClass::Add_Tail(&raw mut sound_btn, &mut (*commands))",
         "GadgetClass::Add_Tail((&raw mut sound_btn).cast::<GadgetClass>(),"
         " &mut (*commands))"),
        ("GaugeClass::Get_Value(&raw const gspeed_btn)",
         "GaugeClass::Get_Value((&raw const gspeed_btn).cast::<GaugeClass>())"),
        ("GaugeClass::Get_Value(&raw const scrate_btn)",
         "GaugeClass::Get_Value((&raw const scrate_btn).cast::<GaugeClass>())"),
    )
    for old_call, new_call in pairs:
        if text.count(old_call) not in (1, 2):
            raise SystemExit(
                "patch_gamedlg_output: %r occurs %d times"
                % (old_call, text.count(old_call)))
        text = text.replace(old_call, new_call)

    old_toggle = "ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))"
    new_toggle = ("ToggleClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]))"
                  ".cast::<ToggleClass>())")
    if text.count(old_toggle) != 2:
        raise SystemExit(
            "patch_gamedlg_output: expected two Turn_Off calls, found %d"
            % text.count(old_toggle))
    text = text.replace(old_toggle, new_toggle)

    old_toggle = "ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))"
    new_toggle = ("ToggleClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]))"
                  ".cast::<ToggleClass>())")
    if text.count(old_toggle) != 2:
        raise SystemExit(
            "patch_gamedlg_output: expected two Turn_On calls, found %d"
            % text.count(old_toggle))
    text = text.replace(old_toggle, new_toggle)

    old_redraw = "GadgetClass::Flag_To_Redraw(\n                                    &raw mut (*buttons[(curbutton) as usize]),\n                                )"
    new_redraw = "GadgetClass::Flag_To_Redraw(\n                                    (&raw mut (*buttons[(curbutton) as usize])).cast::<GadgetClass>(),\n                                )"
    if text.count(old_redraw) != 4:
        raise SystemExit(
            "patch_gamedlg_output: expected four button redraw calls, found %d"
            % text.count(old_redraw))
    text = text.replace(old_redraw, new_redraw)
    return text



def assert_shape(text: str) -> None:
    required = (
        r"let mut d_dialog_w: i32 = \(\(232\) \* \(1\)\);",
        r"let mut d_dialog_h: i32 = \(\(141\) \* \(1\)\);",
        r"let mut d_top_margin: i32 = \(\(25\) \* \(1\)\);",
        r"let mut d_txt6_h: i32 = \(\(\(6\) \* \(1\)\) \+ \(1\)\);",
        r"let mut d_margin1: i32 = \(\(5\) \* \(1\)\);",
        r"let mut d_margin2: i32 = \(\(2\) \* \(1\)\);",
        r"let mut d_speed_w: i32 = \(\(d_dialog_w\) - \(\(34\) \* \(1\)\)\);",
        r"let mut d_speed_x: i32 = \(\(d_dialog_x\) \+ \(\(17\) \* \(1\)\)\);",
        r"let mut d_visual_w: i32 = \(\(d_dialog_w\) - \(\(40\) \* \(1\)\)\);",
        r"let mut d_ok_y: i32 =",
        r"anon_29_BUTTON_SPEED: anon_29 = 100;",
        r"anon_29_BUTTON_SCROLLRATE: anon_29 = 101;",
        r"anon_29_BUTTON_VISUAL: anon_29 = 102;",
        r"anon_29_BUTTON_SOUND: anon_29 = 103;",
        r"anon_29_BUTTON_OK: anon_29 = 104;",
        r"anon_29_BUTTON_COUNT: anon_29 = 105;",
        r"anon_8_MAX_SPEED_SETTING: anon_8 = 7;",
        r"anon_8_MAX_SCROLL_SETTING: anon_8 = 7;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_gamedlg_output: the shipped value %r is missing"
                % pattern)

    values = (
        ("TXT_GAME_CONTROLS", r"59,"),
        ("TXT_SOUND_CONTROLS", r"60,"),
        ("TXT_VISUAL_CONTROLS", r"62,"),
        ("TXT_SPEED", r"77,"),
        ("TXT_SCROLLRATE", r"78,"),
        ("TXT_OPTIONS_MENU", r"182,"),
        ("TXT_FASTER", r"229,"),
        ("TXT_SLOWER", r"230,"),
        ("TXT_NO_SOUND_CARD", r"690"),
        ("TPF_BUTTON", r"\(\(\(256\) \| \(6\)\) \| \(16\)\)"),
        ("TPF_TEXT", r"\(\(6\) \| \(16\)\)"),
        ("TPF_RIGHT", r"\| \(512\)"),
        ("TPF_BRIGHT_COLOR", r"\| \(8192\)"),
        ("GAME_NORMAL", r"\)\.Type\) == \(0\)"),
        ("GAME_SKIRMISH", r"\)\.Type\) == \(5\)"),
        ("KN_ESC", r"== \(4123\)"),
        ("KN_LEFT", r"== \(4133\)"),
        ("KN_RIGHT", r"== \(4135\)"),
        ("KN_DOWN", r"== \(4134\)"),
        ("KN_UP", r"== \(4136\)"),
        ("KN_RETURN", r"== \(4109\)"),
        ("the slider BelongToList flag", r"\(true as i32\)"),
    )
    for what, pattern in values:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_gamedlg_output: the shipped %s is missing" % what)

    counts = (
        ("CNC_Record_Save_Settings_", 1),
        ("CNC_Record_Event_", 1),
        ("CNC_Record_Visual_", 1),
        ("CNC_Record_Sound_", 1),
        ("CNC_Record_MessageBox_", 1),
        ("CNC_Record_AddTail_", 1),
        ("CNC_Record_DrawAll_", 1),
        ("CNC_Record_DrawVisit_", 1),
        ("CNC_Record_Input_", 1),
        ("CNC_Record_Toggle_", 2),
        ("CNC_Record_Slider_", 5),
        ("Fancy_Text_Print_25", 8),
        ("GadgetClass::Get_Color_Scheme(", 1),
        ("MouseClass::Flag_To_Redraw(", 1),
        ("MouseClass::Render(", 1),
        ("WWMessageBox::Process(", 1),
        ("Dialog_Box_34(", 1),
        ("Draw_Caption_35(", 1),
        ("Hide_Mouse_33(", 2),
        ("Show_Mouse_36(", 2),
        ("Call_Back_31(", 1),
        ("Main_Loop_32(", 1),
        ("Set_Logic_Page_30(", 1),
        ("String_Pixel_Width_26(", 2),
        ("Text_String_27(", 2),
    )
    for name, expected in counts:
        if text.count(name) != expected:
            raise SystemExit(
                "patch_gamedlg_output: expected %d %s calls, found %d"
                % (expected, name, text.count(name)))


def route_globals(text: str) -> str:
    # The display surface: the whole `&raw mut (*force_mut(...))` spelling is
    # the pointer place `crate::SEEN_BUFF`.
    text = replace_all(
        text,
        r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut SeenBuff_\d+\s*,?\s*\)\)",
        "&raw mut crate::SEEN_BUFF", "SeenBuff", 3)
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut SeenBuff_\d+\s*,?\s*\)\)",
        "crate::SEEN_BUFF", "SeenBuff place", 1)
    # The object globals: `(*force_mut(...))` is the object place.
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut Options_\d+\s*,?\s*\)\)",
        "crate::OPTIONS", "Options", 9)
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut OutList_\d+\s*,?\s*\)\)",
        "crate::OUT_LIST", "OutList", 1)
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut Session_\d+\s*,?\s*\)\)",
        "crate::SESSION", "Session", 3)
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut Map_\d+\s*,?\s*\)\)",
        "crate::MAP", "Map", 2)
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut FontHeight_\d+\s*,?\s*\)\)",
        "crate::FONT_HEIGHT", "FontHeight", 2)
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut FontYSpacing_\d+\s*,?\s*\)\)",
        "crate::FONT_Y_SPACING", "FontYSpacing", 2)
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut SoundType_\d+\s*,?\s*\)\)",
        "crate::SOUND_TYPE", "SoundType", 1)
    return text


def route_recorders(text: str) -> str:
    def recorder(match):
        name = match.group(1)
        if name not in RECORDER_NAMES:
            raise SystemExit(
                "patch_gamedlg_output: the recorder %r has no route" % name)
        return "crate::rec_%s(" % RECORDER_NAMES[name]

    text, count = re.subn(r"CNC_Record_([A-Za-z_]+)_\d+\(", recorder, text)
    if count != 16:
        raise SystemExit(
            "patch_gamedlg_output: %d recorder calls routed, expected 17"
            % count)

    simple = (
        (r"Fancy_Text_Print_25\(", "crate::rec_fancy_scheme(",
         "Fancy_Text_Print", 8),
        (r"String_Pixel_Width_26\(", "crate::string_pixel_width(",
         "String_Pixel_Width", 2),
        (r"Text_String_27\(", "crate::text_string(", "Text_String", 2),
        (r"Set_Logic_Page_30\(", "crate::rec_set_logic_page(",
         "Set_Logic_Page", 1),
        (r"Call_Back_31\(", "crate::rec_call_back(", "Call_Back", 1),
        (r"Main_Loop_32\(", "crate::main_loop(", "Main_Loop", 1),
        (r"Hide_Mouse_33\(", "crate::rec_hide_mouse(", "Hide_Mouse", 2),
        (r"Show_Mouse_36\(", "crate::rec_show_mouse(", "Show_Mouse", 2),
        (r"Dialog_Box_34\(", "crate::rec_dialog_box(", "Dialog_Box", 1),
        (r"Draw_Caption_35\(", "crate::rec_caption(", "Draw_Caption", 1),
        (r"GadgetClass::Get_Color_Scheme\(\)", "crate::get_color_scheme()",
         "Get_Color_Scheme", 1),
        (r"MouseClass::Flag_To_Redraw\(\s*&raw mut crate::MAP,\s*true,?\s*\)",
         "crate::rec_map_flag(1)", "Map.Flag_To_Redraw", 1),
        (r"MouseClass::Render\(\s*&raw mut crate::MAP,?\s*\)",
         "crate::rec_map_render()", "Map.Render", 1),
        (r"WWMessageBox::Process\(", "crate::rec_message_box_ignored(",
         "WWMessageBox::Process", 1),
        (r"CNC_Next_Input_\d+\(", "crate::next_input(",
         "CNC_Next_Input", 1),
    )
    for pattern, replacement, what, expected in simple:
        text = replace_all(text, pattern, replacement, what, expected)

    for leftover in ("std::cell::LazyCell::force_mut", "CNC_Record_",
                     "Fancy_Text_Print_", "String_Pixel_Width_",
                     "Text_String_", "Set_Logic_Page_", "Call_Back_",
                     "Main_Loop_", "Hide_Mouse_", "Show_Mouse_",
                     "Dialog_Box_", "Draw_Caption_", "MouseClass::",
                     "GadgetClass::Get_Color_Scheme", "WWMessageBox::Process",
                     "CNC_Next_Input_"):
        if leftover in text:
            raise SystemExit(
                "patch_gamedlg_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_gamedlg_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = route_globals(text)
    text = route_recorders(text)
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_gamedlg_output: braces unbalanced by %d" % depth)
    Path(sys.argv[2]).write_text(text)
    print("patch_gamedlg_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
