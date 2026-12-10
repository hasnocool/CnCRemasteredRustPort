#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_ddraw_w32_td (TIBERIANDAWN/WIN32LIB/DDRAW.CPP).

Usage: patch_ddraw_w32_td_output.py IN.rs OUT.rs
"""
import sys
from pathlib import Path

def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_ddraw_w32_td_output.py IN.rs OUT.rs")
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    # --- assertions the translation took ---
    for needle in ("Process_DD_Result", "Check_Overlapped_Blit_Capability",
                   "SurfaceMonitorClass", "Get_Video_Hardware_Capabilities",
                   "Set_DD_Palette", "Wait_Blit"):
        assert needle in text, f"missing {needle}"
    assert '"function.h"' not in text and "umbrella survives" not in text, "umbrella survives"
    dst.write_text(text)
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
