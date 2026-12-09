#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``TabClass`` translation
needs.

``TIBERIANDAWN/TAB.CPP`` measured: 70 own live lines; the two ``*Class`` names
it reaches are ``TabClass`` (the module) and ``SidebarClass`` (its base). The
base is supplied by ``tabstub.h`` flattened to the five members the unit
reaches; the display and dialog calls are declared there and recorded by
``tabstub.cpp``, so the differential harness compares the shipped arguments
without a screen.

What the translation still needs:

1. **The flattened fields.** ``IsToRedraw``, ``Eva_Width`` and ``Tab_Height``
   are protected in ``TAB.H`` and come out of the translator private; the
   wrapper and the harness read them, so they are made ``pub``.
2. **The three public entries.** ``Draw_It``, ``AI`` and ``One_Time`` are
   emitted private inside the generated module; the wrapper calls them.
3. **The closure calls.** Every recorded call is rebound onto the crate's
   recorders. The shipped arguments stay verbatim: the shape numbers
   (``0`` for the credits tab and the left tab, ``1`` for the highlighted
   tab), the coordinates, ``TXT_TAB_BUTTON_CONTROLS`` 179, the foreground
   11/``TBLACK``, and the ``TPF_GREEN12|TPF_CENTER|TPF_USE_GRAD_PAL`` flag
   expression, which is left in place and only its value is recorded.
4. **The shipped 80-pixel tab.** ``One_Time``'s ``80 * (width == 320 ? 1 : 2)``
   and ``Tab_Height = 0`` are left untouched; only the closure calls around
   them are rebound.

The constants are the whole risk. ``Eva_Width`` is 80 at 320 pixels and 160
otherwise; ``Tab_Height`` is 0 (drawing disabled, ``TAB.CPP:257``);
``TXT_TAB_BUTTON_CONTROLS`` is 179; the highlighted tab prints with
``0x0008 | 0x0100 | 0x4000`` = 0x4108. A carried-over Red Alert value would
still compile, which is why each is asserted here.

Usage: patch_tab_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("Credits", "IsToRedraw", "Eva_Width", "Tab_Height")


def assert_shape(text: str) -> None:
    if "pub struct TabClass {" not in text:
        raise SystemExit("patch_tab_td_output: the TabClass struct is missing")
    if text.count("pub struct TabClass {") != 1:
        raise SystemExit("patch_tab_td_output: the TabClass struct is duplicated")
    if text.count("pub struct SidebarClass {}") != 1:
        raise SystemExit("patch_tab_td_output: the SidebarClass struct is missing or duplicated")
    if text.count("pub struct CreditClass {}") != 1:
        raise SystemExit("patch_tab_td_output: the CreditClass struct is missing or duplicated")
    if text.count("pub struct SpecialClass {") != 1:
        raise SystemExit("patch_tab_td_output: the SpecialClass struct is missing or duplicated")

    start = text.index("pub struct TabClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_tab_td_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_tab_td_output: TabClass does not carry exactly the four "
            "flattened fields")

    for needle, why in (
            ("pub const KeyNumType_KN_NONE: KeyNumType = 0;", "KN_NONE is not 0"),
            ("pub const KeyNumType_KN_LMOUSE: KeyNumType = 1;", "KN_LMOUSE is not 1"),
            ("pub const MouseType_MOUSE_NORMAL: MouseType = 0;", "MOUSE_NORMAL is not 0"),
            ("pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;",
             "WINDOW_MAIN is not 0"),
            ("pub const anon_1_SHAPE_NORMAL: anon_1 = 0;", "SHAPE_NORMAL is not 0"),
            ("pub const TextPrintType_TPF_GREEN12: TextPrintType = 8;",
             "TPF_GREEN12 is not 0x0008"),
            ("pub const TextPrintType_TPF_CENTER: TextPrintType = 256;",
             "TPF_CENTER is not 0x0100"),
            ("pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;",
             "TPF_USE_GRAD_PAL is not 0x4000")):
        if needle not in text:
            raise SystemExit("patch_tab_td_output: " + why)

    if "self.IsToRedraw = (false as u32);" not in text:
        raise SystemExit(
            "patch_tab_td_output: the shipped redraw-flag clear is missing")
    if "let mut text: i32 = 179;" not in text:
        raise SystemExit(
            "patch_tab_td_output: Hilite_Tab no longer reads "
            "TXT_TAB_BUTTON_CONTROLS as 179")
    if text.count("let mut sel: i32 = -1_i32;") != 1:
        raise SystemExit(
            "patch_tab_td_output: the shipped -1 selection sentinel is missing")
    if text.count("((80) * (factor))") != 1:
        raise SystemExit(
            "patch_tab_td_output: the shipped 80 * factor sizing is missing")


def replace_call(text: str, name: str, pattern: str, repl: str, expected: int) -> str:
    matches = re.findall(pattern, text, flags=re.S)
    if len(matches) != expected:
        raise SystemExit(
            "patch_tab_td_output: `%s` appears %d times, expected %d"
            % (name, len(matches), expected))
    return re.sub(pattern, repl, text, flags=re.S)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # 1. The flattened fields become readable from the crate root.
    text = text.replace(
        "    IsToRedraw: u32,\n    Eva_Width: i32,\n    Tab_Height: i32,",
        "    pub IsToRedraw: u32,\n    pub Eva_Width: i32,\n    pub Tab_Height: i32,")
    if text.count("pub IsToRedraw: u32,") != 1:
        raise SystemExit(
            "patch_tab_td_output: the tab's three fields were not made public")

    # The shipped constructor only clears the redraw flag; the translator's
    # zeroing is the same state, but the clear is written back so the record
    # keeps the shipped body visible.
    if text.count("let mut __v: TabClass = std::mem::zeroed();") != 1:
        raise SystemExit(
            "patch_tab_td_output: the TabClass default-constructor shape changed")
    text = text.replace(
        "let mut __v: TabClass = std::mem::zeroed();",
        "let mut __v: TabClass = std::mem::zeroed();\n"
        "                // `TabClass::TabClass` (`TAB.CPP:59-62`) clears the\n"
        "                // redraw flag; `Eva_Width`/`Tab_Height` come from One_Time.\n"
        "                __v.IsToRedraw = (false as u32);")

    # 2. The three entries the wrapper drives.
    for header in (
            "unsafe fn Draw_It(&mut self, complete: bool)",
            "unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32)",
            "unsafe fn One_Time(&mut self)"):
        if text.count(header) != 1:
            raise SystemExit(
                "patch_tab_td_output: `%s` is missing or duplicated" % header)
        text = text.replace(header, "pub " + header)

    # 3. The shipped name of the tab shape is the whole point of One_Time.
    if text.count('c"TABS.SHP"') != 1:
        raise SystemExit(
            "patch_tab_td_output: the shipped `TABS.SHP` retrieval is missing")
    text = text.replace(
        '(unsafe { Hires_Retrieve_8((c"TABS.SHP".as_ptr()).cast_mut()) })',
        "crate::rec_hires_retrieve()")

    # The base `SidebarClass` calls, in the shipped order.
    text = replace_call(
        text, "base Draw_It",
        r"\(unsafe \{ SidebarClass::Draw_It\(\(self as \*mut TabClass\), complete\) \}\);",
        "crate::rec_base_draw_it(complete);", 1)
    text = text.replace(
        "if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_3)) {",
        "if crate::debug_map() != 0 {")
    text = text.replace(
        "(unsafe { SidebarClass::AI((self as *mut TabClass), input, x, y) });",
        "crate::rec_base_ai(*input, x, y);")
    text = text.replace(
        "(unsafe { CreditClass::AI(&raw mut self.Credits) });",
        "crate::rec_credits_ai();")
    text = text.replace(
        "(unsafe { SidebarClass::One_Time((self as *mut TabClass)) });",
        "crate::rec_one_time();")
    text = text.replace(
        "(unsafe { SidebarClass::Flag_To_Redraw(this, false) });",
        "crate::rec_flag_to_redraw(false);")
    text = text.replace(
        "(unsafe { Queue_Options_11() });",
        "crate::rec_queue_options();")
    text = replace_call(
        text, "Activate(-1)",
        r"\(unsafe \{\s*SidebarClass::Activate\(\s*&raw mut "
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Map_5\)\),\s*"
        r"-1_i32,\s*\)\s*\}\);",
        "crate::rec_activate(-1_i32);", 1)
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut Special_4)).IsScrollMod != 0",
        "crate::special_is_scroll_mod() != 0")
    text = replace_call(
        text, "SeenBuff width",
        r"GraphicViewPortClass::Get_Width\(\s*&raw mut "
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SeenBuff_2\)\),\s*\)",
        "crate::seen_buff_width()", 3)
    text = text.replace(
        "(unsafe { Override_Mouse_Shape_7(MouseType_MOUSE_NORMAL, false) });",
        "crate::rec_override_mouse_shape(MouseType_MOUSE_NORMAL as i32, false);")

    # 4. The two shape draws and the text print.
    text = replace_call(
        text, "CC_Draw_Shape",
        r"\(\s*unsafe \{\s*CC_Draw_Shape_9\(\s*"
        r"\(\*TabShape_6_get_mut\(\)\),\s*"
        r"([^,]+?),\s*([^,]+?),\s*([^,]+?),\s*([^,]+?),\s*"
        r"\(([^)]+?) as u16\),\s*\)\s*\}\s*\);",
        r"crate::rec_draw_shape(\1, \2, \3, \4, \5);", 2)
    text = text.replace("Fancy_Text_Print_10(", "crate::rec_fancy_text_print(")
    if text.count("Box::new([]),") != 1:
        raise SystemExit(
            "patch_tab_td_output: the variadic print trampoline changed")
    text = text.replace("                Box::new([]),\n", "")

    # Post-state assertions: no dangling extern closure remains.
    for needle in (
            "Debug_Map_3", "SeenBuff_2", "Special_4", "Map_5",
            "CC_Draw_Shape_9", "Fancy_Text_Print_10", "Override_Mouse_Shape_7",
            "Hires_Retrieve_8", "Queue_Options_11",
            "SidebarClass::Draw_It", "SidebarClass::AI", "SidebarClass::One_Time",
            "SidebarClass::Activate", "SidebarClass::Flag_To_Redraw",
            "CreditClass::AI"):
        if needle in text:
            raise SystemExit(
                "patch_tab_td_output: the dangling closure `%s` survived" % needle)
    for needle, why in (
            ("crate::rec_draw_shape(0, 320, 0, WindowNumberType_WINDOW_MAIN, anon_1_SHAPE_NORMAL);",
             "the credits shape is not 0 at (320, 0)"),
            ("crate::rec_draw_shape(1, xpos, 0,", "the highlighted shape is not 1 at (0, 0)"),
            ("179,\n                80_u32,\n                0_u32,\n                11_u32,\n                0_u32,",
             "the printed label is not 179 at (80, 0) with foreground 11/TBLACK 0"),
            ("crate::rec_override_mouse_shape(MouseType_MOUSE_NORMAL as i32, false);",
             "the mouse shape is not MOUSE_NORMAL"),
            ("crate::rec_base_draw_it(complete);", "the base Draw_It recorder is missing"),
            ("crate::rec_base_ai(*input, x, y);", "the base AI recorder is missing"),
            ("crate::rec_credits_ai();", "the credit AI recorder is missing"),
            ("crate::rec_one_time();", "the base One_Time recorder is missing"),
            ("crate::rec_activate(-1_i32);", "the Activate recorder is missing"),
            ("crate::rec_queue_options();", "the Queue_Options recorder is missing"),
            ("crate::rec_hires_retrieve()", "the shape retrieval recorder is missing"),
            ("crate::rec_draw_shape(", "the shape recorder is missing"),
            ("crate::rec_fancy_text_print(", "the text recorder is missing"),
            ("crate::rec_flag_to_redraw(false);", "the redraw recorder is missing"),
            ("crate::seen_buff_width()", "the width input is missing"),
            ("crate::special_is_scroll_mod()", "the scroll-mod input is missing")):
        if needle not in text:
            raise SystemExit("patch_tab_td_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_tab_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_tab_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
