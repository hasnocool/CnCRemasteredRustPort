#!/usr/bin/env python3
"""Validate mapedplc extraction (TIBERIANDAWN/MAPEDPLC.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapedplc"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS")
MEMBERS = ["MapEditClass::Placement_Dialog", "MapEditClass::Start_Placement",
           "MapEditClass::Place_Object", "MapEditClass::Cancel_Placement",
           "MapEditClass::Place_Next", "MapEditClass::Place_Prev",
           "MapEditClass::Place_Next_Category", "MapEditClass::Place_Prev_Category",
           "MapEditClass::Place_Home", "MapEditClass::Toggle_House",
           "MapEditClass::Set_House_Buttons", "MapEditClass::Start_Trigger_Placement",
           "MapEditClass::Stop_Trigger_Placement", "MapEditClass::Place_Trigger",
           "MapEditClass::Start_Base_Building", "MapEditClass::Cancel_Base_Building",
           "MapEditClass::Build_Base_To"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mapedplc_td.cpp").read_text(errors="replace")
    assert '#include "mapedplctdstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/MAPEDPLC.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "mapedplctdstub.h"')
    assert ws_eq((root / "mapedplc_td.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["mapedplctdstub.cpp", "mapedplc_td.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapedplc_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapedplc_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
