#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/GETSHAPE.CPP (cnc_getshape_w32_td)."""
import re, sys
from pathlib import Path
NAMES = ("Get_Shape_Size", "Get_Shape_Uncomp_Size", "Get_Shape_Data", "Extract_Shape_Count", "Extract_Shape", "Get_Shape_Width", "Get_Shape_Height", "Set_Shape_Height", "Restore_Shape_Height", "Get_Shape_Original_Height")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    text = re.sub(r"\b(%s)_\d+\b" % "|".join(NAMES), r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
