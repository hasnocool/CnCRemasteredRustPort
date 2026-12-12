#!/usr/bin/env python3
"""Normalise the ``smudge_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/SMUDGE.CPP`` is 144 own live lines. It includes ``function.h``,
so the extraction routes it at ``smudgestub.h`` and supplies the reached
collaborators: the flattened ``ObjectClass`` base, the fifteen shipped
``SmudgeTypeClass`` records, the ``OverlayTypeClass`` ``IsWall`` fact, the
``CellClass``/``MapClass`` surface, the shipped ``PROFILE.CPP`` INI scanner and
the ``Smudges`` pool.

What the pre-pass does, idempotently:

1. asserts the routing, the pre-transform (``Delete_This`` at the hook) and
   the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
3. compiles and runs a probe over the pinned values: the enum numbers, all
   fifteen type records, the pool, a crater mark, a 4x2 bib mark, ``Disown``
   and the INI write/read round trip.

Usage: prepare_smudge_td.py [DIR]
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from class_hierarchy import scan_hierarchy

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "smudge_td")

PROBE = r"""
#include "smudge.h"
#include <cstdio>
#include <cstring>

int main()
{
	std::printf("enum %d %d %d %d %d\n", (int)RTTI_SMUDGE, (int)SMUDGE_NONE,
		(int)SMUDGE_CRATER1, (int)SMUDGE_BIB1, (int)SMUDGE_COUNT);
	Smudge_Type_Pool_Init();
	for (int i = 0; i < SMUDGE_COUNT; i++) {
		SmudgeTypeClass const &t = SmudgeTypeClass::As_Reference((SmudgeType)i);
		std::printf("type %d %s %d %d %d %d\n", i, t.IniName, t.Width, t.Height,
			(int)t.IsCrater, (int)t.IsBib);
	}
	CNC_SmudgeCpp_Pool_Init();
	GameActive = true;
	ScenarioInit = 0;
	ShapeBufferSize = 65536;
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		Map.Array[i].Smudge = SMUDGE_NONE;
		Map.Array[i].Overlay = OVERLAY_NONE;
		Map.Array[i].Owner = HOUSE_NONE;
		Map.Array[i].Land = LAND_CLEAR;
	}
	CELL cell = (CELL)(10 + 5 * MAP_CELL_W);
	new SmudgeClass(SMUDGE_CRATER1, Cell_Coord(cell));
	CellClass &c = Map[cell];
	std::printf("crater %d %d %d %d\n", (int)c.Smudge, (int)c.SmudgeData,
		(int)c.Owner, (int)c.RedrawCount);
	std::printf("pool %d\n", Smudges.ActiveCount);

	CELL bibcell = (CELL)(20 + 6 * MAP_CELL_W);
	new SmudgeClass(SMUDGE_BIB1, Cell_Coord(bibcell), HOUSE_GOOD);
	std::printf("bib");
	for (int h = 0; h < 2; h++) for (int w = 0; w < 4; w++) {
		CellClass &bc = Map[(CELL)(bibcell + w + h * MAP_CELL_W)];
		std::printf(" %d:%d:%d:%d", (int)bc.Smudge, (int)bc.SmudgeData,
			(int)bc.Owner, (int)bc.RedrawCount);
	}
	std::printf("\n");

	SmudgeClass *d = new SmudgeClass(SMUDGE_BIB1, -1);
	d->Disown(bibcell);
	std::printf("disown");
	for (int h = 0; h < 2; h++) for (int w = 0; w < 4; w++) {
		CellClass &bc = Map[(CELL)(bibcell + w + h * MAP_CELL_W)];
		std::printf(" %d:%d:%d", (int)bc.Smudge, (int)bc.SmudgeData, (int)bc.Owner);
	}
	std::printf("\n");

	static char buffer[70000];
	std::memset(buffer, 0, sizeof(buffer));
	SmudgeClass::Write_INI(buffer);
	std::printf("ini-bytes %d\n", (int)std::strlen(buffer));
	std::printf("ini-has %d %d\n", std::strstr(buffer, "SMUDGE") != 0,
		std::strstr(buffer, "CR1") != 0);

	std::memset(buffer, 0, sizeof(buffer));
	std::strcpy(buffer, "[SMUDGE]\r\n010=CR1,266,0\r\n");
	SmudgeClass::Read_INI(buffer);
	std::printf("read %d %d\n", (int)Map[266].Smudge, (int)Map[266].SmudgeData);
	return 0;
}
"""

EXPECTED = (
    "enum 17 -1 0 12 15",
    "type 0 CR1 1 1 1 0",
    "type 1 CR2 1 1 1 0",
    "type 2 CR3 1 1 1 0",
    "type 3 CR4 1 1 1 0",
    "type 4 CR5 1 1 1 0",
    "type 5 CR6 1 1 1 0",
    "type 6 SC1 1 1 0 0",
    "type 7 SC2 1 1 0 0",
    "type 8 SC3 1 1 0 0",
    "type 9 SC4 1 1 0 0",
    "type 10 SC5 1 1 0 0",
    "type 11 SC6 1 1 0 0",
    "type 12 BIB1 4 2 0 1",
    "type 13 BIB2 3 2 0 1",
    "type 14 BIB3 2 2 0 1",
    "crater 0 0 -1 1",
    "pool 0",
    "bib 12:0:0:1 12:1:0:1 12:2:0:1 12:3:0:1 12:4:0:1 12:5:0:1 12:6:0:1 12:7:0:1",
    "disown -1:0:-1 -1:0:-1 -1:0:-1 -1:0:-1 -1:0:-1 -1:0:-1 -1:0:-1 -1:0:-1",
    "ini-bytes 27",
    "ini-has 1 1",
    "read 0 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "SmudgeClass", "SmudgeTypeClass", "SmudgeType", "SMUDGE_NONE",
    "SMUDGE_CRATER1", "SMUDGE_BIB1", "SMUDGE_COUNT", "OverlayTypeClass",
    "OVERLAY_NONE", "OVERLAY_SANDBAG_WALL", "CellClass", "MapClass",
    "Is_Generally_Clear", "Redraw_Objects", "Spot_Index", "In_Radar",
    "ObjectClass", "ObjectTypeClass", "As_Reference", "From_Name",
    "WWGetPrivateProfileString", "WWWritePrivateProfileString",
    "ShapeBufferSize", "GameActive", "ScenarioInit", "Smudges",
)

FORBIDDEN = ("function.h", "GadgetClass", "ControlClass", "HouseClass",
             "BuildingTypeClass", "WeaponTypeClass", "TFixedIHeapClass",
             "CCINIClass", "CCFileClass", "FootClass", "TechnoClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_smudge_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "smudge.cpp").read_text()
    header = (root / "smudge.h").read_text()
    stub = (root / "smudgestub.h").read_text()
    stub_cpp = (root / "smudgestub.cpp").read_text()

    if cpp.count('#include\t"smudge.h"') + cpp.count('#include "smudge.h"') != 1:
        fail("smudge.cpp does not include the routed smudge.h")
    if "function.h" in cpp:
        fail("smudge.cpp still includes function.h")
    if cpp.count("CNC_Smudge_Delete_This(this)") != 2:
        fail("the two Delete_This sites are not at the hook")
    for name in ("Init", "Mark", "Read_INI", "Write_INI", "Disown",
                 "operator new", "operator delete"):
        if name not in cpp:
            fail("smudge.cpp is missing %s" % name)

    if '#include\t"smudgestub.h"' not in header:
        fail("smudge.h does not include the stub")
    if "object.h" in header or "type.h" in header:
        fail("smudge.h still includes the object model")
    for needle in ("class SmudgeClass : public ObjectClass",
                   "static void * operator new(size_t size)",
                   "static void operator delete(void *ptr)",
                   "SmudgeClass(SmudgeType type, COORDINATE pos=-1, HousesType house = HOUSE_NONE)",
                   "virtual bool Mark(MarkType)"):
        if needle not in header:
            fail("smudge.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub and name not in stub_cpp:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef SMUDGESTUB_H", "SMUDGE_COUNT",
                   "class SmudgeHeapClass", "class CellClass", "class MapClass",
                   "WWGetPrivateProfileString", "CNC_Smudge_Delete_This"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)
    if stub_cpp.count("char * WWGetPrivateProfileString") != 1:
        fail("the stub does not define the shipped INI reader")
    if stub_cpp.count("bool WWWritePrivateProfileString") != 1:
        fail("the stub does not define the shipped INI writer")


def compile_extraction(root: Path) -> None:
    for unit in ("smudge.cpp", "smudgestub.cpp"):
        command = list(CLANG) + ["-I" + str(root), "-c", unit,
                                 "-o", str(root / (unit + ".o"))]
        result = subprocess.run(command, cwd=root, capture_output=True,
                                text=True)
        if result.returncode != 0:
            fail("%s does not compile:\n%s" % (unit, result.stderr))
        (root / (unit + ".o")).unlink(missing_ok=True)


def probe(root: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + [
            "-I" + str(root), str(source),
            str(root / "smudge.cpp"), str(root / "smudgestub.cpp"),
            "-o", str(binary),
        ]
        result = subprocess.run(command, capture_output=True, text=True)
        if result.returncode != 0:
            fail("the probe does not compile:\n" + result.stderr)
        run = subprocess.run([str(binary)], capture_output=True, text=True)
        if run.returncode != 0:
            fail("the probe exited %d" % run.returncode)
        lines = run.stdout.splitlines()
        if tuple(lines) != EXPECTED:
            for got, want in zip(lines, EXPECTED):
                if got != want:
                    fail("the probe line is %r, expected %r" % (got, want))
            fail("the probe emitted %d lines, expected %d"
                 % (len(lines), len(EXPECTED)))


HOIST_ONLY_PAIRS = [
    ('SmudgeTypeClass', 'ObjectTypeClass'),
    ('OverlayTypeClass', 'ObjectTypeClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "smudge.h": (root / "smudge.h").read_text(),
        "smudgestub.h": (root / "smudgestub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not (root / "smudge.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    write_hierarchy(root)
    print("prepare_smudge_td: function.h routed at smudgestub.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
