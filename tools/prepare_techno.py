#!/usr/bin/env python3
"""Normalise the ``techno`` extraction for cpp2rust.

`REDALERT/TECHNO.CPP` (6971 lines, 2804 own live lines measured with
`tools/measure_units.py --defines shipped REDALERT/TECHNO.CPP`) includes
`function.h`. `TECHNO.H` includes radio/stage/cargo/flasher/house/target/
bullet/door/crew. This script:

  * routes `function.h` at `techno.h` in `techno.cpp`;
  * drops the nine shipped includes from `techno.h` and inserts
    `technostub.h` after the guard (stub restores shipped defines and
    de-virtualises the foreign object model as recorders);
  * asserts both TUs compile to 0 errors, closure names reached, pinned
    RA values hold, shipped bodies verbatim.

Usage: prepare_techno.py [extracted-dir]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ENC = "latin-1"
DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "techno"

MEMBERS = (
    "bool TechnoClass::Is_Players_Army(void) const",
    "bool TechnoClass::Can_Teleport_Here(CELL cell) const",
    "int TechnoClass::What_Weapon_Should_I_Use(TARGET target) const",
    "int TechnoClass::How_Many_Survivors(void) const",
    "int TechnoClass::Combat_Damage(int which) const",
    "TechnoClass::TechnoClass(RTTIType rtti, int id, HousesType house)",
    "bool TechnoClass::Is_Visible_On_Radar(void) const",
    "bool TechnoClass::Revealed(HouseClass * house)",
    "RadioMessageType TechnoClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "void TechnoClass::AI(void)",
    "void TechnoClass::Cloaking_AI(void)",
    "bool TechnoClass::Is_Ready_To_Cloak(void) const",
    "FireErrorType TechnoClass::Can_Fire(TARGET target, int which) const",
    "bool TechnoClass::Electric_Zap(COORDINATE target_coord, int which, WindowNumberType window, COORDINATE source_coord, unsigned char * remap) const",
    "BulletClass * TechnoClass::Fire_At(TARGET target, int which)",
    "ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "TechnoTypeClass::TechnoTypeClass(",
    "int TechnoTypeClass::Raw_Cost(void) const",
    "bool TechnoTypeClass::Read_INI(CCINIClass & ini)",
    "TechnoClass::BodyShape[32]",
    "void const * TechnoTypeClass::WakeShapes",
)

STUB_NAMES = (
    "class TechnoClass",
    "class FootClass",
    "class BuildingClass",
    "class UnitClass",
    "class InfantryClass",
    "class AircraftClass",
    "class VesselClass",
    "class ObjectClass",
    "class RadioClass",
    "class MissionClass",
    "class StageClass",
    "class CargoClass",
    "class FlasherClass",
    "class DoorClass",
    "class CrewClass",
    "class CellClass",
    "class MapClass",
    "class TechnoTypeClass",
    "class BuildingTypeClass",
    "class UnitTypeClass",
    "class InfantryTypeClass",
    "class AircraftTypeClass",
    "class VesselTypeClass",
    "class HouseClass",
    "class WeaponTypeClass",
    "class WarheadTypeClass",
    "class CDTimerClass",
    "class CCPtr",
    "class fixed",
)

CLOSURE_NAMES = (
    "TechnoClass",
    "TechnoTypeClass",
    "BuildingClass",
    "UnitClass",
    "InfantryClass",
    "VesselClass",
    "HouseClass",
    "MapClass",
    "CellClass",
    "BulletClass",
    "AnimClass",
    "PlayerPtr",
)


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root):
    changed = False
    source = root / "techno.cpp"
    text = source.read_text(encoding=ENC)
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "techno.h"\n', text)
    if '#include "techno.h"' not in new:
        raise SystemExit("prepare_techno: the module does not include techno.h")
    if new != text:
        source.write_text(new, encoding=ENC)
        changed = True
    header = root / "techno.h"
    text = header.read_text(encoding=ENC)
    new = text
    for inc in ("radio.h", "stage.h", "cargo.h", "flasher.h", "house.h",
                "target.h", "bullet.h", "door.h", "crew.h"):
        new = re.sub(r'#include\s+"' + re.escape(inc) + r'"\s*\n', '', new, flags=re.I)
    if '#include "technostub.h"' not in new:
        define = new.index("#define TECHNO_H")
        new = (new[:define] + "#define TECHNO_H\n\n#include \"technostub.h\"\n"
               + new[define + len("#define TECHNO_H"):])
    if new != text:
        header.write_text(new, encoding=ENC)
        changed = True
    return changed


def compile_one(root, name):
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-Wno-non-pod-varargs", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_techno: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()[:2000]))


def preprocess(root):
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "techno.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_techno: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root):
    source = (root / "techno.cpp").read_text(encoding=ENC)
    header = (root / "techno.h").read_text(encoding=ENC)
    stub_h = (root / "technostub.h").read_text(encoding=ENC)
    stub_cpp = (root / "technostub.cpp").read_text(encoding=ENC)
    derived = (root / "technoderived.h").read_text(encoding=ENC)

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_techno: the umbrella is still included")
    guard = header.index("#ifndef TECHNO_H")
    stub_include = header.index('#include "technostub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_techno: technostub.h is not inserted after the guard")
    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_techno: `%s` is missing" % member)
    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit("prepare_techno: the closure name `%s` is no longer reached" % name)
    for name in STUB_NAMES:
        if name not in stub_h and name not in derived:
            raise SystemExit("prepare_techno: the stub is missing `%s`" % name)
    stub_code = strip_comments(stub_h)
    for needle, why in (
            ("RTTI_VESSEL,", "RTTI_VESSEL is missing"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
            ("VESSEL_SS,", "VESSEL_SS is missing"),
            ("#define FIXIT_CSII", "FIXIT_CSII is not restored"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15")):
        if needle not in stub_code:
            raise SystemExit("prepare_techno: " + why)
    for needle in ("MapClass Map;", "HouseClass * PlayerPtr = 0;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_techno: the stub is missing `%s`" % needle)
    for body in ("int const TechnoClass::BodyShape[32]",
                 "void const * TechnoTypeClass::WakeShapes = 0;",
                 "ArmorBias(1),",
                 "IsSecondShot(true),",
                 "MAX_UNCLOAK_STAGE"):
        if body not in source:
            raise SystemExit("prepare_techno: the shipped body `%s` is missing" % body)


def write_bitfield_manifest(root):
    """Write bitfields.json from the module headers for normalize.

    The techno TU's closure declares the AbstractClass..TechnoClass
    chain (plus the derived/*TypeClass stubs) with `unsigned` bitfield
    runs in nearly every class. MSVC x86 packs each contiguous
    same-type run into ONE unsigned allocation unit; the translator
    lowers each flag to a full `u32`, inflating every chain struct. The
    shared `normalize_cpp2rust.py --bitfields` pass lowers each run back
    to one word with get_/set_ accessors (the cell/target/coord
    precedent).

    Every ok entry in the module headers becomes a manifest entry
    (first definition wins on duplicate struct names across
    techno.h/technoderived.h/technostub.h). Word naming: the TU's own
    TechnoClass keeps `Bits`; every other single-run struct gets
    `Bits_<FirstField>` via the manifest `word_name`, so flattened
    derived structs carrying several ancestors' words cannot rebind
    accessor sets to the wrong word through the patch base-field
    restore's duplicate renaming (the foot/vessel lesson).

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
            if ent["struct_name"] != "TechnoClass" \
                    and len(ent.get("runs", [])) == 1:
                ent["word_name"] = "Bits_" + ent["fields"][0]["name"]
            entries.append(ent)
    techno = [e for e in entries if e["struct_name"] == "TechnoClass"]
    want = ["IsUseless", "IsTickedOff", "IsCloakable", "IsLeader",
            "IsALoaner", "IsLocked", "IsInRecoilState", "IsTethered",
            "IsOwnedByPlayer", "IsDiscoveredByPlayer",
            "IsDiscoveredByComputer", "IsALemon", "IsSecondShot"]
    if len(techno) != 1 \
            or [(f["name"], f["width"]) for f in techno[0]["fields"]] \
            != [(n, 1) for n in want]:
        raise SystemExit(
            "prepare_techno: TechnoClass flag widths moved: %s"
            % ([(f["name"], f["width"]) for f in techno[0]["fields"]]
               if techno else "missing"))
    (root / "bitfields.json").write_text(json.dumps(entries, indent=2) + "\n")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_techno: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "techno.cpp")
    compile_one(root, "technostub.cpp")
    write_bitfield_manifest(root)
    print("prepare_techno: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
