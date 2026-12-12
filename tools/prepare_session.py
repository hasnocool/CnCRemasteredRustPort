#!/usr/bin/env python3
"""Validate session extraction (REDALERT/SESSION.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq, without_preamble, clean_text, pin_long
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "session"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["SessionClass::SessionClass", "SessionClass::One_Time", "SessionClass::Init",
           "SessionClass::Create_Connections", "SessionClass::Am_I_Master",
           "SessionClass::Save", "SessionClass::Load",
           "SessionClass::Read_MultiPlayer_Settings", "SessionClass::Write_MultiPlayer_Settings",
           "SessionClass::Read_Scenario_Descriptions", "SessionClass::Free_Scenario_Descriptions",
           "SessionClass::Trap_Object", "SessionClass::Compute_Unique_ID",
           "MultiMission::MultiMission", "MultiMission::Draw_It", "Is_Mission_Counterstrike"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "session.cpp").read_text()
    assert '#include "sessionstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/SESSION.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "sessionstub.h"')
    pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert any(ws_eq(clean_text(without_preamble((root / "session.cpp").read_bytes())), without_preamble(e)) for e in (expect, pinned)), "not verbatim apart from routing"
    for tu in ["sessionstub.cpp", "session.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_session_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_session: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
