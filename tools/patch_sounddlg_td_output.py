#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``SoundControlsClass``
translation needs.

``TIBERIANDAWN/SOUNDDLG.CPP`` is the sound-controls dialog: measured 205 own
live lines whose definitions are ``SoundControlsClass::Init``,
``SoundControlsClass::Process`` and the local ``MusicListClass`` (its
constructor and ``Draw_Entry`` override). The nine ``*Class`` names the
measurement reached -- ``GadgetClass``, ``ControlClass``, ``ToggleClass``,
``TextButtonClass``, ``ShapeButtonClass``, ``GaugeClass``, ``SliderClass``,
``ListClass`` and the module's own two -- are supplied by
``sounddlgstub.h`` as a de-virtualised closure; ``sounddlgstub.cpp`` is the
second TU (the recorders) and is not translated.

**The shipped values are the whole risk.** The dialog's ids 605-612, the text
ids 60/182/185-190, the ``TPF`` bits, the ``GadgetClass::FlagEnum`` values,
``THEME_NONE`` -1 / ``THEME_FIRST`` 0 / ``THEME_COUNT`` 37, ``KN_ESC`` 4123,
``KN_SPACE`` 32, ``KN_BUTTON`` 32768 and ``VOC_BLEEPY3`` 118 are all asserted
here before any rewrite.

What the translation still needs:

1. **The flattened prefixes, in shipped base-then-owned order.** cpp2rust
   emits each derived struct with only its own (or its immediate base's)
   fields: ``ControlClass`` gets the whole ``GadgetClass`` prefix;
   ``ToggleClass``/``TextButtonClass``/``ShapeButtonClass`` get theirs;
   ``GaugeClass`` and ``SliderClass`` get theirs; ``ListClass`` gets the
   ``GadgetClass`` prefix it is missing; ``MusicListClass`` gets the full
   flattened ``ListClass``.
2. **The base initialisers.** ``ControlClass`` -> ``GadgetClass``;
   ``ToggleClass`` -> ``ControlClass(id,x,y,w,h,LEFTPRESS|LEFTRELEASE,true)``;
   ``TextButtonClass``/``ShapeButtonClass`` -> ``ToggleClass`` (the shape
   button with the shipped ``0, 0`` extent);
   ``GaugeClass`` -> ``ControlClass(...,LEFTHELD|LEFTPRESS|LEFTRELEASE,true)``;
   ``SliderClass`` -> ``GaugeClass``; ``ListClass`` ->
   ``ControlClass(id,x,y,w,h,LEFTPRESS|LEFTRELEASE|KEYBOARD,false)``;
   ``MusicListClass`` -> ``ListClass(id,x,y,w,h,TPF_6PT_GRAD|TPF_NOSHADOW,
   Hires_Retrieve("BTN-UP.SHP"), Hires_Retrieve("BTN-DN.SHP"))`` -- the
   constructor the translator left empty.
3. **The qualified base calls.** The flattened layout is identical, so every
   ``GadgetClass::Flag_To_Redraw``/``Add_Tail``, ``GaugeClass::Set_*``/
   ``Get_Value`` and the nine ``Process`` ``Add_Tail`` calls cast the derived
   pointer; ``listbox.Add_Item``/``Remove_Item`` go through ``ListClass`` on
   the flattened object.
4. **The static tabs array.** The shipped ``static int _tabs[]`` is
   function-local, so the translation's global ``_tabs_36`` captures a
   ``factor`` local it cannot see; the array is rebuilt inside ``Process``
   from the same three shipped expressions and the global machinery is
   deleted.
5. **The cleanup free.** The shipped ``delete [] (void*)ptr`` lowers to a
   sized-box drop; it is rebound to ``cnc_free``, the same spelling
   ``expand_td`` uses for its leaked allocations.
6. **The closure.** ``SeenBuff``, ``AllSurfaces``, ``Options``, ``Theme``,
   ``LogicPage``, ``GameToPlay`` and the font globals are crate statics; the
   window layer, the text printers, the scripted input source, the theme
   fixture members, the shape fixtures and the option setters are routed onto
   the crate's recorders. Every shipped argument expression stays verbatim.

Usage: patch_sounddlg_td_output.py IN.rs OUT.rs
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

SHAPEBUTTON_FIELDS = TOGGLE_FIELDS + (
    "    pub ReflectButtonState: u32,\n"
    "    pub ShapeData: *const c_void,\n"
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

LIST_FIELDS = CONTROL_FIELDS + (
    "    pub TextFlags: u16,\n"
    "    pub Tabs: *const i32,\n"
    "    pub List: DynamicVectorClass_const_char_ptr_,\n"
    "    pub LineHeight: i32,\n"
    "    pub LineCount: i32,\n"
    "    pub IsScrollActive: u32,\n"
    "    pub SelectedIndex: i32,\n"
    "    pub CurrentTopIndex: i32,\n"
)

RECORDER_REPLACEMENTS = (
    (r"CNC_Record_Save_Settings_\d+", "crate::rec_save_settings"),
    (r"CNC_Record_Theme_\d+", "crate::rec_theme"),
    (r"CNC_Record_Retrieve_\d+", "crate::rec_retrieve"),
    (r"CNC_Record_ShapeExtents_\d+", "crate::rec_shape_extents"),
    (r"CNC_Record_AddTail_\d+", "crate::rec_add_tail"),
    (r"CNC_Record_DrawAll_\d+", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_\d+", "crate::rec_draw_visit"),
    (r"CNC_Record_AddItem_\d+", "crate::rec_add_item"),
    (r"CNC_Record_SetSelectedIndex_\d+", "crate::rec_set_selected_index"),
    (r"CNC_Record_SetTabs_\d+", "crate::rec_set_tabs"),
    (r"CNC_Record_RemoveItem_\d+", "crate::rec_remove_item"),
    (r"CNC_Record_Input_\d+", "crate::rec_input"),
    (r"CNC_Record_Toggle_\d+", "crate::rec_toggle"),
    (r"CNC_Record_Slider_\d+", "crate::rec_slider"),
    (r"CNC_Next_Input_\d+", "crate::next_input"),
    (r"Fancy_Text_Print_\d+", "crate::rec_fancy"),
    (r"String_Pixel_Width_\d+", "crate::string_pixel_width"),
    (r"Text_String_\d+", "crate::text_string"),
    (r"Get_Build_Frame_Width_\d+", "crate::shape_width"),
    (r"Get_Build_Frame_Height_\d+", "crate::shape_height"),
    (r"Set_Score_Vol_\d+", "crate::set_score_vol"),
    (r"Sound_Effect_\d+", "crate::sound_effect"),
    (r"strcpy_\d+", "cnc_strcpy"),
    (r"sprintf_\d+", "cnc_sprintf"),
    (r"Conquer_Clip_Text_Print_\d+", "crate::rec_clip_print"),
    (r"Set_Logic_Page_\d+", "crate::rec_set_logic_page"),
    (r"Call_Back_\d+", "crate::rec_call_back"),
    (r"Main_Loop_\d+", "crate::main_loop"),
    (r"Hide_Mouse_\d+", "crate::rec_hide_mouse"),
    (r"Dialog_Box_\d+", "crate::rec_dialog_box"),
    (r"Draw_Caption_\d+", "crate::rec_caption"),
    (r"Show_Mouse_\d+", "crate::rec_show_mouse"),
    (r"ThemeClass::Track_Length\(", "crate::theme_track_length("),
    (r"ThemeClass::Full_Name\(", "crate::theme_full_name("),
    (r"ThemeClass::Is_Allowed\(", "crate::theme_is_allowed("),
    (r"ThemeClass::Queue_Song\(", "crate::theme_queue_song("),
    (r"ThemeClass::Stop\(", "crate::theme_stop("),
    (r"MixFileClass::Retrieve\(", "crate::mix_retrieve("),
    (r"GraphicViewPortClass::Fill_Rect\(", "crate::rec_fill_rect("),
)

# The lowered statics, crate statics on the Rust side. Each pattern consumes
# the full `std::cell::LazyCell::force_mut` wrapper spelling (including the
# deref/address-of context the translation wrote around it), longest first;
# the leftover scan asserts nothing of the machinery survives.
GLOBAL_REPLACEMENTS = (
    # `LogicPage` is a pointer global: the double deref is the place; the
    # crate static is already the pointer.
    (r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut LogicPage_\d+\s*,?\s*\)\)\)",
     "crate::LOGIC_PAGE"),
    (r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut SeenBuff_\d+\s*,?\s*\)\)",
     "&raw mut crate::SEEN_BUFF"),
    (r"&mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut SeenBuff_\d+\s*,?\s*\)\)",
     "&mut crate::SEEN_BUFF"),
    (r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Options_\d+\s*,?\s*\)\)",
     "&raw mut crate::OPTIONS"),
    (r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Theme_\d+\s*,?\s*\)\)",
     "&raw mut crate::THEME"),
    (r"&raw const \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Theme_\d+\s*,?\s*\)\)",
     "&raw const crate::THEME"),
    (r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut AllSurfaces_\d+\s*,?\s*\)\)",
     "&raw mut crate::ALL_SURFACES"),
    (r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut FontHeight_\d+\s*,?\s*\)\)",
     "(crate::FONT_HEIGHT)"),
    (r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut FontYSpacing_\d+\s*,?\s*\)\)",
     "(crate::FONT_Y_SPACING)"),
    (r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut GameToPlay_\d+\s*,?\s*\)\)",
     "crate::GAME_TO_PLAY"),
    (r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut AllSurfaces_\d+\s*,?\s*\)\)",
     "crate::ALL_SURFACES"),
    (r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Options_\d+\s*,?\s*\)\)",
     "crate::OPTIONS"),
)

LEFTPRESS = 1
LEFTHELD = 2
LEFTRELEASE = 4
RIGHTPRESS = 0x10
KEYBOARD = 0x100
TOGGLE_FLAGS = LEFTPRESS | LEFTRELEASE
GAUGE_FLAGS = LEFTHELD | LEFTPRESS | LEFTRELEASE
LIST_FLAGS = LEFTPRESS | LEFTRELEASE | KEYBOARD


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n|\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"ThemeType_THEME_NONE: ThemeType = -1;",
        r"ThemeType_THEME_FIRST: ThemeType = 0;",
        r"ThemeType_THEME_COUNT: ThemeType = 37;",
        r"SoundControlsClass_SoundControlsClassEnums_OPTION_WIDTH:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 292;",
        r"SoundControlsClass_SoundControlsClassEnums_OPTION_HEIGHT:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 146;",
        r"SoundControlsClass_SoundControlsClassEnums_SHUFFLE_X:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 91;",
        r"SoundControlsClass_SoundControlsClassEnums_REPEAT_X:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 166;",
        r"SoundControlsClass_SoundControlsClassEnums_BUTTON_STOP:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 605;",
        r"SoundControlsClass_SoundControlsClassEnums_BUTTON_PLAY:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 606;",
        r"SoundControlsClass_SoundControlsClassEnums_BUTTON_SHUFFLE:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 607;",
        r"SoundControlsClass_SoundControlsClassEnums_BUTTON_REPEAT:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 608;",
        r"SoundControlsClass_SoundControlsClassEnums_BUTTON_OPTIONS:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 609;",
        r"SoundControlsClass_SoundControlsClassEnums_SLIDER_MUSIC:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 610;",
        r"SoundControlsClass_SoundControlsClassEnums_SLIDER_SOUND:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 611;",
        r"SoundControlsClass_SoundControlsClassEnums_BUTTON_LISTBOX:\s*"
        r"SoundControlsClass_SoundControlsClassEnums = 612;",
        r"GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;",
        r"GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;",
        r"GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_sounddlg_td_output: the shipped value %r is missing"
                % pattern)

    call_shape = (
        ("music volume text id", re.compile(r"Fancy_Text_Print_\d+\(\s*187,")),
        ("sound volume text id", re.compile(r"Fancy_Text_Print_\d+\(\s*188,")),
        ("shuffle text id", re.compile(r"Fancy_Text_Print_\d+\(\s*185,")),
        ("repeat text id", re.compile(r"Fancy_Text_Print_\d+\(\s*186,")),
        ("caption text id", re.compile(r"Draw_Caption_\d+\(\s*60,")),
        ("options menu text id", re.compile(r"\b182,")),
        ("on text id", re.compile(r"\{ 189 \}")),
        ("off text id", re.compile(r"\{ 190 \}")),
        ("escape key", re.compile(r"__v == 4123")),
        ("space key", re.compile(r"__v == 32\b")),
        ("button bit", re.compile(r"\| \(32768\)")),
        ("music slider max", re.compile(r"SliderClass::Set_Maximum\(&raw mut music, 255\)")),
        ("music thumb", re.compile(r"SliderClass::Set_Thumb_Size\(&raw mut music, 16\)")),
        ("sound slider max", re.compile(r"SliderClass::Set_Maximum\(&raw mut sound, 255\)")),
        ("sound thumb", re.compile(r"SliderClass::Set_Thumb_Size\(&raw mut sound, 16\)")),
        ("the theme format", re.compile(r'c"%cTrack %d\\t%d:%02d\\t%s"')),
        ("the 4-byte allocation", re.compile(r"size_of::<i32>\(\)\)\.count\(\)")),
        ("sound bleep", re.compile(r"Sound_Effect_\d+\(118_i8")),
        ("line height", re.compile(r"\(\(y\) \+ \(self\.LineHeight\)\) - \(1\)")),
        ("the tab stops", re.compile(r"\(\(55\) \* \(factor\)\)")),
        ("green fore", re.compile(r"3_u32,")),
        ("green shadow fill", re.compile(r"140_u8")),
        ("blue/white entry", re.compile(r"\{ 11 \} else \{ 15 \}")),
        ("display width", re.compile(r"GraphicViewPortClass::Get_Width")),
        ("display height", re.compile(r"GraphicViewPortClass::Get_Height")),
        ("score volume read", re.compile(r"\.ScoreVolume as i32")),
        ("volume read", re.compile(r"\.Volume as i32")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_sounddlg_td_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 9:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly nine Add_Tail calls "
            "(eight in Process plus the ListClass override), found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Add_Tail(&raw mut ") != 8:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly eight Process Add_Tail "
            "calls, found %d" % text.count("GadgetClass::Add_Tail(&raw mut "))
    if text.count("ListClass::Add_Tail(&raw mut listbox") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly one Process listbox "
            "Add_Tail call, found %d"
            % text.count("ListClass::Add_Tail(&raw mut listbox"))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly one Input call")
    if text.count("ThemeClass::Queue_Song(") != 2:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly two Queue_Song calls, "
            "found %d" % text.count("ThemeClass::Queue_Song("))


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "ShapeButtonClass", SHAPEBUTTON_FIELDS)
    text = replace_struct(text, "GaugeClass", GAUGE_FIELDS)
    text = replace_struct(text, "SliderClass", SLIDER_FIELDS)
    text = replace_struct(text, "ListClass", LIST_FIELDS)
    text = replace_struct(text, "MusicListClass", LIST_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    # `ControlClass::construct` -> `GadgetClass(x,y,w,h,flags,sticky)`.
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);\n"
        "        (&raw mut (*this).Peer).write(std::ptr::null_mut());\n"
        "        (*this).CNC_Kind = 1_u32;",
        "        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);\n"
        "        (&raw mut (*this).Peer).write(std::ptr::null_mut());\n"
        "        (*this).CNC_Kind = 1_u32;",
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

    # `ShapeButtonClass::construct` -> `ToggleClass(id,x,y,0,0)`
    # (`SHAPEBTN.CPP:84-87`).
    text = replace_once(
        text,
        "        (&raw mut (*this).ReflectButtonState).write(0_u32);",
        "        ToggleClass::construct(this as *mut ShapeButtonClass as *mut ToggleClass,\n"
        "            id, x, y, 0_i32, 0_i32);\n"
        "        (&raw mut (*this).ReflectButtonState).write(0_u32);",
        "the ShapeButtonClass field initialisers")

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

    # `ListClass::construct` -> `ControlClass(id,x,y,w,h,
    # LEFTPRESS|LEFTRELEASE|KEYBOARD, false)` (`LIST.CPP:79-80`).
    text = replace_once(
        text,
        "        (&raw mut (*this).TextFlags).write(0_u16);\n"
        "        (&raw mut (*this).Tabs).write(std::ptr::null());",
        "        ControlClass::construct(\n"
        "            this as *mut ListClass as *mut ControlClass,\n"
        "            id as u32,\n"
        "            x,\n"
        "            y,\n"
        "            w,\n"
        "            h,\n"
        "            %d_u32,\n"
        "            0_i32,\n"
        "        );\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);\n"
        "        (&raw mut (*this).Tabs).write(std::ptr::null());" % LIST_FLAGS,
        "the ListClass base initialiser")

    # `MusicListClass::construct` -> `ListClass(id,x,y,w,h,
    # TPF_6PT_GRAD|TPF_NOSHADOW, Hires_Retrieve("BTN-UP.SHP"),
    # Hires_Retrieve("BTN-DN.SHP"))` (`SOUNDDLG.CPP:38-43`).
    text = replace_once(
        text,
        "        mut h: i32,\n    ) {\n    }\nunsafe fn Draw_Entry",
        "        mut h: i32,\n"
        "    ) {\n"
        "        // `MusicListClass(...) : ListClass(id, x, y, w, h,\n"
        "        //   TPF_6PT_GRAD|TPF_NOSHADOW, Hires_Retrieve(\"BTN-UP.SHP\"),\n"
        "        //   Hires_Retrieve(\"BTN-DN.SHP\"))` from `SOUNDDLG.CPP:40-42`.\n"
        "        ListClass::construct(\n"
        "            this as *mut MusicListClass as *mut ListClass,\n"
        "            id,\n"
        "            x,\n"
        "            y,\n"
        "            w,\n"
        "            h,\n"
        "            (((6) | (16)) as u16),\n"
        "            (unsafe { crate::hires_retrieve(c\"BTN-UP.SHP\".as_ptr()) }),\n"
        "            (unsafe { crate::hires_retrieve(c\"BTN-DN.SHP\".as_ptr()) }),\n"
        "        );\n"
        "    }\n"
        "unsafe fn Draw_Entry",
        "the MusicListClass base initialiser")
    return text


def flatten_calls(text: str) -> str:
    # Every flattened base call: the derived pointer is the base pointer.
    text = text.replace(
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this.cast::<GadgetClass>())")
    text = text.replace(
        "GadgetClass::Flag_To_Redraw((self as *mut ListClass))",
        "GadgetClass::Flag_To_Redraw((self as *mut ListClass).cast::<GadgetClass>())")
    text = text.replace(
        "GaugeClass::Set_Maximum(this, value)",
        "GaugeClass::Set_Maximum(this.cast::<GaugeClass>(), value)")
    text = text.replace(
        "GaugeClass::Set_Value(this, value)",
        "GaugeClass::Set_Value(this.cast::<GaugeClass>(), value)")
    text = text.replace(
        "GadgetClass::Add_Tail(this, object)",
        "GadgetClass::Add_Tail(this.cast::<GadgetClass>(), object)")

    text = replace_once(
        text,
        "let mut optionsbtn: *mut GadgetClass = (&mut returnto as *mut TextButtonClass);",
        "let mut optionsbtn: *mut GadgetClass =\n"
        "            (&mut returnto as *mut TextButtonClass as *mut GadgetClass);",
        "the flattened optionsbtn pointer")

    text = replace_once(
        text,
        "ListClass::Add_Tail(&raw mut listbox, &mut (*optionsbtn))",
        "ListClass::Add_Tail((&raw mut listbox).cast::<ListClass>(),\n"
        "                &mut (*optionsbtn))",
        "the listbox Add_Tail call")

    pairs = (
        ("stopbtn", "ShapeButtonClass"),
        ("playbtn", "ShapeButtonClass"),
        ("shufflebtn", "TextButtonClass"),
        ("repeatbtn", "TextButtonClass"),
        ("music", "SliderClass"),
        ("sound", "SliderClass"),
    )
    for local, _kind in pairs:
        text = replace_once(
            text,
            "GadgetClass::Add_Tail(&raw mut %s, &mut (*optionsbtn))" % local,
            "GadgetClass::Add_Tail((&raw mut %s).cast::<GadgetClass>(),\n"
            "                &mut (*optionsbtn))" % local,
            "the %s Add_Tail call" % local)
    text = replace_once(
        text,
        "GadgetClass::Add_Tail(&raw mut ctrl, &mut (*optionsbtn))",
        "GadgetClass::Add_Tail((&raw mut ctrl).cast::<GadgetClass>(),\n"
        "                &mut (*optionsbtn))",
        "the ctrl Add_Tail call")

    text = replace_once(
        text,
        "GaugeClass::Get_Value(&raw const music)",
        "GaugeClass::Get_Value((&raw const music).cast::<GaugeClass>())",
        "the music Get_Value call")
    text = replace_once(
        text,
        "GaugeClass::Get_Value(&raw const sound)",
        "GaugeClass::Get_Value((&raw const sound).cast::<GaugeClass>())",
        "the sound Get_Value call")

    add_item = re.search(r"listbox\.(Add_Item_\d+)\(\(ptr as \*const c_char\)\)",
                         text)
    if not add_item:
        raise SystemExit(
            "patch_sounddlg_td_output: the listbox Add_Item call is missing")
    text = text.replace(
        "listbox.%s((ptr as *const c_char))" % add_item.group(1),
        "ListClass::%s((&raw mut listbox).cast::<ListClass>(),\n"
        "                                (ptr as *const c_char))" % add_item.group(1))
    text = replace_once(
        text,
        "listbox.Remove_Item(ptr)",
        "ListClass::Remove_Item((&raw mut listbox).cast::<ListClass>(), ptr)",
        "the listbox Remove_Item call")

    # The flattened `MusicListClass` is not a `ListClass` to the type system,
    # and the toggles are not `ToggleClass`es: every remaining qualified base
    # call casts the derived object. The `&mut self` ones pass a reference.
    for callee in ("Count", "Current_Item", "Set_Selected_Index",
                   "Set_View_Index"):
        text = re.sub(
            r"ListClass::%s\(&raw mut listbox" % callee,
            "ListClass::%s((&raw mut listbox).cast::<ListClass>()" % callee,
            text)
    text = text.replace(
        "ListClass::Get_Item(&raw const listbox",
        "ListClass::Get_Item((&raw const listbox).cast::<ListClass>()")
    text = text.replace(
        "ListClass::Add_Item_3((&raw mut listbox).cast::<ListClass>(),",
        "ListClass::Add_Item_3(&mut *(&raw mut listbox).cast::<ListClass>(),")
    text = text.replace(
        "ListClass::Remove_Item((&raw mut listbox).cast::<ListClass>(), ptr)",
        "ListClass::Remove_Item(&mut *(&raw mut listbox).cast::<ListClass>(), ptr)")
    for button in ("shufflebtn", "repeatbtn"):
        for on_off in ("On", "Off"):
            text = text.replace(
                "ToggleClass::Turn_%s(&raw mut %s)" % (on_off, button),
                "ToggleClass::Turn_%s((&raw mut %s).cast::<ToggleClass>())"
                % (on_off, button))

    # The `%s` sprintf argument is a raw `char *`; `CrtArg` carries it as a
    # string pointer, not through `into()`.
    text = text.replace("(fullname).into()", "CrtArg::Str(fullname)")
    return text


def rebuild_tabs(text: str) -> str:
    """The shipped `static int _tabs[]` is function-local: C++ initialises it
    ONCE, on the first `Process` execution, with that run's `factor`, and
    later runs reuse it. The translation's global `_tabs_N` captures a
    `factor` local it cannot see, so delete that machinery and model the
    shipped lazy once-init with the crate's `TABS` static and an
    `TABS_INITIALIZED` guard."""
    start = text.index("/// `Send + Sync` wrapper for a lowered C++ static's value.")
    end = text.index("pub unsafe fn __cpp2rust_init_globals()")
    text = text[:start] + text[end:]

    # The static's suffix number drifts whenever the closure gains a member
    # (it indexes every emitted item), so match the shape, not the number.
    pattern = (r"            ListClass::Set_Tabs\(\n"
               r"                &raw mut listbox,\n"
               r"                \(\(\*_tabs_\d+_get_mut\(\)\)\.as_mut_ptr\(\)\)\n"
               r"                    \.cast_const\(\),\n"
               r"            \)")
    rebuilt = ("            if (crate::TABS_INITIALIZED) == 0 {\n"
               "                crate::TABS =\n"
               "                    [((55) * (factor)), ((72) * (factor)), ((90) * (factor))];\n"
               "                crate::TABS_INITIALIZED = 1_i32;\n"
               "            }\n"
               "            ListClass::Set_Tabs(\n"
               "                (&raw mut listbox).cast::<ListClass>(),\n"
               "                std::ptr::addr_of!(crate::TABS).cast::<i32>(),\n"
               "            )")
    if len(re.findall(pattern, text)) != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: the Set_Tabs call occurs %d times, "
            "expected once" % len(re.findall(pattern, text)))
    return re.sub(pattern, rebuilt.replace("\\", "\\\\"), text, count=1)


def rebind_free(text: str) -> str:
    """`delete [] (void*)ptr` lowers to a sized-box drop; rebind it to the
    same `cnc_free` spelling `expand_td` uses for its leaked allocations."""
    return replace_once(
        text,
        "            {\n"
        "                let mut __p = (ptr as *mut c_void);\n"
        "                if !__p.is_null() {\n"
        "                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
        "                        __p,\n"
        "                        cnc_malloc_usable_size(__p as *mut c_void)\n"
        "                            / ::std::mem::size_of::<()>(),\n"
        "                    )))\n"
        "                }\n"
        "            };",
        "            {\n"
        "                let __p = (ptr as *mut c_void);\n"
        "                if !__p.is_null() {\n"
        "                    // `delete [] (void *)ptr`: the matching free for the\n"
        "                    // translation's leaked allocation.\n"
        "                    cnc_free(__p as *mut c_void);\n"
        "                }\n"
        "            };",
        "the cleanup free")


def route_closure(text: str) -> str:
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    for pattern, replacement in GLOBAL_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    for leftover in ("Options_1", "Theme_1", "SeenBuff_", "AllSurfaces_",
                     "GameToPlay_", "FontHeight_", "FontYSpacing_",
                     "LogicPage_", "_tabs_", "CNC_Record_", "CNC_Next_Input_",
                     "Fancy_Text_Print_", "String_Pixel_Width_", "Text_String_",
                     "Get_Build_Frame_", "Set_Score_Vol_", "Sound_Effect_",
                     "strcpy_", "sprintf_", "Conquer_Clip_Text_Print_",
                     "Set_Logic_Page_", "Call_Back_", "Main_Loop_",
                     "Hide_Mouse_", "Dialog_Box_", "Draw_Caption_",
                     "Show_Mouse_", "ThemeClass::Track_Length",
                     "ThemeClass::Full_Name", "ThemeClass::Is_Allowed",
                     "ThemeClass::Queue_Song", "ThemeClass::Stop",
                     "MixFileClass::Retrieve", "GraphicViewPortClass::Fill_Rect",
                     "LazyCell", "cnc_malloc_usable_size", "malloc_usable_size"):
        if leftover in text:
            raise SystemExit(
                "patch_sounddlg_td_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_sounddlg_td_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = rebuild_tabs(text)
    text = rebind_free(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_sounddlg_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
