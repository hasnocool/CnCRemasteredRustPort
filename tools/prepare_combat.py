#!/usr/bin/env python3
"""Normalise the ``combat`` extraction for cpp2rust.

``REDALERT/COMBAT.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured with ``tools/measure_units.py --defines shipped``:
176 own live lines and the class set
``['CellClass', 'ObjectClass', 'OverlayTypeClass', 'SmudgeClass',
'TechnoClass', 'WarheadTypeClass']``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``combat.h``);
2. inserts ``#include "combatstub.h"`` right after ``COMBAT_H``'s guard;
3. compiles the module and the stub TU to zero errors under the exact flags
   ``compile_commands.json`` uses;
4. asserts every closure name still survives the preprocessor;
5. asserts the stub carries exactly that closure -- no ``function.h`` and no
   vendor header;
6. pins the shipped values with a ``static_assert`` TU: the enums and bridge
   spellings the four bodies test, the 128x128 cell map, the 256-lepton icon,
   ``Bound``'s ordered clamp, ``Coord_Cell``'s packing, ``Distance``'s
   identity and ``fixed``'s two-inch arithmetic.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_combat.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "combat"

CLOSURE = (
    "Warheads", "Special", "Rule", "Map",
    "Cell_Occupier", "Adjacent_Cell", "Reduce_Tiberium", "Reduce_Wall",
    "What_Am_I", "Center_Coord", "Take_Damage",
    "Coord_Cell", "Distance", "Inverse", "SmudgeClass",
)

SOURCE_CLOSURE = (
    "ICON_LEPTON_W", "MAP_CELL_TOTAL", "FACING_COUNT",
    "WARHEAD_AP", "WARHEAD_HE", "WARHEAD_FIRE", "WARHEAD_MECHANICAL",
    "RTTI_BUILDING", "OVERLAY_NONE", "TEMPLATE_BRIDGE_1A",
)

STUB_NAMES = (
    "class ObjectClass", "class TechnoClass", "class CellClass",
    "class MapClass", "class WarheadTypeClass", "class OverlayTypeClass",
    "class SpecialClass", "class RuleClass", "class SmudgeClass",
    "extern WarheadTypeClass Warheads[WARHEAD_COUNT];",
    "extern OverlayTypeClass OverlayTypes[OVERLAY_COUNT];",
    "extern RuleClass Rule;", "extern SpecialClass Special;",
    "extern MapClass Map;",
    "inline int Distance(COORDINATE coord1, COORDINATE coord2)",
    "T Bound(T original, T minval, T maxval)",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "inline int CellClass::Reduce_Tiberium(int levels)",
    "inline int CellClass::Reduce_Wall(int damage)",
    "inline bool MapClass::In_Radar(CELL cell) const",
    "inline bool MapClass::Destroy_Bridge_At(CELL cell)",
)

ASSERTS = r"""
#include "combatstub.h"

static_assert(WARHEAD_MECHANICAL == 8, "WARHEAD_MECHANICAL");
static_assert(WARHEAD_COUNT == 9, "WARHEAD_COUNT");
static_assert(RTTI_AIRCRAFT == 1, "RTTI_AIRCRAFT");
static_assert(RTTI_BUILDING == 5, "RTTI_BUILDING");
static_assert(ARMOR_COUNT == 5, "ARMOR_COUNT");
static_assert(FACING_COUNT == 8, "FACING_COUNT");
static_assert(FACING_NONE == -1, "FACING_NONE");
static_assert(LAND_NONE == -1, "LAND_NONE");
static_assert(LAND_WATER == 2, "LAND_WATER");
static_assert(OVERLAY_NONE == -1, "OVERLAY_NONE");
static_assert(OVERLAY_COUNT == 25, "OVERLAY_COUNT");
static_assert(SMUDGE_SCORCH1 == 6, "SMUDGE_SCORCH1");
static_assert(ANIM_ATOM_BLAST == 60, "ANIM_ATOM_BLAST");
static_assert(ANIM_FLAK == 69, "ANIM_FLAK");
static_assert(TEMPLATE_BRIDGE1 == 131, "TEMPLATE_BRIDGE1");
static_assert(TEMPLATE_BRIDGE2H == 379, "TEMPLATE_BRIDGE2H");
static_assert(MAP_CELL_TOTAL == 16384, "MAP_CELL_TOTAL");
static_assert(ICON_LEPTON_W == 256, "ICON_LEPTON_W");
static_assert(PIXEL_LEPTON_W == 10, "PIXEL_LEPTON_W");
int main(void)
{
	if (Bound(-1, 0, 16) != 0) return 1;
	if (Bound(99, 0, 16) != 16) return 2;
	if (Bound(20, 16, 0) != 0) return 3;
	if (Coord_Cell(((5 << 24) | (3 << 8))) != 643) return 4;
	if (Cell_X(643) != 3) return 5;
	if (Cell_Y(643) != 5) return 6;
	if (XY_Cell(3, 5) != 643) return 7;
	if (Cell_Coord(643) != 0x05800380) return 8;
	if (XY_Coord(0x1234, 0x5678) != 0x56781234) return 9;
	if (Distance(((5 << 24) | (3 << 8)), ((5 << 24) | (3 << 8))) != 0) return 10;
	if (fixed(1).Raw != 0x10000) return 11;
	if ((unsigned)fixed(1, 2) != 1) return 12;
	if ((unsigned)fixed(100, 90) != 1) return 13;
	if (Inverse(fixed(2)).Raw != 0x8000) return 14;
	return 0;
}
"""


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "combat.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"combat.h"' not in new and '#include "combat.h"' not in new:
        raise SystemExit("prepare_combat: the module no longer includes combat.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "combat.h"
    text = header.read_text()
    if '#include "combatstub.h"' not in text:
        new = text.replace(
            "#ifndef COMBAT_H",
            '#ifndef COMBAT_H\n\n#include "combatstub.h"', 1)
    else:
        new = text
    if new != text:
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
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_combat: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def compile_asserts(root: Path) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        (tmp / "assert_constants.cpp").write_text(ASSERTS)
        out = tmp / "assert_constants"
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "assert_constants.cpp", "-o", str(out)],
            cwd=str(tmp), capture_output=True, text=True, errors="replace",
            timeout=120)
        if result.returncode != 0:
            raise SystemExit("prepare_combat: the closed-form asserts do not compile: %s"
                             % result.stderr.strip())
        run = subprocess.run([str(out)], capture_output=True, text=True, timeout=30)
    if run.returncode != 0:
        raise SystemExit("prepare_combat: a closed-form assert failed (exit %d)"
                         % run.returncode)


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "combat.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_combat: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "combat.cpp").read_text()
    header = (root / "combat.h").read_text()
    stub_h = (root / "combatstub.h").read_text()
    stub_cpp = (root / "combatstub.cpp").read_text()

    if re.search(r'#\s*include\s*"function\.h"', source) or \
            re.search(r'#\s*include\s*"function\.h"', header):
        raise SystemExit("prepare_combat: the umbrella is still included")
    if 'combatstub.h' not in header:
        raise SystemExit("prepare_combat: combatstub.h is not included")

    guard = header.index("#ifndef COMBAT_H")
    stub_include = header.index('#include "combatstub.h"')
    define = header.index("#define COMBAT_H")
    if not (guard < stub_include < define):
        raise SystemExit("prepare_combat: combatstub.h is not inserted after the guard")

    for member in (
            "int Modify_Damage(int damage, WarheadType warhead, ArmorType armor, int distance)",
            "void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead)",
            "AnimType Combat_Anim(int damage, WarheadType warhead, LandType land)",
            "void Wide_Area_Damage(COORDINATE coord, LEPTON radius, int rawdamage, TechnoClass * source, WarheadType warhead)",
            "if (!damage) return(damage);",
            "if (Special.IsInert || !damage || warhead == WARHEAD_NONE) return(0);",
            "if (distance < 0x008)",
            "damage = damage * whead->Modifier[armor];",
            "distance /= whead->SpreadFactor * (PIXEL_LEPTON_W/2);",
            "distance = Bound(distance, 0, 16);",
            "damage = max(damage, Rule.MinDamage);",
            "damage = min(damage, Rule.MaxDamage);",
            "range = ICON_LEPTON_W + (ICON_LEPTON_W >> 1);",
            "if (!object->IsToDamage && object != source)",
            "for (FacingType i = FACING_NONE; i < FACING_COUNT; i++)",
            "whead->IsTiberiumDestroyer",
            "whead->IsWallDestroyer || (whead->IsWoodDestroyer && optr->IsWooden)",
            "TEMPLATE_BRIDGE_1A",
            "Random_Pick(1, Rule.BridgeStrength) < strength",
            "switch (wptr->ExplosionSet)",
            "ANIM_ATOM_BLAST",
            "fixed(min(damage, 90), 90)",
            "Inverse(fixed(cell_radius, dist_from_center))",
            "new SmudgeClass(Random_Pick(SMUDGE_SCORCH1, SMUDGE_SCORCH6), Cell_Coord(tcell));"):
        if member not in source:
            raise SystemExit("prepare_combat: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_combat: the closure name `%s` is no longer reached" % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_combat: the closure spelling `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_combat: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "techno.h", "cell.h", "map.h", "object.h",
                      "warhead.h", "type.h", "smudge.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_combat: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("WarheadTypeClass Warheads[WARHEAD_COUNT] = {", "the warhead heap"),
            ("OverlayTypeClass OverlayTypes[OVERLAY_COUNT] = {};", "the overlay table"),
            ("RuleClass Rule = {1, 1000, 1000};", "the Rule defaults"),
            ("SpecialClass Special = {0};", "Special"),
            ("MapClass Map = {};", "Map"),
            ("CombatCounters CombatCount = {0};", "the call recorders"),
            ("SmudgeClass SmudgeClass::Storage[64];", "the smudge slot")):
        if needle not in stub_cpp:
            raise SystemExit("prepare_combat: " + why + " is not the shipped one")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not root.is_dir():
        print("prepare_combat: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "combat.cpp")
    compile_one(root, "combatstub.cpp")
    compile_asserts(root)
    assert_closure(root)

    print("prepare_combat: umbrella routed at combatstub.h; "
          "0 errors, 2 TUs, %d closure names and 40 shipped values verified%s"
          % (len(CLOSURE) + len(SOURCE_CLOSURE),
             " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
