#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/LOADPAL.CPP (cnc_loadpal_w32_td).

Stable names for suffixed recorder controls and Load_Palette/Load_Data.
"""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Load_Palette" in text, "Load_Palette missing"
    assert "CNC_LOADPAL_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_LOADPAL_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\b(Load_Palette|Load_Data)_\d+\b", r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
