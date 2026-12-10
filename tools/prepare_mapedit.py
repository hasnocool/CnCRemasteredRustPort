#!/usr/bin/env python3
"""Validate mapedit extraction (REDALERT/MAPEDIT.CPP + included MAPEDSEL.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapedit"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["MapEditClass::MapEditClass", "MapEditClass::One_Time", "MapEditClass::Init_IO",
           "MapEditClass::Clear_List", "MapEditClass::Add_To_List", "MapEditClass::AI",
           "MapEditClass::Draw_It", "MapEditClass::Mouse_Moved", "MapEditClass::Main_Menu",
           "MapEditClass::AI_Menu", "MapEditClass::Verify_House", "MapEditClass::Cycle_House",
           "MapEditClass::Fatal", "MapEditClass::Scroll_Map", "MapEditClass::Detach",
           "MapEditClass::Get_Waypoint_Name", "MapEditClass::Update_Waypoint",
           "MapEditClass::Read_INI", "MapEditClass::Write_INI",
           "MapEditClass::Select_Object", "MapEditClass::Popup_Controls"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mapedit.cpp").read_text(errors="replace") + (root / "mapedsel.cpp").read_text(errors="replace")
    assert '#include "mapeditstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    assert '#include	"mapedsel.cpp"' in cpp or '#include "mapedsel.cpp"' in cpp, "mapedsel include missing"
    for src, dst in [("REDALERT/MAPEDIT.CPP", "mapedit.cpp"), ("REDALERT/MAPEDSEL.CPP", "mapedsel.cpp")]:
        orig = (REPO / "CnC_Remastered_Collection" / src).read_bytes()
        expect = orig.replace(b'#include\t"function.h"', b'#include "mapeditstub.h"')
        assert (root / dst).read_bytes() == expect, f"{dst} not verbatim apart from routing"
    for tu in ["mapeditstub.cpp", "mapedit.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapedit_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapedit: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
