#!/usr/bin/env python3
"""Normalise the ``foot_td`` extraction for cpp2rust.

``TIBERIANDAWN/FOOT.CPP`` (107668 bytes, 2098 lines) includes only
``function.h``; ``FOOT.H`` (12150 bytes) includes ``target.h``, ``type.h``,
``techno.h`` and ``ftimer.h``. Measured with
``tools/measure_units.py --defines shipped``: **769 own live lines**, class
set ``['AircraftClass', 'BuildingClass', 'BulletTypeClass', 'EventClass',
'FootClass', 'InfantryClass', 'InfantryTypeClass', 'ObjectClass',
'RadioClass', 'TechnoClass', 'TechnoTypeClass', 'Techno_Type_Class',
'TriggerClass', 'UnitClass']``.

Deterministic extraction: the vendor ``FOOT.CPP``/``FOOT.H`` are copied
byte-for-byte to ``cpp/extracted/foot_td/foot.cpp``/``foot.h`` (byte counts
asserted), then idempotently routed: the umbrella include in the .cpp is
replaced by ``footstub.h`` and the header's four includes are dropped (the
stub includes the header at its cut point, so ``TechnoClass`` is complete
before ``FootClass`` is defined). Asserts the extraction compiles to 0
errors, every closure name is reached, all 41 shipped bodies survive, and
the stub carries the closure.

Usage: prepare_foot_td.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "foot_td"
VENDOR = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"

VENDOR_CPP_BYTES = 107668
VENDOR_H_BYTES = 12150

CLOSURE = ("FootClass", "TechnoClass", "HouseClass", "MapClass",
           "CellClass", "TeamClass", "TriggerClass", "Target_Legal",
           "Coord_Add", "Adjacent_Cell", "Direction256", "PathType")

BODIES = (
    "FootClass::FootClass(void)",
    "FootClass::~FootClass(void)",
    "FootClass::FootClass(HousesType house)",
    "void FootClass::Debug_Dump(MonoClass *mono) const",
    "void FootClass::Set_Speed(int speed)",
    "bool FootClass::Mark(MarkType mark)",
    "bool FootClass::Basic_Path(void)",
    "int FootClass::Mission_Move(void)",
    "int FootClass::Mission_Capture(void)",
    "int FootClass::Mission_Attack(void)",
    "int FootClass::Mission_Guard(void)",
    "int FootClass::Mission_Hunt(void)",
    "int FootClass::Mission_Timed_Hunt(void)",
    "bool FootClass::Stop_Driver(void)",
    "bool FootClass::Start_Driver(COORDINATE &headto)",
    "COORDINATE FootClass::Sort_Y(void) const",
    "void FootClass::Stun(void)",
    "void FootClass::Approach_Target(void)",
    "int FootClass::Mission_Guard_Area(void)",
    "bool FootClass::Unlimbo(COORDINATE coord, DirType dir)",
    "void FootClass::Assign_Mission(MissionType order)",
    "bool FootClass::Limbo(void)",
    "ResultType FootClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)",
    "void FootClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "void FootClass::Active_Click_With(ActionType action, CELL cell)",
    "void FootClass::Per_Cell_Process(bool center)",
    "void FootClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom)",
    "bool FootClass::Restore_Mission(void)",
    "RadioMessageType FootClass::Receive_Message(RadioClass * from, RadioMessageType message, long & param)",
    "int FootClass::Mission_Enter(void)",
    "void FootClass::Assign_Destination(TARGET target)",
    "void FootClass::Detach_All(bool all)",
    "int FootClass::Rescue_Mission(TARGET tarcom)",
    "void FootClass::Death_Announcement(TechnoClass const * source) const",
    "TARGET FootClass::Greatest_Threat(ThreatType method) const",
    "void FootClass::Detach(TARGET target, bool all)",
    "int FootClass::Offload_Tiberium_Bail(void)",
    "MoveType FootClass::Can_Enter_Cell(CELL , FacingType) const",
    "bool FootClass::Can_Demolish(void) const",
    "void FootClass::Sell_Back(int control)",
    "COORDINATE FootClass::Likely_Coord(void) const",
)

STUB_NEEDLES = (
    "Desired_Facing256",
    "AdjacentCell[FACING_COUNT]",
    "Coord_Add",
    "Direction256",
    "THREAT_GROUND",
    "CNC_FootTd_Set_PlayerPtr",
    "class FootOutList",
    "void Refund_Money(unsigned money);",
    "TCountDownTimerClass BlitzTime;",
    "short const * Overlap_List(void) const;",
    "bool Spring(EventType event, CELL cell);",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def extract(root: Path) -> bool:
    changed = False
    for vendor_name, local_name, want_bytes in (
            ("FOOT.CPP", "foot.cpp", VENDOR_CPP_BYTES),
            ("FOOT.H", "foot.h", VENDOR_H_BYTES)):
        src = VENDOR / vendor_name
        data = src.read_bytes()
        if len(data) != want_bytes:
            raise SystemExit("prepare_foot_td: %s is %d bytes, expected %d"
                             % (vendor_name, len(data), want_bytes))
        dst = root / local_name
        if not dst.exists() or dst.read_bytes() != data:
            dst.write_bytes(data)
            changed = True
    return changed


def route(root: Path) -> bool:
    changed = False
    source = root / "foot.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "footstub.h"\n', text)
    if '#include "footstub.h"' not in new:
        raise SystemExit("prepare_foot_td: the module no longer includes footstub.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "foot.h"
    text = header.read_text()
    new = text
    for inc in ("target.h", "type.h", "techno.h", "ftimer.h"):
        new = re.sub(r'#include\s+"%s"\s*\n' % inc, "", new)
    if "Routing: the umbrella includes" not in new:
        new = new.replace("#define FOOT_H",
                          '#define FOOT_H\n\n/* Routing: the umbrella includes (target/type/techno/ftimer) are\n'
                          '** replaced by `footstub.h`, which includes this header at its cut\n'
                          '** point so `TechnoClass` is complete before `FootClass` is defined. */', 1)
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_foot_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
         str(root / "foot.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_foot_td: preprocessing failed: %s"
                         % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "foot.cpp").read_text())
    for needle in BODIES:
        if needle not in source:
            raise SystemExit("prepare_foot_td: shipped body missing: `%s`" % needle)
    if source.count("House->CurUnits++;") != 2:
        raise SystemExit("prepare_foot_td: the normal-constructor CurUnits increment is missing")
    if source.count("return(TICKS_PER_SECOND+3);") != 1:
        raise SystemExit("prepare_foot_td: the Mission_Move delay is missing")
    header = strip_comments((root / "foot.h").read_text())
    for needle in ("class FootClass :\tpublic TechnoClass",
                   "unsigned char const Speed;",
                   "virtual ~FootClass(void);",
                   "COORDINATE HeadToCoord;"):
        if needle not in header:
            raise SystemExit("prepare_foot_td: the header lost `%s`" % needle)
    stub = (root / "footstub.h").read_text()
    for needle in STUB_NEEDLES:
        if needle not in stub and needle not in (root / "footstub.cpp").read_text():
            raise SystemExit("prepare_foot_td: the stub lost `%s`" % needle)
    if 'function.h' in strip_comments((root / "foot.cpp").read_text()):
        raise SystemExit("prepare_foot_td: the umbrella is still included")
    for inc in ("target.h", "type.h", "techno.h", "ftimer.h"):
        if inc in strip_comments((root / "foot.h").read_text()):
            raise SystemExit("prepare_foot_td: foot.h still includes %s" % inc)


def write_bitfield_manifest(root):
    """Write bitfields.json from the module headers for normalize.

    `FOOT.H` declares eight contiguous `unsigned Is...:1` members
    (IsInitiated..IsUnloading) and the closure's `AbstractClass`
    (footstub.h) declares `IsActive:1`, `IsRecentlyCreated:1`. MSVC x86
    packs each contiguous same-type run into ONE unsigned allocation
    unit, so the shared `normalize_cpp2rust.py --bitfields` pass lowers
    each run to one word with get_/set_ accessors (the cell/target/coord
    precedent): `Bits` for FootClass's run, `Bits_IsActive` for
    AbstractClass's (distinct so flattened derived structs carrying both
    words cannot rebind either accessor set to the wrong word through
    the patch base-field restore). The Tiberian Dawn FootClass run is
    eight flags where Red Alert's is thirteen; the variants are separate
    modules.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    want = ["IsInitiated", "IsNewNavCom", "IsPlanningToLook",
            "IsDeploying", "IsFiring", "IsRotating", "IsDriving",
            "IsUnloading"]
    foot = [e for e in scan_bitfields.scan(root / "foot.h")
            if e.get("struct_name") == "FootClass"
            and [f["name"] for f in e["fields"]] == want]
    if len(foot) != 1 or foot[0]["status"] != "ok" or foot[0]["storage"] != "u32":
        raise SystemExit(
            "prepare_foot_td: expected one ok FootClass 8-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"]) for e in foot])
    widths = [(f["name"], f["width"], f["offset"]) for f in foot[0]["fields"]]
    if widths != [(n, 1, i) for i, n in enumerate(want)]:
        raise SystemExit(
            "prepare_foot_td: FootClass flag widths moved: %s" % (widths,))
    want_abs = ["IsActive", "IsRecentlyCreated"]
    abstract = [e for e in scan_bitfields.scan(root / "footstub.h")
                if e.get("struct_name") == "AbstractClass"
                and [f["name"] for f in e["fields"]] == want_abs]
    if len(abstract) != 1 or abstract[0]["status"] != "ok" \
            or abstract[0]["storage"] != "u32":
        raise SystemExit(
            "prepare_foot_td: expected one ok AbstractClass 2-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"])
                               for e in abstract])
    abs_widths = [(f["name"], f["width"], f["offset"])
                  for f in abstract[0]["fields"]]
    if abs_widths != [("IsActive", 1, 0), ("IsRecentlyCreated", 1, 1)]:
        raise SystemExit(
            "prepare_foot_td: AbstractClass flag widths moved: %s" % (abs_widths,))
    abstract[0]["word_name"] = "Bits_IsActive"
    (root / "bitfields.json").write_text(
        json.dumps(foot + abstract, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    changed = extract(root)
    changed = route(root) or changed
    assert_shipped(root)
    # Pin Win32 long widths (32-bit) after the shipped-body asserts and
    # before compiling: extract() resets foot.cpp/foot.h from the vendor
    # copies each run, so the committed stub must be re-pinned with them
    # or the two disagree on `long &` parameters.
    from cnc_long import pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    compile_one(root, "foot.cpp")
    compile_one(root, "footstub.cpp")
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_foot_td: `%s` is not reached by the module" % name)
    print("prepare_foot_td: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "already prepared"))
    write_bitfield_manifest(root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
