#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ConfirmationClass``
translation needs.

``TIBERIANDAWN/CONFDLG.CPP`` live body is:

  ConfirmationClass::Process(int)    -> return Process(Text_String(text));
  ConfirmationClass::Process(char const*) -- the full confirmation dialog:
    Format_Window_String, Dialog_Box/Draw_Caption, TextButtonClass buttons via
    Add_Tail, a KN_LEFT/KN_RIGHT/KN_ESC/KN_RETURN switch, and a scripted Input
    loop.

This post-pass asserts the shipped shape, then:

1. flattens the three gadget base prefixes into their derived structs
   (cpp2rust emits no base markers for this non-virtual shape);
2. restores the base initialisers (`GadgetClass`, `ControlClass`,
   `ToggleClass`) the translation cannot see;
3. casts every flattened base call (`Add_Tail`, `Draw_All`, `Input`,
   `Flag_To_Redraw`);
4. routes the window/surface/font/text/input closure onto the crate's
   recorders.

Usage: patch_confdlg_td_output.py IN.rs OUT.rs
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
    "    pub Peer: *mut GadgetClass,\n"
)

TOGGLE_EXTRA = (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
    "    pub IsToggleType: u32,\n"
)

TOGGLE_FIELDS = CONTROL_FIELDS + TOGGLE_EXTRA

TEXTBUTTON_EXTRA = (
    "    pub IsBlackBorder: u32,\n"
    "    pub String: *const c_char,\n"
    "    pub PrintFlags: u16,\n"
)

TEXTBUTTON_FIELDS = TOGGLE_FIELDS + TEXTBUTTON_EXTRA

RECORDER_REPLACEMENTS = (
    (r"CNC_Record_AddTail_\d+", "crate::rec_add_tail"),
    (r"CNC_Record_DrawAll_\d+", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_\d+", "crate::rec_draw_visit"),
    (r"CNC_Record_Input_\d+", "crate::rec_input"),
    (r"CNC_Record_TurnOn_\d+", "crate::rec_turn_on"),
    (r"CNC_Record_TurnOff_\d+", "crate::rec_turn_off"),
    (r"CNC_Next_Input_\d+", "crate::next_input"),
    (r"Text_String_\d+", "crate::text_string"),
    (r"String_Pixel_Width_\d+", "crate::string_pixel_width"),
    (r"Char_Pixel_Width_\d+", "crate::char_pixel_width"),
    (r"Set_Logic_Page_\d+", "crate::rec_set_logic_page"),
    (r"Call_Back_\d+", "crate::rec_call_back"),
    (r"Main_Loop_\d+", "crate::rec_main_loop"),
    (r"Hide_Mouse_\d+", "crate::rec_hide_mouse"),
    (r"Show_Mouse_\d+", "crate::rec_show_mouse"),
    (r"Dialog_Box_\d+", "crate::rec_dialog_box"),
    (r"Draw_Caption_\d+", "crate::rec_caption"),
    (r"Format_Window_String_\d+", "crate::rec_format_window_string"),
)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_confdlg_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_confdlg_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"ConfirmationClass_ConfirmationClassEnum_BUTTON_YES:\s*"
        r"ConfirmationClass_ConfirmationClassEnum\s*=\s*1;",
        r"ConfirmationClass_ConfirmationClassEnum_BUTTON_NO:\s*"
        r"ConfirmationClass_ConfirmationClassEnum\s*=\s*2;",
        r"BoxStyleEnum_BOXSTYLE_GREEN_BORDER: BoxStyleEnum = 11;",
        r"GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_confdlg_td_output: the shipped value %r is missing"
                % pattern)

    call_shape = (
        ("Format_Window_String", re.compile(r"Format_Window_String_\d+\(")),
        ("Dialog_Box", re.compile(r"Dialog_Box_\d+\(x, y, width, height\)")),
        ("Draw_Caption TXT_CONFIRMATION", re.compile(
            r"Draw_Caption_\d+\(\s*217,")),
        ("Fancy_Text_Print", re.compile(r"Fancy_Text_Print_\d+\(")),
        ("Input", re.compile(r"GadgetClass::Input\(")),
        ("Draw_All", re.compile(r"GadgetClass::Draw_All\(")),
        ("TPF_6PT_GRAD", re.compile(r"\b6_u16|\(\(\(\(6\) \| \(512\)\)")),
        ("left key", re.compile(r"__v == \(4100\)")),
        ("right key", re.compile(r"__v == \(4102\)")),
        ("return key", re.compile(r"__v == \(4109\)")),
        ("escape key", re.compile(r"__v == \(4123\)")),
        ("button bit", re.compile(r"\| \(32768\)")),
        ("display width", re.compile(r"GraphicViewPortClass::Get_Width")),
        ("display height", re.compile(r"GraphicViewPortClass::Get_Height")),
        ("surface restore", re.compile(r"AllSurfaces_\d+")),
        ("yes text", re.compile(r"Text_String_\d+\(1\)")),
        ("int overload delegates", re.compile(
            r"Process_3.{0,120}Process_2\(this, \(unsafe \{ Text_String_\d+\(text\) \}\)\)", re.S)),
        ("return result", re.compile(r"return \(\(result\) != 0\);")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_confdlg_td_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 3:
        raise SystemExit(
            "patch_confdlg_td_output: expected exactly three Add_Tail calls, "
            "found %d" % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_confdlg_td_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_confdlg_td_output: expected exactly one Input call")


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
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
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass field initialisers")
    return text


def fix_gadget_constructor(text: str) -> str:
    """The raw output defines ``construct_1`` but spells the call
    ``construct_2``; the dropped spelling was the default constructor the
    normaliser removed. Rebind the call to the definition."""
    if text.count("pub unsafe fn construct_1(") != 1:
        raise SystemExit(
            "patch_confdlg_td_output: the GadgetClass constructor definition is missing")
    if text.count("GadgetClass::construct_2(") != 1:
        raise SystemExit(
            "patch_confdlg_td_output: the GadgetClass constructor call is missing")
    return text.replace("GadgetClass::construct_2(", "GadgetClass::construct_1(", 1)


def flatten_calls(text: str) -> str:
    # The `Set_Text` body calls the flattened base gate; the layouts are
    # identical, so the derived pointer is the base pointer.
    text = replace_once(
        text,
        "(unsafe { GadgetClass::Flag_To_Redraw(this) });",
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass"
        " as *mut GadgetClass) });",
        "the Set_Text Flag_To_Redraw call")

    pairs = (
        ("GadgetClass::Add_Tail(&raw mut nobtn, &mut yesbtn)",
         "GadgetClass::Add_Tail(&raw mut nobtn as *mut TextButtonClass"
         " as *mut GadgetClass, &mut yesbtn as *mut TextButtonClass"
         " as *mut GadgetClass)"),
        ("GadgetClass::Add_Tail(&raw mut dialog, &mut yesbtn)",
         "GadgetClass::Add_Tail(&raw mut dialog, &mut yesbtn"
         " as *mut TextButtonClass as *mut GadgetClass)"),
        ("GadgetClass::Add_Tail(&raw mut background, &mut yesbtn)",
         "GadgetClass::Add_Tail(&raw mut background as *mut ControlClass"
         " as *mut GadgetClass, &mut yesbtn as *mut TextButtonClass"
         " as *mut GadgetClass)"),
        ("GadgetClass::Draw_All(&raw mut yesbtn, true)",
         "GadgetClass::Draw_All(&raw mut yesbtn as *mut TextButtonClass"
         " as *mut GadgetClass, true)"),
        ("GadgetClass::Input(&raw mut yesbtn)",
         "GadgetClass::Input(&raw mut yesbtn as *mut TextButtonClass"
         " as *mut GadgetClass)"),
    )
    for old_call, new_call in pairs:
        text = replace_once(text, old_call, new_call, old_call)

    # The button-array navigation re-points through the flattened base.
    old_redraw = ("GadgetClass::Flag_To_Redraw(&raw mut "
                  "(*buttons[(curbutton) as usize]))")
    if text.count(old_redraw) != 4:
        raise SystemExit(
            "patch_confdlg_td_output: expected four button Flag_To_Redraw calls, "
            "found %d" % text.count(old_redraw))
    text = text.replace(
        old_redraw,
        "GadgetClass::Flag_To_Redraw(&raw mut "
        "(*buttons[(curbutton) as usize]) as *mut TextButtonClass"
        " as *mut GadgetClass)")
    return text


def route_closure(text: str) -> str:
    # The two `Fancy_Text_Print` overloads take different first arguments: the
    # colour-setup call passes the int id `0`, the message call passes the
    # buffer pointer. Route each to its own recorder so the arity matches.
    text = text.replace("Fancy_Text_Print_18(", "crate::rec_text_print_int(")
    text = text.replace("Fancy_Text_Print_26(", "crate::rec_text_print_str(")
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    # The display page, the surface monitor, the game mode and the font
    # globals are crate statics; the generated access strips down to the
    # shipped expression.
    text = text.replace(
        "std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)",
        "crate::seen_buff()")
    text = text.replace(
        "std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_3)",
        "crate::ALL_SURFACES")
    text = text.replace("(*crate::ALL_SURFACES)", "(crate::ALL_SURFACES)")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))",
        "(crate::FONT_HEIGHT)")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_5))",
        "(crate::FONT_Y_SPACING)")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0))",
        "(crate::GAME_TO_PLAY)")

    for leftover in ("FontHeight_4", "FontYSpacing_5", "SeenBuff_1",
                     "AllSurfaces_3", "GameToPlay_0", "Text_String_",
                     "String_Pixel_Width_", "Char_Pixel_Width_",
                     "CNC_Record_", "CNC_Next_Input_", "Set_Logic_Page_",
                     "Dialog_Box_", "Draw_Caption_", "Fancy_Text_Print_",
                     "Format_Window_String_", "Call_Back_", "Main_Loop_",
                     "Hide_Mouse_", "Show_Mouse_"):
        if leftover in text:
            raise SystemExit(
                "patch_confdlg_td_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("Usage: patch_confdlg_td_output.py IN.rs OUT.rs")
        return 2
    inp = Path(sys.argv[1])
    out = Path(sys.argv[2])

    text = inp.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = fix_gadget_constructor(text)
    text = flatten_calls(text)
    text = route_closure(text)
    out.write_text(text)
    print("patch_confdlg_td_output: assertions passed, wrote %s" % out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
