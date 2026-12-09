#!/usr/bin/env python3
"""Normalise the ``sdata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/SDATA.CPP`` is the Tiberian Dawn smudge-type table. Measured:
203 own live lines, class set ``['HouseClass', 'MixFileClass', 'ObjectClass',
'ObjectTypeClass', 'SmudgeClass', 'SmudgeTypeClass']``. The unit includes
``function.h``, the umbrella that pulls in the whole object model, so the
extraction routes it at ``sdata.h`` and supplies the reached collaborators in
``sdatastub.h`` / ``sdatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened bases
  (``TYPE.H:232-270`` / ``:272-365``) with the shipped constructor bodies
  (``OBJECT.CPP:113-139`` over ``ABSTRACT.CPP:96-102``) in ``sdata.h``;
* ``SmudgeType`` / ``ArmorType`` / ``HousesType`` / ``TheaterType`` -- the
  shipped enumerations (``DEFINES.H:1386-1404``, ``:2044-2055``, ``:655-670``,
  ``:1987-1996``);
* ``TheaterDataType`` / ``Theaters`` / ``LastTheater`` -- the shipped theater
  suffixes ``Init`` builds its names from (``DEFINES.H:2006-2008``,
  ``CONST.CPP:282-287``, ``EXTERNS.H:403``);
* ``MixFileClass::Retrieve`` -- flattened to the deterministic name token
  (FNV-1a, forced odd) both halves compute;
* ``SmudgeClass`` / ``ObjectClass`` -- the transitory object the two creation
  routines construct, recorded in ``sdatastub.cpp``;
* ``CC_Draw_Shape`` / ``IsTheaterShape`` -- the draw recorder;
* ``Cell_Coord`` / ``_makepath`` / ``stricmp`` -- the shipped helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the fifteen shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the three classes, every table entry, a fresh construction,
   ``From_Name``, ``Occupy_List``, the fifteen ``Init`` image tokens, the one
   ``Draw_It`` draw and the two creation records.

Usage: prepare_sdata_td.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "sdata_td")

PROBE = r"""
#include "sdata.h"
#include <cstdio>

int main()
{
	std::printf("size %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(SmudgeTypeClass));
	std::printf("enum %d %d %d %d\n", (int)SMUDGE_NONE,
		(int)SMUDGE_CRATER1, (int)SMUDGE_BIB3, (int)SMUDGE_COUNT);
	std::printf("const %d %d %d %d %d %d %d\n", (int)MAP_CELL_W,
		(int)REFRESH_EOL, (int)TXT_CRATER, (int)TXT_SCORCH, (int)TXT_BIB,
		(int)WINDOW_TACTICAL, (int)SHAPE_WIN_REL);
	for (int i = 0; i < SMUDGE_COUNT; i++) {
		SmudgeTypeClass const & b = SmudgeTypeClass::As_Reference((SmudgeType)i);
		std::printf("ref %d type %d name %s full %d w %d h %d crater %d bib %d"
			" crush %d stealth %d select %d legal %d insignif %d immune %d"
			" flammable %d sentient %d armor %d strength %d\n",
			i, (int)b.Type, b.IniName, b.Name, b.Width, b.Height,
			(int)b.IsCrater, (int)b.IsBib, (int)b.IsCrushable,
			(int)b.IsStealthy, (int)b.IsSelectable, (int)b.IsLegalTarget,
			(int)b.IsInsignificant, (int)b.IsImmune, (int)b.IsFlammable,
			(int)b.IsSentient, (int)b.Armor, (int)b.MaxStrength);
	}
	SmudgeTypeClass fresh(SMUDGE_BIB1, "ABCDEFGHI", 7, 3, 2, true, false);
	std::printf("fresh type %d name %s full %d w %d h %d crater %d bib %d"
		" crush %d stealth %d select %d legal %d insignif %d immune %d"
		" flammable %d sentient %d armor %d strength %d\n",
		(int)fresh.Type, fresh.IniName, fresh.Name, fresh.Width, fresh.Height,
		(int)fresh.IsCrater, (int)fresh.IsBib, (int)fresh.IsCrushable,
		(int)fresh.IsStealthy, (int)fresh.IsSelectable, (int)fresh.IsLegalTarget,
		(int)fresh.IsInsignificant, (int)fresh.IsImmune, (int)fresh.IsFlammable,
		(int)fresh.IsSentient, (int)fresh.Armor, (int)fresh.MaxStrength);
	std::printf("fromname %d %d %d %d\n",
		(int)SmudgeTypeClass::From_Name("cr1"),
		(int)SmudgeTypeClass::From_Name("BIB3"),
		(int)SmudgeTypeClass::From_Name("ScOrCh6"),
		(int)SmudgeTypeClass::From_Name("nope"));
	short const * list = SmudgeTypeClass::As_Reference(SMUDGE_BIB1).Occupy_List(false);
	std::printf("occupy");
	for (int i = 0; i < 9; i++) std::printf(" %d", (int)list[i]);
	std::printf("\n");
	LastTheater = THEATER_NONE;
	SmudgeTypeClass::Init(THEATER_TEMPERATE);
	for (int i = 0; i < SMUDGE_COUNT; i++) {
		SmudgeTypeClass const & b = SmudgeTypeClass::As_Reference((SmudgeType)i);
		std::printf("token %d %u\n", i, (unsigned)(size_t)b.ImageData);
	}
	SmudgeTypeClass::As_Reference(SMUDGE_CRATER1).Draw_It(10, 20, 3);
	std::printf("draw %d %u %d %d %d %d %d\n", SdataDrawCalls,
		(unsigned)SdataDrawShape[0], SdataDrawNum[0], SdataDrawX[0],
		SdataDrawY[0], SdataDrawWindow[0], SdataDrawTheater[0]);
	ObjectClass * one = SmudgeTypeClass::As_Reference(SMUDGE_CRATER2).Create_One_Of(0);
	std::printf("one %d %d %u\n", one != 0, SdataCreateType[0], SdataCreateCoord[0]);
	bool placed = SmudgeTypeClass::As_Reference(SMUDGE_BIB2).Create_And_Place((CELL)0x0081, HOUSE_NONE);
	std::printf("place %d %d %d %u\n", placed, SdataCreateType[1], SdataCreateCalls, SdataCreateCoord[1]);
	SmudgeTypeClass::One_Time();
	return 0;
}
"""

EXPECTED = (
    # Native x86-64 layout of the shipped declarations (`TYPE.H:232-365`,
    # `:1952-2005`); the two one-bit fields pack into one 32-bit word.
    "size 16 40 64",
    # `DEFINES.H:1386-1404`: `SMUDGE_BIB3` is 14 and `SMUDGE_COUNT` 15.
    "enum -1 0 14 15",
    # `MAP_CELL_W` 64, `REFRESH_EOL` 32767, `TXT_CRATER` 70,
    # `TXT_SCORCH` 71, `TXT_BIB` 228, `WINDOW_TACTICAL` 2, `SHAPE_WIN_REL` 16.
    "const 64 32767 70 71 228 2 16",
    # `SDATA.CPP:47-180`, the fifteen entries in `Pointers` order. The
    # `ObjectTypeClass` argument list is
    # `(false, false, false, true, false, false, true, true, fullname, ininame,
    # ARMOR_NONE, 0)`.
    "ref 0 type 0 name CR1 full 70 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 1 type 1 name CR2 full 70 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 2 type 2 name CR3 full 70 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 3 type 3 name CR4 full 70 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 4 type 4 name CR5 full 70 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 5 type 5 name CR6 full 70 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 6 type 6 name SC1 full 71 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 7 type 7 name SC2 full 71 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 8 type 8 name SC3 full 71 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 9 type 9 name SC4 full 71 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 10 type 10 name SC5 full 71 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 11 type 11 name SC6 full 71 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 12 type 12 name BIB1 full 228 w 4 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 13 type 13 name BIB2 full 228 w 3 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    "ref 14 type 14 name BIB3 full 228 w 2 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    # The shipped constructor writes every argument; `IniName` truncates to
    # its shipped eight characters plus the forced NUL (`TYPE.H:232-270`).
    "fresh type 12 name ABCDEFGH full 7 w 3 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 0 armor 0 strength 0",
    # `stricmp` is case-insensitive; `SCORCH6` is not a table name (the
    # shipped INI name is `SC6`).
    "fromname 0 14 -1 -1",
    # `SDATA.CPP:272-283`: `x + y*MAP_CELL_W` over a 4 by 2 bib, then
    # `REFRESH_EOL`.
    "occupy 0 64 1 65 2 66 3 67 32767",
    # `SDATA.CPP:302-311`: `MixFileClass::Retrieve(<IniName><suffix>)` with
    # the `TEM` suffix (`CONST.CPP:286`).
    "token 0 3291161191",
    "token 1 2052077117",
    "token 2 1552126961",
    "token 3 3556310847",
    "token 4 3013460179",
    "token 5 3573799833",
    "token 6 2872597453",
    "token 7 3144105655",
    "token 8 55749763",
    "token 9 3009581037",
    "token 10 1258523881",
    "token 11 698081059",
    "token 12 1842655841",
    "token 13 664037795",
    "token 14 1625646807",
    # `SDATA.CPP:443-454`: one draw of the `CR1` token, shape 3, at 10,20,
    # in `WINDOW_TACTICAL`, with the theater flag raised.
    "draw 1 3291161191 3 10 20 2 1",
    # `SDATA.CPP:422-425`: `new SmudgeClass(Type, -1)`.
    "one 1 1 4294967295",
    # `SDATA.CPP:395-401`: cell `0x0081` becomes `0x02800180` through the
    # shipped `Cell_Coord` (`FUNCTION.H:757`).
    "place 1 13 2 41943424",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "SmudgeTypeClass", "IniName",
    "Name", "IsCrushable", "IsStealthy", "IsSelectable", "IsLegalTarget",
    "IsInsignificant", "IsImmune", "IsFlammable", "IsSentient", "Armor",
    "MaxStrength", "ImageData", "RadarIcon", "SmudgeType", "SMUDGE_NONE",
    "SMUDGE_CRATER1", "SMUDGE_BIB3", "SMUDGE_COUNT", "ArmorType",
    "ARMOR_NONE", "HousesType", "HOUSE_NONE", "TheaterType", "THEATER_NONE",
    "THEATER_TEMPERATE", "THEATER_COUNT", "TheaterDataType", "Theaters",
    "LastTheater", "MixFileClass", "Retrieve", "SmudgeClass", "ObjectClass",
    "CC_Draw_Shape", "IsTheaterShape", "Cell_Coord", "COORDINATE", "CELL",
    "_makepath", "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH", "stricmp",
    "WINDOW_TACTICAL", "SHAPE_WIN_REL", "REFRESH_EOL", "MAP_CELL_W",
)

FORBIDDEN = ("function.h", "TechnoClass", "FootClass", "BuildingClass",
             "TFixedIHeapClass", "CCINIClass", "RTTIType", "MixFileClass<")


def fail(message: str) -> None:
    raise SystemExit("prepare_sdata_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "sdata.cpp").read_text()
    header = (root / "sdata.h").read_text()
    stub = (root / "sdatastub.h").read_text()
    stub_cpp = (root / "sdatastub.cpp").read_text()

    if cpp.count('#include\t"sdata.h"') + cpp.count('#include "sdata.h"') != 1:
        fail("sdata.cpp does not include the routed sdata.h")
    if "function.h" in cpp or "type.h" in cpp:
        fail("sdata.cpp still includes the umbrella or type.h")
    if cpp.count("static SmudgeTypeClass const ") + cpp.count("volatile SmudgeTypeClass const ") != 15:
        fail("the shipped table is not fifteen static entries")
    if "SmudgeTypeClass const * const SmudgeTypeClass::Pointers[SMUDGE_COUNT]" not in cpp:
        fail("the shipped Pointers array is missing")
    if cpp.count("new SmudgeClass(Type, Cell_Coord(cell))") != 1:
        fail("Create_And_Place lost the shipped construction")
    if cpp.count("new SmudgeClass(Type, -1)") != 1:
        fail("Create_One_Of lost the shipped construction")
    if cpp.count("MixFileClass::Retrieve(fullname)") != 1:
        fail("Init lost the shipped mixfile branch")

    guard = "#ifndef SDATA_TD_H\n#define SDATA_TD_H\n\n#include \"sdatastub.h\"\n"
    if guard not in header:
        fail("sdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class SmudgeTypeClass : public ObjectTypeClass",
                   "static SmudgeTypeClass const & As_Reference(SmudgeType type)",
                   "static SmudgeTypeClass const * const Pointers[SMUDGE_COUNT]"):
        if needle not in header:
            fail("sdata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef SDATASTUB_TD_H",
                   "SMUDGE_NONE=-1",
                   "class MixFileClass",
                   "class SmudgeClass : public ObjectClass",
                   "void CC_Draw_Shape(",
                   "extern bool IsTheaterShape;",
                   "inline COORDINATE Cell_Coord(CELL cell)",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TheaterDataType const Theaters[THEATER_COUNT]",
                   "SmudgeClass::SmudgeClass(SmudgeType type, COORDINATE pos)",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("sdatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("sdata.cpp", "sdatastub.cpp"):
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
            str(root / "sdata.cpp"), str(root / "sdatastub.cpp"),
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
    if not (root / "sdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_sdata_td: function.h routed at sdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
