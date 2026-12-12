#!/usr/bin/env python3
"""Validate mapedit_td extraction (TIBERIANDAWN/MAPEDIT.CPP + included MAPEDSEL.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapedit_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS")
MEMBERS = ["MapEditClass::MapEditClass", "MapEditClass::One_Time", "MapEditClass::Init_IO",
           "MapEditClass::Clear_List", "MapEditClass::Add_To_List", "MapEditClass::AI",
           "MapEditClass::Draw_It", "MapEditClass::Mouse_Moved", "MapEditClass::Main_Menu",
           "MapEditClass::AI_Menu", "MapEditClass::Verify_House", "MapEditClass::Cycle_House",
           "MapEditClass::Fatal", "MapEditClass::Scroll_Map", "MapEditClass::Detach",
           "MapEditClass::Read_INI", "MapEditClass::Write_INI",
           "MapEditClass::Select_Object", "MapEditClass::Popup_Controls", "MapEditClass::Grab_Object",
           "MapEditClass::Move_Grabbed_Object", "MapEditClass::Change_House"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mapedit_td.cpp").read_text(errors="replace") + (root / "mapedsel.cpp").read_text(errors="replace")
    assert '#include "mapedittdstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    assert '#include\t"mapedsel.cpp"' in cpp or '#include "mapedsel.cpp"' in cpp, "mapedsel include missing"
    for src, dst in [("TIBERIANDAWN/MAPEDIT.CPP", "mapedit_td.cpp"), ("TIBERIANDAWN/MAPEDSEL.CPP", "mapedsel.cpp")]:
        orig = (REPO / "CnC_Remastered_Collection" / src).read_bytes()
        expect = orig.replace(b'#include\t"function.h"', b'#include "mapedittdstub.h"')
        # Pin-aware: regen's cnc_long pass rewrites the extraction in place,
        # so accept either the verbatim routing or its pinned form.
        pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
        actual = clean_text(without_preamble((root / dst).read_bytes()))
        assert any(ws_eq(actual, without_preamble(e)) for e in (expect, pinned)), f"{dst} not verbatim apart from routing"
    for tu in ["mapedittdstub.cpp", "mapedit_td.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapedit_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapedit_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
