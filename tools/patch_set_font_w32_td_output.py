#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/SET_FONT.CPP (cnc_set_font_w32_td)."""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Set_Font" in text, "Set_Font missing"
    assert "CNC_SETFONT_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_SETFONT_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\bSet_Font_\d+\b", "Set_Font", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
