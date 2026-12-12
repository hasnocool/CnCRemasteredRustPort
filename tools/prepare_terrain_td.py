#!/usr/bin/env python3
"""Normalise the ``terrain_td`` extraction for cpp2rust.

``REDALERT/TERRAIN.CPP`` (46944 bytes, 788 lines) includes ``function.h`` and
``terrain.h``. Measured with ``tools/measure_units.py --defines shipped``:
**253 own live lines**, class set ``['AnimClass', 'CCINIClass', 'ObjectClass',
'StageClass', 'TechnoClass', 'TerrainClass']``.

Deterministic extraction: vendor files copied byte-for-byte (byte counts
asserted), then idempotently routed: umbrella include dropped;
``object.h``/``type.h`` replaced by ``terrainstub.h``; the header's
``CCPtr<TerrainTypeClass> Class`` spelled as a plain pointer (the closure
models the smart pointer as its stored pointer); the second base
``StageClass`` (merged into the stub `ObjectClass`), the NoInit placement
constructor and the `Load`/`Save` declarations (outside this unit's closure)
removed from the extracted header. Asserts 0 compile errors, closure reach,
all shipped bodies, and stub pins.

Usage: prepare_terrain.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "terrain_td"
VENDOR = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"
VENDOR_CPP_BYTES = 51674
VENDOR_H_BYTES = 6219

CLOSURE = ("TerrainClass", "ObjectClass", "AnimClass", "TriggerClass",
           "TerrainTypeClass", "TechnoClass", "Terrains", "Map")

BODIES = (
    "TerrainClass::~TerrainClass(void)",
    "ResultType TerrainClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)",
    "void * TerrainClass::operator new(size_t)",
    "void TerrainClass::operator delete(void *ptr)",
    "TARGET TerrainClass::As_Target(void) const",
    "TerrainClass::TerrainClass(void)",
    "TerrainClass::TerrainClass(TerrainType type, CELL cell)",
    "bool TerrainClass::Mark(MarkType mark)",
    "void TerrainClass::Draw_It(int x, int y, WindowNumberType window)",
    "void TerrainClass::Init(void)",
    "MoveType TerrainClass::Can_Enter_Cell(CELL cell, FacingType) const",
    "bool TerrainClass::Catch_Fire(void)",
    "void TerrainClass::Fire_Out(void)",
    "void TerrainClass::AI(void)",
    "bool TerrainClass::Unlimbo(COORDINATE coord, DirType dir)",
    "void TerrainClass::Start_To_Crumble(void)",
    "bool TerrainClass::Limbo(void)",
    "COORDINATE TerrainClass::Center_Coord(void) const",
    "unsigned char * TerrainClass::Radar_Icon(CELL cell)",
    "void TerrainClass::Read_INI(char *buffer)",
    "void TerrainClass::Write_INI(char *buffer)",
)

STUB_NEEDLES = (
    "TERRAIN_BLOSSOMTREE1",
    "WARHEAD_FIRE",
    "WARHEAD_SPORE",
    "RESULT_DESTROYED",
    "IsFlammable",
    "IsTransformable",
    "KIND_TERRAIN",
    "ANIM_BURN_BIG",
    "REFRESH_EOL 32767",
    "CNC_Terrain_Map_Cell",
    "Graphic_Logic",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def extract(root: Path) -> bool:
    changed = False
    for vendor_name, local_name, want_bytes in (
            ("TERRAIN.CPP", "terrain.cpp", VENDOR_CPP_BYTES),
            ("TERRAIN.H", "terrain.h", VENDOR_H_BYTES)):
        data = (VENDOR / vendor_name).read_bytes()
        if len(data) != want_bytes:
            raise SystemExit("prepare_terrain_td: %s is %d bytes, expected %d"
                             % (vendor_name, len(data), want_bytes))
        dst = root / local_name
        if not ws_eq(not dst.exists() or dst.read_bytes(), data):
            dst.write_bytes(data)
            changed = True
    return changed


def route(root: Path) -> bool:
    changed = False
    source = root / "terrain.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"terrain.h"' not in new and '#include "terrain.h"' not in new:
        raise SystemExit("prepare_terrain_td: the module no longer includes terrain.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "terrain.h"
    text = header.read_text()
    new = text
    new = re.sub(r'#include\s+"object\.h"\s*\n', "", new)
    new = re.sub(r'#include\s+"type\.h"\s*\n', "", new)
    if '#include "terrainstub.h"' not in new:
        new = new.replace("#ifndef TERRAIN_H",
                          '#ifndef TERRAIN_H\n\n#include "terrainstub.h"', 1)
    new = new.replace("class TerrainClass : public ObjectClass, public StageClass",
                      "class TerrainClass : public ObjectClass")
    new = new.replace("CCPtr<TerrainTypeClass> Class;", "TerrainTypeClass const * Class;")
    new = re.sub(r"\n\t\tTerrainClass\(NoInitClass const & x\)[^\n]*\n", "\n", new)
    new = re.sub(r"\n\t\tbool Load\(Straw & file\);[^\n]*", "", new)
    new = re.sub(r"\n\t\tbool Save\(Pipe & file\) const;[^\n]*", "", new)
    new = re.sub(r"\n\t\tbool Load\(FileClass & file\);[^\n]*", "", new)
    new = re.sub(r"\n\t\tbool Save\(FileClass & file\);[^\n]*", "", new)
    new = re.sub(r"\n\t\tvirtual void Code_Pointers\(void\);[^\n]*", "", new)
    new = re.sub(r"\n\t\tvirtual void Decode_Pointers\(void\);[^\n]*", "", new)
    new = re.sub(r"\n\t\tint Validate\(void\) const;[^\n]*", "", new)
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
        raise SystemExit("prepare_terrain_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
         str(root / "terrain.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_terrain_td: preprocessing failed: %s" % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "terrain.cpp").read_text())
    for needle in BODIES:
        if needle not in source:
            raise SystemExit("prepare_terrain_td: shipped body missing: `%s`" % needle)
    header = strip_comments((root / "terrain.h").read_text())
    for needle in ("class TerrainClass : public ObjectClass",
                   "TerrainTypeClass const * const Class;",
                   "virtual ~TerrainClass(void);",
                   "static void Init(void);"):
        if needle not in header:
            raise SystemExit("prepare_terrain_td: the header lost `%s`" % needle)
    stub = (root / "terrainstub.h").read_text()
    for needle in STUB_NEEDLES:
        if needle not in stub:
            raise SystemExit("prepare_terrain_td: the stub lost `%s`" % needle)
    if "function.h" in source:
        raise SystemExit("prepare_terrain_td: the umbrella is still included")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    changed = extract(root)
    changed = route(root) or changed
    assert_shipped(root)
    compile_one(root, "terrain.cpp")
    compile_one(root, "terrainstub.cpp")
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_terrain_td: `%s` is not reached by the module" % name)
    print("prepare_terrain_td: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "already prepared"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
