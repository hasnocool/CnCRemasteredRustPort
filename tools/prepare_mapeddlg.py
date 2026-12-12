#!/usr/bin/env python3
"""Validate mapeddlg extraction (REDALERT/MAPEDDLG.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapeddlg"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["MapEditClass::New_Scenario", "MapEditClass::Load_Scenario",
           "MapEditClass::Save_Scenario", "MapEditClass::Pick_Scenario",
           "MapEditClass::Size_Map", "MapEditClass::Scenario_Dialog",
           "MapEditClass::Handle_Triggers", "MapEditClass::Select_Trigger"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mapeddlg.cpp").read_text(errors="replace")
    assert '#include "mapeddlgstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/MAPEDDLG.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "mapeddlgstub.h"')
    # Pin-aware: regen's cnc_long pass rewrites mapeddlg.cpp in place, so
    # accept either the verbatim routing or its pinned form, ignoring the
    # prepended typedef preamble.
    pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    actual = clean_text(without_preamble((root / "mapeddlg.cpp").read_bytes()))
    assert any(ws_eq(actual, without_preamble(e)) for e in (expect, pinned)), "not verbatim apart from routing"
    for tu in ["mapeddlgstub.cpp", "mapeddlg.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapeddlg_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapeddlg: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
