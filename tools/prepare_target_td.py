#!/usr/bin/env python3
"""Normalise the ``target_td`` extraction for cpp2rust.

``TIBERIANDAWN/TARGET.CPP`` is the target resolver: the twelve ``As_*``
conversions, ``Target_Legal``, ``As_Cell``, ``As_Coord`` and
``As_Movement_Coord``. It includes ``function.h``, the umbrella that pulls in
the whole object model. Measured, the unit's live lines reach only the target
encoding, the ten object pools, the ``IsActive`` flag, the ``Is_Techno``
predicate, the two virtual coordinate queries, ``IsBadReadPtr``,
``Coord_Cell`` and ``Cell_Coord``. ``targetstub.h`` supplies exactly those.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``target.h``) and the
   module's header at ``targetstub.h``, inserted after the guard;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every one of the unit's out-of-line conversions survives;
4. asserts the stub carries exactly the closure -- the target widths and
   encoding, the runtime classes as recorders, the ten pools and the two
   coordinate helpers -- and that the preprocessed unit reaches each name;
5. pins the shipped widths: ``TARGET`` two bytes, ``CELL`` two bytes,
   ``COORDINATE`` four bytes, ``TARGET_NONE`` 0.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_target_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "target_td"

MEMBERS = (
    "As_Trigger(TARGET target, bool check_active)",
    "As_Team(TARGET target, bool check_active)",
    "As_TeamType(TARGET target)",
    "As_Animation(TARGET target, bool check_active)",
    "As_Bullet(TARGET target, bool check_active)",
    "As_Aircraft(TARGET target, bool check_active)",
    "As_Techno(TARGET target, bool check_active)",
    "As_Object(TARGET target, bool check_active)",
    "As_Unit(TARGET target, bool check_active)",
    "As_Infantry(TARGET target, bool check_active)",
    "As_Building(TARGET target, bool check_active)",
    "Target_Legal(TARGET target)",
    "As_Cell(TARGET target)",
    "As_Coord(TARGET target)",
    "As_Movement_Coord(TARGET target)",
)

STUB_NAMES = (
    "typedef int16_t CELL;",
    "typedef uint16_t TARGET;",
    "#define TARGET_NONE ((TARGET)0)",
    "typedef uint32_t COORDINATE;",
    "class ObjectClass",
    "bool Is_Techno(void) const",
    "COORDINATE Target_Coord(void) const",
    "COORDINATE Docking_Coord(void) const",
    "class TechnoClass : public ObjectClass",
    "class InfantryClass : public ObjectClass",
    "class UnitClass : public ObjectClass",
    "class BuildingClass : public TechnoClass",
    "class AircraftClass : public ObjectClass",
    "class BulletClass : public ObjectClass",
    "class AnimClass : public ObjectClass",
    "class TerrainClass : public ObjectClass",
    "class TriggerClass",
    "class TeamClass",
    "class TeamTypeClass",
    "class TFixedIHeapClass",
    "T * Raw_Ptr(int index)",
    "extern TFixedIHeapClass<UnitClass> Units;",
    "extern TFixedIHeapClass<TerrainClass> Terrains;",
    "extern TFixedIHeapClass<InfantryClass> Infantry;",
    "extern TFixedIHeapClass<BulletClass> Bullets;",
    "extern TFixedIHeapClass<BuildingClass> Buildings;",
    "extern TFixedIHeapClass<AnimClass> Anims;",
    "extern TFixedIHeapClass<AircraftClass> Aircraft;",
    "extern TFixedIHeapClass<TriggerClass> Triggers;",
    "extern TFixedIHeapClass<TeamTypeClass> TeamTypes;",
    "extern TFixedIHeapClass<TeamClass> Teams;",
    "inline int IsBadReadPtr",
    "inline CELL Coord_Cell",
    "inline COORDINATE Cell_Coord",
    "ObjectClass * As_Object(TARGET target, bool check_active = true);",
    "bool Target_Legal(TARGET target);",
)

CLOSURE_NAMES = (
    "Target_Kind", "Target_Value", "Build_Target", "As_Target",
    "Is_Target_Cell", "Is_Target_Unit", "Is_Target_Infantry",
    "Is_Target_Building", "Is_Target_Aircraft", "Is_Target_Terrain",
    "Is_Target_Bullet", "Is_Target_Animation", "Is_Target_Trigger",
    "Is_Target_Team", "Is_Target_TeamType", "Triggers", "Teams",
    "TeamTypes", "Anims", "Bullets", "Aircraft", "Infantry", "Units",
    "Buildings", "Terrains", "ObjectClass", "TechnoClass", "Is_Techno",
    "Target_Coord", "Docking_Coord", "IsBadReadPtr", "Coord_Cell",
    "Cell_Coord",
)

BODIES = (
    "TriggerClass* trigger = Is_Target_Trigger(target) ? Triggers.Raw_Ptr(Target_Value(target)) : NULL;",
    "TeamClass* team = Is_Target_Team(target) ? Teams.Raw_Ptr(Target_Value(target)) : NULL;",
    "return(Is_Target_TeamType(target) ? TeamTypes.Raw_Ptr(Target_Value(target)) : NULL);",
    "AnimClass* anim = Is_Target_Animation(target) ? Anims.Raw_Ptr(Target_Value(target)) : NULL;",
    "BulletClass* bullet = Is_Target_Bullet(target) ? Bullets.Raw_Ptr(Target_Value(target)) : NULL;",
    "AircraftClass* aircraft = Is_Target_Aircraft(target) ? Aircraft.Raw_Ptr(Target_Value(target)) : NULL;",
    "ObjectClass * obj = As_Object(target, check_active);",
    "if (obj && obj->Is_Techno())",
    "case KIND_INFANTRY:",
    "case KIND_UNIT:",
    "case KIND_BUILDING:",
    "case KIND_AIRCRAFT:",
    "case KIND_TERRAIN:",
    "case KIND_BULLET:",
    "case KIND_ANIMATION:",
    "if (check_active && object != NULL && !object->IsActive)",
    "UnitClass* unit = Is_Target_Unit(target) ? Units.Raw_Ptr(Target_Value(target)) : NULL;",
    "InfantryClass* infantry = Is_Target_Infantry(target) ? Infantry.Raw_Ptr(Target_Value(target)) : NULL;",
    "BuildingClass* building = Is_Target_Building(target) ? Buildings.Raw_Ptr(Target_Value(target)) : NULL;",
    "if (target == TARGET_NONE) return(false);",
    "return(obj->IsActive);",
    "return(Coord_Cell(As_Coord(target)));",
    "return(Cell_Coord((CELL)Target_Value(target)));",
    "if (IsBadReadPtr ((void*)obj, sizeof (ObjectClass) ) || !obj->IsActive){",
    "return(obj->Target_Coord());",
    "return(obj->Docking_Coord());",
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
            "prepare_target_td: the module does not include target.h")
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
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_target_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "target.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_target_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "target.cpp").read_text()
    header = (root / "target.h").read_text()
    stub_h = (root / "targetstub.h").read_text()
    stub_cpp = (root / "targetstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_target_td: the umbrella is still included")

    guard = header.index("#ifndef TARGET_H")
    stub_include = (header.index('#include\t"targetstub.h"')
                    if '#include\t"targetstub.h"' in header
                    else header.index('#include "targetstub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_target_td: targetstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_target_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_target_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_target_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "FootClass", "TechnoTypeClass",
                      "AbstractClass", "AbstractTypeClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_target_td: the stub carries the foreign `%s`"
                % forbidden)

    for needle, why in (
            ("typedef int16_t CELL;", "CELL is not the shipped 16 bits"),
            ("typedef uint16_t TARGET;", "TARGET is not the shipped 16 bits"),
            ("typedef uint32_t COORDINATE;",
             "COORDINATE is not the shipped four bytes"),
            ("#define TARGET_NONE ((TARGET)0)", "TARGET_NONE is not 0")):
        if needle not in stub_code:
            raise SystemExit("prepare_target_td: " + why)

    for global_name, class_name in (
            ("Units", "UnitClass"), ("Terrains", "TerrainClass"),
            ("Infantry", "InfantryClass"), ("Bullets", "BulletClass"),
            ("Buildings", "BuildingClass"), ("Anims", "AnimClass"),
            ("Aircraft", "AircraftClass"), ("Triggers", "TriggerClass"),
            ("TeamTypes", "TeamTypeClass"), ("Teams", "TeamClass")):
        if ("TFixedIHeapClass<%s> %s;" % (class_name, global_name)) not in stub_cpp:
            raise SystemExit(
                "prepare_target_td: the stub TU is missing the %s pool"
                % global_name)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_target_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_target_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "target.cpp")
    compile_one(root, "targetstub.cpp")
    print("prepare_target_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
