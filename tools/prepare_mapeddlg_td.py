#!/usr/bin/env python3
"""Validate mapeddlg_td extraction (TIBERIANDAWN/MAPEDDLG.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapeddlg_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS")
MEMBERS = ["MapEditClass::New_Scenario", "MapEditClass::Load_Scenario",
           "MapEditClass::Save_Scenario", "MapEditClass::Pick_Scenario",
           "MapEditClass::Size_Map", "MapEditClass::Scenario_Dialog",
           "MapEditClass::Handle_Triggers", "MapEditClass::Select_Trigger",
           "MapEditClass::Edit_Trigger", "MapEditClass::Import_Triggers",
           "MapEditClass::Import_Teams"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mapeddlg_td.cpp").read_text(errors="replace")
    assert '#include "mapeddlgtdstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/MAPEDDLG.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "mapeddlgtdstub.h"')
    assert (root / "mapeddlg_td.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["mapeddlgtdstub.cpp", "mapeddlg_td.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapeddlg_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapeddlg_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
