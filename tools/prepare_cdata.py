#!/usr/bin/env python3
"""Normalise the ``cdata`` extraction for cpp2rust and pin its closure.

``REDALERT/CDATA.CPP`` is 2938 own live lines: 402 static
``TemplateTypeClass`` entries (``Empty`` and ``Clear`` both spell
``TEMPLATE_CLEAR1``, and the ``FIXIT_ANTS`` entry is not in the shipped
build), the fixed-heap ``Init_Heap`` copy-construction plus
``_Watcom_Ugh_Hack``, the four-argument constructor, ``From_Name``,
``Land_Type``, ``Occupy_List``, ``Init``, ``Coord_Fixup``, the two creation
routines and the empty ``One_Time``. It includes ``function.h``, the umbrella
that pulls in the whole object model.

The closure is ``cdatastub.h``: the ``TemplateType`` (400 entries),
``RTTIType``, ``ArmorType``, ``LandType``, ``TheaterType`` and ``HousesType``
enumerations, the shipped theater suffix table, the name-token
``MixFileClass::Retrieve``/``MFCD::Retrieve``, the deterministic icon set
queries, ``Coord_Whole``, ``_makepath`` and ``stricmp``. ``TemplateClass`` is
the transitory map object the two creation routines allocate; its shipped
constructor is ``TEMPLATE.CPP``, not this unit, so the stub records the
arguments.

The pre-pass is idempotent: it routes ``function.h`` at ``cdata.h``, rewrites
the two enum increments clang rejects, asserts the shipped shape, compiles both
translation units to 0 errors and pins a probe over the enumerations, the class
layout, the heap order, ten table entries, ``From_Name``, the ``Init`` tokens,
the occupy list, ``Land_Type``, ``Coord_Fixup`` and the two creation records.

Usage: prepare_cdata.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "cdata")

PROBE = r"""
#include "cdata.h"
#include <cstdio>

int main()
{
	std::printf("enum %d %d %d %d %d %d\n", (int)TEMPLATE_COUNT,
		(int)TEMPLATE_NONE, (int)TEMPLATE_CLEAR1, (int)TEMPLATE_WATER,
		(int)TEMPLATE_SHORE01, (int)TEMPLATE_XTRA0016);
	std::printf("size %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(TemplateTypeClass));

	TemplateTypeClass::Init_Heap();
	std::printf("heap %d\n", TemplateTypes.Count());

	int idx[] = {0, 1, 2, 3, 10, 40, 100, 150, 200, TEMPLATE_COUNT-1};
	for (unsigned i = 0; i < sizeof(idx)/sizeof(idx[0]); i++) {
		TemplateTypeClass const & t =
			TemplateTypeClass::As_Reference((TemplateType)idx[i]);
		std::printf("ref %d %d %s %d %d %d %d %d\n",
			idx[i], (int)t.Type, t.IniName, (int)t.Theater,
			t.FullName, (int)t.Width, (int)t.Height,
			(int)t.IsFootprint);
	}

	std::printf("from %d %d %d %d\n",
		(int)TemplateTypeClass::From_Name("CLEAR1"),
		(int)TemplateTypeClass::From_Name("clear1"),
		(int)TemplateTypeClass::From_Name("D01"),
		(int)TemplateTypeClass::From_Name("nope"));

	TemplateTypeClass::Init(THEATER_TEMPERATE);
	for (unsigned i = 0; i < sizeof(idx)/sizeof(idx[0]); i++) {
		TemplateTypeClass const & t =
			TemplateTypeClass::As_Reference((TemplateType)idx[i]);
		std::printf("tok %d %u %d %d\n", idx[i],
			(unsigned)(size_t)t.ImageData, (int)t.Width, (int)t.Height);
	}

	TemplateTypeClass const & c =
		TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1);
	short const * occ = c.Occupy_List(false);
	std::printf("occ %d %d %d %d\n", (int)occ[0], (int)occ[1],
		(int)occ[11], (int)occ[12]);
	std::printf("land %d %d\n", (int)c.Land_Type(0), (int)c.Land_Type(5));
	std::printf("coord %08x\n", (unsigned)c.Coord_Fixup(0x12345678));
	std::printf("create %d %d %d\n",
		(int)c.Create_And_Place(1234, HOUSE_GOOD),
		(int)(c.Create_One_Of(0) != 0), (int)CdataCreateCalls);
	std::printf("rec %d %d %d %d %d %d\n",
		CdataCreateType[0], CdataCreateCell[0],
		CdataCreateType[1], CdataCreateCell[1],
		CdataCreateType[2], CdataCreateCell[2]);
	return 0;
}
"""

EXPECTED = (
    # `DEFINES.H:1740-2153`: 400 templates, `TEMPLATE_NONE` 65535.
    "enum 400 65535 0 1 3 399",
    # Native x86-64 layout of `TYPE.H:50-100` / `:180-317` / `:1607-1668`.
    "size 36 320 328",
    # `Init_Heap` + `_Watcom_Ugh_Hack` fill all 400 heap slots.
    "heap 400",
    # `CDATA.CPP:51-2458`, the table in `Pointers`/heap order.
    "ref 0 0 CLEAR1 7 29 0 0 0",
    "ref 1 1 W1 3 30 0 0 0",
    "ref 2 2 W2 3 30 0 0 0",
    "ref 3 3 SH01 3 377 0 0 0",
    "ref 10 10 SH08 3 377 0 0 0",
    "ref 40 40 SH38 3 377 0 0 0",
    "ref 100 100 B4 3 32 0 0 0",
    "ref 150 150 S16 3 32 0 0 0",
    "ref 200 200 D28 3 31 0 0 0",
    "ref 399 399 XTRA0016 4 464 0 0 0",
    # `From_Name`: the shipped `stricmp` is case-insensitive.
    "from 0 0 173 65535",
    # `Init(THEATER_TEMPERATE)`: the FNV-1a token of `<IniName>.TEM`, and the
    # iconset map dimensions the shipped `Get_IconSet_Map*` reports.
    "tok 0 2021006097 4 3",
    "tok 1 3163779917 4 3",
    "tok 2 469234607 4 3",
    "tok 3 4103150601 4 3",
    "tok 10 2933826685 4 3",
    "tok 40 1452413317 4 3",
    "tok 100 1865454919 4 3",
    "tok 150 1112158229 4 3",
    "tok 200 2370613337 4 3",
    "tok 399 0 0 0",
    # The 4x3 all-clear map yields twelve occupied cells.
    "occ 0 1 259 32767",
    "land 0 0",
    "coord 12005600",
    "create 1 1 2",
    "rec 0 1234 0 -1 0 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "TemplateType", "TEMPLATE_CLEAR1", "TEMPLATE_WATER", "TEMPLATE_WATER2",
    "TEMPLATE_SHORE01", "TEMPLATE_XTRA0016", "TEMPLATE_COUNT",
    "TEMPLATE_NONE", "TEMPLATE_FIRST",
    "RTTIType", "RTTI_NONE", "RTTI_TEMPLATETYPE", "RTTI_COUNT",
    "ArmorType", "ARMOR_NONE", "ARMOR_CONCRETE", "ARMOR_COUNT",
    "LandType", "LAND_CLEAR", "LAND_ROAD", "LAND_WATER", "LAND_ROCK",
    "LAND_WALL", "LAND_TIBERIUM", "LAND_BEACH", "LAND_ROUGH", "LAND_RIVER",
    "LAND_COUNT", "LAND_NONE",
    "TheaterType", "THEATER_NONE", "THEATER_TEMPERATE", "THEATER_SNOW",
    "THEATER_INTERIOR", "THEATER_COUNT",
    "HousesType", "HOUSE_NONE", "HOUSE_GOOD", "HOUSE_NEUTRAL",
    "TheaterDataType", "Theaters", "MixFileClass", "Retrieve", "MFCD",
    "IconsetClass", "Map_Width", "Map_Height", "Control_Map", "Map_Data",
    "Get_IconSet_MapWidth", "Get_IconSet_MapHeight", "Coord_Whole",
    "_makepath", "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH", "stricmp",
    "AbstractTypeClass", "ObjectTypeClass", "TemplateTypeClass",
    "RTTI", "ID", "IniName", "FullName", "GraphicName", "IsCrushable",
    "IsStealthy", "IsSelectable", "IsLegalTarget", "IsInsignificant",
    "IsImmune", "IsSentient", "IsFootprint", "Armor", "MaxStrength",
    "ImageData", "DimensionData", "RadarIcon",
    "Type", "Theater", "Width", "Height",
    "As_Reference", "From_Name", "Occupy_List", "Init", "One_Time",
    "Init_Heap", "Land_Type", "Coord_Fixup", "Create_And_Place",
    "Create_One_Of", "operator new", "operator delete",
    "ObjectClass", "TemplateClass", "HouseClass", "TemplateHeap",
    "TemplateTypes", "Alloc", "Free", "Ptr",
    "MAP_CELL_W", "REFRESH_EOL", "ICON_PIXEL_W", "ICON_PIXEL_H",
)

FORBIDDEN = ("function.h", "TechnoTypeClass", "BuildingTypeClass",
             "HouseTypeClass", "WeaponTypeClass", "WindowNumberType",
             "CC_Draw_Shape", "Display")


def fail(message: str) -> None:
    raise SystemExit("prepare_cdata: " + message)


def route(text: str) -> str:
    return re.sub(r'#include\s+"function\.h"', '#include "cdata.h"', text)


def increments(text: str) -> str:
    return text.replace(
        "for (TemplateType index = TEMPLATE_FIRST; index < TEMPLATE_COUNT; "
        "index++) {",
        "for (TemplateType index = TEMPLATE_FIRST; index < TEMPLATE_COUNT; "
        "index = (TemplateType)(index + 1)) {")


def assert_text(root: Path) -> None:
    cpp = (root / "cdata.cpp").read_text()
    header = (root / "cdata.h").read_text()
    stub = (root / "cdatastub.h").read_text()
    stub_cpp = (root / "cdatastub.cpp").read_text()

    if cpp.count('#include "cdata.h"') != 1:
        fail("cdata.cpp does not include the routed cdata.h")
    if "function.h" in cpp:
        fail("cdata.cpp still includes function.h")
    if cpp.count("static TemplateTypeClass const") != 402:
        fail("the shipped table is not 402 static entries")
    if cpp.count("new TemplateTypeClass") != 401:
        fail("the heap is not the 401 shipped constructions")
    for member in ("TemplateTypeClass::TemplateTypeClass",
                   "TemplateTypeClass::operator new",
                   "TemplateTypeClass::operator delete",
                   "TemplateTypeClass::Init_Heap",
                   "TemplateTypeClass::Land_Type",
                   "TemplateTypeClass::From_Name",
                   "TemplateTypeClass::Occupy_List",
                   "TemplateTypeClass::Init",
                   "TemplateTypeClass::Create_And_Place",
                   "TemplateTypeClass::Create_One_Of",
                   "TemplateTypeClass::One_Time",
                   "TemplateTypeClass::As_Reference",
                   "TemplateTypeClass::Coord_Fixup"):
        if member not in cpp:
            fail("the unit lost %s" % member)
    if cpp.count("for (TemplateType index = TEMPLATE_FIRST; index < "
                 "TEMPLATE_COUNT; index = (TemplateType)(index + 1)) {") != 2:
        fail("the two shipped enum loops are not rewritten")

    guard = "#ifndef CDATA_H\n#define CDATA_H\n\n#include \"cdatastub.h\"\n"
    if guard not in header:
        fail("cdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TemplateTypeClass : public ObjectTypeClass",
                   "static TemplateTypeClass & As_Reference(TemplateType type)",
                   "static void Init_Heap(void)",
                   "extern TemplateHeap TemplateTypes"):
        if needle not in header:
            fail("cdata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef CDataSTUB_H",
                   "TEMPLATE_CLEAR1",
                   "TEMPLATE_COUNT",
                   "TEMPLATE_NONE=65535",
                   "class MixFileClass",
                   "class MFCD",
                   "class IconsetClass",
                   "Coord_Whole",
                   "#define _MAX_FNAME 256",
                   "2166136261U",
                   "16777619U",
                   "class TemplateClass",
                   "class ObjectClass",
                   "class HouseClass"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TheaterDataType const Theaters[THEATER_COUNT]",
                   '{"TEMPERATE","TEMPERAT","TEM"}',
                   "TemplateHeap TemplateTypes",
                   "TemplateTypeClass * TemplateHeap::Alloc",
                   "int TemplateHeap::Free",
                   "int CdataCreateCalls",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("cdatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("cdata.cpp", "cdatastub.cpp"):
        command = list(CLANG) + ["-I" + str(root), "-c", unit,
                                 "-o", str(root / (unit + ".o"))]
        result = subprocess.run(command, cwd=root, capture_output=True,
                                text=True)
        if result.returncode != 0:
            fail("%s does not compile:\n%s" % (unit, result.stderr))
        (root / (unit + ".o")).unlink(missing_ok=True)


def probe(root: Path) -> None:
    with __import__("tempfile").TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + [
            "-I" + str(root), str(source),
            str(root / "cdata.cpp"), str(root / "cdatastub.cpp"),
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
    if not (root / "cdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    cpp = root / "cdata.cpp"
    text = cpp.read_text()
    cpp.write_text(increments(route(text)))

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_cdata: function.h routed at cdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
