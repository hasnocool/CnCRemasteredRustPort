#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``DIALOG.CPP`` translation
needs.

``REDALERT/DIALOG.CPP`` is 383 own live lines: thirteen free functions. There
is no class to flatten. What the translation still needs:

1. **The closure state.** ``WindowList``, ``LogicPage``, ``HidPage``,
   ``SeenBuff``, ``WWMouse``, ``ColorRemaps``, ``Debug_Map``, the three font
   metrics and the twelve font pointers are declared in the stub header but
   defined only in the recorder TU, so the raw translation leaves the ``*_N``
   globals unresolved. They are rebound to the crate's accessors; every read
   and write keeps its shipped position.
2. **The recorders.** The page, shape, text and mouse calls are declared
   ``CNC_Record_*`` in the stub header and defined in the recorder TU. They are
   rebound to the crate recorders.

Usage: patch_dialog_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GLOBALS = (
    ("WindowList_0", "(*crate::window_list())"),
    ("SeenBuff_9", "(*crate::seen_buff())"),
    ("HidPage_10", "(*crate::hid_page())"),
    ("LogicPage_11", "(*crate::logic_page_slot())"),
    ("WWMouse_12", "(crate::wwmouse())"),
    ("ColorRemaps_13", "(*crate::color_remaps())"),
    ("Debug_Map_14", "crate::debug_map()"),
    ("FontXSpacing_27", "(*crate::font_x_spacing())"),
    ("FontYSpacing_28", "(*crate::font_y_spacing())"),
    ("FontHeight_29", "(*crate::font_height())"),
    ("FontPtr_30", "(crate::font_token(0))"),
    ("ScoreFontPtr_31", "(crate::font_token(1))"),
    ("Metal12FontPtr_32", "(crate::font_token(2))"),
    ("MapFontPtr_33", "(crate::font_token(3))"),
    ("VCRFontPtr_34", "(crate::font_token(4))"),
    ("GradFont6Ptr_35", "(crate::font_token(5))"),
    ("Font3Ptr_36", "(crate::font_token(6))"),
    ("Font6Ptr_37", "(crate::font_token(7))"),
    ("Font8Ptr_38", "(crate::font_token(8))"),
    ("FontLEDPtr_39", "(crate::font_token(9))"),
    ("TypeFontPtr_40", "(crate::font_token(10))"),
    ("EditorFont_41", "(crate::font_token(11))"),
)

CALLS = (
    ("CNC_Record_FillRect_1", "crate::rec_fill_rect"),
    ("CNC_Record_DrawRect_2", "crate::rec_draw_rect"),
    ("CNC_Record_DrawLine_3", "crate::rec_draw_line"),
    ("CNC_Record_PutPixel_4", "crate::rec_put_pixel"),
    ("CNC_Record_Print_5", "crate::rec_print"),
    ("CNC_Record_Blit_6", "crate::rec_blit"),
    ("CNC_Record_DrawMouse_7", "crate::rec_draw_mouse"),
    ("CNC_Record_EraseMouse_8", "crate::rec_erase_mouse"),
    ("CNC_Record_LogicPage_16", "crate::rec_logic_page"),
    ("CNC_Record_HideMouse_19", "crate::rec_hide_mouse"),
    ("CNC_Record_ShowMouse_21", "crate::rec_show_mouse"),
    ("CNC_Record_Retrieve_22", "crate::rec_retrieve"),
    ("CNC_Record_DrawShape_24", "crate::rec_draw_shape"),
    ("CNC_Record_SetFont_43", "crate::rec_set_font"),
    ("CNC_Record_SetFontPalette_45", "crate::rec_set_font_palette"),
)

FUNCTIONS = (
    "Dialog_Box_50", "Draw_Box_51", "Format_Window_String_52", "Window_Box_53",
    "Simple_Text_Print_54", "Fancy_Text_Print_57", "Fancy_Text_Print_59",
    "Conquer_Clip_Text_Print_60", "Plain_Text_Print_63", "Plain_Text_Print_64",
    "Font_Palette_65", "Draw_Caption_67", "Draw_Caption_68",
)


def assert_shape(text: str) -> None:
    for name in FUNCTIONS:
        if not re.search(r"\bfn %s\(" % re.escape(name), text):
            raise SystemExit("patch_dialog_output: the function `%s` is missing" % name)
    if text.count("pub unsafe fn ") < 40:
        raise SystemExit("patch_dialog_output: the translation is truncated")

    for needle, why in (
            ('c"DD-BKGND.SHP"', "the background shape name is missing"),
            ('c"DD-EDGE.SHP"', "the edge shape name is missing"),
            ('c"DD-LEFT.SHP"', "the left shape name is missing"),
            ('c"DD-RIGHT.SHP"', "the right shape name is missing"),
            ('c"DD-BOTM.SHP"', "the bottom shape name is missing"),
            ('c"DD-TOP.SHP"', "the top shape name is missing"),
            ('c"DD-CRNR.SHP"', "the corner shape name is missing"),
            ("((7) * (2))", "the shipped 7*RESFACTOR origin is missing"),
            ("((7) + (8)) * (2)", "the shipped (7+8)*RESFACTOR origin is missing"),
            ("((100) * (2))", "the shipped 100*RESFACTOR origin is missing"),
            ("((12) * (2)) - (1)", "the shipped (12*RESFACTOR)-1 origin is missing"),
            ("((160) * (2))", "the shipped 160*RESFACTOR origin is missing"),
            ("((8) * (2))", "the shipped 8*RESFACTOR origin is missing"),
            ("(312)", "the shipped 312 half-width is missing"),
            ("(192)", "the shipped 192 half-height is missing"),
            ("yy += 6;", "the shipped six-pixel edge step is missing")):

        if needle not in text:
            raise SystemExit("patch_dialog_output: " + why)

    if text.count("(*xspace_56_get_mut()) = 1;") == 0:
        raise SystemExit("patch_dialog_output: the shipped WIN32 xspace is missing")
    if text.count("let ButtonColors: [BoxStyleType; 6]") != 1:
        raise SystemExit("patch_dialog_output: the six box styles changed")
    if text.count("unsafe fn grey_26") == 0 and "static grey" not in text:
        raise SystemExit("patch_dialog_output: the grey scheme is missing")
    if "va_list" in text:
        raise SystemExit("patch_dialog_output: a raw va_list survived")
    if "Box<[VaArg]>" not in text:
        raise SystemExit("patch_dialog_output: the varargs lowering changed")

    for ident, _ in GLOBALS:
        if "*&raw mut %s)" % ident not in text:
            raise SystemExit("patch_dialog_output: the global `%s` is missing" % ident)
    for name, _ in CALLS:
        if name + "(" not in text:
            raise SystemExit("patch_dialog_output: the recorder `%s` is missing" % name)


def rebind(text: str) -> tuple[str, int]:
    count = 0
    for ident, replacement in GLOBALS:
        pattern = re.compile(
            r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut %s,?\s*\)\)"
            % re.escape(ident))
        found = len(pattern.findall(text))
        if found == 0:
            raise SystemExit("patch_dialog_output: the shape of `%s` changed" % ident)
        count += found
        text = pattern.sub(lambda _m, r=replacement: r, text)
    for name, replacement in CALLS:
        count += text.count(name + "(")
        text = text.replace(name + "(", replacement + "(")
    return text, count


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # cpp2rust's line wrapper split the `Simple` identifier after the first
    # letter; put it back before the shape check.
    text = text.replace("pub unsafe fn S\nimple_Text_Print_54(", "pub unsafe fn Simple_Text_Print_54(")

    assert_shape(text)
    text, rebound = rebind(text)

    for leftover in [ident for ident, _ in GLOBALS] + [name for name, _ in CALLS]:
        if leftover in text:
            raise SystemExit(
                "patch_dialog_output: the unresolved closure `%s` survived" % leftover)
    if "force_mut(&mut" in text:
        raise SystemExit("patch_dialog_output: a LazyCell global survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_dialog_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_dialog_output: %d bytes written to %s (%d rebinds)"
          % (len(text), dest, rebound))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
