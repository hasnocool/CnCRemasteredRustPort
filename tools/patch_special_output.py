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
(``TXT_OK`` 37, ``TXT_CANCEL`` 27, ``TXT_EASY`` 469, ``TXT_HARD`` 470,
``TXT_NORMAL`` 471, ``TXT_DIFFICULTY`` 472), the flag bits
(``TPF_6PT_GRAD`` 6, ``TPF_NOSHADOW`` 16, ``TPF_DROPSHADOW`` 32,
``TPF_CENTER`` 256, ``TPF_RIGHT`` 512, ``TPF_MEDIUM_COLOR`` 4096,
``TPF_BRIGHT_COLOR`` 8192, ``TPF_USE_GRAD_PAL`` 16384), the colour
(``TBLACK`` 0), the dialog colour indices (``PCOLOR_GREY`` 6,
``PCOLOR_DIALOG_BLUE`` 10) and the keys (``KN_ESC`` 27, ``KN_RETURN``
13, ``BUTTON_FLAG`` 32768).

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
    "    pub IsFocused: u32,\n"
    "    pub Next: *mut GadgetClass,\n"
    "    pub Prev: *mut GadgetClass,\n"
    "    pub CNC_Kind: u32,\n"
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
    "    pub PrintFlags: u16,\n"
    "    pub IsBlackBorder: u32,\n"
    "    pub TextID: i32,\n"
)

EDIT_FIELDS = CONTROL_FIELDS + (
    "    pub TextFlags: u16,\n"
    "    pub EditFlags: EditStyle,\n"
    "    pub String: *mut c_char,\n"
    "    pub MaxLength: i32,\n"
    "    pub Length: i32,\n"
    "    pub Color: *mut RemapControlType,\n"
)

GAUGE_FIELDS = CONTROL_FIELDS + (
    "    pub IsColorized: u32,\n"
    "    pub HasThumb: u32,\n"
    "    pub IsHorizontal: u32,\n"
    "    pub MaxValue: i32,\n"
    "    pub CurValue: i32,\n"
)

SLIDER_FIELDS = GAUGE_FIELDS

STATIC_ACCESSORS = {
    "SeenBuff": "seen_buff",
    "LogicPage": "logic_page",
    "CNC_ColorScheme": "color_scheme",
    "Rule": "rule",
    "ColorRemaps": "color_remaps",
    "FontPtr": "font_ptr",
    "GradFont6Ptr": "grad_font6_ptr",
    "FontHeight": "font_height",
    "FontYSpacing": "font_y_spacing",
    "FontXSpacing": "font_xspacing",
    "AllSurfaces": "all_surfaces",
}

RECORDER_REPLACEMENTS = (
    ("CNC_Special_Push", "crate::push_event"),
    ("CNC_Next_Input", "crate::next_input"),
    ("CNC_Special_Font_Height", "crate::special_font_height"),
    ("CNC_Special_Font_YSpacing", "crate::special_font_yspacing"),
    ("CNC_Special_Font_XSpacing", "crate::special_font_xspacing"),
    ("Char_Pixel_Width", "crate::char_pixel_width"),
    ("String_Pixel_Width", "crate::string_pixel_width"),
    ("Text_String", "crate::text_string"),
    ("Conquer_Clip_Text_Print", "crate::conquer_clip_text_print"),
    ("Conditional_Hide_Mouse", "crate::conditional_hide_mouse"),
    ("Conditional_Show_Mouse", "crate::conditional_show_mouse"),
    ("Draw_Box", "crate::draw_box"),
    ("Dialog_Box", "crate::dialog_box"),
    ("Draw_Caption", "crate::draw_caption"),
    ("Format_Window_String", "crate::format_window_string"),
    ("Hide_Mouse", "crate::hide_mouse"),
    ("Set_Logic_Page", "crate::set_logic_page"),
    ("Show_Mouse", "crate::show_mouse"),
    ("Call_Back", "crate::call_back"),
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
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n|\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_special_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"const anon_0_TPF_6PT_GRAD: anon_0 = 6;",
        r"const anon_0_TPF_NOSHADOW: anon_0 = 16;",
        r"const anon_0_TPF_DROPSHADOW: anon_0 = 32;",
        r"const anon_0_TPF_CENTER: anon_0 = 256;",
        r"const anon_0_TPF_RIGHT: anon_0 = 512;",
        r"const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;",
        r"const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;",
        r"const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;",
        r"const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;",
        r"const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;",
        r"const CNC_Special_EventKind_CNC_EV_GADGET: CNC_Special_EventKind = 3;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_special_output: the shipped value %r is missing" % pattern)

    fixed = (
        ("TXT_OK", re.compile(r"\(btext\) == \(0\)", re.S), re.compile(r"btext = 37;")),
        ("TXT_DIFFICULTY", re.compile(r"Text_String_\d+\(472\)"), None),
        ("TXT_HARD", re.compile(r"Fancy_Text_Print_\d+\(\s*470,"), None),
        ("TXT_EASY", re.compile(r"Fancy_Text_Print_\d+\(\s*469,"), None),
        ("TXT_NORMAL", re.compile(r"Fancy_Text_Print_\d+\(\s*471,"), None),
        ("fine difficulty", re.compile(r"Rule_\d+\)\)\.IsFineDifficulty"), None),
        ("escape key", re.compile(r"__v == \(27\)"), None),
        ("return key", re.compile(r"__v == \(?13\)?"), None),
        ("button flag", re.compile(r"\(32768\)"), None),
        ("password buffer", re.compile(r"pbuffer_\d+_get_mut\(\)"), None),
        ("Init flags", re.compile(r"IsTGrowth = \(true as u32\)"), None),
        ("password paint", re.compile(r"cnc_strlen\(text\)"), None),
        ("colour remaps", re.compile(r"ColorRemaps_\d+"), None),
        ("dialog box", re.compile(r"Dialog_Box_\d+\(x, y, width, height\)"), None),
        ("caption", re.compile(r"Draw_Caption_\d+\(caption, x, y, width\)"), None),
        ("slider maximum", re.compile(r"slider\.Set_Maximum\(5\)"), None),
        ("slider value", re.compile(r"slider\.Set_Value\(2\)"), None),
        ("event push", re.compile(r"CNC_Special_Push_\d+\("), None),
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
    if text.count(".Input()") != 2:
        raise SystemExit(
            "patch_special_output: expected two Input calls, found %d"
            % text.count(".Input()"))


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "EditClass", EDIT_FIELDS)
    text = replace_struct(text, "PWEditClass", EDIT_FIELDS)
    text = replace_struct(text, "GaugeClass", GAUGE_FIELDS)
    text = replace_struct(text, "SliderClass", SLIDER_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    text = replace_once(
        text,
        "        (&raw mut (*this).String).write(std::ptr::null());",
        "        ControlClass::construct(this as *mut TextButtonClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (*this).IsPressed = 0_u32;\n"
        "        (*this).IsOn = 0_u32;\n"
        "        (*this).IsToggleType = 0_u32;\n"
        "        (&raw mut (*this).String).write(std::ptr::null());",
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
        "            EditStyle_ALPHANUMERIC);\n"
        "    }\npub unsafe fn Draw_Text",
        "the PWEditClass construction")

    text = replace_once(
        text,
        "        (&raw mut (*this).MaxValue).write(0_i32);",
        "        ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 7_u32, 1_i32);\n"
        "        (&raw mut (*this).MaxValue).write(0_i32);",
        "the GaugeClass field initialisers")

    text = replace_once(
        text,
        "        (*this).IsColorized = 0_u32;",
        "        GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,\n"
        "            id, x, y, w, h);\n"
        "        (*this).IsColorized = 0_u32;",
        "the SliderClass construction")
    return text


def flatten_calls(text: str) -> str:
    # The obscured paint fills its local staging buffer.
    text = text.replace(
        "let buffer: [c_char; 80] = [(0 as c_char); 80];",
        "let mut buffer: [c_char; 80] = [(0 as c_char); 80];")

    # cpp2rust dropped the inline GadgetClass::Has_Focus body.
    text = replace_once(
        text,
        "pub unsafe fn Flag_To_Redraw(this: *mut Self) {\n"
        "        (*this).IsToRepaint = (true as u32);\n"
        "    }",
        "pub unsafe fn Flag_To_Redraw(this: *mut Self) {\n"
        "        (*this).IsToRepaint = (true as u32);\n"
        "    }\n"
        "pub unsafe fn Has_Focus(this: *mut Self) -> bool {\n"
        "        (*this).IsFocused != 0\n"
        "    }",
        "the GadgetClass::Has_Focus body")
    text = text.replace(
        "self.Has_Focus()",
        "GadgetClass::Has_Focus(self as *mut Self as *mut GadgetClass)")

    # Base-call casts for the flattened hierarchies.
    text = text.replace(
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this as *mut GadgetClass)")
    text = text.replace(
        "GadgetClass::Flag_To_Redraw((self as *mut EditClass))",
        "GadgetClass::Flag_To_Redraw(self as *mut EditClass as *mut GadgetClass)")
    text = text.replace(
        "GadgetClass::Flag_To_Redraw((self as *mut GaugeClass))",
        "GadgetClass::Flag_To_Redraw(self as *mut GaugeClass as *mut GadgetClass)")

    # Recursive self-calls cpp2rust emitted for base methods.
    text = text.replace(
        "self.Draw_Me(forced)",
        "(*(self as *mut Self as *mut GadgetClass)).Draw_Me(forced)")
    text = text.replace(
        "self.Set_Focus()",
        "(*(self as *mut Self as *mut GadgetClass)).Set_Focus()")
    text = text.replace(
        "self.Set_Maximum(value)",
        "(*(self as *mut Self as *mut GaugeClass)).Set_Maximum(value)")
    text = text.replace(
        "self.Set_Value(value)",
        "(*(self as *mut Self as *mut GaugeClass)).Set_Value(value)")
    text = text.replace(
        "self.Draw_Text(_text)",
        "(*(self as *mut Self as *mut PWEditClass)).Draw_Text(_text)")
    text = text.replace(
        "slider.Get_Value()",
        "(*( &raw mut slider as *mut GaugeClass)).Get_Value()")

    # Draw_All dispatches on the gadget kind (the PWEdit paint is kind 6).
    text = replace_once(
        text,
        "            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });",
        "            let mut redrew: i32 = (unsafe {\n"
        "                if (*gadget).CNC_Kind == 6 {\n"
        "                    (*(gadget as *mut EditClass)).Draw_Me((forced as i32))\n"
        "                } else if (*gadget).CNC_Kind == 3 {\n"
        "                    (*(gadget as *mut TextButtonClass)).Draw_Me((forced as i32))\n"
        "                } else {\n"
        "                    (*gadget).Draw_Me((forced as i32))\n"
        "                }\n"
        "            });",
        "the Draw_All dispatch")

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
    text = replace_once(
        text,
        "button2.Set_Focus()",
        "(*( &raw mut button2 as *mut EditClass)).Set_Focus()",
        "the password edit focus")
    text = replace_once(
        text,
        "GadgetClass::Flag_To_Redraw(&raw mut button2)",
        "GadgetClass::Flag_To_Redraw(&raw mut button2 as *mut PWEditClass as *mut GadgetClass)",
        "the password edit redraw")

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

    # The crate ABI reaches these private inherent methods.
    text = re.sub(r"(?<!pub )unsafe fn (Draw_Me|Set_Focus|Input|Draw_Text)\b",
                  r"pub unsafe fn \1", text)
    return text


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
    text = text.replace(", Box::new([])", "")
    text = text.replace("Box::new([]),", "")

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
                     "SeenBuff_3", "LogicPage_4", "CNC_ColorScheme_5",
                     "ColorRemaps_6", "FontPtr_7", "GradFont6Ptr_8",
                     "FontHeight_9", "FontYSpacing_10", "Rule_13",
                     "CNC_Special_Push_", "CNC_Next_Input_",
                     "CNC_Special_Font_", "Text_String_", "String_Pixel_Width_",
                     "Char_Pixel_Width_", "Conquer_Clip_Text_Print_",
                     "Conditional_Hide_Mouse_", "Conditional_Show_Mouse_",
                     "Draw_Box_", "Set_Logic_Page_", "Call_Back_", "Hide_Mouse_",
                     "Show_Mouse_", "Dialog_Box_", "Draw_Caption_",
                     "Fancy_Text_Print_", "Format_Window_String_", "Box::new"):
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
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_special_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
