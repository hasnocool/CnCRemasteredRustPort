#!/usr/bin/env python3
"""Normalise the ``sdata`` extraction for cpp2rust and pin its closure.

``REDALERT/SDATA.CPP`` is the Red Alert smudge-type table. Measured: 234 own
live lines, class set ``['HouseClass', 'ObjectClass', 'ObjectTypeClass',
'SmudgeClass', 'SmudgeTypeClass']``. The unit includes ``function.h``, the
umbrella that pulls in the whole object model, so the extraction routes it at
``sdata.h`` and supplies the reached collaborators in ``sdatastub.h`` /
``sdatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened bases
  (``TYPE.H:44-107`` / ``:180-267``) with the shipped constructor bodies
  (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``) in ``sdata.h``;
* ``RTTIType`` / ``SmudgeType`` / ``ArmorType`` / ``HousesType`` /
  ``TheaterType`` -- the shipped enumerations (``DEFINES.H:421-456``,
  ``:2216-2236``, ``:2758-2767``, ``:655-680``, ``:2946-2954``);
* ``TheaterDataType`` / ``Theaters`` / ``LastTheater`` -- the shipped theater
  suffixes ``Init`` builds its names from (``DEFINES.H:2964-2969``,
  ``CONST.CPP:649-653``, ``EXTERNS.H:387``, ``:438``);
* ``TFixedIHeapClass<SmudgeTypeClass>`` -- the bounded heap ``Init_Heap``
  copies the fifteen records onto (``HEAP.H:171-193``);
* ``MFCD::Retrieve`` -- flattened to the deterministic name token (FNV-1a,
  forced odd) both halves compute;
* ``SmudgeClass`` / ``ObjectClass`` -- the transitory object the two creation
  routines construct, recorded in ``sdatastub.cpp``;
* ``CC_Draw_Shape`` / ``IsTheaterShape`` -- the draw recorder;
* ``Cell_Coord`` / ``_makepath`` / ``stricmp`` -- the shipped helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the fifteen shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the three classes, the heap fill, every table entry, a fresh
   construction, ``From_Name``, ``Occupy_List``, the fifteen ``Init`` image
   tokens, the one ``Draw_It`` draw and the two creation records.

Usage: prepare_sdata.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "sdata")

PROBE = r"""
#include "sdata.h"
#include <cstdio>

int main()
{
	std::printf("size %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(SmudgeTypeClass));
	std::printf("enum %d %d %d %d %d\n", (int)SMUDGE_NONE,
		(int)SMUDGE_CRATER1, (int)SMUDGE_BIB3, (int)SMUDGE_COUNT,
		(int)RTTI_SMUDGETYPE);
	std::printf("const %d %d %d %d %d %d %d\n", (int)MAP_CELL_W,
		(int)REFRESH_EOL, (int)TXT_CRATER, (int)TXT_SCORCH, (int)TXT_BIB,
		(int)WINDOW_TACTICAL, (int)SHAPE_WIN_REL);
	SmudgeTypeClass::Init_Heap();
	std::printf("heap %d %d %d\n", SmudgeTypes.Count(), SMUDGE_HEAP_CAPACITY,
		(int)sizeof(SmudgeTypeClass));
	for (int i = 0; i < SMUDGE_COUNT; i++) {
		SmudgeTypeClass const & b = SmudgeTypeClass::As_Reference((SmudgeType)i);
		std::printf("ref %d type %d name %s full %d w %d h %d crater %d bib %d"
			" crush %d stealth %d select %d legal %d insignif %d immune %d"
			" sentient %d footprint %d armor %d strength %d rtti %d id %d"
			" graphic %d\n",
			i, (int)b.Type, b.IniName, b.FullName, b.Width, b.Height,
			(int)b.IsCrater, (int)b.IsBib, (int)b.IsCrushable,
			(int)b.IsStealthy, (int)b.IsSelectable, (int)b.IsLegalTarget,
			(int)b.IsInsignificant, (int)b.IsImmune, (int)b.IsSentient,
			(int)b.IsFootprint, (int)b.Armor, (int)b.MaxStrength,
			(int)b.RTTI, b.ID, (int)(unsigned char)b.GraphicName[0]);
	}
	SmudgeTypeClass fresh(SMUDGE_BIB1, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", 7, 3, 2, true, false);
	std::printf("fresh type %d name %s full %d w %d h %d crater %d bib %d"
		" crush %d stealth %d select %d legal %d insignif %d immune %d"
		" sentient %d footprint %d armor %d strength %d rtti %d id %d\n",
		(int)fresh.Type, fresh.IniName, fresh.FullName, fresh.Width, fresh.Height,
		(int)fresh.IsCrater, (int)fresh.IsBib, (int)fresh.IsCrushable,
		(int)fresh.IsStealthy, (int)fresh.IsSelectable, (int)fresh.IsLegalTarget,
		(int)fresh.IsInsignificant, (int)fresh.IsImmune, (int)fresh.IsSentient,
		(int)fresh.IsFootprint, (int)fresh.Armor, (int)fresh.MaxStrength,
		(int)fresh.RTTI, fresh.ID);
	std::printf("fromname %d %d %d %d\n",
		(int)SmudgeTypeClass::From_Name("cr1"),
		(int)SmudgeTypeClass::From_Name("BIB3"),
		(int)SmudgeTypeClass::From_Name("ScOrCh6"),
		(int)SmudgeTypeClass::From_Name("sc6"));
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
    # Native x86-64 layout of the shipped declarations (`TYPE.H:44-107`,
    # `:180-267`, `:1995-2049`).
    "size 36 320 336",
    # `DEFINES.H:2216-2236`, `:421-456`: `SMUDGE_BIB3` is 14, `SMUDGE_COUNT`
    # 15 and `RTTI_SMUDGETYPE` 18.
    "enum -1 0 14 15 18",
    # `MAP_CELL_W` 128, `REFRESH_EOL` 32767, `TXT_CRATER` 49,
    # `TXT_SCORCH` 50, `TXT_BIB` 171, `WINDOW_TACTICAL` 2, `SHAPE_WIN_REL` 16.
    "const 128 32767 49 50 171 2 16",
    # `SDATA.CPP:278-300`: fifteen records copied onto the bounded heap.
    "heap 15 32 336",
    # `SDATA.CPP:47-180`, the fifteen entries in `Init_Heap` order. The
    # `ObjectTypeClass` argument list is
    # `(RTTI_SMUDGETYPE, int(smudge), false, true, false, false, true, true,
    # false, fullname, ininame)`.
    "ref 0 type 0 name CR1 full 49 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 0 graphic 0",
    "ref 1 type 1 name CR2 full 49 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 1 graphic 0",
    "ref 2 type 2 name CR3 full 49 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 2 graphic 0",
    "ref 3 type 3 name CR4 full 49 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 3 graphic 0",
    "ref 4 type 4 name CR5 full 49 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 4 graphic 0",
    "ref 5 type 5 name CR6 full 49 w 1 h 1 crater 1 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 5 graphic 0",
    "ref 6 type 6 name SC1 full 50 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 6 graphic 0",
    "ref 7 type 7 name SC2 full 50 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 7 graphic 0",
    "ref 8 type 8 name SC3 full 50 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 8 graphic 0",
    "ref 9 type 9 name SC4 full 50 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 9 graphic 0",
    "ref 10 type 10 name SC5 full 50 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 10 graphic 0",
    "ref 11 type 11 name SC6 full 50 w 1 h 1 crater 0 bib 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 11 graphic 0",
    "ref 12 type 12 name BIB1 full 171 w 4 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 12 graphic 0",
    "ref 13 type 13 name BIB2 full 171 w 3 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 13 graphic 0",
    "ref 14 type 14 name BIB3 full 171 w 2 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 14 graphic 0",
    # The shipped constructor writes every argument; `IniName` truncates to
    # its shipped 23 characters plus the forced NUL (`TYPE.H:44-107`).
    "fresh type 12 name ABCDEFGHIJKLMNOPQRSTUVW full 7 w 3 h 2 crater 0 bib 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 0 footprint 0 armor 0 strength 0 rtti 18 id 12",
    # `stricmp` is case-insensitive; `SCORCH6` is not a table name (the
    # shipped INI name is `SC6`, which is `SMUDGE_SCORCH6`).
    "fromname 0 14 -1 11",
    # `SDATA.CPP:349-363`: `x + y*MAP_CELL_W` over a 4 by 2 bib.
    "occupy 0 128 1 129 2 130 3 131 32767",
    # `SDATA.CPP:379-390`: `MFCD::Retrieve(<IniName><suffix>)` with the `TEM`
    # suffix (`CONST.CPP:650`).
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
    # `SDATA.CPP:521-532`: one draw of the `CR1` token, shape 3, at 10,20,
    # in `WINDOW_TACTICAL`, with the theater flag raised.
    "draw 1 3291161191 3 10 20 2 1",
    # `SDATA.CPP:500-503`: `new SmudgeClass(Type, -1)`.
    "one 1 1 4294967295",
    # `SDATA.CPP:473-486`: cell `0x0081` becomes `0x01800180` through the
    # shipped `Cell_Coord` (`INLINE.H:449-459`).
    "place 1 13 2 25166208",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "SmudgeTypeClass", "IniName",
    "FullName", "GraphicName", "IsCrushable", "IsStealthy", "IsSelectable",
    "IsLegalTarget", "IsInsignificant", "IsImmune", "IsSentient",
    "IsFootprint", "Armor", "MaxStrength", "ImageData", "DimensionData",
    "RadarIcon", "RTTIType", "RTTI_SMUDGETYPE", "SmudgeType", "SMUDGE_NONE",
    "SMUDGE_CRATER1", "SMUDGE_BIB3", "SMUDGE_COUNT", "ArmorType",
    "ARMOR_NONE", "HousesType", "HOUSE_NONE", "TheaterType", "THEATER_NONE",
    "THEATER_TEMPERATE", "THEATER_COUNT", "TheaterDataType", "Theaters",
    "LastTheater", "TFixedIHeapClass", "SmudgeTypes", "MFCD", "Retrieve",
    "SmudgeClass", "ObjectClass", "CC_Draw_Shape", "IsTheaterShape",
    "Cell_Coord", "COORDINATE", "CELL", "_makepath", "_MAX_FNAME",
    "_MAX_EXT", "_MAX_PATH", "stricmp", "WINDOW_TACTICAL", "SHAPE_WIN_REL",
    "REFRESH_EOL", "MAP_CELL_W",
)

FORBIDDEN = ("function.h", "TechnoClass", "FootClass", "BuildingClass",
             "CCINIClass", "MixFileClass<")


def fail(message: str) -> None:
    raise SystemExit("prepare_sdata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "sdata.cpp").read_text()
    header = (root / "sdata.h").read_text()
    stub = (root / "sdatastub.h").read_text()
    stub_cpp = (root / "sdatastub.cpp").read_text()

    if cpp.count('#include\t"sdata.h"') + cpp.count('#include "sdata.h"') != 1:
        fail("sdata.cpp does not include the routed sdata.h")
    if "function.h" in cpp or "type.h" in cpp:
        fail("sdata.cpp still includes the umbrella or type.h")
    if cpp.count("static SmudgeTypeClass const ") != 15:
        fail("the shipped table is not fifteen static entries")
    if cpp.count("new SmudgeTypeClass(") != 15:
        fail("Init_Heap is not the fifteen shipped copies")
    if cpp.count("new SmudgeClass(Type, Cell_Coord(cell))") != 1:
        fail("Create_And_Place lost the shipped construction")
    if cpp.count("new SmudgeClass(Type, -1)") != 1:
        fail("Create_One_Of lost the shipped construction")
    if cpp.count("MFCD::Retrieve(fullname)") != 1:
        fail("Init lost the shipped mixfile branch")
    if "return(*SmudgeTypes.Ptr(type));" not in cpp:
        fail("As_Reference lost the heap lookup")

    guard = "#ifndef SDATA_H\n#define SDATA_H\n\n#include \"sdatastub.h\"\n"
    if guard not in header:
        fail("sdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class SmudgeTypeClass : public ObjectTypeClass",
                   "static SmudgeTypeClass & As_Reference(SmudgeType type)",
                   "static void Init_Heap(void)"):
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

    for needle in ("#ifndef SDATASTUB_H",
                   "SMUDGE_NONE=-1",
                   "class MFCD",
                   "class SmudgeClass : public ObjectClass",
                   "class TFixedIHeapClass",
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
                   "TFixedIHeapClass SmudgeTypes;",
                   "SmudgeClass::SmudgeClass(SmudgeType type, COORDINATE pos",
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
    print("prepare_sdata: function.h routed at sdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
