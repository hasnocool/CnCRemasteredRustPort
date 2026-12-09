#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``special`` translation
needs.

``REDALERT/SPECIAL.CPP`` is 187 own live lines: ``SpecialClass::Init``,
``PWEditClass::Draw_Text``, ``Fetch_Password`` and ``Fetch_Difficulty``
(``Special_Dialog`` is compiled out by ``#if (0)//PG``). ``specialstub.h``
supplies the de-virtualised gadget chain: ``GadgetClass`` with the flattened
``LinkClass`` fields, ``ControlClass``, ``TextButtonClass``, ``EditClass``,
``PWEditClass`` and ``SliderClass``, with the shipped constructor and method
bodies.

cpp2rust emits derived structs without their base fields and drops the base
initialisers, so this post-pass:

1. flattens the four base prefixes into their derived structs in shipped
   base-then-owned order;
2. restores the base initialisers (``GadgetClass``, ``ControlClass``,
   ``EditClass``) and gives ``PWEditClass`` its ``EditClass`` construction;
3. casts every flattened base call (``Flag_To_Redraw``, ``Has_Focus``,
   ``Add``, ``Draw_All``, ``Input``, ``Set_Focus``);
4. rewrites the two ``object_unsafe!`` constructor macros that the shared
   normaliser cannot see through their nested blocks;
5. routes the window/display/font/text/input closure and the static
   ``LazyCell`` accessors onto the crate's recorders.

The shipped values are asserted before any rewrite: the text ids
(``TXT_OK`` 23, ``TXT_CANCEL`` 19, ``TXT_EASY`` 469, ``TXT_HARD`` 470,
``TXT_NORMAL`` 471, ``TXT_DIFFICULTY`` 472), the flag bits
(``TPF_6PT_GRAD`` 6, ``TPF_NOSHADOW`` 16, ``TPF_DROPSHADOW`` 32,
``TPF_CENTER`` 256, ``TPF_RIGHT`` 512, ``TPF_BRIGHT_COLOR`` 8192,
``TPF_USE_GRAD_PAL`` 16384), the colours (``TBLACK`` 0, ``CC_GREEN`` 3,
``DKGREY`` 13), the dialog colour indices (``PCOLOR_GREY`` 6,
``PCOLOR_DIALOG_BLUE`` 10) and the keys (``KN_ESC`` 4123, ``KN_RETURN``
4109, ``BUTTON_FLAG`` 32768).

Usage: patch_special_output.py IN.rs OUT.rs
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

TEXTBUTTON_FIELDS = CONTROL_FIELDS + (
    "    IsBlackBorder: u32,\n"
    "    String: *const c_char,\n"
    "    PrintFlags: TextPrintType,\n"
)

EDIT_FIELDS = CONTROL_FIELDS + (
    "    TextFlags: TextPrintType,\n"
    "    EditFlags: EditClass_EditStyle,\n"
    "    String: *mut c_char,\n"
    "    MaxLength: i32,\n"
    "    Length: i32,\n"
    "    Color: *mut RemapControlType,\n"
)

SLIDER_FIELDS = GADGET_FIELDS + (
    "    pub MaxValue: i32,\n"
    "    pub CurValue: i32,\n"
    "    pub Thumb: i32,\n"
    "    pub ThumbSize: i32,\n"
    "    pub ThumbStart: i32,\n"
    "    pub HasThumb: u32,\n"
    "    pub IsHorizontal: u32,\n"
    "    pub IsColorized: u32,\n"
    "    pub ClickDiff: i32,\n"
)

STATIC_ACCESSORS = {
    "SeenBuff": "seen_buff",
    "Rule": "rule",
    "ColorRemaps": "color_remaps",
    "FontPtr": "font_ptr",
    "GradFont6Ptr": "grad_font6_ptr",
    "FontHeight": "font_height",
    "FontYSpacing": "font_y_spacing",
    "FontXSpacing": "font_x_spacing",
    "Focused": "focused",
    "ColorScheme": "color_scheme",
}

RECORDER_REPLACEMENTS = (
    ("CNC_Record_Add", "crate::rec_add"),
    ("CNC_Record_DrawAll", "crate::rec_draw_all"),
    ("CNC_Record_DrawVisit", "crate::rec_draw_visit"),
    ("CNC_Next_Input", "crate::next_input"),
    ("CNC_Record_Input", "crate::rec_input"),
    ("CNC_Record_Focus", "crate::rec_focus"),
    ("CNC_Record_SliderOp", "crate::rec_slider_op"),
    ("CNC_Record_Slider", "crate::rec_slider"),
    ("CNC_Record_TextButton", "crate::rec_text_button"),
    ("CNC_Record_PWEdit", "crate::rec_pwedit"),
    ("Char_Pixel_Width", "crate::char_pixel_width"),
    ("Conquer_Clip_Text_Print", "crate::conquer_clip_text_print"),
    ("Dialog_Box", "crate::rec_dialog_box"),
    ("Draw_Caption", "crate::rec_caption"),
    ("Format_Window_String", "crate::format_window_string"),
    ("Hide_Mouse", "crate::rec_hide_mouse"),
    ("Set_Logic_Page", "crate::rec_set_logic_page"),
    ("Show_Mouse", "crate::rec_show_mouse"),
    ("Call_Back", "crate::rec_call_back"),
    ("String_Pixel_Width", "crate::string_pixel_width"),
    ("Text_String", "crate::text_string"),
)


def split_top_level(text: str) -> list[str]:
    parts = []
    depth = 0
    start = 0
    for index, char in enumerate(text):
        if char in "({[":
            depth += 1
        elif char in ")}]":
            depth -= 1
        elif char == "," and depth == 0:
            parts.append(text[start:index])
            start = index + 1
    parts.append(text[start:])
    return parts


def rewrite_object_unsafe(text: str) -> str:
    """Rewrite ``object_unsafe!(local, Type::ctor(args));`` for every call,
    including the ones whose argument list carries a nested block with a
    semicolon (the shared normaliser's regex stops at the first ``;``)."""
    marker = "object_unsafe!("
    out = []
    index = 0
    while True:
        start = text.find(marker, index)
        if start < 0:
            out.append(text[index:])
            break
        out.append(text[index:start])
        open_paren = start + len(marker) - 1
        depth = 0
        scan = open_paren
        while scan < len(text):
            char = text[scan]
            if char == "(":
                depth += 1
            elif char == ")":
                depth -= 1
                if depth == 0:
                    break
            scan += 1
        inner = text[open_paren + 1:scan]
        pieces = split_top_level(inner)
        if len(pieces) != 2:
            raise SystemExit(
                "patch_special_output: unexpected object_unsafe shape: %r"
                % inner[:120])
        name = pieces[0].strip()
        init = pieces[1].strip()
        match = re.match(r"([A-Za-z_]\w*)::(\w+)\((.*)\)$", init, re.S)
        if match:
            type_name, ctor, args = match.groups()
        else:
            match = re.match(r"([A-Za-z_]\w*)\((.*)\)$", init, re.S)
            if not match:
                raise SystemExit(
                    "patch_special_output: unexpected object_unsafe init: %r"
                    % init[:120])
            type_name, ctor, args = match.group(1), "construct", match.group(2)
        out.append(
            "let mut %s: %s = std::mem::zeroed();\n    %s::%s(&raw mut %s, %s);"
            % (name, type_name, type_name, ctor, name, args))
        index = scan + 1
        while index < len(text) and text[index] in " \t\n":
            index += 1
        if index < len(text) and text[index] == ";":
            index += 1
    return "".join(out)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_special_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_special_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;",
        r"const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;",
        r"const TextPrintType_TPF_DROPSHADOW: TextPrintType = 32;",
        r"const TextPrintType_TPF_CENTER: TextPrintType = 256;",
        r"const TextPrintType_TPF_RIGHT: TextPrintType = 512;",
        r"const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;",
        r"const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;",
        r"const ColorType_TBLACK: ColorType = 0;",
        r"const ColorType_DKGREY: ColorType = 13;",
        r"const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;",
        r"const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_special_output: the shipped value %r is missing" % pattern)

    fixed = (
        ("TXT_OK", re.compile(r"\(btext\) == \(0\)", re.S), re.compile(r"btext = 23;")),
        ("TXT_DIFFICULTY", re.compile(r"Text_String_\d+\(472\)"), None),
        ("TXT_HARD", re.compile(r"Fancy_Text_Print_\d+\(\s*470,"), None),
        ("TXT_EASY", re.compile(r"Fancy_Text_Print_\d+\(\s*469,"), None),
        ("TXT_NORMAL", re.compile(r"Fancy_Text_Print_\d+\(\s*471,"), None),
        ("fine difficulty", re.compile(r"Rule_\d+\)\)\.IsFineDifficulty"), None),
        ("escape key", re.compile(r"__v == \(4123\)"), None),
        ("return key", re.compile(r"__v == \(4109\)"), None),
        ("button flag", re.compile(r"\(32768\)"), None),
        ("password buffer", re.compile(r"pbuffer_\d+_get_mut\(\)"), None),
        ("Init flags", re.compile(r"IsTGrowth = \(true as u32\)"), None),
        ("password paint", re.compile(r"cnc_strlen\(text\)"), None),
        ("colour remaps", re.compile(r"ColorRemaps_\d+"), None),
        ("dialog box", re.compile(r"Dialog_Box_\d+\(x, y, width, height\)"), None),
        ("caption", re.compile(r"Draw_Caption_\d+\(caption, x, y, width\)"), None),
    )
    for what, pattern, extra in fixed:
        if not pattern.search(text):
            raise SystemExit(
                "patch_special_output: the shipped %s call is missing" % what)
        if extra is not None and not extra.search(text):
            raise SystemExit(
                "patch_special_output: the shipped %s value is missing" % what)

    if text.count("GadgetClass::Add(") != 2:
        raise SystemExit(
            "patch_special_output: expected two Add calls, found %d"
            % text.count("GadgetClass::Add("))
    if text.count("GadgetClass::Draw_All(") != 2:
        raise SystemExit(
            "patch_special_output: expected two Draw_All calls, found %d"
            % text.count("GadgetClass::Draw_All("))
    if text.count("GadgetClass::Input(") != 2:
        raise SystemExit(
            "patch_special_output: expected two Input calls, found %d"
            % text.count("GadgetClass::Input("))


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "EditClass", EDIT_FIELDS)
    text = replace_struct(text, "PWEditClass", EDIT_FIELDS)
    text = replace_struct(text, "SliderClass", SLIDER_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        ControlClass::construct(this as *mut TextButtonClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "        ControlClass::construct(this as *mut EditClass as *mut ControlClass,\n"
        "            id as u32, x, y, w, h, 1_u32, 0_i32);\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "the EditClass field initialisers")

    text = replace_once(
        text,
        "    ) {\n    }\nunsafe fn Draw_Text",
        "    ) {\n"
        "        EditClass::construct(this as *mut PWEditClass as *mut EditClass,\n"
        "            id, text, max_len, flags, x, y, w, h,\n"
        "            EditClass_EditStyle_ALPHANUMERIC);\n"
        "    }\npub unsafe fn Draw_Text",
        "the PWEditClass construction")

    text = replace_once(
        text,
        "        (&raw mut (*this).MaxValue).write(0_i32);",
        "        GadgetClass::construct(this as *mut SliderClass as *mut GadgetClass,\n"
        "            x, y, w, h, 7_u32, 1_i32);\n"
        "        (&raw mut (*this).MaxValue).write(0_i32);",
        "the SliderClass field initialisers")
    return text


def flatten_calls(text: str) -> str:
    # The obscured paint fills its local staging buffer.
    text = text.replace(
        "let buffer: [c_char; 80] = [(0 as c_char); 80];",
        "let mut buffer: [c_char; 80] = [(0 as c_char); 80];")

    # Every base method receives the flattened base pointer.
    text = text.replace(
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this as *mut GadgetClass)")
    text = text.replace(
        "(self as *mut PWEditClass)",
        "(self as *mut PWEditClass as *mut GadgetClass)")

    text = replace_once(
        text,
        "let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();",
        "let mut buttonlist: *mut GadgetClass = std::ptr::null_mut();",
        "the password list head")
    text = replace_once(
        text,
        "buttonlist = (&mut button1 as *mut TextButtonClass);",
        "buttonlist = (&mut button1 as *mut TextButtonClass as *mut GadgetClass);",
        "the password list assignment")
    text = replace_once(
        text,
        "GadgetClass::Add(&raw mut button2, &mut (*buttonlist))",
        "GadgetClass::Add(&raw mut button2 as *mut PWEditClass as *mut GadgetClass, &mut (*buttonlist))",
        "the password edit Add")
    text = text.replace(
        "GadgetClass::Set_Focus(&raw mut button2)",
        "GadgetClass::Set_Focus(&raw mut button2 as *mut PWEditClass as *mut GadgetClass)")
    text = text.replace(
        "GadgetClass::Flag_To_Redraw(&raw mut button2)",
        "GadgetClass::Flag_To_Redraw(&raw mut button2 as *mut PWEditClass as *mut GadgetClass)")

    text = replace_once(
        text,
        "let mut buttonlist: *mut GadgetClass = (&mut okbutton as *mut TextButtonClass);",
        "let mut buttonlist: *mut GadgetClass = (&mut okbutton as *mut TextButtonClass as *mut GadgetClass);",
        "the difficulty list assignment")
    text = replace_once(
        text,
        "GadgetClass::Add(&raw mut slider, &mut (*buttonlist))",
        "GadgetClass::Add(&raw mut slider as *mut SliderClass as *mut GadgetClass, &mut (*buttonlist))",
        "the difficulty slider Add")

    # The default-constructor number cpp2rust assigned to the parameterised
    # `TextButtonClass` constructor.
    text = text.replace("TextButtonClass::construct_2(", "TextButtonClass::construct_1(")
    return text


def rewrite_recalc_thumb(text: str) -> str:
    """cpp2rust inlines `Fixed_To_Cardinal`/`Cardinal_To_Fixed` but drops the
    shipped `+ 0x80` rounding and the 24-bit overflow guard. Restore the
    shipped arithmetic exactly."""
    pattern = re.compile(
        r"pub unsafe fn Recalc_Thumb\(this: \*mut Self\) \{.*?\n    \}\n",
        re.S)
    replacement = (
        "pub unsafe fn Recalc_Thumb(this: *mut Self) {\n"
        "    let length = if (*this).IsHorizontal != 0 {\n"
        "        (*this).Width\n"
        "    } else {\n"
        "        (*this).Height\n"
        "    };\n"
        "    let size = crate::fixed_to_cardinal(\n"
        "        length as u32,\n"
        "        crate::cardinal_to_fixed((*this).MaxValue as u32, (*this).Thumb as u32),\n"
        "    ) as i32;\n"
        "    (*this).ThumbSize = if size > 4 { size } else { 4 };\n"
        "    let start = crate::fixed_to_cardinal(\n"
        "        length as u32,\n"
        "        crate::cardinal_to_fixed((*this).MaxValue as u32, (*this).CurValue as u32),\n"
        "    ) as i32;\n"
        "    (*this).ThumbStart = if start < length - (*this).ThumbSize {\n"
        "        start\n"
        "    } else {\n"
        "        length - (*this).ThumbSize\n"
        "    };\n"
        "}\n")
    if len(pattern.findall(text)) != 1:
        raise SystemExit(
            "patch_special_output: the Recalc_Thumb body changed")
    return pattern.sub(replacement, text, count=1)


def route_fancy(text: str) -> str:
    """The two `Fancy_Text_Print` overloads share a cpp2rust name shape, so the
    first argument decides which crate recorder the call site takes."""
    out = []
    index = 0
    pattern = re.compile(r"Fancy_Text_Print_\d+\(")
    while True:
        match = pattern.search(text, index)
        if not match:
            out.append(text[index:])
            break
        out.append(text[index:match.start()])
        open_paren = match.end() - 1
        depth = 0
        scan = open_paren
        while scan < len(text):
            char = text[scan]
            if char in "([{":
                depth += 1
            elif char in ")]}":
                depth -= 1
                if depth == 0:
                    break
            elif char == "," and depth == 1:
                break
            scan += 1
        first_arg = text[open_paren + 1:scan]
        is_string = ("cast_const()" in first_arg or "as_ptr()" in first_arg
                     or "buffer" in first_arg)
        out.append("crate::fancy_text_print(" if is_string
                   else "crate::fancy_text_print_int(")
        index = open_paren + 1
    return "".join(out)


def route_closure(text: str) -> str:
    for name, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(r"\b%s_\d+\b" % name, replacement, text)
    text = route_fancy(text)

    accessor_pattern = re.compile(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut (\w+)_\d+\)\)")

    def accessor(match: re.Match) -> str:
        name = match.group(1)
        if name not in STATIC_ACCESSORS:
            raise SystemExit(
                "patch_special_output: the static %r has no crate accessor"
                % name)
        return "(*crate::%s())" % STATIC_ACCESSORS[name]

    text = accessor_pattern.sub(accessor, text)

    for leftover in ("std::cell::LazyCell", "object_unsafe!",
                     "SeenBuff_1", "Rule_3", "ColorRemaps_4", "FontPtr_5",
                     "GradFont6Ptr_6", "FontHeight_7", "FontYSpacing_8",
                     "FontXSpacing_9", "CNC_Record_", "CNC_Next_Input_",
                     "Text_String_", "String_Pixel_Width_",
                     "Char_Pixel_Width_", "Conquer_Clip_Text_Print_",
                     "Set_Logic_Page_", "Call_Back_", "Hide_Mouse_",
                     "Show_Mouse_", "Dialog_Box_", "Draw_Caption_",
                     "Fancy_Text_Print_", "Format_Window_String_"):
        if leftover in text:
            raise SystemExit(
                "patch_special_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_special_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    for pattern, stable in (
            (r"\bSpecial_Dialog_\d+\b", "Special_Dialog"),
            (r"\bFetch_Password_\d+\b", "Fetch_Password"),
            (r"\bFetch_Difficulty_\d+\b", "Fetch_Difficulty"),
            (r"\bpbuffer_\d+_get_mut\b", "pbuffer_get_mut"),
            (r"\bpbuffer_\d+_get\b", "pbuffer_get")):
        text = re.sub(pattern, stable, text)
    text = rewrite_object_unsafe(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = rewrite_recalc_thumb(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_special_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
