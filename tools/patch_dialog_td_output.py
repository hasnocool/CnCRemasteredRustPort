#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``DIALOG.CPP``
translation needs.

``TIBERIANDAWN/DIALOG.CPP`` is 345 own live lines: eight free functions. There
is no class to flatten. What the translation still needs:

1. **The closure state.** ``WindowList``, ``LogicPage``, ``SeenBuff``,
   ``InMainLoop``, the three font metrics and the twelve font pointers are
   declared in the stub header but defined only in the recorder TU; they are
   rebound to the crate's accessors.
2. **The recorders.** The page, texture, text and font calls are declared
   ``CNC_Record_*`` and defined in the recorder TU; they are rebound to the
   crate recorders.

Usage: patch_dialog_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GLOBALS = (
    ("WindowList_0", "(*crate::window_list())"),
    ("InMainLoop_1", "crate::in_main_loop()"),
    ("SeenBuff_7", "(*crate::seen_buff())"),
    ("LogicPage_9", "(*crate::logic_page_slot())"),
    ("FontXSpacing_20", "(*crate::font_x_spacing())"),
    ("FontYSpacing_21", "(*crate::font_y_spacing())"),
    ("FontHeight_22", "(*crate::font_height())"),
    ("FontPtr_23", "(crate::font_token(0))"),
    ("MapFontPtr_26", "(crate::font_token(3))"),
    ("VCRFontPtr_27", "(crate::font_token(4))"),
    ("GradFont6Ptr_28", "(crate::font_token(5))"),
    ("Font3Ptr_29", "(crate::font_token(6))"),
    ("Font6Ptr_30", "(crate::font_token(7))"),
    ("Font8Ptr_31", "(crate::font_token(8))"),
    ("FontLEDPtr_32", "(crate::font_token(9))"),
    ("Green12FontPtr_33", "(crate::font_token(10))"),
    ("Green12GradFontPtr_34", "(crate::font_token(11))"),
)

CALLS = (
    ("CNC_Record_FillRect_2", "crate::rec_fill_rect"),
    ("CNC_Record_DrawRect_3", "crate::rec_draw_rect"),
    ("CNC_Record_DrawLine_4", "crate::rec_draw_line"),
    ("CNC_Record_PutPixel_5", "crate::rec_put_pixel"),
    ("CNC_Record_Print_6", "crate::rec_print"),
    ("CNC_Record_LogicPage_11", "crate::rec_logic_page"),
    ("CNC_Record_HideMouse_14", "crate::rec_hide_mouse"),
    ("CNC_Record_ShowMouse_16", "crate::rec_show_mouse"),
    ("CNC_Record_Retrieve_17", "crate::rec_retrieve"),
    ("CNC_Record_TextureFill_19", "crate::rec_texture_fill"),
    ("CNC_Record_SetFont_36", "crate::rec_set_font"),
    ("CNC_Record_SetFontPalette_38", "crate::rec_set_font_palette"),
)

FUNCTIONS = (
    "Dialog_Box_43", "Draw_Box_44", "Format_Window_String_46", "Window_Box_47",
    "Simple_Text_Print_49", "Fancy_Text_Print_55", "Fancy_Text_Print_57",
    "Conquer_Clip_Text_Print_58",
)


def assert_shape(text: str) -> None:
    for name in FUNCTIONS:
        if not re.search(r"\bfn %s\(" % re.escape(name), text):
            raise SystemExit("patch_dialog_td_output: the function `%s` is missing" % name)

    for needle, why in (
            ('c"BTEXTURE.SHP"', "the texture name is missing"),
            ("[BoxStyleType; 12]", "the twelve box styles changed"),
            ("Filler: 14,", "the LTGREY filler is missing"),
            ("Filler: 10,", "the LTBLUE filler is missing"),
            ("Filler: 141,", "the CC_GREEN_BKGD filler is missing"),
            ("Filler: 12,", "the BLACK filler is missing")):
        if needle not in text:
            raise SystemExit("patch_dialog_td_output: " + why)

    if text.count("let _border: [[i32; 2]; 12]") == 0 and "_border_48" not in text:
        raise SystemExit("patch_dialog_td_output: the border table changed")
    if text.count("(*xspace_51_get_mut()) = 1;") == 0:
        raise SystemExit("patch_dialog_td_output: the WIN32 xspace is missing")
    if "Box<[VaArg]>" not in text:
        raise SystemExit("patch_dialog_td_output: the varargs lowering changed")
    if "_textfontpal_52_get" not in text:
        raise SystemExit("patch_dialog_td_output: the gradient palette table is missing")

    for ident, _ in GLOBALS:
        if "*&raw mut %s)" % ident not in text:
            raise SystemExit("patch_dialog_td_output: the global `%s` is missing" % ident)
    for name, _ in CALLS:
        if name + "(" not in text:
            raise SystemExit("patch_dialog_td_output: the recorder `%s` is missing" % name)


def rebind(text: str) -> tuple[str, int]:
    count = 0
    for ident, replacement in GLOBALS:
        pattern = re.compile(
            r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut %s,?\s*\)\)"
            % re.escape(ident))
        found = len(pattern.findall(text))
        if found == 0:
            raise SystemExit("patch_dialog_td_output: the shape of `%s` changed" % ident)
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

    text = text.replace("pub unsafe fn S\nimple_Text_Print_49(", "pub unsafe fn Simple_Text_Print_49(")

    assert_shape(text)
    text, rebound = rebind(text)

    for leftover in [ident for ident, _ in GLOBALS] + [name for name, _ in CALLS]:
        if leftover in text:
            raise SystemExit(
                "patch_dialog_td_output: the unresolved closure `%s` survived" % leftover)
    if "force_mut(&mut" in text:
        raise SystemExit("patch_dialog_td_output: a LazyCell global survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_dialog_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_dialog_td_output: %d bytes written to %s (%d rebinds)"
          % (len(text), dest, rebound))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
