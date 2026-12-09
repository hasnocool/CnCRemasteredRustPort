#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``HelpClass`` translation
needs.

``TIBERIANDAWN/HELP.CPP`` measured: 131 own live lines; the three ``*Class``
names it reaches are ``HelpClass`` (the module), ``TabClass`` (its base) and
``CountDownTimerClass`` (the pop-up delay). The base is supplied by
``helpstub.h`` with the reached part of the
``TabClass : SidebarClass : PowerClass : RadarClass : DisplayClass`` chain
flattened in; the display, timer and string calls are declared there and
recorded by ``helpstub.cpp``, so the differential harness compares the shipped
arguments without a screen.

What the translation still needs:

1. **The module's own fields.** ``HelpClass``'s members come out of the
   translator private; the wrapper, the parity tests and the harness read them,
   so they are made ``pub``.
2. **The two public entries.** ``Init_Clear``, ``Draw_It``, ``AI``,
   ``Scroll_Map``, ``Set_Tactical_Position`` and ``Set_Text`` are emitted
   private inside the generated module; the wrapper calls them.
3. **The shipped constructor.** ``HelpClass::HelpClass`` (`HELP.CPP:83-93`)
   sets ``Color = LTGREY`` (14) and starts the pop-up timer at 0. The
   translator's dropped-constructor default only zeroes the storage, so both
   the foreground and the timer start are restored here.
4. **The closure calls.** Every recorded call is rebound onto the crate's
   recorders. The shipped arguments stay verbatim: the ``TPF_MAP|TPF_NOSHADOW``
   flag expression, ``BLACK`` 12 as the second-line colour, the ``$%d`` cost
   format, the ``Coord_Cell`` refresh, and the ``MIN(width+1, Width)`` line.
5. **The cost buffer.** ``sprintf`` writes through it, so the translator's
   immutable local must be mutable.

The constants are the whole risk. ``TXT_NONE`` is 0, ``REFRESH_EOL`` is 32767,
``HELP_DELAY`` is 60, ``X_OFFSET``/``Y_OFFSET`` are 10/0, ``LTGREY`` 14 and
``BLACK`` 12, and ``TPF_MAP|TPF_NOSHADOW`` is ``0x0007|0x0010``. A carried-over
Red Alert value would still compile, which is why each is asserted here.

Usage: patch_help_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("HelpX", "HelpY", "HelpWidth", "IsRight", "Cost",
          "X", "Y", "DrawX", "DrawY", "Width", "Text", "Color")


def _matching_paren(text: str, open_index: int) -> int:
    depth = 0
    i = open_index
    while i < len(text):
        if text[i] == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                if text[i] == "\\":
                    i += 1
                i += 1
        elif text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced parentheses")


def _split_top_level(args: str) -> list[str]:
    parts, depth, start = [], 0, 0
    for i, ch in enumerate(args):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            parts.append(args[start:i])
            start = i + 1
    parts.append(args[start:])
    return [p.strip() for p in parts if p.strip()]


def replace_calls(text: str, name: str, build, expected: int) -> str:
    """Replace every `name(...)` by `build(args)`; assert the call count."""
    token = name + "("
    count = 0
    start = 0
    while True:
        start = text.find(token, start)
        if start == -1:
            break
        open_index = start + len(name)
        close = _matching_paren(text, open_index)
        args = _split_top_level(text[open_index + 1:close])
        replacement = build(args)
        if replacement is None:
            start = close
            continue
        text = text[:start] + replacement + text[close + 1:]
        count += 1
        start += len(replacement)
    if count != expected:
        raise SystemExit(
            "patch_help_td_output: `%s` appears %d times, expected %d"
            % (name, count, expected))
    return text


def assert_shape(text: str) -> None:
    if text.count("pub struct HelpClass {") != 1:
        raise SystemExit("patch_help_td_output: the HelpClass struct is missing")
    if text.count("pub struct TabClass {") != 1:
        raise SystemExit("patch_help_td_output: the TabClass struct is missing")
    if text.count("pub struct CountDownTimerClass {}") != 1:
        raise SystemExit(
            "patch_help_td_output: the CountDownTimerClass stub is missing")
    if text.count("pub struct GraphicViewPortClass {}") != 1:
        raise SystemExit(
            "patch_help_td_output: the GraphicViewPortClass stub is missing")

    start = text.index("pub struct HelpClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_help_td_output: the field `%s` is missing" % field)

    for needle, why in (
            ("pub const TextPrintType_TPF_MAP: TextPrintType = 7;",
             "TPF_MAP is not 0x0007"),
            ("pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;",
             "TPF_NOSHADOW is not 0x0010"),
            ("pub const HelpClass_HelpClassEnum_HELP_DELAY: HelpClass_HelpClassEnum = 60;",
             "HELP_DELAY is not TIMER_SECOND*1"),
            ("pub const HelpClass_HelpClassEnum_Y_OFFSET: HelpClass_HelpClassEnum = 0;",
             "Y_OFFSET is not 0"),
            ("pub const HelpClass_HelpClassEnum_X_OFFSET: HelpClass_HelpClassEnum = 10;",
             "X_OFFSET is not 10"),
            ("32767_i16", "REFRESH_EOL is not 32767")):
        if needle not in text:
            raise SystemExit("patch_help_td_output: " + why)

    if not re.search(r"\n    Text: i32,", text):
        raise SystemExit(
            "patch_help_td_output: the shipped TXT_NONE text field is missing")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # 1. The module's own fields become readable from the crate root.
    for field in FIELDS:
        pattern = r"\n    %s: " % re.escape(field)
        if len(re.findall(pattern, text)) != 1:
            raise SystemExit(
                "patch_help_td_output: the field `%s` is not exactly once" % field)
        text = re.sub(pattern, "\n    pub %s: " % field, text)

    # 2. The entries the wrapper drives.
    for header in (
            "unsafe fn Init_Clear(&mut self)",
            "unsafe fn AI(&mut self, key: *mut KeyNumType, x: i32, y: i32)",
            "unsafe fn Draw_It(&mut self, forced: bool)",
            "unsafe fn Set_Text(this: *mut Self, mut text: i32)",
            "unsafe fn Scroll_Map(&mut self, facing: DirType, distance: *mut i32, really: bool) -> bool",
            "unsafe fn Set_Tactical_Position(&mut self, coord: u32)"):
        if text.count(header) != 1:
            raise SystemExit(
                "patch_help_td_output: `%s` is missing or duplicated" % header)
        text = text.replace(header, "pub " + header)

    # 3. The shipped constructor: the ZEROED storage plus the two assignments
    # the translator dropped with the constructor body.
    old_default = ("                let mut __v: HelpClass = std::mem::zeroed();\n"
                   "                \n"
                   "                __v")
    if text.count(old_default) != 1:
        raise SystemExit(
            "patch_help_td_output: the HelpClass default-constructor shape changed")
    text = text.replace(
        old_default,
        "                let mut __v: HelpClass = std::mem::zeroed();\n"
        "                // `HelpClass::HelpClass` (`HELP.CPP:83-93`): the\n"
        "                // foreground starts at LTGREY and the pop-up timer at 0.\n"
        "                __v.Color = 14;\n"
        "                crate::rec_timer_set(0, 1);\n"
        "                __v")

    # 4. The cost buffer is written through, so it must be mutable.
    if text.count("let buffer: [c_char; 15]") != 1:
        raise SystemExit(
            "patch_help_td_output: the shipped cost buffer is missing")
    text = text.replace("let buffer: [c_char; 15]",
                        "let mut buffer: [c_char; 15]")

    # 5. Rebind the closure calls onto the crate's recorders.
    text = replace_calls(
        text, "TabClass::Init_Clear",
        lambda a: "crate::rec_base_init_clear()", 1)
    text = replace_calls(
        text, "TabClass::Draw_It",
        lambda a: "crate::rec_base_draw_it(%s)" % a[1], 1)
    text = replace_calls(
        text, "TabClass::AI",
        lambda a: "crate::rec_base_ai(*%s, %s, %s)" % (a[1], a[2], a[3]), 1)
    text = replace_calls(
        text, "TabClass::Scroll_Map",
        lambda a: "crate::rec_base_scroll_map(%s as i32, *%s, %s)"
        % (a[1], a[2], a[3]), 1)
    text = replace_calls(
        text, "TabClass::Set_Tactical_Position",
        lambda a: "crate::rec_base_set_tactical_position(%s)" % a[1], 1)
    text = replace_calls(
        text, "TabClass::Refresh_Cells",
        lambda a: "crate::rec_refresh_cells(%s, %s)" % (a[1], a[2]), 1)
    text = replace_calls(
        text, "TabClass::Text_Overlap_List",
        lambda a: "crate::rec_text_overlap_list(%s, %s, %s, %s)"
        % (a[1], a[2], a[3], a[4]), 1)

    text = replace_calls(
        text, "CountDownTimerClass::Time",
        lambda a: "crate::rec_timer_time()", 4)
    text = replace_calls(
        text, "CountDownTimerClass::Set",
        lambda a: "crate::rec_timer_set(%s, %s)" % (a[1], a[2]), 3)
    text = replace_calls(
        text, "CountDownTimerClass::Start",
        lambda a: "crate::rec_timer_start()", 1)

    text = replace_calls(
        text, "GraphicViewPortClass::Lock",
        lambda a: "crate::rec_lock()", 1)
    text = replace_calls(
        text, "GraphicViewPortClass::Unlock",
        lambda a: "crate::rec_unlock()", 1)
    text = replace_calls(
        text, "GraphicViewPortClass::Draw_Rect",
        lambda a: "crate::rec_draw_rect(%s)" % ", ".join(a[1:]), 2)
    text = replace_calls(
        text, "GraphicViewPortClass::Draw_Line",
        lambda a: "crate::rec_draw_line(%s)" % ", ".join(a[1:]), 1)

    text = replace_calls(
        text, "Fancy_Text_Print_8",
        lambda a: "crate::rec_fancy_text_number(%s)" % ", ".join(a[:6]), 2)
    text = replace_calls(
        text, "Fancy_Text_Print_11",
        lambda a: "crate::rec_fancy_text_string(%s)" % ", ".join(a[:6]), 1)
    text = replace_calls(
        text, "String_Pixel_Width_10",
        lambda a: "crate::rec_string_pixel_width(%s)" % a[0], 2)
    text = replace_calls(
        text, "Text_String_15",
        lambda a: "crate::rec_text_string(%s)" % a[0], 2)
    text = replace_calls(
        text, "Coord_Cell_12",
        lambda a: "crate::coord_cell(%s)" % a[0], 1)
    text = replace_calls(
        text, "Get_Mouse_X_13", lambda a: "crate::rec_mouse_x()", 1)
    text = replace_calls(
        text, "Get_Mouse_Y_14", lambda a: "crate::rec_mouse_y()", 1)

    # `FontHeight` is a disabled display global; the harness supplies it.
    font = re.compile(
        r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut FontHeight_2,?\s*\)\)\s*as i32")
    count = len(font.findall(text))
    if count != 9:
        raise SystemExit(
            "patch_help_td_output: FontHeight appears %d times, expected 9"
            % count)
    text = font.sub("crate::font_height()", text)

    # 6. Post-state: no dangling closure survives.
    for needle in (
            "Debug_Map", "SeenBuff", "Special_", "Map_5",
            "TabClass::Init_Clear", "TabClass::Draw_It", "TabClass::AI",
            "TabClass::Scroll_Map", "TabClass::Set_Tactical_Position",
            "TabClass::Refresh_Cells", "TabClass::Text_Overlap_List",
            "CountDownTimerClass::Time", "CountDownTimerClass::Set",
            "CountDownTimerClass::Start",
            "GraphicViewPortClass::Lock", "GraphicViewPortClass::Unlock",
            "GraphicViewPortClass::Draw_Rect", "GraphicViewPortClass::Draw_Line",
            "Fancy_Text_Print_8", "Fancy_Text_Print_11",
            "String_Pixel_Width_10", "Text_String_15", "Coord_Cell_12",
            "Get_Mouse_X_13", "Get_Mouse_Y_14", "FontHeight_2",
            "Box::new([])"):
        if needle in text:
            raise SystemExit(
                "patch_help_td_output: the dangling closure `%s` survived" % needle)

    if "__v.Color = 14;" not in text:
        raise SystemExit(
            "patch_help_td_output: the constructor's LTGREY is not 14")
    if "crate::rec_timer_set(0, 1);" not in text:
        raise SystemExit(
            "patch_help_td_output: the constructor's timer start is missing")

    if text.count('c"$%d"') != 1:
        raise SystemExit(
            "patch_help_td_output: the cost format is not `$%d`")
    if text.count("12_u8") < 1:
        raise SystemExit(
            "patch_help_td_output: the second-line line colour is not BLACK")
    if text.count("unsafe { MIN_4(") != 1:
        raise SystemExit(
            "patch_help_td_output: the MIN(width+1, Width) line is missing")
    if text.count("crate::rec_refresh_cells(") != 1:
        raise SystemExit(
            "patch_help_td_output: the refresh recorder is missing")
    if text.count("crate::rec_text_overlap_list(") != 1:
        raise SystemExit(
            "patch_help_td_output: the overlap-list recorder is missing")
    if text.count("crate::rec_base_scroll_map(") != 1:
        raise SystemExit(
            "patch_help_td_output: the base scroll recorder is missing")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_help_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_help_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
