#!/usr/bin/env python3
"""Normalise the ``target`` extraction for cpp2rust.

``REDALERT/TARGET.CPP`` is the target resolver: the four `TargetClass`
constructors, the `xTargetClass` conversions, the free `As_*` conversions,
`Target_Legal`, `As_Cell`, `As_Coord`, `As_Movement_Coord`, the two
`As_Target` packers, `As_TechnoType` and `As_TriggerType`. It includes
``function.h``, the umbrella that pulls in the whole object model.
Measured, the unit's live lines reach only the target encoding, the
fourteen object pools, the nine type-class reference tables, the cell
map, the `IsActive` flag, the `Is_Techno` predicate, the two coordinate
queries and the coordinate helpers. ``targetstub.h`` supplies exactly
those.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``target.h``) and the
   module's header at ``targetstub.h``, inserted after the guard;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every one of the unit's out-of-line definitions survives;
4. asserts the stub carries exactly the closure -- the target widths and
   encoding, the runtime classes as recorders, the fourteen pools, the
   reference tables, the map and the coordinate helpers -- and that the
   preprocessed unit reaches each name;
5. pins the shipped widths: ``TARGET`` four bytes, ``CELL`` two bytes,
   ``COORDINATE`` four bytes, ``TARGET_MANTISSA`` 24, ``TARGET_NONE`` 0.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_target.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "target"

MEMBERS = (
    "TargetClass::TargetClass(TARGET target)",
    "TargetClass::TargetClass(AbstractClass const * ptr)",
    "TargetClass::TargetClass(AbstractTypeClass const * ptr)",
    "TargetClass::TargetClass(CellClass const * ptr)",
    "CellClass * xTargetClass::As_Cell(void)",
    "TriggerClass * As_Trigger(TARGET target, bool check_active)",
    "TeamClass * As_Team(TARGET target, bool check_active)",
    "TeamTypeClass * As_TeamType(TARGET target)",
    "AnimClass * As_Animation(TARGET target, bool check_active)",
    "BulletClass * As_Bullet(TARGET target, bool check_active)",
    "AircraftClass * As_Aircraft(TARGET target, bool check_active)",
    "TechnoClass * As_Techno(TARGET target, bool check_active)",
    "ObjectClass * As_Object(TARGET target, bool check_active)",
    "UnitClass * As_Unit(TARGET target, bool check_active)",
    "VesselClass * As_Vessel(TARGET target, bool check_active)",
    "InfantryClass * As_Infantry(TARGET target, bool check_active)",
    "BuildingClass * As_Building(TARGET target, bool check_active)",
    "bool Target_Legal(TARGET target)",
    "CELL As_Cell(TARGET target)",
    "COORDINATE As_Coord(TARGET target)",
    "COORDINATE As_Movement_Coord(TARGET target)",
    "AbstractClass * xTargetClass::As_Abstract(bool check_active) const",
    "AbstractTypeClass * xTargetClass::As_TypeClass(void) const",
    "TechnoClass * xTargetClass::As_Techno(bool check_active) const",
    "ObjectClass * xTargetClass::As_Object(bool check_active) const",
    "TARGET As_Target(CELL cell)",
    "TARGET As_Target(COORDINATE coord)",
    "TechnoTypeClass const * As_TechnoType(TARGET target)",
    "TriggerTypeClass * As_TriggerType(TARGET target)",
)

STUB_NAMES = (
    "typedef enum RTTIType : unsigned char",
    "RTTI_NONE=0,",
    "RTTI_VESSELTYPE,",
    "typedef int32_t TARGET;",
    "#define TARGET_NONE ((TARGET)0)",
    "#define TARGET_MANTISSA 24",
    "#define TARGET_EXPONENT 8",
    "typedef union {",
    "} TARGET_COMPOSITE;",
    "inline TARGET Build_Target(RTTIType kind, int value)",
    "typedef uint16_t LEPTON;",
    "typedef uint32_t COORDINATE;",
    "typedef int16_t CELL;",
    "class NoInitClass",
    "class AbstractClass {",
    "class ObjectClass : public AbstractClass",
    "bool Is_Techno(void) const {return(RTTI == RTTI_BUILDING",
    "COORDINATE Target_Coord(void) const",
    "COORDINATE Docking_Coord(void) const",
    "class TechnoClass : public ObjectClass",
    "class InfantryClass : public TechnoClass",
    "class UnitClass : public TechnoClass",
    "class VesselClass : public TechnoClass",
    "class BuildingClass : public TechnoClass",
    "class AircraftClass : public TechnoClass",
    "class TerrainClass : public ObjectClass",
    "class BulletClass : public ObjectClass",
    "class AnimClass : public ObjectClass",
    "class OverlayClass : public ObjectClass",
    "class SmudgeClass : public ObjectClass",
    "class TriggerClass : public AbstractClass",
    "class TeamClass : public AbstractClass",
    "class AbstractTypeClass {",
    "class TeamTypeClass : public AbstractTypeClass",
    "class TriggerTypeClass : public AbstractTypeClass",
    "class TechnoTypeClass : public AbstractTypeClass",
    "class InfantryTypeClass : public TechnoTypeClass",
    "static InfantryTypeClass & As_Reference(InfantryType type)",
    "static UnitTypeClass & As_Reference(UnitType type)",
    "static VesselTypeClass & As_Reference(VesselType type)",
    "static AircraftTypeClass & As_Reference(AircraftType type)",
    "static BuildingTypeClass & As_Reference(StructType type)",
    "static BulletTypeClass & As_Reference(BulletType type)",
    "static OverlayTypeClass & As_Reference(OverlayType type)",
    "static SmudgeTypeClass & As_Reference(SmudgeType type)",
    "static TerrainTypeClass & As_Reference(TerrainType type)",
    "static AnimTypeClass & As_Reference(AnimType type)",
    "class CellClass {",
    "class MapEditClass {",
    "CellClass & operator[](CELL index)",
    "extern MapEditClass Map;",
    "class TFixedIHeapClass {",
    "T * Raw_Ptr(int index)",
    "extern TFixedIHeapClass<AircraftClass> Aircraft;",
    "extern TFixedIHeapClass<AnimClass> Anims;",
    "extern TFixedIHeapClass<BuildingClass> Buildings;",
    "extern TFixedIHeapClass<BulletClass> Bullets;",
    "extern TFixedIHeapClass<InfantryClass> Infantry;",
    "extern TFixedIHeapClass<OverlayClass> Overlays;",
    "extern TFixedIHeapClass<SmudgeClass> Smudges;",
    "extern TFixedIHeapClass<TeamClass> Teams;",
    "extern TFixedIHeapClass<TeamTypeClass> TeamTypes;",
    "extern TFixedIHeapClass<TerrainClass> Terrains;",
    "extern TFixedIHeapClass<TriggerClass> Triggers;",
    "extern TFixedIHeapClass<UnitClass> Units;",
    "extern TFixedIHeapClass<VesselClass> Vessels;",
    "extern TFixedIHeapClass<TriggerTypeClass> TriggerTypes;",
    "inline COORDINATE XY_Coord(LEPTON x, LEPTON y)",
    "inline LEPTON Coord_X(COORDINATE coord)",
    "inline LEPTON Coord_Y(COORDINATE coord)",
    "inline int Cell_X(CELL cell)",
    "inline int Cell_Y(CELL cell)",
    "inline COORDINATE Cell_Coord(CELL cell)",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "ObjectClass * As_Object(TARGET target, bool check_active = true);",
    "bool Target_Legal(TARGET target);",
)

CLOSURE_NAMES = (
    "Target_Kind", "Target_Value", "Build_Target", "As_Target",
    "Is_Target_Cell", "Is_Target_Unit", "Is_Target_Infantry",
    "Is_Target_Building", "Is_Target_Aircraft", "Is_Target_Terrain",
    "Is_Target_Bullet", "Is_Target_Animation", "Is_Target_Trigger",
    "Is_Target_Team", "Is_Target_TeamType", "Is_Target_Vessel",
    "Triggers", "Teams", "TeamTypes", "TriggerTypes", "Anims",
    "Bullets", "Aircraft", "Infantry", "Units", "Vessels", "Buildings",
    "Terrains", "Overlays", "Smudges", "ObjectClass", "TechnoClass",
    "AbstractClass", "AbstractTypeClass", "Is_Techno", "Target_Coord",
    "Docking_Coord", "RTTI_NONE", "RTTI_CELL", "RTTI_UNIT",
    "RTTI_INFANTRYTYPE", "RTTI_TRIGGERTYPE", "As_Reference", "Map",
    "XY_Coord", "Coord_X", "Coord_Y", "Cell_X", "Cell_Y", "Coord_Cell",
    "Cell_Coord",
)

BODIES = (
    "Target.Target = target;",
    "Target.Sub.Exponent = ptr->RTTI;",
    "Target.Sub.Mantissa = ptr->ID;",
    "Target.Sub.Exponent = RTTI_CELL;",
    "return(&Map[(CELL)Target.Sub.Mantissa]);",
    "TriggerClass* trigger = Is_Target_Trigger(target) ? Triggers.Raw_Ptr(Target_Value(target)) : NULL;",
    "TeamClass* team = Is_Target_Team(target) ? Teams.Raw_Ptr(Target_Value(target)) : NULL;",
    "return(Is_Target_TeamType(target) ? TeamTypes.Raw_Ptr(Target_Value(target)) : NULL);",
    "AnimClass* anim = Is_Target_Animation(target) ? Anims.Raw_Ptr(Target_Value(target)) : NULL;",
    "BulletClass* bullet = Is_Target_Bullet(target) ? Bullets.Raw_Ptr(Target_Value(target)) : NULL;",
    "AircraftClass* aircraft = Is_Target_Aircraft(target) ? Aircraft.Raw_Ptr(Target_Value(target)) : NULL;",
    "ObjectClass * obj = As_Object(target, check_active);",
    "if (obj && obj->Is_Techno())",
    "case RTTI_INFANTRY:",
    "case RTTI_UNIT:",
    "case RTTI_VESSEL:",
    "case RTTI_BUILDING:",
    "case RTTI_AIRCRAFT:",
    "case RTTI_TERRAIN:",
    "case RTTI_BULLET:",
    "case RTTI_ANIM:",
    "if (check_active && object != NULL && !object->IsActive)",
    "UnitClass* unit = Is_Target_Unit(target) ? Units.Raw_Ptr(Target_Value(target)) : NULL;",
    "VesselClass* vessel = Is_Target_Vessel(target) ? Vessels.Raw_Ptr(Target_Value(target)) : NULL;",
    "InfantryClass* infantry = Is_Target_Infantry(target) ? Infantry.Raw_Ptr(Target_Value(target)) : NULL;",
    "BuildingClass* building = Is_Target_Building(target) ? Buildings.Raw_Ptr(Target_Value(target)) : NULL;",
    "if (target == TARGET_NONE) return(false);",
    "return(obj->IsActive);",
    "return(Coord_Cell(As_Coord(target)));",
    "int x = ((v & 0x0FFF) << 4) + 0x0008;",
    "return(XY_Coord(x, y));",
    "return(obj->Target_Coord());",
    "return(Cell_Coord((CELL)Target_Value(target)));",
    "return(obj->Docking_Coord());",
    "case RTTI_TEAM:",
    "case RTTI_OVERLAY:",
    "case RTTI_SMUDGE:",
    "case RTTI_TEAMTYPE:",
    "case RTTI_TRIGGERTYPE:",
    "return((BulletTypeClass *)&BulletTypeClass::As_Reference(BulletType(Value())));",
    "return((BuildingTypeClass *)&BuildingTypeClass::As_Reference(StructType(Value())));",
    "return(Build_Target(RTTI_CELL, ((y << 12) | x) ));",
    "case RTTI_INFANTRYTYPE:",
    "return(&InfantryTypeClass::As_Reference(InfantryType(val)));",
    "if (Target_Kind(target) == RTTI_TRIGGERTYPE)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "target.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"target.h"\n', text)
    if '#include\t"target.h"' not in new and '#include "target.h"' not in new:
        raise SystemExit(
            "prepare_target: the module does not include target.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "target.h"
    text = header.read_text()
    if '#include "targetstub.h"' not in text and '#include\t"targetstub.h"' not in text:
        define = text.index("#define TARGET_H")
        new = (text[:define] + "#define TARGET_H\n\n#include\t\"targetstub.h\"\n"
               + text[define + len("#define TARGET_H"):])
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_target: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DNDEBUG", "-P", "-I", str(root), str(root / "target.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_target: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "target.cpp").read_text()
    header = (root / "target.h").read_text()
    stub_h = (root / "targetstub.h").read_text()
    stub_cpp = (root / "targetstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_target: the umbrella is still included")

    guard = header.index("#ifndef TARGET_H")
    stub_include = (header.index('#include\t"targetstub.h"')
                    if '#include\t"targetstub.h"' in header
                    else header.index('#include "targetstub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_target: targetstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_target: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_target: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_target: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "FootClass", "RadioClass",
                      "DriveClass", "StageClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_target: the stub carries the foreign `%s`"
                % forbidden)

    for needle, why in (
            ("typedef int32_t TARGET;", "TARGET is not the shipped 32 bits"),
            ("typedef int16_t CELL;", "CELL is not the shipped 16 bits"),
            ("typedef uint32_t COORDINATE;",
             "COORDINATE is not the shipped four bytes"),
            ("#define TARGET_MANTISSA 24", "TARGET_MANTISSA is not 24"),
            ("#define TARGET_NONE ((TARGET)0)", "TARGET_NONE is not 0")):
        if needle not in stub_code:
            raise SystemExit("prepare_target: " + why)

    for global_name, class_name in (
            ("Aircraft", "AircraftClass"), ("Anims", "AnimClass"),
            ("Buildings", "BuildingClass"), ("Bullets", "BulletClass"),
            ("Infantry", "InfantryClass"), ("Overlays", "OverlayClass"),
            ("Smudges", "SmudgeClass"), ("Teams", "TeamClass"),
            ("TeamTypes", "TeamTypeClass"), ("Terrains", "TerrainClass"),
            ("Triggers", "TriggerClass"), ("Units", "UnitClass"),
            ("Vessels", "VesselClass"), ("TriggerTypes", "TriggerTypeClass")):
        if ("TFixedIHeapClass<%s> %s;" % (class_name, global_name)) not in stub_cpp:
            raise SystemExit(
                "prepare_target: the stub TU is missing the %s pool"
                % global_name)

    for type_name in (
            "InfantryTypeClass", "UnitTypeClass", "VesselTypeClass",
            "AircraftTypeClass", "BuildingTypeClass", "BulletTypeClass",
            "OverlayTypeClass", "SmudgeTypeClass", "TerrainTypeClass",
            "AnimTypeClass"):
        if ("%s %s::Slots[64];" % (type_name, type_name)) not in stub_cpp:
            raise SystemExit(
                "prepare_target: the stub TU is missing the %s table"
                % type_name)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_target: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_target: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "target.cpp")
    compile_one(root, "targetstub.cpp")
    # Bitfield manifest for normalize_cpp2rust --bitfields: scan the
    # extracted headers. TARGET_COMPOSITE spells its widths with the
    # TARGET_MANTISSA/TARGET_EXPONENT macros, which the scanner's
    # literal-width grammar cannot read, so numeric #define widths are
    # substituted before scanning that header. The shared pass lowers
    # both composites to one Bits word with get_/set_ accessors,
    # replacing the hand packing patch_target_output.py carried.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    scanned = []
    for name in ("target.h", "targetstub.h"):
        header = root / name
        if not header.exists():
            continue
        text = header.read_text()
        defines = dict(re.findall(
            r"#define\s+([A-Z_][A-Z0-9_]*)\s+(\d+)\s*$", text, re.M))
        text = re.sub(
            r":\s*([A-Z_][A-Z0-9_]*)",
            lambda m: ":" + defines[m.group(1)]
            if m.group(1) in defines else m.group(0), text)
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td) / header.name
            tmp.write_text(text)
            entries = scan_bitfields.scan(tmp)
        for entry in entries:
            entry["source"] = str(header)
        scanned += entries
    wanted = ("TARGET_COMPOSITE", "CELL_COMPOSITE")
    manifest = [e for e in scanned if e["union_name"] in wanted]
    bad = [(e["union_name"], e["status"]) for e in manifest
           if e["status"] != "ok"]
    ok = [e["union_name"] for e in manifest if e["status"] == "ok"]
    if bad or sorted(ok) != sorted(wanted):
        raise SystemExit(
            "prepare_target: expected one ok entry each for "
            "TARGET_COMPOSITE and CELL_COMPOSITE, got ok=%s bad=%s"
            % (ok, bad))
    (root / "bitfields.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("prepare_target: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
