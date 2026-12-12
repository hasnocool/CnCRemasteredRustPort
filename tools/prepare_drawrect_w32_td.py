#!/usr/bin/env python3
"""Validate drawrect_w32_td extraction (TIBERIANDAWN/WIN32LIB/DRAWRECT.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "drawrect_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["GraphicViewPortClass::Draw_Rect"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "drawrect.cpp").read_text()
    assert '#include "drawrect.h"' in cpp, "routing missing"
    assert '"gbuffer.h"' not in cpp and '"misc.h"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/DRAWRECT.CPP").read_bytes()
    expect = orig.replace(b'#include "gbuffer.h"\n#include "misc.h"', b'#include "drawrect.h"', 1)
    assert ws_eq((root / "drawrect.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["drawrect.cpp", "drawrectstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_drawrect_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_drawrect_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
