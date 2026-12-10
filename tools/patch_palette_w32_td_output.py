#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/PALETTE.CPP (cnc_palette_w32_td).

Stable names for the suffixed unit and recorder functions. (The
extern "C" CurrentPalette array is defined in palettestub.cpp with an
initializer so cpp2rust emits its definition.)
"""
import re, sys
from pathlib import Path
NAMES = ("Set_Palette_Range", "Set_Palette_Color", "Set_Palette", "Fade_Palette_To", "Determine_Bump_Rate", "Bump_Palette")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_PALETTE_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(%s)_\d+\b" % "|".join(NAMES), r"\1", text)
    text = re.sub(r"\b(CNC_PALETTE_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    assert "pub static CurrentPalette_0" in text, "CurrentPalette_0 definition missing"
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
