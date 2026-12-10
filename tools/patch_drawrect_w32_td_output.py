#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/DRAWRECT.CPP (cnc_drawrect_w32_td).

Stable names for the suffixed recorder controls (the stub TU is translated
first, so definitions share the suffixes).
"""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Draw_Rect" in text, "Draw_Rect missing"
    assert "CNC_DRAWRECT_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_DRAWRECT_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
