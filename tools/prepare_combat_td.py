#!/usr/bin/env python3
"""Normalise the ``combat_td`` extraction for cpp2rust.

``TIBERIANDAWN/COMBAT.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured with ``tools/measure_units.py --defines
shipped``: 76 own live lines and the class set
``['CellClass', 'ObjectClass', 'OverlayTypeClass', 'TechnoClass',
'WarheadTypeClass']``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``combat.h``);
2. inserts ``#include "combatstub.h"`` right after ``COMBAT_H``'s guard;
3. compiles the module and the stub TU to zero errors under the exact flags
   ``compile_commands.json`` uses;
4. asserts every closure name still survives the preprocessor;
5. asserts the stub carries exactly that closure -- no ``function.h`` and no
   vendor header;
6. pins the shipped values with a ``static_assert`` TU: the four enums the
   damage model indexes, the 64x64 cell map, the 256-lepton icon,
   ``Fixed_To_Cardinal``'s two branches, ``Bound``'s limit swap,
   ``Coord_Cell``'s packing and ``Distance``'s identity.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_combat_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "combat_td"

CLOSURE = (
    "Warheads", "Special", "Map",
    "Cell_Occupier", "Adjacent_Cell", "Reduce_Tiberium", "Reduce_Wall",
    "What_Am_I", "Center_Coord", "Take_Damage",
    "Fixed_To_Cardinal", "Bound", "Distance", "Coord_Cell",
)

SOURCE_CLOSURE = (
    "ICON_LEPTON_W", "MAP_CELL_TOTAL", "FACING_COUNT", "WARHEAD_HE",
    "RTTI_BUILDING", "RTTI_AIRCRAFT", "OVERLAY_NONE",
)

STUB_NAMES = (
    "class ObjectClass", "class TechnoClass", "class CellClass",
    "class MapClass", "class WarheadTypeClass", "class OverlayTypeClass",
    "class SpecialClass",
    "extern WarheadTypeClass const Warheads[WARHEAD_COUNT];",
    "extern OverlayTypeClass OverlayTypes[OVERLAY_COUNT];",
    "extern SpecialClass Special;", "extern MapClass Map;",
    "inline int Distance(COORDINATE coord1, COORDINATE coord2)",
    "inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)",
    "inline int Bound(int original, int minval, int maxval)",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "inline int CellClass::Reduce_Tiberium(int levels)",
    "inline int CellClass::Reduce_Wall(int damage)",
)

ASSERTS = r"""
#include "combatstub.h"

static_assert(WARHEAD_HE == 1, "WARHEAD_HE");
static_assert(WARHEAD_COUNT == 12, "WARHEAD_COUNT");
static_assert(RTTI_AIRCRAFT == 5, "RTTI_AIRCRAFT");
static_assert(RTTI_BUILDING == 7, "RTTI_BUILDING");
static_assert(ARMOR_COUNT == 5, "ARMOR_COUNT");
static_assert(FACING_COUNT == 8, "FACING_COUNT");
static_assert(FACING_NONE == -1, "FACING_NONE");
static_assert(LAND_TIBERIUM == 5, "LAND_TIBERIUM");
static_assert(OVERLAY_NONE == -1, "OVERLAY_NONE");
static_assert(MAP_CELL_TOTAL == 4096, "MAP_CELL_TOTAL");
static_assert(ICON_LEPTON_W == 256, "ICON_LEPTON_W");
int main(void)
{
	if (Fixed_To_Cardinal(100, 0x40) != 25) return 1;
	if (Fixed_To_Cardinal(100, 0x100) != 100) return 2;
	if (Fixed_To_Cardinal(0xFFFFFF, 0x100) != 0xFFFF) return 3;
	if (Bound(-1, 0, 16) != 0) return 4;
	if (Bound(99, 0, 16) != 16) return 5;
	if (Bound(20, 16, 0) != 16) return 6;
	if (Coord_Cell(((5 << 24) | (3 << 8))) != 323) return 7;
	if (Distance(((5 << 24) | (3 << 8)), ((5 << 24) | (3 << 8))) != 0) return 8;
	if (Distance(((5 << 24) | ((3 << 8) | 1)), ((5 << 24) | (3 << 8))) != 1) return 9;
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
        raise SystemExit(
            "prepare_combat_td: the module no longer includes combat.h")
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
        raise SystemExit("prepare_combat_td: %s does not compile to 0 errors: %s"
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
            raise SystemExit("prepare_combat_td: the closed-form asserts do not compile: %s"
                             % result.stderr.strip())
        run = subprocess.run([str(out)], capture_output=True, text=True, timeout=30)
    if run.returncode != 0:
        raise SystemExit("prepare_combat_td: a closed-form assert failed (exit %d)"
                         % run.returncode)


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "combat.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_combat_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "combat.cpp").read_text()
    header = (root / "combat.h").read_text()
    stub_h = (root / "combatstub.h").read_text()
    stub_cpp = (root / "combatstub.cpp").read_text()

    if re.search(r'#\s*include\s*"function\.h"', source) or \
            re.search(r'#\s*include\s*"function\.h"', header):
        raise SystemExit("prepare_combat_td: the umbrella is still included")
    if 'combatstub.h' not in header:
        raise SystemExit("prepare_combat_td: combatstub.h is not included")

    guard = header.index("#ifndef COMBAT_H")
    stub_include = header.index('#include "combatstub.h"')
    define = header.index("#define COMBAT_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_combat_td: combatstub.h is not inserted after the guard")

    for member, where in (
            ("int Modify_Damage(int damage, WarheadType warhead, ArmorType armor, int distance)", source),
            ("void Explosion_Damage(COORDINATE coord, unsigned strength, TechnoClass * source, WarheadType warhead)", source),
            ("return(damage);", source),
            ("if (Special.IsInert || !damage || warhead == WARHEAD_NONE) return(0);", source),
            ("Fixed_To_Cardinal(damage, whead->Modifier[armor])", source),
            ("distance >>= whead->SpreadFactor;", source),
            ("damage >>= distance;", source),
            ("for (FacingType i = FACING_NONE; i < FACING_COUNT; i++)", source),
            ("warhead == WARHEAD_HE && object->What_Am_I() == RTTI_AIRCRAFT", source),
            ("cellptr->Reduce_Tiberium(strength / 10);", source),
            ("whead->IsWallDestroyer || (whead->IsWoodDestroyer && optr->IsWooden)", source)):
        if member not in where:
            raise SystemExit("prepare_combat_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_combat_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_combat_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_combat_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "techno.h", "cell.h", "map.h", "object.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_combat_td: the stub carries the foreign `%s`" % forbidden)

    if "WarheadTypeClass const Warheads[WARHEAD_COUNT] = {" not in stub_cpp:
        raise SystemExit("prepare_combat_td: the shipped warhead table is absent")
    for needle, why in (
            ("{  6,true,true,true,{0xE0, 0xC0, 0x90, 0x40, 0x100}}", "WARHEAD_HE row"),
            ("{255,false,false,false,{0x100, 0x01, 0x01, 0x01, 0x01}}", "WARHEAD_SPORE row"),
            ("OverlayTypeClass OverlayTypes[OVERLAY_COUNT];", "overlay table"),
            ("SpecialClass Special;", "Special"),
            ("MapClass Map;", "Map")):
        if needle not in stub_cpp:
            raise SystemExit("prepare_combat_td: " + why + " is not the shipped one")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not root.is_dir():
        print("prepare_combat_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "combat.cpp")
    compile_one(root, "combatstub.cpp")
    compile_asserts(root)
    assert_closure(root)

    print("prepare_combat_td: umbrella routed at combatstub.h; "
          "0 errors, 2 TUs, %d closure names and 20 shipped values verified%s"
          % (len(CLOSURE) + len(SOURCE_CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
