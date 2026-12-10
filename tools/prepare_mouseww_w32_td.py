#!/usr/bin/env python3
"""Validate mouseww_w32_td extraction (TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP). Idempotent.

Routing: mouse.h becomes mouseww_w32_td.h. <mmsystem.h> stays verbatim and
resolves to the recorder shim in the extraction dir.
"""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mouseww_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["WWMouseClass::WWMouseClass", "WWMouseClass::~WWMouseClass", "WWMouseClass::Process_Mouse", "WWMouseClass::Set_Cursor", "WWMouseClass::Conditional_Hide_Mouse", "WWMouseClass::Get_Mouse_XY", "Process_Mouse( UINT event_id"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mouseww.cpp").read_text()
    assert '#include "mouseww_w32_td.h"' in cpp, "routing missing"
    assert '"mouse.h"' not in cpp, "original header survives"
    assert (root / "mmsystem.h").exists(), "mmsystem shim missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP").read_bytes()
    expect = orig.replace(b'#include "mouse.h"', b'#include "mouseww_w32_td.h"', 1)
    assert (root / "mouseww.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["mouseww.cpp", "mousewwstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mouseww_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mouseww_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
