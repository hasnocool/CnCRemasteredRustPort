#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``GameControlsClass``
translation needs.

``TIBERIANDAWN/GAMEDLG.CPP`` is 238 own live lines whose only definition is
``GameControlsClass::Process`` (``GAMEDLG.CPP:58-419``). The class is plain
(``GAMEDLG.H:35-40``); the work is the five-gadget list the body builds, the
slider arithmetic and the option/event updates. ``gamedlgstub.h`` supplies
the de-virtualised closure: ``GadgetClass`` (with ``LinkClass`` flattened),
``ControlClass``, ``ToggleClass``, ``TextButtonClass``, ``GaugeClass`` and
``SliderClass``, plus the option/event/dialog surroundings.

cpp2rust emits the derived structs with only their own fields and drops the
base-constructor calls, so this post-pass performs the shipped flatten at the
Rust level and restores what the translator cannot see:

1. **The flattened prefixes, in shipped base-then-owned order.**
   ``ControlClass`` gets the whole ``GadgetClass`` prefix; ``ToggleClass``
   gets ``ControlClass``'s; ``TextButtonClass``/``GaugeClass`` get theirs;
   ``SliderClass`` gets ``GaugeClass``'s.
2. **The base initialisers.** ``ControlClass`` -> ``GadgetClass``;
   ``ToggleClass`` -> ``ControlClass(id,x,y,w,h,LEFTPRESS|LEFTRELEASE,true)``;
   ``TextButtonClass`` -> ``ToggleClass``; ``GaugeClass`` ->
   ``ControlClass(id,x,y,w,h,LEFTHELD|LEFTPRESS|LEFTRELEASE,true)``;
   ``SliderClass`` -> ``GaugeClass``.
3. **The qualified base calls.** The flattened layout is identical, so every
   ``GadgetClass::Flag_To_Redraw``/``ToggleClass::Turn_*``/
   ``GaugeClass::Get_Value`` call and the four ``Add_Tail`` calls cast the
   derived pointer to the base pointer.
4. **The closure.** ``SeenBuff``, ``AllSurfaces``, ``Options``, ``OutList``,
   ``GameToPlay``, ``SoundType`` and the font globals are crate statics; the
   window layer, the text printer/lookup and the scripted input source are
   routed onto the crate's recorders. Every shipped argument expression stays
   verbatim.

The shipped values are asserted before any rewrite: the dialog's own geometry
(232x141, factor from ``SeenBuff.Get_Width() == 320``), the option limits 7,
the button ids 100-105, the switch keys (``KN_ESC`` 4123, ``KN_RETURN`` 4109,
``KN_LEFT`` 4133, ``KN_RIGHT`` 4135, ``KN_UP`` 4134, ``KN_DOWN`` 4136,
``KN_BUTTON`` 32768), the text ids and the four ``Add_Tail`` calls.

Usage: patch_gamedlg_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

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

RECORDER_REPLACEMENTS = (
    (r"CNC_Record_Save_Settings_\d+", "crate::rec_save_settings"),
    (r"CNC_Record_Event_\d+", "crate::rec_event"),
    (r"CNC_Record_Visual_\d+", "crate::rec_visual"),
    (r"CNC_Record_Sound_\d+", "crate::rec_sound"),
    (r"CNC_Record_MessageBox_\d+", "crate::rec_message_box"),
    (r"CNC_Record_AddTail_\d+", "crate::rec_add_tail"),
    (r"CNC_Record_DrawAll_\d+", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_\d+", "crate::rec_draw_visit"),
    (r"CNC_Next_Input_\d+", "crate::next_input"),
    (r"CNC_Record_Input_\d+", "crate::rec_input"),
    (r"CNC_Record_Toggle_\d+", "crate::rec_toggle"),
    (r"CNC_Record_Slider_\d+", "crate::rec_slider"),
    (r"Fancy_Text_Print_\d+", "crate::rec_fancy"),
    (r"String_Pixel_Width_\d+", "crate::string_pixel_width"),
    (r"Text_String_\d+", "crate::text_string"),
    (r"Set_Logic_Page_\d+", "crate::rec_set_logic_page"),
    (r"Call_Back_\d+", "crate::rec_call_back"),
    (r"Main_Loop_\d+", "crate::main_loop"),
    (r"Hide_Mouse_\d+", "crate::rec_hide_mouse"),
    (r"Dialog_Box_\d+", "crate::rec_dialog_box"),
    (r"Draw_Caption_\d+", "crate::rec_caption"),
    (r"Show_Mouse_\d+", "crate::rec_show_mouse"),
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
            "patch_gamedlg_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_gamedlg_td_output: the %s struct occurs %d times, expected once"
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
                "patch_gamedlg_td_output: the shipped value %r is missing"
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
                "patch_gamedlg_td_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 4:
        raise SystemExit(
            "patch_gamedlg_td_output: expected exactly four Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_gamedlg_td_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_gamedlg_td_output: expected exactly one Input call")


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
                "patch_gamedlg_td_output: %r occurs %d times"
                % (old_call, text.count(old_call)))
        text = text.replace(old_call, new_call)

    old_toggle = "ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))"
    new_toggle = ("ToggleClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]))"
                  ".cast::<ToggleClass>())")
    if text.count(old_toggle) != 2:
        raise SystemExit(
            "patch_gamedlg_td_output: expected two Turn_Off calls, found %d"
            % text.count(old_toggle))
    text = text.replace(old_toggle, new_toggle)

    old_toggle = "ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))"
    new_toggle = ("ToggleClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]))"
                  ".cast::<ToggleClass>())")
    if text.count(old_toggle) != 2:
        raise SystemExit(
            "patch_gamedlg_td_output: expected two Turn_On calls, found %d"
            % text.count(old_toggle))
    text = text.replace(old_toggle, new_toggle)

    old_redraw = "GadgetClass::Flag_To_Redraw(\n                                    &raw mut (*buttons[(curbutton) as usize]),\n                                )"
    new_redraw = "GadgetClass::Flag_To_Redraw(\n                                    (&raw mut (*buttons[(curbutton) as usize])).cast::<GadgetClass>(),\n                                )"
    if text.count(old_redraw) != 4:
        raise SystemExit(
            "patch_gamedlg_td_output: expected four button redraw calls, found %d"
            % text.count(old_redraw))
    text = text.replace(old_redraw, new_redraw)
    return text


def route_closure(text: str) -> str:
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    # The display page, the surface monitor, the option/event globals, the
    # game type and the font metrics are crate statics.
    text = text.replace(
        "&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_8))",
        "&raw mut crate::OPTIONS")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut Options_8))",
        "crate::OPTIONS")
    text = text.replace(
        "&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_10))",
        "&raw mut crate::OUT_LIST")
    text = text.replace(
        "&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4))",
        "&mut (*crate::seen_buff())")
    text = text.replace(
        "&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4))",
        "crate::seen_buff()")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_5))",
        "crate::ALL_SURFACES")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0))",
        "crate::GAME_TO_PLAY")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut SoundType_14))",
        "crate::SOUND_TYPE")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_15))",
        "(crate::FONT_HEIGHT)")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_16))",
        "(crate::FONT_Y_SPACING)")

    for leftover in ("Options_8", "OutList_10", "SeenBuff_4", "AllSurfaces_5",
                     "GameToPlay_0", "SoundType_14", "FontHeight_15",
                     "FontYSpacing_16", "CNC_Record_", "CNC_Next_Input_",
                     "Fancy_Text_Print_", "String_Pixel_Width_",
                     "Text_String_", "Set_Logic_Page_", "Call_Back_",
                     "Main_Loop_", "Hide_Mouse_", "Dialog_Box_",
                     "Draw_Caption_", "Show_Mouse_"):
        if leftover in text:
            raise SystemExit(
                "patch_gamedlg_td_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_gamedlg_td_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_gamedlg_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
