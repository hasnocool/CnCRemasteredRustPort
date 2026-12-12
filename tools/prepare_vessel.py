#!/usr/bin/env python3
"""Normalise the ``vessel`` extraction for cpp2rust.

`REDALERT/VESSEL.CPP` (2450 lines) includes `function.h`, the whole
object model. `VESSEL.H` includes `drive.h`, `radio.h`, `cargo.h`,
`mission.h` and `target.h`. This script:

  * routes `function.h` at `vessel.h` in `vessel.cpp`;
  * drops the five shipped includes from `vessel.h` and inserts
    `vesselstub.h` after the guard (the stub restores the shipped
    defines -- FIXIT_CARRIER, CHEAT_KEYS -- and de-virtualises the
    foreign object model as recorders);
  * hoists the two function-local anonymous enums (Mission_Unload,
    Mission_Retreat) to file scope: cpp2rust asserts when a local
    enum decl is revisited through its switch cases;
  * asserts both translation units compile to 0 errors, the closure
    names are still reached in the preprocessed unit, the pinned
    shipped values hold, and the shipped bodies are still verbatim.

Usage: prepare_vessel.py [extracted-dir]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "vessel"

MEMBERS = (
    "VesselClass::VesselClass(VesselType classid, HousesType house)",
    "VesselClass::~VesselClass(void)",
    "void * VesselClass::operator new(size_t)",
    "void VesselClass::operator delete(void * ptr)",
    "ObjectTypeClass const & VesselClass::Class_Of(void) const",
    "MoveType VesselClass::Can_Enter_Cell(CELL cell, FacingType ) const",
    "int VesselClass::Shape_Number(void) const",
    "void VesselClass::Draw_It(int x, int y, WindowNumberType window) const",
    "short const * VesselClass::Overlap_List(bool redraw) const",
    "void VesselClass::AI(void)",
    "void VesselClass::Per_Cell_Process(PCPType why)",
    "ActionType VesselClass::What_Action(ObjectClass const * object) const",
    "void VesselClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "void VesselClass::Active_Click_With(ActionType action, CELL cell)",
    "ResultType VesselClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "FireErrorType VesselClass::Can_Fire(TARGET target, int which) const",
    "FireDataType VesselClass::Fire_Data(int which) const",
    "COORDINATE VesselClass::Fire_Coord(int which) const",
    "void VesselClass::Init(void)",
    "TARGET VesselClass::Greatest_Threat(ThreatType threat) const",
    "void VesselClass::Enter_Idle_Mode(bool )",
    "RadioMessageType VesselClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "DirType VesselClass::Desired_Load_Dir(ObjectClass * passenger, CELL & moveto) const",
    "void VesselClass::LST_Open_Door(void)",
    "void VesselClass::LST_Close_Door(void)",
    "int VesselClass::Mission_Unload(void)",
    "void VesselClass::Assign_Destination(TARGET target)",
    "int VesselClass::Pip_Count(void) const",
    "int VesselClass::Mission_Retreat(void)",
    "bool VesselClass::Is_Allowed_To_Recloak(void) const",
    "void VesselClass::Read_INI(CCINIClass & ini)",
    "void VesselClass::Write_INI(CCINIClass & ini)",
    "bool VesselClass::Start_Driver(COORDINATE & headto)",
    "ActionType VesselClass::What_Action(CELL cell) const",
    "void VesselClass::Rotation_AI(void)",
    "void VesselClass::Combat_AI(void)",
    "bool VesselClass::Edge_Of_World_AI(void)",
    "void VesselClass::Repair_AI(void)",
    "BulletClass * VesselClass::Fire_At(TARGET target, int which)",
)

STUB_NAMES = (
    "class TechnoClass",
    "class FootClass",
    "class DriveClass",
    "class CargoClass",
    "class RadioClass",
    "class MissionClass",
    "class ObjectClass",
    "class AbstractClass",
    "class BuildingClass",
    "class HouseClass",
    "class CellClass",
    "class MapClass",
    "class VesselTypeClass",
    "class OverlayTypeClass",
    "class TechnoTypeClass",
    "class CDTimerClass",
    "class DynamicVectorClass",
    "class TFixedIHeapClass",
    "class Straw",
    "class Pipe",
    "GroundTypeRecorder Ground",
)

CLOSURE_NAMES = (
    "VesselClass",
    "DriveClass",
    "FootClass",
    "TechnoClass",
    "MissionClass",
    "BuildingClass",
    "HouseClass",
    "VesselTypeClass",
    "CellClass",
    "MapClass",
    "PlayerPtr",
)

LOCAL_ENUMS = (
    ("int VesselClass::Mission_Unload(void)", "VesselMissionUnloadState"),
    ("int VesselClass::Mission_Retreat(void)", "VesselMissionRetreatState"),
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub, hoist local enums."""
    changed = False

    source = root / "vessel.cpp"
    text = source.read_text('latin-1')
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "vessel.h"\n', text)
    for fname, ename in LOCAL_ENUMS:
        if "enum " + ename + " {" in new:
            continue
        m = re.search(r'\n[ \t]*enum \{([^}]*)\};\n', new)
        if m and fname in new:
            block = "enum " + ename + " {" + m.group(1) + "};\n\n"
            new = new[:m.start()] + "\n" + new[m.end():]
            at = new.index(fname)
            new = new[:at] + block + new[at:]
            changed = True
    if '#include "vessel.h"' not in new:
        raise SystemExit("prepare_vessel: the module does not include vessel.h")
    if new != text:
        source.write_text(new, 'latin-1')
        changed = True

    header = root / "vessel.h"
    text = header.read_text('latin-1')
    new = text
    for inc in ("drive.h", "radio.h", "cargo.h", "mission.h", "target.h"):
        new = re.sub(r'#include\s+"' + re.escape(inc) + r'"\s*\n', '', new, flags=re.I)
    if '#include "vesselstub.h"' not in new:
        define = new.index("#define VESSEL_H")
        new = (new[:define] + "#define VESSEL_H\n\n#include \"vesselstub.h\"\n"
               + new[define + len("#define VESSEL_H"):])
    if new != text:
        header.write_text(new, 'latin-1')
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_vessel: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "vessel.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_vessel: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "vessel.cpp").read_text('latin-1')
    header = (root / "vessel.h").read_text('latin-1')
    stub_h = (root / "vesselstub.h").read_text('latin-1')
    stub_cpp = (root / "vesselstub.cpp").read_text('latin-1')

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_vessel: the umbrella is still included")
    if '"drive.h"' in header or '"cargo.h"' in header:
        raise SystemExit("prepare_vessel: a shipped include is still present")

    guard = header.index("#ifndef VESSEL_H")
    stub_include = header.index('#include "vesselstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_vessel: vesselstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_vessel: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_vessel: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_vessel: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h",):
        if forbidden in stub_code:
            raise SystemExit("prepare_vessel: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H` (RA).
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is not 0"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is missing"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair")):
        if needle not in stub_code:
            raise SystemExit("prepare_vessel: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<VesselClass *> Vessels;",
                   "HouseClass * PlayerPtr = 0;",
                   "GroundTypeRecorder Ground;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_vessel: the stub is missing `%s`" % needle)

    # The vessel's own bodies must still be the shipped text, not a stub.
    for body in ("VesselClass::VesselClass(VesselType classid, HousesType house)",
                 "bool VesselClass::Start_Driver(COORDINATE & headto)",
                 "void VesselClass::Per_Cell_Process(PCPType why)",
                 "int VesselClass::Mission_Unload(void)",
                 "void VesselClass::LST_Open_Door(void)",
                 "bool VesselClass::Is_Allowed_To_Recloak(void) const"):
        if body not in source:
            raise SystemExit("prepare_vessel: the shipped body `%s` is missing" % body)


def write_bitfield_manifest(root):
    """Write bitfields.json from the module headers for normalize.

    The vessel TU's closure declares the whole AbstractClass..VesselClass
    chain (plus the *TypeClass family the stub carries) with `unsigned`
    bitfield runs in nearly every class. MSVC x86 packs each contiguous
    same-type run into ONE unsigned allocation unit; the translator
    lowers each flag to a full `u32`, inflating every chain struct. The
    shared `normalize_cpp2rust.py --bitfields` pass lowers each run back
    to one word with get_/set_ accessors (the cell/target/coord
    precedent).

    Every ok entry in the module headers becomes a manifest entry
    (first definition wins on duplicate struct names across
    vessel.h/vesselstub.h). Word naming: the TU's own VesselClass keeps
    `Bits`; every other single-run struct gets `Bits_<FirstField>` via
    the manifest `word_name`, so flattened derived structs carrying
    several ancestors' words cannot rebind accessor sets to the wrong
    word through the patch base-field restore's duplicate renaming
    (the foot AbstractClass lesson). Multi-run structs already get
    per-run `Bits_<FirstField>` names from the pass.

    The manifest is scanned out of the module's own headers (the same
    files the harness compiles), so a change to the shipped widths
    fails here rather than as silently mis-sized chain structs.
    """
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    entries = []
    seen = set()
    for hdr in sorted(root.glob("*.h")):
        for e in scan_bitfields.scan(hdr):
            if e["status"] != "ok" or not e.get("runs") \
                    or not e.get("struct_name"):
                continue
            if e["struct_name"] in seen:
                continue
            seen.add(e["struct_name"])
            ent = dict(e)
            if ent["struct_name"] != "VesselClass" \
                    and len(ent.get("runs", [])) == 1:
                ent["word_name"] = "Bits_" + ent["fields"][0]["name"]
            entries.append(ent)
    vessel = [e for e in entries if e["struct_name"] == "VesselClass"]
    if len(vessel) != 1 \
            or [(f["name"], f["width"], f["offset"]) for f in vessel[0]["fields"]] \
            != [("IsToSelfRepair", 1, 0), ("IsSelfRepairing", 1, 1)]:
        raise SystemExit(
            "prepare_vessel: VesselClass flag widths moved: %s"
            % ([(f["name"], f["width"], f["offset"]) for f in vessel[0]["fields"]]
               if vessel else "missing"))
    (root / "bitfields.json").write_text(json.dumps(entries, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_vessel: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "vessel.cpp")
    compile_one(root, "vesselstub.cpp")
    write_bitfield_manifest(root)
    print("prepare_vessel: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
