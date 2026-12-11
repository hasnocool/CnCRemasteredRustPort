#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/REGIONSZ.CPP (cnc_regionsz_w32_td)."""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Size_Of_Region" in text, "Size_Of_Region missing"
    text = re.sub(r"\bSize_Of_Region_\d+\b", "Size_Of_Region", text)
    text, n = re.subn(r"\(width\)\s*\*\s*\(height\)", "(width).wrapping_mul(height)", text)
    assert n == 1, f"expected 1 wrapping_mul site, found {n}"
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
