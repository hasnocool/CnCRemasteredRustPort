#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/FONT.CPP (cnc_font_w32_td)."""
import re, sys
from pathlib import Path
NAMES = ("Char_Pixel_Width", "String_Pixel_Width", "Get_Next_Text_Print_XY")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_FONT_W32_TD_Reset" in text, "recorder missing"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_FONT_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
