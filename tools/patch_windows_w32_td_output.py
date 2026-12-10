#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/WINDOWS.CPP (cnc_windows_w32_td).

  * the `switch!(match ...)` in Window_Print (the normaliser's switch
    lowering missed this site): plain `match`, dropping the macro call's
    closing paren, and arm-level C++ `break;`s removed (no-ops in a
    match; session precedent);
  * the Window_More_Ptr accessor return types carry a stray `>,` token
    from the normaliser's SyncCell wrapping: drop it.
"""
import re, sys
from pathlib import Path
NAMES = ("Standard_More_Prompt", "Set_More_Prompt", "Set_More_On", "Set_More_Off",
         "Change_Window", "Change_New_Window", "New_Window", "Window_Int_Print", "Window_Print",
         "Char_Pixel_Width", "String_Pixel_Width", "GetCursorPos")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        if name == "GetCursorPos":
            continue
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_WINDOWS_W32_TD_Reset" in text, "recorder missing"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_WINDOWS_W32_TD_[A-Za-z0-9]+?)_\d+\b", r"\1", text)
    old_syntax = "unsafe fn(*const c_char, i32, i32, i32)>, {"
    assert text.count(old_syntax) == 2, "Window_More_Ptr accessor syntax sites"
    text = text.replace(old_syntax, "unsafe fn(*const c_char, i32, i32, i32)> {")
    old_open = "        switch!(match (c as i32) {"
    assert text.count(old_open) == 1, "Window_Print switch open"
    text = text.replace(old_open, "        match (c as i32) {")
    old_close = "        });\n    }\n    if ((*Pos_65_get_mut()) != 0) {"
    assert text.count(old_close) == 1, "Window_Print switch close"
    text = text.replace(old_close, "        }\n    }\n    if ((*Pos_65_get_mut()) != 0) {")
    lo = text.index("pub unsafe fn Window_Print(")
    hi = text.index("pub unsafe fn Scroll_Window", lo)
    seg, n = re.subn(r"(?m)^ {16}break;\n", "", text[lo:hi])
    assert n == 10, f"Window_Print arm breaks removed {n}, want 10"
    text = text[:lo] + seg + text[hi:]
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
