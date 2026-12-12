#!/usr/bin/env python3
"""Validate diptabl_w32_td extraction (TIBERIANDAWN/WIN32LIB/_DIPTABL.CPP). Idempotent.

Routing: a leading include of diptabl.h (the shipped unit has no includes),
and the trailing DOS EOF byte (0x1A) removed, as tools/prepare_source.py does.
"""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "diptabl_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Common[16]", "Dipthong[16][8]"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "diptabl.cpp").read_text()
    assert '#include "diptabl.h"' in cpp, "routing missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/_DIPTABL.CPP").read_bytes()
    expect = b'#include "diptabl.h"\n' + orig.replace(b"\x1a", b"")
    assert ws_eq((root / "diptabl.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["diptabl.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc__diptabl_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_diptabl_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
