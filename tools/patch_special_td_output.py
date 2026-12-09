#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``Special_Dialog``
translation needs.

``TIBERIANDAWN/SPECIAL.CPP`` is 180 own live lines whose only definition is
``Special_Dialog``. The dialog class is ``SpecialClass`` (``SPECIAL.H``); the
work is the gadget list built inside the dialog, the checkbox painting and the
option table's static entries. ``specialstub.h`` supplies the closure:
``GadgetClass`` (with ``LinkClass`` flattened into it), ``ControlClass``,
``ToggleClass``, ``TextButtonClass``, ``CheckBoxClass`` and the special-flags
``EventClass``, with the Tiberian Dawn constructor bodies, the shipped
``Add``/``Draw_All``/``Draw_Me`` bodies, ``Turn_On``/``Turn_Off``, the
``AllSurfaces.SurfacesRestored`` redraw, and a scripted key source in place of
the game input loop.

cpp2rust does not emit the base/derived markers ``normalize_cpp2rust.py``
hoists fields from, so this post-pass performs the same flatten at the Rust
level for the four derived gadget classes, then restores the base initialisers
the translation cannot see:

1. **The flattened prefixes.** ``ControlClass`` gets the whole
   ``GadgetClass`` prefix; ``ToggleClass`` gets ``ControlClass``'s; and
   ``TextButtonClass``/``CheckBoxClass`` get theirs. The field order is the
   shipped base-then-owned order, so a derived pointer is a valid base
   pointer.
2. **The base initialisers.** ``ControlClass`` -> ``GadgetClass``;
   ``ToggleClass`` -> ``ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE,
   true)``; ``TextButtonClass`` -> ``ToggleClass(id, x, y, w, h)``;
   ``CheckBoxClass`` -> ``ToggleClass(id, x, y, 7, 7)``.
3. **The qualified base calls and the virtual dispatch.**
   ``GadgetClass::Flag_To_Redraw``/``Add`` receive the flattened pointer, and
   ``Draw_All`` dispatches ``CNC_Kind == 5`` to the shipped
   ``CheckBoxClass::Draw_Me`` (``CHECKBOX.CPP:58-67``) instead of the base
   gate.
4. **The closure.** The window/display layer, the display surface, the map,
   the hidden page, the event queue, the font measurements, the text lookup
   and the input source are routed onto the crate's recorders; every shipped
   argument expression stays verbatim.

The shipped values are asserted before any rewrite: the dialog's geometry
(``OPTION_WIDTH`` 236, ``OPTION_HEIGHT`` 162, ``(320-236)/2`` = 42,
``(200-162)/2`` = 19), the option table's ten text ids in shipped order
(676, 601, 602, 603, 604, 606, 678, 609, 610, 654), the text ids 600/37/27,
and the switch keys ``KN_ESC`` 0x101B (4123), ``KN_BUTTON`` 0x8000, the
OK/Cancel button ids 200/201 and the first checkbox id 100.

Usage: patch_special_td_output.py IN.rs OUT.rs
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
    "    PrintFlags: TextPrintType,\n"
)

CHECKBOX_FIELDS = TOGGLE_FIELDS

STATIC_ACCESSORS = {
    "Special_12": "special",
    "SeenBuff_1": "seen_buff",
    "AllSurfaces_3": "all_surfaces",
    "GameToPlay_6": "game_to_play",
    "Map_5": "map",
    "HiddenPage_4": "hidden_page",
    "OutList_11": "out_list",
    "FontHeight_7": "font_height",
    "FontYSpacing_8": "font_y_spacing",
}

RECORDER_REPLACEMENTS = (
    (r"CNC_Record_Add_13", "crate::rec_add"),
    (r"CNC_Record_CheckBox_10", "crate::rec_check_box"),
    (r"CNC_Record_Toggle_18", "crate::rec_toggle"),
    (r"CNC_Record_Input_17", "crate::rec_input"),
    (r"CNC_Record_DrawAll_14", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_15", "crate::rec_draw_visit"),
    (r"CNC_Record_Event_20", "crate::rec_event"),
    (r"CNC_Next_Input_16", "crate::next_input"),
    (r"Text_String_19", "crate::text_string"),
    (r"String_Pixel_Width_9", "crate::string_pixel_width"),
    (r"Set_Logic_Page_24", "crate::rec_set_logic_page"),
    (r"Call_Back_25", "crate::rec_call_back"),
    (r"Main_Loop_26", "crate::rec_main_loop"),
    (r"Hide_Mouse_27", "crate::rec_hide_mouse"),
    (r"Dialog_Box_28", "crate::rec_dialog_box"),
    (r"Draw_Caption_29", "crate::rec_caption"),
    (r"Fancy_Text_Print_30", "crate::rec_print"),
    (r"Show_Mouse_31", "crate::rec_show_mouse"),
)

CHECKBOX_DRAW = '''
/* `CHECKBOX.CPP:58-67`, body verbatim over the flattened base layout. */
impl CheckBoxClass {
    pub unsafe fn Draw_Me(this: *mut Self, forced: i32) -> i32 {
        if (*(this as *mut GadgetClass)).Draw_Me(forced) != 0 {
            crate::rec_hide_mouse();
            crate::rec_box(
                (*this).X,
                (*this).Y,
                (*this).Width,
                (*this).Height,
                BoxStyleEnum_BOXSTYLE_GREEN_DOWN as i32,
                0,
            );
            crate::rec_fill(
                (*this).X + 1,
                (*this).Y + 1,
                (*this).X + (*this).Width - 2,
                (*this).Y + (*this).Height - 2,
                13,
            );
            if (*this).IsOn != 0 {
                crate::rec_line(
                    (*this).X + 1,
                    (*this).Y + 1,
                    (*this).X + (*this).Width - 2,
                    (*this).Y + (*this).Height - 2,
                    12,
                );
                crate::rec_line(
                    (*this).X + (*this).Width - 2,
                    (*this).Y + 1,
                    (*this).X + 1,
                    (*this).Y + (*this).Height - 2,
                    12,
                );
            }
            crate::rec_show_mouse();
            return 1;
        }
        0
    }
}
'''


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_special_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_special_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"const ColorType_TBLACK: ColorType = 0;",
        r"const ColorType_GREEN: ColorType = 3;",
        r"const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;",
        r"const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;",
        r"const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;",
        r"const MouseType_MOUSE_NORMAL: MouseType = 0;",
        r"const GameEnum_GAME_NORMAL: GameEnum = 0;",
        r"const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;",
        r"const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;",
        r"const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_special_td_output: the shipped value %r is missing"
                % pattern)

    # The ten option descriptions, in the shipped order.
    descriptions = [
        int(value) for value in re.findall(
            r"Description: (\d+),", text)]
    expected = [676, 601, 602, 603, 604, 606, 678, 609, 610, 654]
    if descriptions != expected:
        raise SystemExit(
            "patch_special_td_output: the option table is %r, expected %r"
            % (descriptions, expected))

    fixed = (
        ("option panel width", re.compile(r"Dialog_Box_28\([^;]*?236, 162\)", re.S)),
        ("option panel x", re.compile(r"Dialog_Box_28\(\(\(\(320\) - \(236\)\) / \(2\)\)")),
        ("option panel y", re.compile(r",\s*\(\(\(200\) - \(162\)\) / \(2\)\),\s*236")),
        ("caption", re.compile(r"Draw_Caption_29\(600,")),
        ("OK button id", re.compile(r"TextButtonClass::construct\([^;]*?200_u32[^;]*?37,", re.S)),
        ("Cancel button id", re.compile(r"TextButtonClass::construct\([^;]*?201_u32[^;]*?27,", re.S)),
        ("first checkbox id", re.compile(r"\(\(100\) \+ \(index\)\) as u32")),
        ("escape key", re.compile(r"__v == 4123")),
        ("OK button key", re.compile(r"__v == \(\(200\) \| \(32768\)\)")),
        ("Cancel button key", re.compile(r"__v == \(\(201\) \| \(32768\)\)")),
        ("TPF flags", re.compile(r"TextPrintType_TPF_6PT_GRAD,\s*TextPrintType_TPF_NOSHADOW")),
        ("text flags", re.compile(r"TextPrintType_TPF_USE_GRAD_PAL")),
        ("description colour", re.compile(r"3_u32,\s*\(ColorType_TBLACK as u32\)")),
        ("surface restore", re.compile(r"AllSurfaces_3")),
        ("main loop", re.compile(r"Main_Loop_26")),
        ("call back", re.compile(r"Call_Back_25")),
    )
    for what, pattern in fixed:
        if not pattern.search(text):
            raise SystemExit(
                "patch_special_td_output: the shipped %s call is missing" % what)

    if text.count("ToggleClass::Turn_On(") != 2:
        raise SystemExit(
            "patch_special_td_output: expected two Turn_On calls, found %d"
            % text.count("ToggleClass::Turn_On("))
    if text.count("ToggleClass::Turn_Off(") != 2:
        raise SystemExit(
            "patch_special_td_output: expected two Turn_Off calls, found %d"
            % text.count("ToggleClass::Turn_Off("))
    if text.count("GadgetClass::Add(") != 2:
        raise SystemExit(
            "patch_special_td_output: expected two Add calls, found %d"
            % text.count("GadgetClass::Add("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_special_td_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_special_td_output: expected exactly one Input call")


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "CheckBoxClass", CHECKBOX_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "the ToggleClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass field initialisers")

    text = replace_once(
        text,
        "        (*this).CNC_Kind = 5_u32;",
        "        ToggleClass::construct(this as *mut CheckBoxClass as *mut ToggleClass,\n"
        "            id, x, y, 7_i32, 7_i32);\n"
        "        (*this).CNC_Kind = 5_u32;",
        "the CheckBoxClass field initialisers")
    return text


def reuse_checkbox_storage(text: str) -> str:
    """The shipped `new CheckBoxClass` is one process-lifetime allocation per
    option-table entry. The translated dialog reuses a crate static slot by
    table index instead of leaking a fresh box on every call."""
    old = ("let __p: *mut CheckBoxClass = "
           "Box::leak(Box::new(std::mem::zeroed()));")
    if text.count(old) != 1:
        raise SystemExit(
            "patch_special_td_output: expected one checkbox allocation, found %d"
            % text.count(old))
    return text.replace(old, "let __p: *mut CheckBoxClass = crate::checkbox_storage(index);", 1)


def fix_event_constructor(text: str) -> str:
    if text.count("pub unsafe fn construct_1(this: *mut Self, mut data: SpecialClass)") != 1:
        raise SystemExit(
            "patch_special_td_output: the EventClass constructor definition is missing")
    if text.count("EventClass::construct_2(") != 1:
        raise SystemExit(
            "patch_special_td_output: the EventClass constructor call is missing")
    return text.replace("EventClass::construct_2(", "EventClass::construct_1(", 1)


def flatten_calls(text: str) -> str:
    text = replace_once(
        text,
        "buttons = (&mut ok as *mut TextButtonClass);",
        "buttons = (&mut ok as *mut TextButtonClass as *mut GadgetClass);",
        "the head-of-list assignment")

    text = replace_once(
        text,
        "GadgetClass::Add(&raw mut cancel,",
        "GadgetClass::Add(&raw mut cancel as *mut GadgetClass,",
        "the cancel Add argument")

    text = replace_once(
        text,
        "&mut (*buttons),",
        "buttons,",
        "the list argument of Add")

    # The option table's checkbox pointer is a `CheckBoxClass *`; the base
    # calls take the flattened base pointer.
    pattern = re.compile(
        r"(GadgetClass::Add\(\s*)&raw mut \(\*\(\*_options_23_get_mut\(\)\)\s*"
        r"\[\(index\) as usize\]\s*\.Button\),")
    text, count = pattern.subn(
        r"\1&raw mut (*(*_options_23_get_mut())[(index) as usize].Button)"
        " as *mut GadgetClass,", text)
    if count != 1:
        raise SystemExit(
            "patch_special_td_output: expected one Add checkbox pointer, found %d"
            % count)

    # Every `Turn_On`/`Turn_Off` receives the checkbox's base pointer.
    pattern = re.compile(
        r"&raw mut \(\*\(\*_options_23_get_mut\(\)\)\[\(index\) as usize\]\s*"
        r"\.Button\),")
    text, count = pattern.subn(
        "&raw mut (*(*_options_23_get_mut())[(index) as usize].Button)"
        " as *mut ToggleClass,", text)
    if count != 4:
        raise SystemExit(
            "patch_special_td_output: expected four toggle pointers, found %d"
            % count)

    text = text.replace(
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this as *mut GadgetClass)")

    old_draw = ("let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });")
    new_draw = (
        "let mut redrew: i32 = if (*gadget).CNC_Kind == 5 {\n"
        "            CheckBoxClass::Draw_Me(gadget as *mut CheckBoxClass, forced as i32)\n"
        "        } else {\n"
        "            GadgetClass::Draw_Me(&mut *gadget, forced as i32)\n"
        "        };")
    text = replace_once(text, old_draw, new_draw,
                        "the Draw_All virtual dispatch")
    return text


def route_closure(text: str) -> str:
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    accessor_pattern = re.compile(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut (\w+)\)\)")

    def accessor(match: re.Match) -> str:
        name = match.group(1)
        if name not in STATIC_ACCESSORS:
            raise SystemExit(
                "patch_special_td_output: the static %r has no crate accessor"
                % name)
        return "(*crate::%s())" % STATIC_ACCESSORS[name]

    text = accessor_pattern.sub(accessor, text)

    for leftover in ("std::cell::LazyCell", "Special_12", "SeenBuff_1", "AllSurfaces_3",
                     "GameToPlay_6", "Map_5", "HiddenPage_4", "OutList_11",
                     "FontHeight_7", "FontYSpacing_8", "CNC_Record_",
                     "CNC_Next_Input_", "Text_String_", "String_Pixel_Width_",
                     "Set_Logic_Page_", "Call_Back_", "Main_Loop_",
                     "Hide_Mouse_", "Dialog_Box_", "Draw_Caption_",
                     "Fancy_Text_Print_", "Show_Mouse_"):
        if leftover in text:
            raise SystemExit(
                "patch_special_td_output: the closure name %r was not routed"
                % leftover)

    if text.count("(*(this as *mut GadgetClass)).Draw_Me") > 0:
        pass

    text = text.rstrip() + "\n" + CHECKBOX_DRAW
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_special_td_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = fix_event_constructor(text)
    text = reuse_checkbox_storage(text)
    text = flatten_calls(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_special_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
