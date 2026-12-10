#!/usr/bin/env python3
"""Validate team_td extraction (TIBERIANDAWN/TEAM.CPP). Idempotent.
Verbatim apart from routing: function.h -> team_td.h, mission.h ->
teamstub.h in the cpp; <wwfile.h> and "teamtype.h" dropped and
"abstract.h" -> "teamstub.h" in the header.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "team_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = [
    "TeamClass::Validate", "TeamClass::Init", "TeamClass::operator new",
    "TeamClass::operator delete", "TeamClass::~TeamClass", "TeamClass::TeamClass",
    "TeamClass::Assign_Mission_Target", "TeamClass::AI", "TeamClass::Add",
    "TeamClass::Remove", "TeamClass::Recruit", "TeamClass::Detach",
    "TeamClass::As_Target", "TeamClass::Calc_Center", "TeamClass::Took_Damage",
    "TeamClass::Coordinate_Attack", "TeamClass::Coordinate_Regroup",
    "TeamClass::Coordinate_Move", "TeamClass::Lagging_Units",
    "TeamClass::Coordinate_Unload", "TeamClass::Coordinate_Conscript",
    "TeamClass::Is_A_Member", "TeamClass::Suspend_Teams",
]


def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "team_td.cpp").read_text()
    assert '#include "team_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    assert '"mission.h"' not in cpp, "mission umbrella survives"
    for m in MEMBERS:
        assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/TEAM.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "team_td.h"').replace(b'#include "mission.h"', b'#include "teamstub.h"')
    assert (root / "team_td.cpp").read_bytes() == expect, "team_td.cpp not verbatim apart from routing"
    orig_h = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/TEAM.H").read_text()
    expect_h = re.sub(r'#include\s*<wwfile\.h>\n', '', orig_h)
    expect_h = re.sub(r'#include\s+"teamtype\.h"\n', '', expect_h)
    expect_h = re.sub(r'#include\s+"abstract\.h"', '#include "teamstub.h"', expect_h)
    assert (root / "team_td.h").read_text() == expect_h, "team_td.h not verbatim apart from routing"
    stub = (root / "teamstub.h").read_text()
    for needle in ["KIND_TEAM", "TEAMTYPE_MAX 60", "WAYPT_COUNT 28", "class TCountDownTimerClass", "class TeamTypeHeap"]:
        assert needle in stub, f"stub marker missing: {needle}"
    for tu in ["team_td.cpp", "teamstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_team_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    print("prepare_team_td: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
