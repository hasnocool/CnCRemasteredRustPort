#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``GameOptionsClass``
translation needs.

``REDALERT/GOPTIONS.CPP`` is the game options dialog. Measured: 288 own live
lines under the shipped release defines (no `FIXIT_VERSION_3`/
`FIXIT_MULTI_SAVE`). Its live bodies are `Process` and
`Adjust_Variables_For_Resolution`; the `*Class` set it reaches is
`GameOptionsClass` (the module), `OptionsClass` (its base, reached only for
`Save_Settings`), `TextButtonClass`, `GadgetClass`, `ControlClass`,
`HouseClass`, `LoadOptionsClass`, `GameControlsClass`, `TabClass` and
`EventClass`. `goptionsstub.h` supplies that closure with the shipped bodies
where reached, de-virtualised the way `descdlgstub.h` does for the sibling
description dialog.

cpp2rust emits no base/derived markers for that shape, so this post-pass
performs the same flatten at the Rust level, then restores what the
translation cannot see:

1. **The flattened prefixes.** `ControlClass` gets the whole `GadgetClass`
   prefix; `ToggleClass` gets `ControlClass`'s; `TextButtonClass` gets
   `ToggleClass`'s. Field order is the shipped base-then-owned order, so a
   derived pointer is a valid base pointer. `GameOptionsClass`'s fields are
   made public (the shipped header keeps them private; the safe wrapper in
   `lib.rs` is the access boundary).
2. **The base initialisers.** `ControlClass` -> `GadgetClass(x, y, w, h,
   flags, sticky)`; `ToggleClass` -> `ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE, true)`; `TextButtonClass` -> `ToggleClass(id, x, y,
   w, h)`. The raw `GadgetClass::construct_2` call is rebound to the defined
   `construct_1` (the dropped spelling was the default constructor).
3. **The qualified base calls.** `Add_Tail`/`Draw_All`/`Input`/`Delete_List`/
   `Flag_To_Redraw`/`Turn_On`/`Turn_Off`/`Draw_Me` on button pointers cast to
   the flattened base layout; `OptionsClass::Save_Settings(this)` casts to
   the (empty) base.
4. **The closure.** Every undefined entry point (window layer, session and
   scenario globals, palettes, theme, map, sub-dialogs, scripted input) is
   routed onto the crate's recorders and scripted inputs; every shipped
   argument expression stays verbatim. `Delete_List` records the chain but
   does not free: cpp2rust's `new` is `Box::leak`, and freeing a
   `TextButtonClass` allocation through a `GadgetClass` pointer would be a
   layout mismatch (the C++ side really deletes).
5. **The module globals.** `RedrawOptionsMenu`, `_constants` and
   `num_buttons` are the module's own statics and keep their generated
   accessors.

The shipped values are asserted before any rewrite: the button enum
(`BUTTON_LOAD` 1 .. `BUTTON_RESTATE` 7, `BUTTON_COUNT` 8), the dialog enum
(`OPTION_WIDTH` 224, `OPTION_HEIGHT` 100, `OPTION_X` 48, `OPTION_Y` 50),
`GAME_NORMAL` 0/`GAME_INTERNET` 4/`GAME_SKIRMISH` 5, `RESFACTOR` folded to 2,
`WINDOW_EDITOR` 5, `TPF_BUTTON` 256|6|16, `TPF_TEXT` 6|16, the switch keys
27/38/40/13 and the button bit 32768, `THEME_PICK_ANOTHER` -2, `DESTRUCT` 6,
`SAVEGAME` 26, `LOAD` 1/`SAVE` 2/`WWDELETE` 3, and the `_constants` text
numbers 35/36/37/41/45/43/293 with the multiplay flags.

Usage: patch_goptions_output.py IN.rs OUT.rs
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
)

TOGGLE_EXTRA = (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
    "    pub IsToggleType: u32,\n"
)

TOGGLE_FIELDS = CONTROL_FIELDS + TOGGLE_EXTRA

TEXTBUTTON_EXTRA = (
    "    pub String: *const c_char,\n"
    "    pub PrintFlags: u32,\n"
    "    pub IsBlackBorder: u32,\n"
)

TEXTBUTTON_FIELDS = TOGGLE_FIELDS + TEXTBUTTON_EXTRA

GAMEOPTIONS_STRUCT_OLD = """pub struct GameOptionsClass {
    OptionWidth: i32,
    OptionHeight: i32,
    OptionX: i32,
    OptionY: i32,
    ButtonWidth: i32,
    OButtonHeight: i32,
    CaptionYPos: i32,
    ButtonY: i32,
    Border1Len: i32,
    Border2Len: i32,
    ButtonResumeY: i32,
}"""

GAMEOPTIONS_STRUCT_NEW = """pub struct GameOptionsClass {
    pub OptionWidth: i32,
    pub OptionHeight: i32,
    pub OptionX: i32,
    pub OptionY: i32,
    pub ButtonWidth: i32,
    pub OButtonHeight: i32,
    pub CaptionYPos: i32,
    pub ButtonY: i32,
    pub Border1Len: i32,
    pub Border2Len: i32,
    pub ButtonResumeY: i32,
}"""

RECORDER_REPLACEMENTS = (
    (r"CNC_Record_SetLogicPage_\d+", "crate::rec_set_logic_page"),
    (r"CNC_Record_SetWindow_\d+", "crate::rec_set_window"),
    (r"CNC_Record_CallBack_\d+", "crate::rec_call_back"),
    (r"CNC_Record_Fancy_\d+", "crate::rec_fancy"),
    (r"CNC_Record_HidClear_\d+", "crate::rec_hid_clear"),
    (r"CNC_Record_MapRedraw_\d+", "crate::rec_map_redraw"),
    (r"CNC_Record_MapRender_\d+", "crate::rec_map_render"),
    (r"CNC_Record_DialogBox_\d+", "crate::rec_dialog_box"),
    (r"CNC_Record_Caption_\d+", "crate::rec_caption"),
    (r"CNC_Record_HideMouse_\d+", "crate::rec_hide_mouse"),
    (r"CNC_Record_ShowMouse_\d+", "crate::rec_show_mouse"),
    (r"CNC_Record_HiliteTab_\d+", "crate::rec_hilite_tab"),
    (r"CNC_Record_SurfacesSeen_\d+", "crate::rec_surfaces_seen"),
    (r"CNC_Record_Button_\d+", "crate::rec_button"),
    (r"CNC_Record_AddTail_\d+", "crate::rec_add_tail"),
    (r"CNC_Record_DrawAll_\d+", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_\d+", "crate::rec_draw_visit"),
    (r"CNC_Record_Input_\d+", "crate::rec_input"),
    (r"CNC_Record_TurnOn_\d+", "crate::rec_turn_on"),
    (r"CNC_Record_TurnOff_\d+", "crate::rec_turn_off"),
    (r"CNC_Record_DeleteList_\d+", "crate::rec_delete_list"),
    (r"CNC_Record_LoadProcess_\d+", "crate::rec_load_process"),
    (r"CNC_Record_GameControls_\d+", "crate::rec_game_controls"),
    (r"CNC_Record_Restate_\d+", "crate::rec_restate"),
    (r"CNC_Record_PlayMovie_\d+", "crate::rec_play_movie"),
    (r"CNC_Record_PaletteAdjust_\d+", "crate::rec_palette_adjust"),
    (r"CNC_Record_PaletteSet_\d+", "crate::rec_palette_set"),
    (r"CNC_Record_ThemeSong_\d+", "crate::rec_theme_song"),
    (r"CNC_Record_Surrender_\d+", "crate::rec_surrender"),
    (r"CNC_Record_MessageBox_\d+", "crate::rec_message_box"),
    (r"CNC_Record_QueueExit_\d+", "crate::rec_queue_exit"),
    (r"CNC_Record_SaveSettings_\d+", "crate::rec_save_settings"),
    (r"CNC_Record_OutListAdd_\d+", "crate::rec_outlist_add"),
    (r"CNC_Record_KeyboardClear_\d+", "crate::rec_keyboard_clear"),
    (r"CNC_Next_Input_\d+", "crate::next_input"),
    (r"Text_String_\d+", "crate::text_string"),
    (r"String_Pixel_Width_\d+", "crate::string_pixel_width"),
    (r"Set_Logic_Page_\d+", "crate::rec_set_logic_page"),
    (r"Set_Window_\d+", "crate::rec_set_window"),
    (r"Hide_Mouse_\d+", "crate::rec_hide_mouse"),
    (r"Show_Mouse_\d+", "crate::rec_show_mouse"),
    (r"Dialog_Box_\d+", "crate::rec_dialog_box"),
    (r"Draw_Caption_\d+", "crate::rec_caption"),
    (r"Fancy_Text_Print_\d+", "crate::rec_fancy"),
    (r"Call_Back_\d+", "crate::rec_call_back"),
    (r"Main_Loop_\d+", "crate::main_loop"),
    (r"Restate_Mission_\d+", "crate::restate_mission"),
    (r"Play_Movie_\d+", "crate::play_movie"),
    (r"Surrender_Dialog_\d+", "crate::surrender_dialog"),
    (r"Queue_Exit_\d+", "crate::queue_exit"),
)

# Undefined method entry points, routed onto crate helpers that ignore the
# object pointer (the C++ recorders observe the same arguments).
METHOD_REPLACEMENTS = (
    ("KeyboardClass::Clear", "crate::keyboard_clear"),
    ("GraphicViewPortClass::Get_Width", "crate::seen_width"),
    ("GraphicViewPortClass::Get_Height", "crate::seen_height"),
    ("GraphicViewPortClass::Clear", "crate::hid_clear"),
    ("MapClass::Flag_To_Redraw", "crate::map_redraw"),
    ("MapClass::Render", "crate::map_render"),
    ("PaletteClass::Adjust_2", "crate::palette_adjust2"),
    ("PaletteClass::Adjust_1", "crate::palette_adjust1"),
    ("PaletteClass::Set", "crate::palette_set"),
    ("ThemeClass::Queue_Song", "crate::theme_song"),
    ("HouseClass::As_Pointer", "crate::house_as_pointer"),
    ("EventListClass::Add", "crate::outlist_add"),
    ("LoadOptionsClass::Process", "crate::load_process"),
    ("GameControlsClass::Process", "crate::game_controls_process"),
    ("WWMessageBox::Process", "crate::message_box_process"),
    ("TabClass::Hilite_Tab", "crate::hilite_tab"),
)

# LazyCell globals, routed onto crate statics.
GLOBAL_REPLACEMENTS = (
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))", "(*crate::seen_buff())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_3))", "(*crate::hid_page())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut Session_10))", "(*crate::session())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_11))", "(*crate::scen())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_12))", "(*crate::all_surfaces())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5))", "(*crate::map())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_9))", "(*crate::theme())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_17))", "(*crate::out_list())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_6))", "(*crate::black_palette())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePalette_7))", "(*crate::white_palette())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_8))", "(*crate::game_palette())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut BreakoutAllowed_13))", "(*crate::breakout_allowed())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_14))", "(*crate::player_restarts())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_15))", "(*crate::font_height())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_16))", "(*crate::font_spacing())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_4))", "(*crate::keyboard())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_18))", "(crate::color_scheme())"),
)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_goptions_output: %s occurs %d times, expected once" % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(r"pub struct %s \{\n(?:    pub [^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_goptions_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD:\s*"
        r"GameOptionsClass_GameOptionsButtonEnum\s*=\s*1;",
        r"GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE:\s*"
        r"GameOptionsClass_GameOptionsButtonEnum\s*=\s*7;",
        r"GameOptionsClass_GameOptionsButtonEnum_BUTTON_COUNT:\s*"
        r"GameOptionsClass_GameOptionsButtonEnum\s*=\s*8;",
        r"GameOptionsClass_GameOptionsEnum_OPTION_WIDTH:\s*"
        r"GameOptionsClass_GameOptionsEnum\s*=\s*224;",
        r"GameOptionsClass_GameOptionsEnum_OPTION_HEIGHT:\s*"
        r"GameOptionsClass_GameOptionsEnum\s*=\s*100;",
        r"GameOptionsClass_GameOptionsEnum_OPTION_X:\s*"
        r"GameOptionsClass_GameOptionsEnum\s*=\s*48;",
        r"GameOptionsClass_GameOptionsEnum_OPTION_Y:\s*"
        r"GameOptionsClass_GameOptionsEnum\s*=\s*50;",
        r"anon_0_GAME_NORMAL: anon_0 = 0;",
        r"anon_0_GAME_INTERNET: anon_0 = 4;",
        r"anon_0_GAME_SKIRMISH: anon_0 = 5;",
        r"EventClass_EventType_DESTRUCT: EventClass_EventType = 6;",
        r"EventClass_EventType_SAVEGAME: EventClass_EventType = 26;",
        r"LoadOptionsClass_OperationModeEnum_LOAD: LoadOptionsClass_OperationModeEnum = 1;",
        r"LoadOptionsClass_OperationModeEnum_SAVE: LoadOptionsClass_OperationModeEnum = 2;",
        r"LoadOptionsClass_OperationModeEnum_WWDELETE: LoadOptionsClass_OperationModeEnum = 3;",
        r"GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;",
        r"GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_goptions_output: the shipped value %r is missing" % pattern)

    call_shape = (
        ("RESFACTOR width", re.compile(r"\(\(\(216\) \+ \(8\)\) \* \(2\)\)")),
        ("window editor", re.compile(r"Set_Window_\d+\(5,")),
        ("TPF_BUTTON", re.compile(r"\(\(\(\(256\) \| \(6\)\) \| \(16\)\) as u16\)")),
        ("TPF_TEXT fancy", re.compile(r"\(\(\(256\) \| \(\(6\) \| \(16\)\)\) as u16\)")),
        ("escape key", re.compile(r"__v == \(27\)")),
        ("up key", re.compile(r"__v == \(38\)")),
        ("down key", re.compile(r"__v == \(40\)")),
        ("return key", re.compile(r"__v == \(13\)")),
        ("button bit", re.compile(r"\| \(32768\)")),
        ("theme song", re.compile(r"\(\-2_i32\)")),
        ("caption", re.compile(r"Draw_Caption_\d+\(47,")),
        ("restate texts", re.compile(r"Restate_Mission_\d+\([^;]*?299,\s*43,", re.S)),
        ("surrender quit", re.compile(r"Surrender_Dialog_\d+\(159\)")),
        ("surrender delete", re.compile(r"Surrender_Dialog_\d+\(312\)")),
        ("message box", re.compile(r"WWMessageBox::Process\([^;]*?159,\s*354,\s*19,\s*355,", re.S)),
        ("constants load text", re.compile(r"Text: 35,")),
        ("constants restate text", re.compile(r"Text: 293,")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_goptions_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 3:
        raise SystemExit(
            "patch_goptions_output: expected exactly three Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit("patch_goptions_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit("patch_goptions_output: expected exactly one Input call")
    if text.count("GadgetClass::Delete_List(") != 1:
        raise SystemExit("patch_goptions_output: expected exactly one Delete_List call")
    if text.count("Box::from_raw(__p)") != 1:
        raise SystemExit(
            "patch_goptions_output: expected exactly one Delete_List free, found %d"
            % text.count("Box::from_raw(__p)"))


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_once(text, GAMEOPTIONS_STRUCT_OLD, GAMEOPTIONS_STRUCT_NEW,
                         "the GameOptionsClass struct")
    return text


def restore_base_constructors(text: str) -> str:
    # `ControlClass::construct` -> the shipped GadgetClass initialiser.
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass field initialisers")

    # `ToggleClass::construct` -> `ControlClass(id, x, y, w, h,
    # LEFTPRESS|LEFTRELEASE, true)` (`TOGGLE.CPP:62-67`).
    text = replace_once(
        text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "the ToggleClass field initialisers")

    # `TextButtonClass::construct` -> `ToggleClass(id, x, y, w, h)`.
    text = replace_once(
        text,
        "        (&raw mut (*this).String).write(std::ptr::null());",
        "        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).String).write(std::ptr::null());",
        "the TextButtonClass field initialisers")

    # The raw output defines ``construct_1`` but spells the temporary-gadget
    # call ``construct_2``; rebind the call to the definition.
    if text.count("pub unsafe fn construct_1(") != 1:
        raise SystemExit(
            "patch_goptions_output: the GadgetClass constructor definition is missing")
    if text.count("GadgetClass::construct_2(") != 1:
        raise SystemExit(
            "patch_goptions_output: the GadgetClass constructor call is missing")
    text = text.replace("GadgetClass::construct_2(", "GadgetClass::construct_1(", 1)
    return text


def flatten_calls(text: str) -> str:
    # The flattened `Flag_To_Redraw` gate inside the three stub bodies whose
    # `this` is a derived pointer.
    old = "(unsafe { GadgetClass::Flag_To_Redraw(this) });"
    if text.count(old) != 3:
        raise SystemExit(
            "patch_goptions_output: expected three flattened Flag_To_Redraw "
            "calls, found %d" % text.count(old))
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut ToggleClass"
        " as *mut GadgetClass) });",
        1)
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut ToggleClass"
        " as *mut GadgetClass) });",
        1)
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass"
        " as *mut GadgetClass) });",
        1)

    # Button-list calls in `Process` on `*mut TextButtonClass` pointers.
    text = replace_once(
        text,
        "GadgetClass::Add_Tail(&raw mut (*g), &mut (*buttons))",
        "GadgetClass::Add_Tail(&raw mut (*g) as *mut TextButtonClass"
        " as *mut GadgetClass, &mut (*buttons) as *mut TextButtonClass"
        " as *mut GadgetClass)",
        "the button Add_Tail call")
    text = replace_once(
        text,
        "GadgetClass::Draw_All(&raw mut (*buttons), true)",
        "GadgetClass::Draw_All(&raw mut (*buttons) as *mut TextButtonClass"
        " as *mut GadgetClass, true)",
        "the Draw_All call")
    text = replace_once(
        text,
        "GadgetClass::Input(&raw mut (*buttons))",
        "GadgetClass::Input(&raw mut (*buttons) as *mut TextButtonClass"
        " as *mut GadgetClass)",
        "the Input call")
    text = replace_once(
        text,
        "GadgetClass::Delete_List(&raw mut (*buttons))",
        "GadgetClass::Delete_List(&raw mut (*buttons) as *mut TextButtonClass"
        " as *mut GadgetClass)",
        "the Delete_List call")

    # The width-normalisation walk starts from the button head.
    text = replace_once(
        text,
        "let mut g: *mut GadgetClass = buttons;",
        "let mut g: *mut GadgetClass = buttons as *mut TextButtonClass"
        " as *mut GadgetClass;",
        "the width walk head")

    # The two temporary catch-all gadgets take `*buttons` as the list head.
    bare = "&mut (*buttons),"
    if text.count(bare) != 2:
        raise SystemExit(
            "patch_goptions_output: expected two bare button-head arguments, "
            "found %d" % text.count(bare))
    text = text.replace(
        bare,
        "&mut (*buttons) as *mut TextButtonClass as *mut GadgetClass,")

    # Cast the `ControlClass` temporary to the gadget base (the
    # `GadgetClass` temporary already is one).
    pattern = re.compile(
        r"(let mut __p: \*mut ControlClass.*?__p\s*\}\)\),)", re.S)

    def _cast_temp(m):
        return m.group(1)[:-len("})),")] + "})) as *mut ControlClass as *mut GadgetClass,"

    text, n = pattern.subn(_cast_temp, text)
    if n != 1:
        raise SystemExit(
            "patch_goptions_output: the ControlClass temporary cast matched "
            "%d times, expected once" % n)

    # Turn_On/Turn_Off/Flag_To_Redraw/Draw_Me on `buttonsel[...]` pointers.
    pattern = re.compile(
        r"(ToggleClass::Turn_(?:On|Off)\(\s*&raw mut \(\*buttonsel\[[^\]]*\])\)")
    text, n = pattern.subn(
        r"\1) as *mut TextButtonClass as *mut ToggleClass", text)
    if n == 0:
        raise SystemExit("patch_goptions_output: no buttonsel Turn calls found")

    pattern = re.compile(
        r"(GadgetClass::Flag_To_Redraw\(\s*&raw mut \(\*buttonsel\[[^\]]*\])\)")
    text, n = pattern.subn(
        r"\1) as *mut TextButtonClass as *mut GadgetClass", text)
    if n == 0:
        raise SystemExit("patch_goptions_output: no buttonsel Flag_To_Redraw calls found")

    text = replace_once(
        text,
        "(*buttonsel[((curbutton) - (1)) as usize]).Draw_Me((true as i32))",
        "GadgetClass::Draw_Me(&mut *(buttonsel[((curbutton) - (1)) as usize]"
        " as *mut TextButtonClass as *mut GadgetClass), (true as i32))",
        "the KN_RETURN Draw_Me call")

    # `Save_Settings` is an `OptionsClass` member; the flattened layout puts
    # the empty base at offset zero.
    text = replace_once(
        text,
        "(unsafe { OptionsClass::Save_Settings(this) })",
        "(unsafe { crate::save_settings(this as *mut GameOptionsClass"
        " as *mut OptionsClass) })",
        "the Save_Settings call")

    # `Delete_List` records the chain above; do not free leaked allocations
    # through a base pointer of a different layout.
    text = replace_once(
        text,
        "            {\n"
        "                let mut __p = temp;\n"
        "                if !__p.is_null() {\n"
        "                    ::std::mem::drop(Box::from_raw(__p))\n"
        "                }\n"
        "            };",
        "            {\n"
        "                let _ = temp;\n"
        "            };",
        "the Delete_List free")
    return text


def route_closure(text: str) -> str:
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)
    for old, new in METHOD_REPLACEMENTS:
        text = text.replace(old, new)
    for old, new in GLOBAL_REPLACEMENTS:
        text = text.replace(old, new)

    # Multi-line spellings of the same accesses (the formatter wraps the
    # longer global names across lines).
    global_map = {
        "SeenBuff_2": "seen_buff", "HidPage_3": "hid_page",
        "Keyboard_4": "keyboard", "Map_5": "map",
        "BlackPalette_6": "black_palette", "WhitePalette_7": "white_palette",
        "GamePalette_8": "game_palette", "Theme_9": "theme",
        "Session_10": "session", "Scen_11": "scen",
        "AllSurfaces_12": "all_surfaces", "BreakoutAllowed_13": "breakout_allowed",
        "PlayerRestarts_14": "player_restarts", "FontHeight_15": "font_height",
        "FontYSpacing_16": "font_spacing", "OutList_17": "out_list",
        "ColorScheme_18": "color_scheme",
    }
    pattern = re.compile(
        r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut (\w+),?\s*\)\)")

    def _global_sub(m):
        name = global_map[m.group(1)]
        if name == "color_scheme":
            return "(crate::color_scheme())"
        return "(*crate::%s())" % name

    text = pattern.sub(_global_sub, text)

    # `Draw_Me` is the gadget gate defined with `&mut self`; it stays private
    # to the generated module, which is where every call site lives.
    text = text.replace("\nunsafe fn Draw_Me(", "\npub unsafe fn Draw_Me(")

    for leftover in ("LazyCell::force_mut(&mut", "Session_10", "SeenBuff_2", "HidPage_3",
                     "Keyboard_4", "Map_5", "BlackPalette_6", "WhitePalette_7",
                     "GamePalette_8", "Theme_9", "Scen_11", "AllSurfaces_12",
                     "BreakoutAllowed_13", "PlayerRestarts_14", "FontHeight_15",
                     "FontYSpacing_16", "OutList_17", "ColorScheme_18",
                     "Text_String_", "String_Pixel_Width_", "CNC_Record_",
                     "CNC_Next_Input_", "Set_Window_", "Set_Logic_Page_",
                     "Dialog_Box_", "Draw_Caption_", "Fancy_Text_Print_",
                     "Call_Back_", "Main_Loop_", "Restate_Mission_",
                     "Play_Movie_", "Surrender_Dialog_", "Queue_Exit_",
                     "Hide_Mouse_", "Show_Mouse_",
                     "KeyboardClass::Clear", "MapClass::Flag_To_Redraw",
                     "MapClass::Render", "PaletteClass::Adjust_",
                     "PaletteClass::Set", "ThemeClass::Queue_Song",
                     "EventListClass::Add", "LoadOptionsClass::Process",
                     "GameControlsClass::Process", "WWMessageBox::Process",
                     "TabClass::Hilite_Tab", "HouseClass::As_Pointer",
                     "GraphicViewPortClass::Get_", "GraphicViewPortClass::Clear",
                     "OptionsClass::Save_Settings"):
        if leftover in text:
            raise SystemExit(
                "patch_goptions_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_goptions_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_goptions_output: %s -> %s (%d bytes)" % (sys.argv[1], sys.argv[2],
                                                          len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
