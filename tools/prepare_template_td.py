#!/usr/bin/env python3
"""Normalise the ``template_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/TEMPLATE.CPP`` is 127 own live lines. It includes
``function.h``, so the extraction routes it at ``templatestub.h`` and supplies
the reached collaborators: the flattened ``ObjectClass`` base, the shipped
``TemplateTypeClass`` records, the ``CellClass``/``MapClass`` surface, the
icon-set map header, the shipped ``PROFILE.CPP`` INI scanner and the
``Templates`` pool.

What the pre-pass does, idempotently:

1. asserts the routing, the pre-transform (``CNC_Template_Delete_This`` at the
   hook) and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
3. compiles and runs a probe over the pinned values: the enum numbers, the
   thirty-two type records, the pool, a water placement, a clear placement, a
   forced lift, a 2x1 synthetic footprint, ``As_Target`` and the INI
   write/read round trip.

Usage: prepare_template_td.py [DIR]
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from class_hierarchy import scan_hierarchy

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "template_td")
HOIST_ONLY_PAIRS = [
    ('TemplateTypeClass', 'ObjectTypeClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "template.h": (root / "template.h").read_text(),
        "templatestub.h": (root / "templatestub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

PROBE = r"""
#include "template.h"
#include <cstdio>
#include <cstring>

static void reset_cells()
{
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		CellClass &c = Map.Array[i];
		c.TType = TEMPLATE_NONE;
		c.TIcon = 0;
		c.Overlay = OVERLAY_NONE;
		c.OverlayData = 0;
		c.Smudge = SMUDGE_NONE;
		c.SmudgeData = 0;
		c.Land = LAND_CLEAR;
		c.CellIndex = i;
		c.RedrawCount = 0;
		c.RecalcCount = 0;
	}
}

int main()
{
	std::printf("enum %d %d %d %d %d %d %d %d\n", (int)RTTI_TEMPLATE,
		(int)RTTI_TEMPLATETYPE, (int)TEMPLATE_CLEAR1, (int)TEMPLATE_WATER,
		(int)TEMPLATE_NONE, (int)MARK_UP, (int)MARK_DOWN,
		(int)KIND_TEMPLATE);
	Template_Type_Pool_Init();
	for (int i = 0; i < TEMPLATE_TYPE_CAP; i++) {
		TemplateTypeClass const &t = TemplateTypeClass::As_Reference((TemplateType)i);
		std::printf("type %d %s %d %d %d\n", i, t.IniName, (int)t.Width,
			(int)t.Height, (int)t.Land);
	}
	CNC_TemplateCpp_Pool_Init();
	GameActive = true;
	ScenarioInit = 0;
	ShapeBufferSize = 65536;
	reset_cells();

	CELL cell = (CELL)(10 + 5 * MAP_CELL_W);
	new TemplateClass(TEMPLATE_WATER, cell);
	CellClass &c = Map[cell];
	std::printf("water %d %d %d %d %d %d\n", (int)c.TType, (int)c.TIcon,
		(int)c.Land, c.RedrawCount, c.RecalcCount, Templates.ActiveCount);

	reset_cells();
	c.TType = TEMPLATE_WATER;
	c.TIcon = 0;
	c.Land = LAND_ROCK;
	new TemplateClass(TEMPLATE_CLEAR1, cell);
	std::printf("clear %d %d %d %d %d %d\n", (int)c.TType, (int)c.TIcon,
		(int)c.Land, c.RedrawCount, c.RecalcCount, Templates.ActiveCount);

	reset_cells();
	c.TType = TEMPLATE_WATER;
	c.TIcon = 0;
	TemplateClass *lift = new TemplateClass(TEMPLATE_WATER, -1);
	lift->Coord = Cell_Coord(cell);
	lift->IsInLimbo = false;
	lift->IsDown = true;
	std::printf("lifted %d", lift->Mark(MARK_UP));
	std::printf(" %d %d %d %d\n", (int)c.TType, (int)c.TIcon, c.RedrawCount,
		c.RecalcCount);
	delete lift;

	reset_cells();
	TemplateClass *target = new TemplateClass(TEMPLATE_WATER, -1);
	std::printf("target %d %d\n", Templates.ID(target), (int)target->As_Target());
	delete target;

	reset_cells();
	TemplateTypeClass &wide = TemplateTypeRecords[3];
	wide.Type = (TemplateType)3;
	wide.Width = 2;
	wide.Height = 1;
	wide.Land = LAND_CLEAR;
	wide.ImageData = &TemplateIconSetData;
	wide.Set_Name("TEST");
	new TemplateClass((TemplateType)3, (CELL)300);
	std::printf("wide");
	for (int i = 0; i < 3; i++) {
		CellClass &w = Map[(CELL)(300 + i)];
		std::printf(" %d:%d:%d", (int)w.TType, (int)w.TIcon, (int)w.Land);
	}
	std::printf("\n");

	reset_cells();
	Map[100].TType = TEMPLATE_WATER;
	Map[100].TIcon = 0;
	static char buffer[70000];
	std::memset(buffer, 0, sizeof(buffer));
	TemplateClass::Write_INI(buffer);
	std::printf("ini-bytes %d\n", (int)std::strlen(buffer));
	std::printf("ini-has %d %d %d\n", std::strstr(buffer, "[TEMPLATE]") != 0,
		std::strstr(buffer, "100=WATER") != 0,
		std::strstr(buffer, "TIcon") != 0);

	reset_cells();
	std::memset(buffer, 0, sizeof(buffer));
	std::strcpy(buffer, "[TEMPLATE]\r\n266=WATER,266,0\r\n");
	TemplateClass::Read_INI(buffer);
	std::printf("read %d %d %d %d\n", (int)Map[266].TType, (int)Map[266].TIcon,
		(int)Map[266].Land, Templates.ActiveCount);
	return 0;
}
"""

EXPECTED = (
    "enum 20 21 0 1 255 0 1 7",
    "type 0 CLEAR1 1 1 0",
    "type 1 WATER 1 1 2",
    "type 2 WATER2 1 1 2",
    "type 3  0 0 0",
    "type 4  0 0 0",
    "type 5  0 0 0",
    "type 6  0 0 0",
    "type 7  0 0 0",
    "type 8  0 0 0",
    "type 9  0 0 0",
    "type 10  0 0 0",
    "type 11  0 0 0",
    "type 12  0 0 0",
    "type 13  0 0 0",
    "type 14  0 0 0",
    "type 15  0 0 0",
    "type 16  0 0 0",
    "type 17  0 0 0",
    "type 18  0 0 0",
    "type 19  0 0 0",
    "type 20  0 0 0",
    "type 21  0 0 0",
    "type 22  0 0 0",
    "type 23  0 0 0",
    "type 24  0 0 0",
    "type 25  0 0 0",
    "type 26  0 0 0",
    "type 27  0 0 0",
    "type 28  0 0 0",
    "type 29  0 0 0",
    "type 30  0 0 0",
    "type 31  0 0 0",
    "water 1 0 3 5 5 0",
    "clear 255 0 0 5 5 0",
    "lifted 1 255 0 1 1",
    "target 0 28672",
    "wide 3:0:3 3:1:3 255:0:0",
    "ini-bytes 25",
    "ini-has 1 1 0",
    "read 1 0 3 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "TemplateClass", "TemplateTypeClass", "TemplateType", "TEMPLATE_NONE",
    "TEMPLATE_CLEAR1", "TEMPLATE_WATER", "CellClass", "MapClass",
    "Redraw_Objects", "Recalc_Attributes", "In_Radar", "ObjectClass",
    "ObjectTypeClass", "As_Reference", "From_Name", "Get_Icon_Set_Map",
    "WWGetPrivateProfileString", "WWWritePrivateProfileString",
    "ShapeBufferSize", "GameActive", "ScenarioInit", "Templates",
    "TemplateHeapClass", "Coord_Cell", "Cell_Coord", "Build_Target",
    "KIND_TEMPLATE",
)

FORBIDDEN = ("function.h", "GadgetClass", "ControlClass", "HouseClass",
             "BuildingTypeClass", "WeaponTypeClass", "TFixedIHeapClass",
             "CCINIClass", "CCFileClass", "FootClass", "TechnoClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_template_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "template.cpp").read_text()
    header = (root / "template.h").read_text()
    stub = (root / "templatestub.h").read_text()
    stub_cpp = (root / "templatestub.cpp").read_text()

    if cpp.count('#include\t"template.h"') + cpp.count('#include "template.h"') != 1:
        fail("template.cpp does not include the routed template.h")
    if "function.h" in cpp:
        fail("template.cpp still includes function.h")
    if cpp.count("CNC_Template_Delete_This(this)") != 1:
        fail("the delete site is not at the hook")
    for name in ("Init", "Mark", "Read_INI", "Write_INI",
                 "operator new", "operator delete", "As_Target"):
        if name not in cpp:
            fail("template.cpp is missing %s" % name)

    if '#include\t"templatestub.h"' not in header:
        fail("template.h does not include the stub")
    if "object.h" in header or "type.h" in header:
        fail("template.h still includes the object model")
    for needle in ("class TemplateClass : public ObjectClass",
                   "static void * operator new(size_t size)",
                   "static void operator delete(void *ptr)",
                   "TemplateClass(TemplateType type, CELL pos=-1)",
                   "virtual bool Mark(MarkType mark)"):
        if needle not in header:
            fail("template.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub and name not in stub_cpp:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef TEMPLATESTUB_H", "TEMPLATE_TYPE_CAP",
                   "class TemplateHeapClass", "class CellClass", "class MapClass",
                   "WWGetPrivateProfileString", "CNC_Template_Delete_This"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)
    if stub_cpp.count("char * WWGetPrivateProfileString") != 1:
        fail("the stub does not define the shipped INI reader")
    if stub_cpp.count("bool WWWritePrivateProfileString") != 1:
        fail("the stub does not define the shipped INI writer")


def compile_extraction(root: Path) -> None:
    for unit in ("template.cpp", "templatestub.cpp"):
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
            str(root / "template.cpp"), str(root / "templatestub.cpp"),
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
    if not (root / "template.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_template_td: function.h routed at templatestub.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
