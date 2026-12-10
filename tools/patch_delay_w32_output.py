#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/WIN32LIB/DELAY.CPP (cnc_delay_w32)."""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "Delay" in text, "Delay missing"
    assert "CNC_DELAY_W32_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_DELAY_W32_[A-Za-z]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\bDelay_\d+\b", "Delay", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
