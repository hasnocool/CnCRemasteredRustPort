#!/usr/bin/env python3
"""Apply the closure-specific fixes the TD ``Main_Menu`` translation needs.

``TIBERIANDAWN/MENUS.CPP`` measured **165 own live lines**, class set
``['ControlClass', 'TextButtonClass']``. With ``SCENARIO_EDITOR`` undefined the
whole editor-menu block is compiled out; the only live definition is
``Main_Menu``. The work after cpp2rust is the same shape as
``patch_descdlg_td_output.py``:

1. **The flattened gadget prefixes.** cpp2rust leaves ``ControlClass``,
   ``ToggleClass`` and ``TextButtonClass`` as standalone structs while the
   generated methods assume the shipped base layout. Each derived struct gets
   its base prefix in shipped order, so a derived pointer is a valid base
   pointer.
2. **The base initialisers.** Each constructor gets its shipped base call:
   ``ControlClass`` -> ``GadgetClass(x, y, w, h, flags, sticky)``;
   ``ToggleClass`` -> ``ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE,
   true)``; ``TextButtonClass`` -> ``ToggleClass(id, x, y, w, h)``.
3. **The flattened base calls.** ``Add_Tail``/``Draw_All``/``Input``/
   ``Draw_Me``/``Flag_To_Redraw``/``Turn_On``/``Turn_Off`` on a derived pointer
   are cast to the base prefix.
4. **The closure.** The display/title layer, the surface monitor, the keyboard
   clear, ``Expansion_Present``, ``DDEServer``, ``Version_Number``, the text
   lookup/metrics and the scripted key source are routed onto the crate's
   recorders; every shipped argument expression stays verbatim.

Shipped values asserted before any rewrite: the dialog geometry enum
(``D_DIALOG_X`` 170, ``D_DIALOG_W`` 304, ``D_DIALOG_H`` 272, ``D_EXIT_X`` 256,
``D_EXIT_W`` 126, heights 18, y steps 26/30), the button enum
(``BUTTON_EXPAND`` 200 .. ``BUTTON_EXIT`` 207), and the switch keys
``KN_UP`` 4134, ``KN_DOWN`` 4136, ``KN_RETURN`` 4109, ``KN_BUTTON`` 32768.

Usage: patch_menus_td_output.py IN.rs OUT.rs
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
    "    Peer: *mut GadgetClass,\n"
)

TOGGLE_FIELDS = CONTROL_FIELDS + (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
    "    pub IsToggleType: u32,\n"
)

TEXTBUTTON_FIELDS = TOGGLE_FIELDS + (
    "    IsBlackBorder: u32,\n"
    "    String: *const c_char,\n"
    "    PrintFlags: u16,\n"
)

CLOSURE = (
    (r"CNC_Record_AddTail_\d+", "crate::rec_add_tail"),
    (r"CNC_Record_DrawAll_\d+", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_\d+", "crate::rec_draw_visit"),
    (r"CNC_Record_FlagRedraw_\d+", "crate::rec_flag_redraw"),
    (r"CNC_Record_Input_\d+", "crate::rec_input"),
    (r"CNC_Record_Turn_\d+", "crate::rec_turn"),
    (r"CNC_Next_Input_\d+", "crate::next_input"),
    (r"Expansion_Present_\d+", "crate::expansion_present"),
    (r"Set_Logic_Page_\d+", "crate::rec_set_logic_page"),
    (r"Fancy_Text_Print_26", "crate::rec_fancy_text_id"),
    (r"Fancy_Text_Print_\d+", "crate::rec_fancy_text_format"),
    (r"Get_Mouse_State_\d+", "crate::rec_get_mouse_state"),
    (r"Show_Mouse_\d+", "crate::rec_show_mouse"),
    (r"Hide_Mouse_\d+", "crate::rec_hide_mouse"),
    (r"Call_Back_\d+", "crate::rec_call_back"),
    (r"Load_Title_Screen_\d+", "crate::rec_load_title_screen"),
    (r"Blit_Hid_Page_To_Seen_Buff_\d+", "crate::rec_blit_hid_page"),
    (r"Dialog_Box_\d+", "crate::rec_dialog_box"),
    (r"Draw_Caption_\d+", "crate::rec_draw_caption"),
    (r"Version_Number_\d+", "crate::rec_version_number"),
    (r"Text_String_\d+", "crate::text_string"),
    (r"String_Pixel_Width_\d+", "crate::string_pixel_width"),
)

LAZY = (
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))",
     "(*crate::seen_buff())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2))",
     "(*crate::hid_page())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_3))",
     "(*crate::palette())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0))",
     "(*crate::all_surfaces())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_4))",
     "(*crate::running_as_dll())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_5))",
     "(*crate::screen_width())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut VersionText_6))",
     "(*crate::version_text())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_9))",
     "(crate::FONT_HEIGHT)"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_10))",
     "(crate::FONT_Y_SPACING)"),
)

DDE_OLD = """        if ((unsafe {
            DDEServerClass::Get_MPlayer_Game_Info(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_7)),
            )
        }) != 0)"""
DDE_NEW = "        if ((unsafe { crate::rec_dde_query() }) != 0)"


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_menus_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    if len(pattern.findall(text)) != 1:
        raise SystemExit(
            "patch_menus_td_output: the %s struct is not unique" % name)
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"anon_22_D_DIALOG_W: anon_22 = 304;",
        r"anon_22_D_DIALOG_H: anon_22 = 272;",
        r"anon_22_D_DIALOG_X: anon_22 = 170;",
        r"anon_22_D_DIALOG_Y: anon_22 = 0;",
        r"anon_22_D_DIALOG_CX: anon_22 = 322;",
        r"anon_22_D_START_X: anon_22 = 196;",
        r"anon_22_D_START_Y: anon_22 = 70;",
        r"anon_22_D_START_W: anon_22 = 250;",
        r"anon_22_D_START_H: anon_22 = 18;",
        r"anon_22_D_EXIT_X: anon_22 = 256;",
        r"anon_22_D_EXIT_W: anon_22 = 126;",
        r"anon_22_D_EXIT_Y: anon_22 = 222;",
        r"anon_23_BUTTON_EXPAND: anon_23 = 200;",
        r"anon_23_BUTTON_START: anon_23 = 201;",
        r"anon_23_BUTTON_BONUS: anon_23 = 202;",
        r"anon_23_BUTTON_INTERNET: anon_23 = 203;",
        r"anon_23_BUTTON_LOAD: anon_23 = 204;",
        r"anon_23_BUTTON_MULTI: anon_23 = 205;",
        r"anon_23_BUTTON_INTRO: anon_23 = 206;",
        r"anon_23_BUTTON_EXIT: anon_23 = 207;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_menus_td_output: the shipped value %r is missing" % pattern)
    for key in ("4134", "4136", "4109", "32768"):
        if key not in text:
            raise SystemExit(
                "patch_menus_td_output: the shipped key %s is missing" % key)
    if text.count("GadgetClass::Add_Tail(") != 7:
        raise SystemExit(
            "patch_menus_td_output: expected seven Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit("patch_menus_td_output: expected one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit("patch_menus_td_output: expected one Input call")
    if text.count("ToggleClass::Turn_On(") != 3:
        raise SystemExit(
            "patch_menus_td_output: expected three Turn_On calls, found %d"
            % text.count("ToggleClass::Turn_On("))
    if text.count("ToggleClass::Turn_Off(") != 2:
        raise SystemExit(
            "patch_menus_td_output: expected two Turn_Off calls, found %d"
            % text.count("ToggleClass::Turn_Off("))


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct_1(this as *mut ControlClass"
        " as *mut GadgetClass, x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        ControlClass::construct(this as *mut ToggleClass"
        " as *mut ControlClass, id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "the ToggleClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        ToggleClass::construct(this as *mut TextButtonClass"
        " as *mut ToggleClass, id, x, y, w, h);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass field initialisers")
    return text


def flatten_calls(text: str) -> str:
    # `TextButtonClass::Set_Text(char const *)` and
    # `ToggleClass::Turn_On`/`Turn_Off` call the flattened base gate.
    old = "(unsafe { GadgetClass::Flag_To_Redraw(this) });"
    if text.count(old) != 3:
        raise SystemExit(
            "patch_menus_td_output: expected three base gates, found %d"
            % text.count(old))
    set_text = text.index("pub unsafe fn Set_Text_3(")
    gate = text.index(old, set_text)
    text = (text[:gate]
            + "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut"
              " TextButtonClass as *mut GadgetClass) });"
            + text[gate + len(old):])
    if text.count(old) != 2:
        raise SystemExit(
            "patch_menus_td_output: expected two Turn base gates, found %d"
            % text.count(old))
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut ToggleClass"
        " as *mut GadgetClass) });", 2)

    # The seven buttons, linked under startbtn.
    for name in ("expandbtn", "bonusbtn", "internetbutton", "loadbtn",
                 "multibtn", "introbtn", "exitbtn"):
        old_call = ("GadgetClass::Add_Tail(&raw mut %s, &mut (*commands))"
                    % name)
        new_call = ("GadgetClass::Add_Tail(&raw mut %s as *mut TextButtonClass"
                    " as *mut GadgetClass, commands as *mut ControlClass"
                    " as *mut GadgetClass)" % name)
        text = replace_once(text, old_call, new_call, old_call)

    text = replace_once(
        text,
        "GadgetClass::Draw_All(&raw mut startbtn, true)",
        "GadgetClass::Draw_All(&raw mut startbtn as *mut TextButtonClass"
        " as *mut GadgetClass, true)",
        "the Draw_All call")
    text = replace_once(
        text,
        "commands = (&mut startbtn as *mut TextButtonClass);",
        "commands = (&mut startbtn as *mut TextButtonClass"
        " as *mut ControlClass);",
        "the commands assignment")
    text = replace_once(
        text,
        "GadgetClass::Input(&raw mut (*commands))",
        "GadgetClass::Input(commands as *mut ControlClass as *mut GadgetClass)",
        "the Input call")

    # Turn_On/Turn_Off on `buttons[curbutton]` (a TextButtonClass pointer).
    for method in ("Turn_On", "Turn_Off"):
        old_call = ("ToggleClass::%s(&raw mut (*buttons[(curbutton) as usize]))"
                    % method)
        new_call = ("ToggleClass::%s(buttons[(curbutton) as usize]"
                    " as *mut TextButtonClass as *mut ToggleClass)" % method)
        count = text.count(old_call)
        if count not in (2, 3):
            raise SystemExit(
                "patch_menus_td_output: %s calls are %d, expected 2 or 3"
                % (method, count))
        text = text.replace(old_call, new_call)

    old_flag = "GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))"
    new_flag = ("GadgetClass::Flag_To_Redraw(buttons[(curbutton) as usize]"
                " as *mut TextButtonClass as *mut GadgetClass)")
    if text.count(old_flag) != 4:
        raise SystemExit(
            "patch_menus_td_output: expected four button redraw flags, found %d"
            % text.count(old_flag))
    text = text.replace(old_flag, new_flag)

    text = replace_once(
        text,
        "(*buttons[(curbutton) as usize]).Draw_Me((true as i32))",
        "GadgetClass::Draw_Me(&mut *(buttons[(curbutton) as usize]"
        " as *mut TextButtonClass as *mut GadgetClass), 1_i32)",
        "the button Draw_Me call")
    return text


def route_closure(text: str) -> str:
    for pattern, replacement in CLOSURE:
        text = re.sub(pattern, replacement, text)
    for old, new in LAZY:
        text = text.replace(old, new)
    text = replace_once(text, DDE_OLD, DDE_NEW, "the DDEServer query")
    text = text.replace("KeyboardClass::Clear()", "crate::rec_keyboard_clear()")

    for leftover in ("LazyCell", "CNC_Record_", "CNC_Next_Input_",
                     "Expansion_Present_", "Set_Logic_Page_", "Show_Mouse_",
                     "Hide_Mouse_", "Call_Back_", "Load_Title_Screen_",
                     "Blit_Hid_Page_To_Seen_Buff_", "Dialog_Box_",
                     "Draw_Caption_", "Version_Number_", "Text_String_",
                     "String_Pixel_Width_", "Get_Mouse_State_",
                     "Fancy_Text_Print_", "FontHeight_", "FontYSpacing_",
                     "SeenBuff_", "HidPage_", "Palette_", "AllSurfaces_",
                     "RunningAsDLL_", "ScreenWidth_", "VersionText_",
                     "DDEServerClass::Get_MPlayer_Game_Info"):
        if leftover in text:
            raise SystemExit(
                "patch_menus_td_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_menus_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_menus_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
