#!/usr/bin/env python3
"""Normalise the ``cdata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/CDATA.CPP`` is 2489 own live lines: 217 static
``TemplateTypeClass`` entries (``Empty`` and ``Clear`` both spell
``TEMPLATE_CLEAR1``), the 216-entry ``Pointers`` array, the nine-argument
constructor, ``From_Name``, ``Occupy_List``, ``Init``, ``Create_And_Place``,
``Create_One_Of`` and the empty ``One_Time``. It includes ``function.h``, the
umbrella that pulls in the whole object model.

The closure is ``cdatastub.h``: the ``TemplateType`` / ``LandType`` /
``ArmorType`` / ``HousesType`` / ``TheaterType`` enumerations, the shipped
theater suffix table, the name-token ``MixFileClass::Retrieve``, the
deterministic icon control map, ``Mem_Copy``, ``_makepath`` and ``stricmp``.
``TemplateClass`` is the transitory map object the two creation routines
allocate; its shipped constructor is ``TEMPLATE.CPP``, not this unit, so the
stub records the arguments.

The pre-pass is idempotent: it routes ``function.h`` at ``cdata.h``, rewrites
the two enum increments clang rejects, asserts the shipped shape, compiles both
translation units to 0 errors and pins a probe over the enumerations, the class
layout, eleven table entries, ``From_Name``, the ``Init`` tokens, the occupy
list and the two creation records.

Usage: prepare_cdata_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "cdata_td")

PROBE = r"""
#include "cdata.h"
#include <cstdio>

int main()
{
	std::printf("enum %d %d %d %d %d\n", (int)TEMPLATE_COUNT,
		(int)TEMPLATE_NONE, (int)TEMPLATE_CLEAR1, (int)TEMPLATE_SHORE63,
		(int)TEMPLATE_WATER);
	std::printf("size %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(TemplateTypeClass));

	int idx[] = {0, 1, 2, 3, 10, 40, 100, 150, 200, 210, TEMPLATE_COUNT-1};
	for (unsigned i = 0; i < sizeof(idx)/sizeof(idx[0]); i++) {
		TemplateTypeClass const & t =
			TemplateTypeClass::As_Reference((TemplateType)idx[i]);
		std::printf("ref %d %d %s %d %d %d %d %d %d %d\n",
			idx[i], (int)t.Type, t.IniName, (int)t.Theater, (int)t.Land,
			t.FullName, (int)t.Width, (int)t.Height, (int)t.AltLand,
			(int)(t.AltIcons != 0));
	}

	std::printf("from %d %d %d %d\n",
		(int)TemplateTypeClass::From_Name("CLEAR1"),
		(int)TemplateTypeClass::From_Name("water"),
		(int)TemplateTypeClass::From_Name("D01"),
		(int)TemplateTypeClass::From_Name("nope"));

	TemplateTypeClass::Init(THEATER_TEMPERATE);
	for (unsigned i = 0; i < sizeof(idx)/sizeof(idx[0]); i++) {
		TemplateTypeClass const & t =
			TemplateTypeClass::As_Reference((TemplateType)idx[i]);
		std::printf("tok %d %u\n", idx[i], (unsigned)(size_t)t.ImageData);
	}

	TemplateTypeClass const & c =
		TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1);
	short const * occ = c.Occupy_List(false);
	std::printf("occ %d %d %d\n", (int)occ[0], (int)occ[1], (int)occ[2]);
	std::printf("create %d %d %d\n",
		(int)c.Create_And_Place(1234, HOUSE_GOOD),
		(int)(c.Create_One_Of(0) != 0), (int)CdataTdCreateCalls);
	std::printf("rec %d %d %d %d %d %d\n",
		CdataTdCreateType[0], CdataTdCreateCell[0],
		CdataTdCreateType[1], CdataTdCreateCell[1],
		CdataTdCreateType[2], CdataTdCreateCell[2]);
	return 0;
}
"""

EXPECTED = (
    # `DEFINES.H:1098-1328`: 216 templates, `TEMPLATE_NONE` 255.
    "enum 216 255 0 215 1",
    # Native x86-64 layout of `TYPE.H:232-365` / `:1457-1606`.
    "size 16 40 64",
    # `CDATA.CPP:81-2241`, the table in `Pointers` order.
    "ref 0 0 CLEAR1 15 0 0 1 1 0 0",
    "ref 1 1 W1 13 2 0 1 1 2 0",
    "ref 2 2 W2 12 2 0 2 2 2 0",
    "ref 3 3 SH1 12 2 0 3 3 6 1",
    "ref 10 10 SH13 12 2 0 3 3 6 1",
    "ref 40 40 S28 13 3 0 2 2 3 0",
    "ref 100 100 D08 13 0 0 3 2 0 0",
    "ref 150 150 RV15 1 2 0 4 3 3 0",
    "ref 200 200 SH48 1 2 0 3 3 0 0",
    "ref 210 210 SH58 1 2 0 2 3 0 0",
    "ref 215 215 SH63 1 2 0 4 1 0 0",
    # `From_Name`: the shipped `stricmp` is case-insensitive.
    "from 0 255 93 255",
    # `Init(THEATER_TEMPERATE)`: the FNV-1a token of `<IniName>.TEM`; entries
    # that do not list the temperate theater keep their null `ImageData`.
    "tok 0 2021006097",
    "tok 1 3163779917",
    "tok 2 469234607",
    "tok 3 1539007941",
    "tok 10 2949203617",
    "tok 40 3447072475",
    "tok 100 1179620695",
    "tok 150 0",
    "tok 200 0",
    "tok 210 0",
    "tok 215 0",
    # The stub's all-clear control map makes the 1x1 entry occupy cell 0.
    "occ 0 32767 0",
    "create 1 1 2",
    "rec 0 1234 0 -1 0 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "TemplateType", "TEMPLATE_CLEAR1", "TEMPLATE_WATER", "TEMPLATE_SHORE63",
    "TEMPLATE_COUNT", "TEMPLATE_NONE", "TEMPLATE_FIRST",
    "LandType", "LAND_CLEAR", "LAND_ROAD", "LAND_WATER", "LAND_ROCK",
    "LAND_WALL", "LAND_TIBERIUM", "LAND_BEACH", "LAND_COUNT",
    "ArmorType", "ARMOR_NONE", "ARMOR_CONCRETE", "ARMOR_COUNT",
    "HousesType", "HOUSE_NONE", "HOUSE_GOOD", "HOUSE_NEUTRAL",
    "TheaterType", "THEATER_NONE", "THEATER_DESERT", "THEATER_JUNGLE",
    "THEATER_TEMPERATE", "THEATER_WINTER", "THEATER_COUNT",
    "TheaterDataType", "Theaters", "LastTheater",
    "MixFileClass", "Retrieve", "Get_Icon_Set_Map", "Mem_Copy", "_makepath",
    "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH", "stricmp",
    "AbstractTypeClass", "ObjectTypeClass", "TemplateTypeClass",
    "IniName", "Name", "ImageData", "IsCrushable", "IsStealthy",
    "IsSelectable", "IsLegalTarget", "IsInsignificant", "IsImmune",
    "IsFlammable", "IsSentient", "Armor", "MaxStrength", "RadarIcon",
    "Type", "Theater", "Land", "FullName", "Width", "Height", "AltLand",
    "AltIcons", "As_Reference", "From_Name", "Occupy_List", "Init",
    "One_Time", "Create_And_Place", "Create_One_Of", "Pointers",
    "ObjectClass", "TemplateClass", "HouseClass",
    "MAP_CELL_W", "REFRESH_EOL", "ICON_PIXEL_W", "ICON_PIXEL_H",
)

FORBIDDEN = ("function.h", "TechnoTypeClass", "BuildingTypeClass",
             "HouseTypeClass", "RTTIType", "WeaponTypeClass",
             "WindowNumberType", "CC_Draw_Shape", "MFCD", "IconsetClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_cdata_td: " + message)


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
    if cpp.count("static TemplateTypeClass const") != 217:
        fail("the shipped table is not 217 static entries")
    if ("TemplateTypeClass const * const TemplateTypeClass::Pointers"
            "[TEMPLATE_COUNT]") not in cpp:
        fail("the shipped Pointers array is missing")
    for member in ("TemplateTypeClass::TemplateTypeClass",
                   "TemplateTypeClass::From_Name",
                   "TemplateTypeClass::Occupy_List",
                   "TemplateTypeClass::Init",
                   "TemplateTypeClass::Create_And_Place",
                   "TemplateTypeClass::Create_One_Of",
                   "TemplateTypeClass::One_Time"):
        if member not in cpp:
            fail("the unit lost %s" % member)
    if cpp.count("for (TemplateType index = TEMPLATE_FIRST; index < "
                 "TEMPLATE_COUNT; index = (TemplateType)(index + 1)) {") != 2:
        fail("the two shipped enum loops are not rewritten")

    guard = "#ifndef CDATA_TD_H\n#define CDATA_TD_H\n\n#include \"cdatastub.h\"\n"
    if guard not in header:
        fail("cdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TemplateTypeClass : public ObjectTypeClass",
                   "static TemplateTypeClass const &  As_Reference(TemplateType type)",
                   "static TemplateTypeClass const * const Pointers[TEMPLATE_COUNT]"):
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

    for needle in ("#ifndef CDataTDSTUB_H",
                   "TEMPLATE_CLEAR1",
                   "TEMPLATE_COUNT",
                   "TEMPLATE_NONE=255",
                   "class MixFileClass",
                   "Get_Icon_Set_Map",
                   "void Mem_Copy(",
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
                   "TheaterType LastTheater",
                   "unsigned char const CDATA_TD_MAP",
                   "int CdataTdCreateCalls",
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
    print("prepare_cdata_td: function.h routed at cdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
