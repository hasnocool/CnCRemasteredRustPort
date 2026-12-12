#!/usr/bin/env python3
"""Validate regionsz_w32_td extraction (TIBERIANDAWN/WIN32LIB/REGIONSZ.CPP). Idempotent.

Routing: a leading include of regionsz_w32_td.h (the shipped unit has no includes).
"""
import subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from cnc_long import pin_long, ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "regionsz_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Size_Of_Region(int width, int height)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "regionsz.cpp").read_text()
    assert '#include "regionsz_w32_td.h"' in cpp, "routing missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/REGIONSZ.CPP").read_bytes()
    expect = b'#include "regionsz_w32_td.h"\n' + orig
    # Pin-aware: regen's cnc_long pass rewrites regionsz.cpp in place, so
    # accept either the verbatim routing or its pinned form.
    pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert any(ws_eq((root / "regionsz.cpp").read_bytes(), e) for e in (expect, pinned)), "not verbatim apart from routing"
    for tu in ["regionsz.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_regionsz_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_regionsz_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
