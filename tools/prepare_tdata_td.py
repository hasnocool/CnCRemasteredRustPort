#!/usr/bin/env python3
"""Normalise the ``tdata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/TDATA.CPP`` is the Tiberian Dawn terrain-type table. Measured:
784 own live lines, class set ``['Clump1Class', ..., 'HouseClass',
'MixFileClass', 'ObjectClass', 'ObjectTypeClass', 'Rock1Class', ...,
'TerrainClass', 'TerrainTypeClass', 'Tree1Class', ...]``. The unit includes
``function.h``, the umbrella that pulls in the whole object model, so the
extraction routes it at ``tdata.h`` and supplies the reached collaborators in
``tdatastub.h`` / ``tdatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened bases
  (``TYPE.H:232-270`` / ``:272-365``) with the shipped constructor bodies
  (``OBJECT.CPP:113-139`` over ``ABSTRACT.CPP:96-102``) in ``tdata.h``;
* ``TerrainType`` / ``ArmorType`` / ``HousesType`` / ``TheaterType`` -- the
  shipped enumerations (``DEFINES.H:1338-1375``, ``:2044-2055``, ``:655-670``,
  ``:1987-1996``) and the ``THEATERF_*`` masks (``:2000-2003``);
* ``TheaterDataType`` / ``Theaters`` / ``LastTheater`` -- the shipped theater
  suffixes ``Init`` builds its names from (``DEFINES.H:2006-2008``,
  ``CONST.CPP:282-287``, ``EXTERNS.H:403``);
* ``MixFileClass::Retrieve`` -- flattened to the deterministic name token
  (FNV-1a, forced odd) both halves compute;
* ``Get_Radar_Icon`` -- the radar-icon recorder (arguments recorded, NULL
  answered; the icon is imagery, not this unit's arithmetic);
* ``TerrainClass`` / ``ObjectClass`` -- the transitory object the two creation
  routines construct, recorded in ``tdatastub.cpp``;
* ``IsTheaterShape`` / ``XYP_COORD`` / ``_makepath`` / ``stricmp`` -- the
  shipped helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the thirty-two shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the three classes, every table entry, a fresh construction,
   ``From_Name``, both offset lists, the ``Init`` image tokens, the one radar
   request, the two creation records and ``Coord_Fixup``.

Usage: prepare_tdata_td.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "tdata_td")

PROBE = r"""
#include "tdata.h"
#include <cstdio>
int main(){
  std::printf("size %d %d %d\n",(int)sizeof(AbstractTypeClass),(int)sizeof(ObjectTypeClass),(int)sizeof(TerrainTypeClass));
  std::printf("enum %d %d %d %d\n",(int)TERRAIN_NONE,(int)TERRAIN_TREE1,(int)TERRAIN_ROCK7,(int)TERRAIN_COUNT);
  std::printf("const %d %d %d %d %d %d %d\n",(int)MAP_CELL_W,(int)REFRESH_EOL,(int)TXT_TREE,(int)TXT_ROCK,(int)TXT_BLOSSOM_TREE,(int)THEATERF_DESERT,(int)XYP_COORD(11,41));
  for(int i=0;i<TERRAIN_COUNT;i++){
    TerrainTypeClass const &b=TerrainTypeClass::As_Reference((TerrainType)i);
    std::printf("ref %d type %d name %s full %d str %d armor %d cbase %u theater %d spawn %d destroy %d transform %d crush %d stealth %d select %d legal %d insignif %d immune %d flammable %d sentient %d\n",
      i,(int)b.Type,b.IniName,(int)b.Name,(int)b.MaxStrength,(int)b.Armor,(unsigned)b.CenterBase,(int)b.Theater,(int)b.IsTiberiumSpawn,(int)b.IsDestroyable,(int)b.IsTransformable,(int)b.IsCrushable,(int)b.IsStealthy,(int)b.IsSelectable,(int)b.IsLegalTarget,(int)b.IsInsignificant,(int)b.IsImmune,(int)b.IsFlammable,(int)b.IsSentient);
  }
  TerrainTypeClass fresh(TERRAIN_TREE1,THEATERF_DESERT,XYP_COORD(3,4),true,true,true,true,true,true,true,true,true,"ABCDEFGHIJ",7,800,ARMOR_STEEL,0,0);
  std::printf("fresh type %d name %s full %d str %d armor %d cbase %u theater %d spawn %d destroy %d transform %d crush %d stealth %d select %d legal %d insignif %d immune %d flammable %d sentient %d\n",
    (int)fresh.Type,fresh.IniName,(int)fresh.Name,(int)fresh.MaxStrength,(int)fresh.Armor,(unsigned)fresh.CenterBase,(int)fresh.Theater,(int)fresh.IsTiberiumSpawn,(int)fresh.IsDestroyable,(int)fresh.IsTransformable,(int)fresh.IsCrushable,(int)fresh.IsStealthy,(int)fresh.IsSelectable,(int)fresh.IsLegalTarget,(int)fresh.IsInsignificant,(int)fresh.IsImmune,(int)fresh.IsFlammable,(int)fresh.IsSentient);
  std::printf("fromname %d %d %d %d\n",(int)TerrainTypeClass::From_Name("t01"),(int)TerrainTypeClass::From_Name("ROCK7"),(int)TerrainTypeClass::From_Name("nope"),(int)TerrainTypeClass::From_Name(0));
  for(int i=0;i<TERRAIN_COUNT;i++){
    TerrainTypeClass const &b=TerrainTypeClass::As_Reference((TerrainType)i);
    short const *o=b.Occupy_List(false); short const *v=b.Overlap_List();
    std::printf("lists %d occ",i); for(int k=0;k<8 && o[k]!=REFRESH_EOL;k++) std::printf(" %d",(int)o[k]); std::printf(" ovl"); for(int k=0;k<8 && v[k]!=REFRESH_EOL;k++) std::printf(" %d",(int)v[k]); std::printf("\n");
  }
  LastTheater=THEATER_NONE; TerrainTypeClass::Init(THEATER_TEMPERATE);
  for(int i=0;i<TERRAIN_COUNT;i++) std::printf("tok %d %u\n",i,(unsigned)(size_t)TerrainTypeClass::As_Reference((TerrainType)i).ImageData);
  std::printf("radar %d %u %d %d %d\n",TdataRadarCalls,(unsigned)TdataRadarShape[0],TdataRadarNum[0],TdataRadarFrames[0],TdataRadarZoom[0]);
  LastTheater=THEATER_TEMPERATE;
  TerrainTypeClass::Init(THEATER_TEMPERATE);
  std::printf("gated %d\n",TdataRadarCalls);
  ObjectClass *one=TerrainTypeClass::As_Reference(TERRAIN_TREE2).Create_One_Of(0);
  std::printf("one %d %d %d\n",one!=0,TdataCreateType[0],TdataCreateCell[0]);
  bool placed=TerrainTypeClass::As_Reference(TERRAIN_ROCK3).Create_And_Place((CELL)0x81,HOUSE_NONE);
  std::printf("place %d %d %d %d\n",placed,TdataCreateType[1],TdataCreateCalls,TdataCreateCell[1]);
  TerrainTypeClass::One_Time();
  std::printf("cbase %u %u\n",(unsigned)TerrainTypeClass::As_Reference(TERRAIN_TREE1).Coord_Fixup(0x12345678), (unsigned)TerrainTypeClass::As_Reference(TERRAIN_TREE1).Coord_Fixup(0xFF00FF00));
  return 0;
}
"""

EXPECTED = (
    'size 16 40 72',
    'enum -1 0 31 32',
    'const 64 32767 38 28 635 1 28639349',
    'ref 0 type 0 name T01 full 38 str 600 armor 1 cbase 28639349 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 1 type 1 name T02 full 38 str 600 armor 1 cbase 30736501 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 2 type 2 name T03 full 38 str 600 armor 1 cbase 31457408 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 3 type 3 name T04 full 38 str 600 armor 1 cbase 6291541 theater 1 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 4 type 4 name T05 full 38 str 600 armor 1 cbase 28639392 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 5 type 5 name T06 full 38 str 600 armor 1 cbase 25821354 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 6 type 6 name T07 full 38 str 600 armor 1 cbase 28639392 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 7 type 7 name T08 full 38 str 600 armor 1 cbase 15335573 theater 13 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 8 type 8 name T09 full 38 str 600 armor 1 cbase 15335541 theater 1 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 9 type 9 name T10 full 38 str 600 armor 1 cbase 30015754 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 10 type 10 name T11 full 38 str 600 armor 1 cbase 30736629 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 11 type 11 name T12 full 38 str 600 armor 1 cbase 25165973 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 12 type 12 name T13 full 38 str 600 armor 1 cbase 27918538 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 13 type 13 name T14 full 38 str 600 armor 1 cbase 27918538 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 14 type 14 name T15 full 38 str 600 armor 1 cbase 27918538 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 15 type 15 name T16 full 38 str 600 armor 1 cbase 25165962 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 16 type 16 name T17 full 38 str 600 armor 1 cbase 30736576 theater 12 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 17 type 17 name T18 full 38 str 600 armor 1 cbase 27918688 theater 1 spawn 0 destroy 1 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 flammable 1 sentient 1',
    'ref 18 type 18 name SPLIT2 full 635 str 600 armor 1 cbase 30736576 theater 12 spawn 1 destroy 0 transform 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 19 type 19 name SPLIT3 full 635 str 600 armor 1 cbase 30736576 theater 13 spawn 1 destroy 0 transform 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 20 type 20 name TC01 full 38 str 600 armor 1 cbase 28639530 theater 12 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 21 type 21 name TC02 full 38 str 600 armor 1 cbase 28639637 theater 12 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 22 type 22 name TC03 full 38 str 600 armor 1 cbase 24445280 theater 12 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 23 type 23 name TC04 full 38 str 600 armor 1 cbase 34210261 theater 12 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 24 type 24 name TC05 full 38 str 600 armor 1 cbase 40501770 theater 12 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 25 type 25 name ROCK1 full 28 str 1000 armor 3 cbase 28639584 theater 1 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 26 type 26 name ROCK2 full 28 str 1000 armor 3 cbase 16056576 theater 1 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 27 type 27 name ROCK3 full 28 str 1000 armor 3 cbase 27263189 theater 1 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 28 type 28 name ROCK4 full 28 str 1000 armor 3 cbase 13959296 theater 1 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 29 type 29 name ROCK5 full 28 str 1000 armor 3 cbase 13238453 theater 1 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 30 type 30 name ROCK6 full 28 str 1000 armor 3 cbase 27918634 theater 1 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'ref 31 type 31 name ROCK7 full 28 str 1000 armor 3 cbase 15336032 theater 1 spawn 0 destroy 0 transform 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 flammable 0 sentient 1',
    'fresh type 0 name ABCDEFGH full 7 str 800 armor 3 cbase 2752544 theater 1 spawn 1 destroy 1 transform 1 crush 1 stealth 1 select 1 legal 1 insignif 1 immune 1 flammable 1 sentient 1',
    'fromname 0 31 -1 -1',
    'lists 0 occ 64 ovl 0 65',
    'lists 1 occ 64 ovl 0 65',
    'lists 2 occ 64 ovl 0 65',
    'lists 3 occ 0 ovl',
    'lists 4 occ 64 ovl 0 65',
    'lists 5 occ 64 ovl 0 65',
    'lists 6 occ 64 ovl 0 65',
    'lists 7 occ 0 ovl 1',
    'lists 8 occ 0 ovl 1',
    'lists 9 occ 64 65 ovl 0 1',
    'lists 10 occ 64 65 ovl 0 1',
    'lists 11 occ 64 ovl 0 65',
    'lists 12 occ 64 ovl 0 1 65',
    'lists 13 occ 64 65 ovl 0 1',
    'lists 14 occ 64 65 ovl 0 1',
    'lists 15 occ 64 ovl 0 65',
    'lists 16 occ 64 ovl 0 65',
    'lists 17 occ 65 ovl 0 1 2 64 66',
    'lists 18 occ 64 ovl 0 1 65',
    'lists 19 occ 64 ovl 0 1 65',
    'lists 20 occ 64 65 ovl 0 1 66',
    'lists 21 occ 1 64 65 ovl 0 2 66',
    'lists 22 occ 0 1 64 65 ovl 2',
    'lists 23 occ 64 65 66 128 ovl 0 1 2 67 129 130',
    'lists 24 occ 2 64 65 66 129 130 ovl 0 1 67 128 131',
    'lists 25 occ 64 65 ovl 0 1 2 66',
    'lists 26 occ 0 1 ovl 2',
    'lists 27 occ 64 65 ovl 0 1 66',
    'lists 28 occ 0 ovl 1',
    'lists 29 occ 0 ovl 1',
    'lists 30 occ 64 65 66 ovl 0 1',
    'lists 31 occ 0 1 2 3 ovl 4',
    'tok 0 2999442923',
    'tok 1 1286697769',
    'tok 2 1733603637',
    'tok 3 0',
    'tok 4 1122661239',
    'tok 5 1100634741',
    'tok 6 1305620849',
    'tok 7 3058747335',
    'tok 8 0',
    'tok 9 4143090729',
    'tok 10 1982061357',
    'tok 11 3158025871',
    'tok 12 3582751075',
    'tok 13 1886757645',
    'tok 14 398340097',
    'tok 15 3323300547',
    'tok 16 2158162679',
    'tok 17 0',
    'tok 18 2932027719',
    'tok 19 1023528019',
    'tok 20 242798295',
    'tok 21 1927436525',
    'tok 22 459807329',
    'tok 23 3390093551',
    'tok 24 3814818755',
    'tok 25 0',
    'tok 26 0',
    'tok 27 0',
    'tok 28 0',
    'tok 29 0',
    'tok 30 0',
    'tok 31 0',
    'radar 22 2999442923 0 1 3',
    'gated 22',
    'one 1 1 -1',
    'place 1 27 2 129',
    'cbase 302011904 4278255360'
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "TerrainTypeClass", "IniName",
    "Name", "IsCrushable", "IsStealthy", "IsSelectable", "IsLegalTarget",
    "IsInsignificant", "IsImmune", "IsFlammable", "IsSentient", "Armor",
    "MaxStrength", "ImageData", "RadarIcon", "TerrainType", "TERRAIN_NONE",
    "TERRAIN_TREE1", "TERRAIN_ROCK7", "TERRAIN_COUNT", "ArmorType",
    "ARMOR_WOOD", "ARMOR_STEEL", "HousesType", "HOUSE_NONE", "TheaterType",
    "THEATER_NONE", "THEATER_DESERT", "THEATER_TEMPERATE", "THEATER_WINTER",
    "THEATER_COUNT", "THEATERF_DESERT", "THEATERF_TEMPERATE",
    "THEATERF_WINTER", "TheaterDataType", "Theaters", "LastTheater",
    "MixFileClass", "Retrieve", "Get_Radar_Icon", "TerrainClass",
    "ObjectClass", "IsTheaterShape", "COORDINATE", "CELL",
    "_makepath", "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH", "stricmp",
    "XYP_COORD", "REFRESH_EOL", "MAP_CELL_W",
)

FORBIDDEN = ("function.h", "TechnoClass", "FootClass", "BuildingClass",
             "TFixedIHeapClass", "CCINIClass", "RTTIType", "MixFileClass<")


def fail(message: str) -> None:
    raise SystemExit("prepare_tdata_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "tdata.cpp").read_text()
    header = (root / "tdata.h").read_text()
    stub = (root / "tdatastub.h").read_text()
    stub_cpp = (root / "tdatastub.cpp").read_text()

    if cpp.count('#include\t"tdata.h"') + cpp.count('#include "tdata.h"') != 1:
        fail("tdata.cpp does not include the routed tdata.h")
    if "function.h" in cpp or "terrain.h" in cpp or "type.h" in cpp:
        fail("tdata.cpp still includes the umbrella or a shipped header")
    if cpp.count("static TerrainTypeClass const ") != 32:
        fail("the shipped table is not thirty-two static entries")
    if "TerrainTypeClass const * const TerrainTypeClass::Pointers[TERRAIN_COUNT]" not in cpp:
        fail("the shipped Pointers array is missing")
    if cpp.count("new TerrainClass(Type, cell)") != 1:
        fail("Create_And_Place lost the shipped construction")
    if cpp.count("new TerrainClass(Type, -1)") != 1:
        fail("Create_One_Of lost the shipped construction")
    if cpp.count("MixFileClass::Retrieve(fullname)") != 1:
        fail("Init lost the shipped mixfile branch")
    if cpp.count("Get_Radar_Icon(terrain.Get_Image_Data(), 0, 1, 3)") != 1:
        fail("Init lost the shipped radar-icon request")

    guard = '#ifndef TDATA_TD_H\n#define TDATA_TD_H\n\n#include "tdatastub.h"\n'
    if guard not in header:
        fail("tdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TerrainTypeClass : public ObjectTypeClass",
                   "static TerrainTypeClass const & As_Reference(TerrainType type)",
                   "static TerrainTypeClass const * const Pointers[TERRAIN_COUNT]"):
        if needle not in header:
            fail("tdata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef TDATASTUB_TD_H",
                   "TERRAIN_NONE=-1",
                   "class MixFileClass",
                   "class TerrainClass : public ObjectClass",
                   "void const *Get_Radar_Icon(",
                   "extern bool IsTheaterShape;",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TheaterDataType const Theaters[THEATER_COUNT]",
                   "TerrainClass::TerrainClass(TerrainType type, CELL cell)",
                   "void const *Get_Radar_Icon(void const *shapefile",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("tdatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("tdata.cpp", "tdatastub.cpp"):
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
            str(root / "tdata.cpp"), str(root / "tdatastub.cpp"),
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
    if not (root / "tdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_tdata_td: function.h routed at tdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
