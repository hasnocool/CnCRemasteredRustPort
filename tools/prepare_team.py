#!/usr/bin/env python3
"""Validate team extraction (REDALERT/TEAM.CPP). Idempotent.
Measured shipped: 1431 own live lines.
"""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "team"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["TeamClass::Init", "TeamClass::operator new", "TeamClass::operator delete",
           "TeamClass::~TeamClass", "TeamClass::TeamClass", "TeamClass::Assign_Mission_Target",
           "TeamClass::AI", "TeamClass::Add", "TeamClass::Can_Add", "TeamClass::Remove",
           "TeamClass::Recruit", "TeamClass::Detach", "TeamClass::Calc_Center",
           "TeamClass::Took_Damage", "TeamClass::Coordinate_Attack", "TeamClass::Coordinate_Regroup",
           "TeamClass::Coordinate_Do", "TeamClass::Coordinate_Move", "TeamClass::Lagging_Units",
           "TeamClass::TMission_Unload", "TeamClass::TMission_Load", "TeamClass::Coordinate_Conscript",
           "TeamClass::Is_A_Member", "TeamClass::Suspend_Teams", "TeamClass::Is_Leaving_Map",
           "TeamClass::Has_Entered_Map", "TeamClass::Scan_Limit", "TeamClass::TMission_Formation",
           "TeamClass::TMission_Attack", "TeamClass::TMission_Spy", "TeamClass::TMission_Follow",
           "TeamClass::TMission_Loop", "TeamClass::TMission_Invulnerable", "TeamClass::TMission_Set_Global",
           "TeamClass::TMission_Patrol", "TeamClass::TMission_Deploy", "TeamClass::Fetch_A_Leader",
           "_Is_It_Breathing", "_Is_It_Playing"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "team.cpp").read_text()
    assert '#include "team.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    assert '"mission.h"' not in cpp, "mission umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/TEAM.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "team.h"').replace(b'#include "mission.h"', b'#include "teamstub.h"')
    assert (root / "team.cpp").read_bytes() == expect, "team.cpp not verbatim apart from routing"
    orig_h = (REPO / "CnC_Remastered_Collection/REDALERT/TEAM.H").read_text()
    import re
    expect_h = re.sub(r'#include\s+"wwfile\.h"\n', '', orig_h)
    expect_h = re.sub(r'#include\s+"teamtype\.h"\n', '', expect_h)
    expect_h = re.sub(r'#include\s+"abstract\.h"\n', '#include "teamstub.h"\n', expect_h)
    assert (root / "team.h").read_text() == expect_h, "team.h not verbatim apart from routing"
    stub = (root / "teamstub.h").read_text()
    for needle in ["1431 own live lines", "RTTI_TEAM", "TMISSION_HOUND_DOG", "WAYPT_COUNT 101", "CNC_MissionRecruitable"]:
        assert needle in stub, f"stub marker missing: {needle}"
    for tu in ["team.cpp", "teamstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_team_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    print("prepare_team: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
