#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/MORPHPAL.CPP (cnc_morphpal_w32_td).

Stable names for suffixed recorder controls and unit functions. Drops the
residual register_static_destructor registration for TickCount (its shipped
destructor is empty) and fixes __cpp2rust_init_globals moving the TickCount
class object out of its static cell.
"""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Morph_Palette" in text, "Morph_Palette missing"
    assert "CNC_MORPHPAL_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_MORPHPAL_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\b(Morph_Palette|Palette_To_Palette|Set_Palette)_\d+\b", r"\1", text)
    text, n = re.subn(r"\s*register_static_destructor\(\|\| \{\s*\}\);", "", text)
    assert n == 1, f"register_static_destructor count {n}"
    assert text.count("    *TickCount_0_get();\n") == 1, "TickCount init_globals move missing"
    text = text.replace("    *TickCount_0_get();\n", "    let _ = TickCount_0_get();\n")
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
