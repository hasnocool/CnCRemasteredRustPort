#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/DIPTHONG.CPP (cnc_dipthong_w32_td)."""
import re, sys
from pathlib import Path
NAMES = ("Fixup_Text", "Dip_Text", "UnDip_Text", "Extract_String")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
