#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/_DIPTABL.CPP (cnc__diptabl_w32_td)."""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Common" in text and "Dipthong" in text, "tables missing"
    text = re.sub(r"\b(Common|Dipthong)_\d+", r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
