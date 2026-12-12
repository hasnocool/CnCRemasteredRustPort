#!/usr/bin/env python3
"""Validate ddraw_w32_td extraction (TIBERIANDAWN/WIN32LIB/DDRAW.CPP). Idempotent.

Routing: misc.h/gbuffer.h/palette.h/stdio.h become ddraw_w32_td.h.
"""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ddraw_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Process_DD_Result", "Check_Overlapped_Blit_Capability", "Set_Video_Mode", "Reset_Video_Mode", "Get_Free_Video_Memory", "Get_Video_Hardware_Capabilities", "Wait_Vert_Blank", "Set_DD_Palette", "Wait_Blit", "SurfaceMonitorClass::SurfaceMonitorClass", "SurfaceMonitorClass::Add_DD_Surface", "SurfaceMonitorClass::Remove_DD_Surface", "SurfaceMonitorClass::Got_Surface_Already", "SurfaceMonitorClass::Restore_Surfaces", "SurfaceMonitorClass::Set_Surface_Focus", "SurfaceMonitorClass::Release"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "ddraw.cpp").read_text()
    assert '#include "ddraw_w32_td.h"' in cpp, "routing missing"
    assert '"misc.h"' not in cpp and "<gbuffer.h>" not in cpp and "<palette.h>" not in cpp, "original headers survive"
    assert (root / "ddraw_w32_td.h").exists() and (root / "ddrawstub.cpp").exists(), "stub files missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/DDRAW.CPP").read_bytes()
    old = b'#include "misc.h"\n#include <gbuffer.h>\n#include <palette.h>\n#include "stdio.h"'
    assert old in orig, "original include block not found"
    expect = orig.replace(old, b'#include "ddraw_w32_td.h"', 1)
    assert ws_eq((root / "ddraw.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["ddraw.cpp", "ddrawstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_ddraw_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_ddraw_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
