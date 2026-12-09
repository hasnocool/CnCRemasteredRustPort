#!/usr/bin/env python3
"""Normalise the ``overlay_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/OVERLAY.CPP`` is 152 own live lines. It includes
``function.h``, so the extraction routes it at ``overlaystub.h`` and supplies
the reached collaborators: the flattened ``ObjectClass`` base, the shipped
``OverlayTypeClass`` table, the ``CellClass``/``MapClass`` surface, the ground
``Build`` column, the shipped ``PROFILE.CPP`` INI scanner and the transitory
``Overlays`` pool (``OVERLAY_MAX`` 1).

What the pre-pass does, idempotently:

1. routes the umbrella at ``overlay.h``, inserts ``overlaystub.h`` after the
   guard, and spells the two ``Delete_This()`` sites as the
   ``CNC_Overlay_Delete_This`` hook;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
3. compiles and runs a probe over the pinned values: the enum numbers, the
   thirty type records, the transitory pool, road/clear/wall/crate/squish/
   tiberium/concrete placement, the inactive-game limbo, ``Init`` and the INI
   write/read round trip.

Usage: prepare_overlay_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "overlay_td")

PROBE = r"""
#include "overlay.h"
#include <cstdio>
#include <cstring>

static void reset_cells()
{
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		CellClass &c = Map.Array[i];
		c.Overlay = OVERLAY_NONE;
		c.OverlayData = 0;
		c.Owner = HOUSE_NONE;
		c.Smudge = SMUDGE_NONE;
		c.SmudgeData = 0;
		c.Land = LAND_CLEAR;
		c.CellIndex = i;
		c.RedrawCount = 0;
		c.RecalcCount = 0;
		c.WallUpdateCount = 0;
		c.TiberiumAdjustCount = 0;
		c.ConcreteCalcCount = 0;
	}
}

static void dump(const char *label, int cell)
{
	CellClass &c = Map[cell];
	std::printf("%s %d %d %d %d %d %d %d %d %d\n", label, (int)c.Overlay,
		(int)c.OverlayData, (int)c.Owner, (int)c.Land, c.RedrawCount,
		c.RecalcCount, c.WallUpdateCount, c.TiberiumAdjustCount,
		c.ConcreteCalcCount);
}

int main()
{
	std::printf("enum %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
		(int)RTTI_OVERLAY, (int)RTTI_OVERLAYTYPE, (int)OVERLAY_NONE,
		(int)OVERLAY_CONCRETE, (int)OVERLAY_SANDBAG_WALL, (int)OVERLAY_ROAD,
		(int)OVERLAY_SQUISH, (int)OVERLAY_FLAG_SPOT, (int)OVERLAY_WOOD_CRATE,
		(int)OVERLAY_STEEL_CRATE, (int)OVERLAY_COUNT, (int)HOUSE_NONE,
		(int)MARK_UP, (int)MARK_DOWN, (int)GAME_NORMAL, (int)OVERLAY_MAX);
	Overlay_Type_Pool_Init();
	for (int i = 0; i < OVERLAY_COUNT; i++) {
		OverlayTypeClass const &t = OverlayTypeClass::As_Reference((OverlayType)i);
		std::printf("type %d %s %d %d %d %d\n", i, t.IniName, (int)t.Land,
			(int)t.IsWall, (int)t.IsCrate, (int)t.IsCrushable);
	}
	CNC_OverlayCpp_Pool_Init();
	GameActive = true;
	ScenarioInit = 0;
	ShapeBufferSize = 65536;
	GameToPlay = GAME_NORMAL;
	Special.IsGross = false;
	CrateCount = 0;
	reset_cells();

	void *a = OverlayClass::operator new(sizeof(OverlayClass));
	void *b = OverlayClass::operator new(sizeof(OverlayClass));
	std::printf("pool %d %d %d\n", a != 0, b != 0, Overlays.ActiveCount);
	OverlayClass::operator delete(a);
	Overlays.Free_All();

	OverlayClass::Init();
	std::printf("init %d\n", Overlays.ActiveCount);

	reset_cells();
	new OverlayClass(OVERLAY_ROAD, (CELL)650);
	dump("road", 650);
	std::printf("crate-count %d\n", CrateCount);

	reset_cells();
	Map[650].Overlay = OVERLAY_ROAD;
	Map[650].OverlayData = 0;
	new OverlayClass(OVERLAY_ROAD, (CELL)650);
	dump("road2", 650);

	reset_cells();
	new OverlayClass(OVERLAY_SANDBAG_WALL, (CELL)650, HOUSE_GOOD);
	dump("wall", 650);

	reset_cells();
	Map[650].Land = LAND_ROCK;
	new OverlayClass(OVERLAY_SANDBAG_WALL, (CELL)650);
	dump("wallrock", 650);
	std::printf("wallrock-active %d\n", Overlays.ActiveCount);

	reset_cells();
	Map[650].Overlay = OVERLAY_FLAG_SPOT;
	new OverlayClass(OVERLAY_SANDBAG_WALL, (CELL)650);
	dump("wallflag", 650);

	reset_cells();
	new OverlayClass(OVERLAY_WOOD_CRATE, (CELL)650);
	dump("crate", 650);
	std::printf("crate-count %d\n", CrateCount);

	reset_cells();
	new OverlayClass(OVERLAY_SQUISH, (CELL)650);
	dump("squish", 650);

	reset_cells();
	new OverlayClass(OVERLAY_TIBERIUM1, (CELL)650);
	dump("tib", 650);

	reset_cells();
	Map[651].Overlay = OVERLAY_TIBERIUM1;
	Map[651].Land = LAND_TIBERIUM;
	new OverlayClass(OVERLAY_TIBERIUM1, (CELL)650);
	dump("tib2", 650);

	reset_cells();
	new OverlayClass(OVERLAY_CONCRETE, (CELL)650);
	dump("conc", 650);
	dump("conc-east", 651);

	reset_cells();
	GameActive = false;
	new OverlayClass(OVERLAY_CONCRETE, (CELL)650);
	dump("inactive", 650);
	std::printf("inactive-active %d\n", Overlays.ActiveCount);
	Overlays.Free_All();
	GameActive = true;

	reset_cells();
	static char buffer[70000];
	std::memset(buffer, 0, sizeof(buffer));
	std::strcpy(buffer, "[OVERLAY]\r\n266=CONC\r\n");
	OverlayClass::Read_INI(buffer);
	dump("read", 266);

	reset_cells();
	GameToPlay = GAME_GLYPHX_MULTIPLAYER;
	std::memset(buffer, 0, sizeof(buffer));
	std::strcpy(buffer, "[OVERLAY]\r\n266=WCRATE\r\n");
	OverlayClass::Read_INI(buffer);
	dump("read-crate", 266);
	GameToPlay = GAME_NORMAL;

	reset_cells();
	std::memset(buffer, 0, sizeof(buffer));
	std::strcpy(buffer, "[OVERLAY]\r\n10=CONC\r\n");
	OverlayClass::Read_INI(buffer);
	dump("read-edge", 10);

	reset_cells();
	Map[100].Overlay = OVERLAY_CONCRETE;
	Map[101].Overlay = OVERLAY_ROAD;
	Map[102].Overlay = OVERLAY_NONE;
	std::memset(buffer, 0, sizeof(buffer));
	OverlayClass::Write_INI(buffer);
	std::printf("ini-bytes %d\n", (int)std::strlen(buffer));
	std::printf("ini-has %d %d %d\n", std::strstr(buffer, "[OVERLAY]") != 0,
		std::strstr(buffer, "100=CONC") != 0,
		std::strstr(buffer, "101=ROAD") != 0);
	return 0;
}
"""

EXPECTED = (
    'enum 15 16 -1 0 1 18 19 27 28 29 30 -1 0 1 0 1',
    'type 0 CONC 1 0 0 0',
    'type 1 SBAG 4 1 0 0',
    'type 2 CYCL 4 1 0 1',
    'type 3 BRIK 4 1 0 0',
    'type 4 BARB 4 1 0 1',
    'type 5 WOOD 4 1 0 1',
    'type 6 TI1 5 0 0 0',
    'type 7 TI2 5 0 0 0',
    'type 8 TI3 5 0 0 0',
    'type 9 TI4 5 0 0 0',
    'type 10 TI5 5 0 0 0',
    'type 11 TI6 5 0 0 0',
    'type 12 TI7 5 0 0 0',
    'type 13 TI8 5 0 0 0',
    'type 14 TI9 5 0 0 0',
    'type 15 TI10 5 0 0 0',
    'type 16 TI11 5 0 0 0',
    'type 17 TI12 5 0 0 0',
    'type 18 ROAD 1 0 0 0',
    'type 19 SQUISH 0 0 0 0',
    'type 20 V12 3 0 0 1',
    'type 21 V13 3 0 0 1',
    'type 22 V14 3 0 0 1',
    'type 23 V15 3 0 0 1',
    'type 24 V16 3 0 0 1',
    'type 25 V17 3 0 0 1',
    'type 26 V18 3 0 0 1',
    'type 27 FPLS 0 0 0 0',
    'type 28 WCRATE 0 0 1 0',
    'type 29 SCRATE 0 0 1 0',
    'pool 1 0 1',
    'init 0',
    'road 18 0 -1 0 1 0 0 0 0',
    'crate-count 0',
    'road2 18 1 -1 0 1 0 0 0 0',
    'wall 1 0 0 4 1 1 1 0 0',
    'wallrock -1 0 -1 3 0 0 0 0 0',
    'wallrock-active 0',
    'wallflag 27 0 -1 0 0 0 0 0 0',
    'crate 28 0 -1 0 1 1 0 0 0',
    'crate-count 1',
    'squish -1 0 -1 0 1 1 0 0 0',
    'tib 6 0 -1 5 1 1 0 1 0',
    'tib2 6 1 -1 5 1 1 0 1 0',
    'conc 0 0 -1 1 1 1 0 0 1',
    'conc-east -1 0 -1 0 0 0 0 0 1',
    'inactive -1 0 -1 0 0 0 0 0 0',
    'inactive-active 1',
    'read 0 0 -1 1 1 1 0 0 1',
    'read-crate -1 0 -1 0 0 0 0 0 0',
    'read-edge -1 0 -1 0 0 0 0 0 0',
    'ini-bytes 33',
    'ini-has 1 1 1',
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

MEMBERS = ("OverlayClass::Init", "OverlayClass::Mark",
           "OverlayClass::operator new", "OverlayClass::operator delete",
           "OverlayClass::OverlayClass", "OverlayClass::Read_INI",
           "OverlayClass::Write_INI")

CLOSURE = (
    "OverlayClass", "OverlayTypeClass", "OverlayType", "OVERLAY_NONE",
    "OVERLAY_CONCRETE", "OVERLAY_ROAD", "OVERLAY_SQUISH",
    "OVERLAY_FLAG_SPOT", "OVERLAY_WOOD_CRATE", "OVERLAY_STEEL_CRATE",
    "OVERLAY_COUNT", "CellClass", "MapClass", "Is_Generally_Clear",
    "Cell_Terrain", "Land_Type", "Redraw_Objects", "Wall_Update",
    "Tiberium_Adjust", "Concrete_Calc", "Recalc_Attributes", "Adjacent_Cell",
    "Cell_Number", "ObjectClass", "ObjectTypeClass", "As_Reference",
    "From_Name", "Create_And_Place", "WWGetPrivateProfileString",
    "WWWritePrivateProfileString", "ShapeBufferSize", "GameActive",
    "ScenarioInit", "GameToPlay", "CrateCount", "Special", "Ground",
    "Overlays", "OverlayHeapClass",
)

FORBIDDEN = ("function.h", "object.h", '"type.h"', "GadgetClass",
             "ControlClass", "BuildingClass", "WeaponTypeClass",
             "TFixedIHeapClass", "CCINIClass", "CCFileClass", "FootClass",
             "TechnoClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_overlay_td: " + message)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub and spell `Delete_This()`."""
    changed = False

    source = root / "overlay.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"overlay.h"' not in new and '#include "overlay.h"' not in new:
        fail("the module does not include overlay.h")
    new = new.replace("Delete_This();", "CNC_Overlay_Delete_This(this);")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "overlay.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"(?:object|type)\.h"\s*\n', "", text)
    if ('#include "overlaystub.h"' not in new
            and '#include\t"overlaystub.h"' not in new):
        define = new.index("#define OVERLAY_H")
        new = (new[:define] + "#define OVERLAY_H\n\n#include\t\"overlaystub.h\"\n"
               + new[define + len("#define OVERLAY_H"):])
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def assert_text(root: Path) -> None:
    cpp = (root / "overlay.cpp").read_text()
    header = (root / "overlay.h").read_text()
    stub = (root / "overlaystub.h").read_text()
    stub_cpp = (root / "overlaystub.cpp").read_text()

    if "function.h" in cpp:
        fail("overlay.cpp still includes function.h")
    if cpp.count("CNC_Overlay_Delete_This(this)") != 2:
        fail("the two Delete_This sites are not at the hook")
    for name in MEMBERS:
        if name not in cpp:
            fail("overlay.cpp is missing %s" % name)

    if '#include\t"overlaystub.h"' not in header:
        fail("overlay.h does not include the stub")
    guard = header.index("#ifndef OVERLAY_H")
    if header.index('#include\t"overlaystub.h"') < guard:
        fail("overlaystub.h is not inserted after the guard")
    if "object.h" in header or "type.h" in header:
        fail("overlay.h still includes the object model")
    for needle in ("class OverlayClass : public ObjectClass",
                   "static void * operator new(size_t size)",
                   "static void operator delete(void *ptr)",
                   "OverlayClass(OverlayType type, CELL pos=-1",
                   "virtual bool Mark(MarkType)"):
        if needle not in header:
            fail("overlay.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub and name not in stub_cpp:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef OVERLAYSTUB_H", "OVERLAY_COUNT",
                   "class OverlayHeapClass", "class CellClass", "class MapClass",
                   "WWGetPrivateProfileString", "CNC_Overlay_Delete_This",
                   "OVERLAY_MAX 1"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)
    for needle in ("char * WWGetPrivateProfileString",
                   "bool WWWritePrivateProfileString",
                   "void CNC_Overlay_Delete_This(OverlayClass *object)",
                   "OverlayHeapClass Overlays;", "MapClass Map;",
                   "bool GameActive = false;", "int ScenarioInit = 0;",
                   "GameType GameToPlay = GAME_NORMAL;", "int CrateCount = 0;",
                   "GroundType const Ground[LAND_COUNT]"):
        if needle not in stub_cpp:
            fail("the stub TU is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("overlay.cpp", "overlaystub.cpp"):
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
            str(root / "overlay.cpp"), str(root / "overlaystub.cpp"),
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


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not (root / "overlay.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    changed = route(root)
    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_overlay_td: function.h routed at overlaystub.h; 0 errors, "
          "%d closure names and %d probe lines verified%s"
          % (len(CLOSURE), len(EXPECTED),
             " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
