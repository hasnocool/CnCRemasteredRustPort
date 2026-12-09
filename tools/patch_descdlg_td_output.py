#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``DescriptionClass``
translation needs.

``TIBERIANDAWN/DESCDLG.CPP`` is 68 own live lines whose only definition is
``DescriptionClass::Process``. The dialog class is plain; the work is the
gadget list built inside ``Process``. ``descdlgstub.h`` supplies the closure:
``GadgetClass`` (with ``LinkClass`` flattened into it), ``ControlClass``,
``ToggleClass``, ``TextButtonClass`` and ``EditClass``, with the Tiberian Dawn
constructor bodies, the shipped ``Add_Tail``/``Draw_All``/``Draw_Me`` bodies,
the ``AllSurfaces.SurfacesRestored`` redraw, and a scripted key source in
place of the game input loop.

cpp2rust does not emit the base/derived markers that
``normalize_cpp2rust.py`` hoists fields from, so this post-pass performs the
same flatten at the Rust level for the four derived gadget classes, then
restores the base initialisers the translation cannot see:

1. **The flattened prefixes.** ``ControlClass`` gets the whole
   ``GadgetClass`` prefix; ``ToggleClass`` gets ``ControlClass``'s; and
   ``TextButtonClass``/``EditClass`` get theirs. The field order is the shipped
   base-then-owned order, so a derived pointer is a valid base pointer.
2. **The base initialisers.** The raw ``construct`` functions only initialise
   the struct's own fields. Each gets its shipped base-constructor call,
   transcribed: ``ControlClass`` -> ``GadgetClass``; ``ToggleClass`` ->
   ``ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)``;
   ``TextButtonClass`` -> ``ToggleClass(id, x, y, w, h)``; ``EditClass`` ->
   ``ControlClass(id, x, y, w, h, LEFTPRESS)``.
3. **The qualified base calls.** The flattened layout is identical, so the
   ``GadgetClass::Flag_To_Redraw`` calls inside the two ``Set_Text`` bodies and
   every ``Add_Tail``/``Draw_All``/``Input`` call in ``Process`` simply cast
   the derived pointer to the base pointer.
4. **The closure.** The window layer, the display surface
   (``SeenBuff.Get_Width()``/``Get_Height()`` and
   ``AllSurfaces.SurfacesRestored``), the font measurements, the text resource
   lookup, ``strtrim`` and the input source are routed onto the crate's
   recorders; every shipped argument expression stays verbatim.

The shipped values are asserted before any rewrite: the dialog's enum
(``OPTION_X`` 48, ``OPTION_Y`` 39, ``BUTTON_Y`` 141, ``EDIT_Y`` 89,
``EDIT_W`` 180, width 216, height 122), ``WINDOW_EDITOR`` 5,
``BOXSTYLE_GREEN_BORDER`` 11, ``TXT_OK`` 37, ``TXT_CANCEL`` 27,
``TXT_MISSION_DESCRIPTION`` 217, ``TPF_6PT_GRAD`` 6, the dialog flags 1 and
16, and the switch keys ``KN_RETURN`` 0x100D (4109), ``KN_ESC`` 0x101B (4123)
and ``KN_BUTTON`` 0x8000.

Usage: patch_descdlg_td_output.py IN.rs OUT.rs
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

EDIT_EXTRA = (
    "    pub TextFlags: u16,\n"
    "    pub EditFlags: EditClass_EditStyle,\n"
    "    pub String: *mut c_char,\n"
    "    pub MaxLength: i32,\n"
    "    pub Length: i32,\n"
    "    pub Color: i32,\n"
    "    pub IsReadOnly: i32,\n"
)

EDIT_FIELDS = CONTROL_FIELDS + EDIT_EXTRA

RECORDER_REPLACEMENTS = (
    (r"CNC_Record_AddTail_\d+", "crate::rec_add_tail"),
    (r"CNC_Record_DrawAll_\d+", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_\d+", "crate::rec_draw_visit"),
    (r"CNC_Record_Input_\d+", "crate::rec_input"),
    (r"CNC_Record_EditFocus_\d+", "crate::rec_edit_focus"),
    (r"CNC_Next_Input_\d+", "crate::next_input"),
    (r"Text_String_\d+", "crate::text_string"),
    (r"Set_Window_\d+", "crate::rec_set_window"),
    (r"Set_Logic_Page_\d+", "crate::rec_set_logic_page"),
    (r"Call_Back_\d+", "crate::rec_call_back"),
    (r"Window_Hide_Mouse_\d+", "crate::rec_hide_mouse"),
    (r"Window_Box_\d+", "crate::rec_box"),
    (r"Draw_Caption_\d+", "crate::rec_caption"),
    (r"Window_Show_Mouse_\d+", "crate::rec_show_mouse"),
    (r"strtrim_\d+", "crate::strtrim"),
    (r"String_Pixel_Width_\d+", "crate::string_pixel_width"),
    (r"Char_Pixel_Width_\d+", "crate::char_pixel_width"),
)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_descdlg_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_descdlg_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"DescriptionClass_DescriptionClassEnum_OPTION_WIDTH:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*216;",
        r"DescriptionClass_DescriptionClassEnum_OPTION_HEIGHT:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*122;",
        r"DescriptionClass_DescriptionClassEnum_OPTION_X:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*48;",
        r"DescriptionClass_DescriptionClassEnum_OPTION_Y:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*39;",
        r"DescriptionClass_DescriptionClassEnum_BUTTON_Y:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*141;",
        r"DescriptionClass_DescriptionClassEnum_EDIT_Y:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*89;",
        r"DescriptionClass_DescriptionClassEnum_EDIT_W:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*180;",
        r"DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*1;",
        r"DescriptionClass_DescriptionClassEnum_BUTTON_CANCEL:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*2;",
        r"DescriptionClass_DescriptionClassEnum_BUTTON_EDIT:\s*"
        r"DescriptionClass_DescriptionClassEnum\s*=\s*3;",
        r"BoxStyleEnum_BOXSTYLE_GREEN_BORDER: BoxStyleEnum = 11;",
        r"GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;",
        r"EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_descdlg_td_output: the shipped value %r is missing"
                % pattern)

    # The call sites carry the shipped constants.
    call_shape = (
        ("Set_Window", re.compile(r"Set_Window_\d+\(\s*5,")),
        ("Window_Box", re.compile(
            r"Window_Box_\d+\(5, BoxStyleEnum_BOXSTYLE_GREEN_BORDER\)")),
        ("Draw_Caption", re.compile(r"Draw_Caption_\d+\(\s*217,")),
        ("TXT_OK", re.compile(r"TextButtonClass::construct\([^;]*?\b37\b", re.S)),
        ("TXT_CANCEL", re.compile(
            r"TextButtonClass::construct\([^;]*?\b27\b", re.S)),
        ("TPF_6PT_GRAD", re.compile(r"\b6_u16,")),
        ("edit width", re.compile(r"EDIT_W as i32\)")),
        ("return key", re.compile(r"__v == 4109")),
        ("escape key", re.compile(r"__v == 4123")),
        ("button bit", re.compile(r"\| \(32768\)")),
        ("display width", re.compile(r"GraphicViewPortClass::Get_Width")),
        ("display height", re.compile(r"GraphicViewPortClass::Get_Height")),
        ("surface restore", re.compile(r"AllSurfaces_0")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_descdlg_td_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 4:
        raise SystemExit(
            "patch_descdlg_td_output: expected exactly four Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_descdlg_td_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_descdlg_td_output: expected exactly one Input call")


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "EditClass", EDIT_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    # `ControlClass::construct` -> the shipped GadgetClass initialiser. The raw
    # constructor already takes the same eight arguments.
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

    # `EditClass::construct` -> `ControlClass(id, x, y, w, h, LEFTPRESS)`.
    text = replace_once(
        text,
        "        (&raw mut (*this).TextFlags).write(flags);",
        "        ControlClass::construct(this as *mut EditClass as *mut ControlClass,\n"
        "            id as u32, x, y, w, h, 1_u32, 0_i32);\n"
        "        (&raw mut (*this).TextFlags).write(flags);",
        "the EditClass field initialisers")
    return text


def fix_gadget_constructor(text: str) -> str:
    """The raw output defines ``construct_1`` but spells the call
    ``construct_2``; the dropped spelling was the default constructor the
    normaliser removed. Rebind the call to the definition."""
    if text.count("pub unsafe fn construct_1(") != 1:
        raise SystemExit(
            "patch_descdlg_td_output: the GadgetClass constructor definition is missing")
    if text.count("GadgetClass::construct_2(") != 1:
        raise SystemExit(
            "patch_descdlg_td_output: the GadgetClass constructor call is missing")
    return text.replace("GadgetClass::construct_2(", "GadgetClass::construct_1(", 1)


def flatten_calls(text: str) -> str:
    # The two `Set_Text` bodies call the flattened base gate; the layouts are
    # identical, so the derived pointer is the base pointer.
    old = "(unsafe { GadgetClass::Flag_To_Redraw(this) });"
    if text.count(old) != 2:
        raise SystemExit(
            "patch_descdlg_td_output: expected two flattened Flag_To_Redraw calls, "
            "found %d" % text.count(old))
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass"
        " as *mut GadgetClass) });",
        1)
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut EditClass"
        " as *mut GadgetClass) });",
        1)

    pairs = (
        ("GadgetClass::Add_Tail(&raw mut optionsbtn, &mut cancelbtn)",
         "GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass"
         " as *mut GadgetClass, &mut cancelbtn as *mut TextButtonClass"
         " as *mut GadgetClass)"),
        ("GadgetClass::Add_Tail(&raw mut optionsbtn, &mut edit)",
         "GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass"
         " as *mut GadgetClass, &mut edit as *mut EditClass"
         " as *mut GadgetClass)"),
        ("GadgetClass::Add_Tail(&raw mut optionsbtn, &mut dialog)",
         "GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass"
         " as *mut GadgetClass, &mut dialog)"),
        ("GadgetClass::Add_Tail(&raw mut optionsbtn, &mut background)",
         "GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass"
         " as *mut GadgetClass, &mut background as *mut ControlClass"
         " as *mut GadgetClass)"),
        ("GadgetClass::Draw_All(&raw mut optionsbtn, true)",
         "GadgetClass::Draw_All(&raw mut optionsbtn as *mut TextButtonClass"
         " as *mut GadgetClass, true)"),
        ("GadgetClass::Input(&raw mut optionsbtn)",
         "GadgetClass::Input(&raw mut optionsbtn as *mut TextButtonClass"
         " as *mut GadgetClass)"),
    )
    for old_call, new_call in pairs:
        text = replace_once(text, old_call, new_call, old_call)
    return text


def route_closure(text: str) -> str:
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    text = replace_once(
        text,
        "(*string.offset((0) as isize)) = (Default::default() as c_char);",
        "(*string.offset((0) as isize)) = (0 as c_char);",
        "the shipped `string[0] = NULL` assignment")

    # The display page, the surface monitor and the font globals are crate
    # statics; the generated access strips down to the shipped expression.
    text = text.replace(
        "std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4)",
        "crate::seen_buff()")
    text = text.replace(
        "std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0)",
        "crate::ALL_SURFACES")
    text = text.replace("(*crate::ALL_SURFACES)", "(crate::ALL_SURFACES)")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_1))",
        "(crate::FONT_HEIGHT)")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_2))",
        "(crate::FONT_Y_SPACING)")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_3))",
        "(crate::FONT_X_SPACING)")

    for leftover in ("FontHeight_1", "FontYSpacing_2", "FontXSpacing_3",
                     "SeenBuff_4", "AllSurfaces_0", "Text_String_",
                     "String_Pixel_Width_", "Char_Pixel_Width_",
                     "CNC_Record_", "CNC_Next_Input_", "Set_Window_",
                     "Window_Box_", "Draw_Caption_", "strtrim_"):
        if leftover in text:
            raise SystemExit(
                "patch_descdlg_td_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_descdlg_td_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = fix_gadget_constructor(text)
    text = flatten_calls(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_descdlg_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
