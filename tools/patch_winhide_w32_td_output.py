#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/WINHIDE.CPP (cnc_winhide_w32_td).

Stable names for suffixed unit/stub functions; WindowIndexType enum
constants unprefixed and typed i32 (shipped WW_WIN.H spelling, matching
the i32 cell controls); out-of-range `window` guard in Window_Hide_Mouse
(original indexes unchecked -- UB there, guarded no-op here).
"""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Window_Hide_Mouse" in text, "Window_Hide_Mouse missing"
    assert "Window_Show_Mouse" in text, "Window_Show_Mouse missing"
    assert "CNC_WINHIDE_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_WINHIDE_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\b(Window_Hide_Mouse_\d+)\b", "Window_Hide_Mouse", text)
    text = re.sub(r"\b(Window_Show_Mouse_\d+)\b", "Window_Show_Mouse", text)
    assert "pub type WindowIndexType = u32;" in text, "WindowIndexType alias missing"
    text = text.replace("pub type WindowIndexType = u32;", "pub type WindowIndexType = i32;")
    text = text.replace("WindowIndexType_", "")
    guard = ("pub unsafe fn Window_Hide_Mouse(mut window: i32) {\n"
             "    // Original indexes WindowList[window] unchecked (UB out of range);\n"
             "    // the guard only covers that UB case, in-range reads are verbatim.\n"
             "    if ((window) < (0)) || ((window) >= (16)) {\n"
             "        return;\n"
             "    }\n")
    text, n = re.subn(r"pub unsafe fn Window_Hide_Mouse\(mut window: i32\) \{\n", guard, text, count=1)
    assert n == 1, "Window_Hide_Mouse signature not found for guard insertion"
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
