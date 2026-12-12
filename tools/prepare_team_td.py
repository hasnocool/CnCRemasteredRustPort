#!/usr/bin/env python3
"""Validate team_td extraction (TIBERIANDAWN/TEAM.CPP). Idempotent.
Verbatim apart from routing: function.h -> team_td.h, mission.h ->
teamstub.h in the cpp; <wwfile.h> and "teamtype.h" dropped and
"abstract.h" -> "teamstub.h" in the header.
"""
import json
import re
import subprocess
import sys
from pathlib import Path
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "team_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
HOIST_ONLY_PAIRS = [
    ('ObjectClass', 'AbstractClass'),
    ('MissionClass', 'ObjectClass'),
    ('TechnoClass', 'MissionClass'),
    ('FootClass', 'TechnoClass'),
    ('InfantryClass', 'FootClass'),
    ('UnitClass', 'FootClass'),
    ('AircraftClass', 'FootClass'),
    ('BuildingClass', 'TechnoClass'),
    ('InfantryTypeClass', 'TechnoTypeClass'),
    ('UnitTypeClass', 'TechnoTypeClass'),
    ('AircraftTypeClass', 'TechnoTypeClass'),
    ('BuildingTypeClass', 'TechnoTypeClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "team_td.h": (root / "team_td.h").read_text(),
        "teamstub.h": (root / "teamstub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")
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


def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `TEAM.H:68-137` declares `TeamClass`'s ten flag members as one
    contiguous `unsigned` run: `IsForcedActive:1`, `IsHasBeen:1`,
    `IsFullStrength:1`, `IsUnderStrength:1`, `IsReforming:1`, `IsLagging:1`,
    `IsAltered:1`, `IsMoving:1`, `IsNextMission:1`, `Suspended:1`. MSVC x86
    packs a contiguous same-type run into ONE unsigned allocation unit, so
    the ten flags share a single 32-bit word (IsForcedActive in bit 0
    through Suspended in bit 9) -- exactly one `unsigned` wide, starting
    4-byte aligned after the `Class`/`House` pointers. The translator lowers
    each flag to a full `u32`, inflating `TeamClass` by 36 bytes and shifting
    every following field off its shipped offset; the shared
    `normalize_cpp2rust.py --bitfields` pass lowers the run back to one
    `pub Bits: u32` word with get_/set_ accessors (the cell/target/coord
    precedent), restoring the shipped layout.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized team record.

    Only `TeamClass`'s own ten flags are manifested. The base
    `AbstractClass` word (`IsActive:1` + `RTTIPad:7` in teamstub.h) is a
    second, separate run belonging to a different module's struct; it is
    not lowered here.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "team_td.h")
    want = ["IsForcedActive", "IsHasBeen", "IsFullStrength", "IsUnderStrength",
            "IsReforming", "IsLagging", "IsAltered", "IsMoving",
            "IsNextMission", "Suspended"]
    team = [e for e in scanned
            if e.get("struct_name") == "TeamClass"
            and [f["name"] for f in e["fields"]] == want]
    if (len(team) != 1 or team[0]["status"] != "ok"
            or team[0]["storage"] != "u32" or team[0]["total_bits"] != 10):
        raise SystemExit(
            "prepare_team_td: expected one ok TeamClass 10-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"]) for e in team])
    widths = [(f["name"], f["width"], f["offset"]) for f in team[0]["fields"]]
    if widths != [(n, 1, i) for i, n in enumerate(want)]:
        raise SystemExit(
            "prepare_team_td: TeamClass flag widths moved: %s" % (widths,))
    (root / "bitfields.json").write_text(json.dumps(team, indent=2) + "\n")

def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "team_td.cpp").read_text()
    assert '#include "team_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    assert '"mission.h"' not in cpp, "mission umbrella survives"
    for m in MEMBERS:
        assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/TEAM.CPP").read_bytes().decode("utf-8", "surrogateescape")
    expect = orig.replace('#include "function.h"', '#include "team_td.h"').replace('#include "mission.h"', '#include "teamstub.h"')
    sys.path.insert(0, str(REPO / "tools"))
    from cnc_long import pin_long, ws_eq
    expect = pin_long(expect).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "team_td.cpp").read_bytes(), expect), "team_td.cpp not verbatim apart from routing"
    orig_h = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/TEAM.H").read_text()
    expect_h = re.sub(r'#include\s*<wwfile\.h>\n', '', orig_h)
    expect_h = re.sub(r'#include\s+"teamtype\.h"\n', '', expect_h)
    expect_h = re.sub(r'#include\s+"abstract\.h"', '#include "teamstub.h"', expect_h)
    sys.path.insert(0, str(REPO / "tools"))
    from cnc_long import pin_long
    expect_h = pin_long(expect_h)
    assert ws_eq((root / "team_td.h").read_text(), expect_h), "team_td.h not verbatim apart from routing"
    stub = (root / "teamstub.h").read_text()
    for needle in ["KIND_TEAM", "TEAMTYPE_MAX 60", "WAYPT_COUNT 28", "class TCountDownTimerClass", "class TeamTypeHeap"]:
        assert needle in stub, f"stub marker missing: {needle}"
    for tu in ["team_td.cpp", "teamstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_team_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    print("prepare_team_td: ok")
    write_bitfield_manifest(root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
