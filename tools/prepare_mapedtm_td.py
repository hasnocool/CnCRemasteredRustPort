#!/usr/bin/env python3
"""Validate mapedtm_td extraction (TIBERIANDAWN/MAPEDTM.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapedtm_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS")
MEMBERS = ["MapEditClass::Handle_Teams", "MapEditClass::Select_Team",
           "MapEditClass::Edit_Team", "MapEditClass::Team_Members",
           "MapEditClass::Draw_Member", "MapEditClass::Build_Mission_List"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mapedtm_td.cpp").read_text(errors="replace")
    assert '#include "mapedtmtdstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/MAPEDTM.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "mapedtmtdstub.h"')
    assert (root / "mapedtm_td.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["mapedtmtdstub.cpp", "mapedtm_td.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapedtm_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapedtm_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
