#!/usr/bin/env python3
"""Validate vortex extraction (REDALERT/VORTEX.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "vortex"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["ChronalVortexClass::ChronalVortexClass", "ChronalVortexClass::~ChronalVortexClass",
           "ChronalVortexClass::Appear", "ChronalVortexClass::Disappear",
           "ChronalVortexClass::Hide", "ChronalVortexClass::Show",
           "ChronalVortexClass::Stop", "ChronalVortexClass::Load",
           "ChronalVortexClass::Save", "ChronalVortexClass::AI",
           "ChronalVortexClass::Movement", "ChronalVortexClass::Set_Target",
           "ChronalVortexClass::Attack", "ChronalVortexClass::Zap_Target",
           "ChronalVortexClass::Coordinate_Remap", "ChronalVortexClass::Render",
           "ChronalVortexClass::Set_Redraw", "ChronalVortexClass::Setup_Remap_Tables",
           "ChronalVortexClass::Build_Fading_Table", "ChronalVortexClass::Detach"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "vortex.cpp").read_text()
    assert '#include "vortex.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/VORTEX.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "vortex.h"')
    assert ws_eq((root / "vortex.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["vortex.cpp", "vortexstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_vortex_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_vortex: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
