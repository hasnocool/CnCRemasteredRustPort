#!/usr/bin/env python3
"""Normalise the ``tdata`` extraction for cpp2rust and pin its closure.

``REDALERT/TDATA.CPP`` is the Red Alert terrain-type table. Measured: 550 own
live lines, class set ``['Clump1Class', ..., 'HouseClass', 'ObjectClass',
'ObjectTypeClass', 'TerrainClass', 'TerrainTypeClass', 'Tree1Class', ...]``.
The unit includes ``function.h``, the umbrella that pulls in the whole object
model, so the extraction routes it at ``tdata.h`` and supplies the reached
collaborators in ``tdatastub.h`` / ``tdatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened bases
  (``TYPE.H:44-107`` / ``:180-267``) with the shipped constructor bodies
  (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``) in ``tdata.h``;
* ``RTTIType`` / ``ArmorType`` / ``TerrainType`` / ``HousesType`` /
  ``TheaterType`` -- the shipped enumerations (``DEFINES.H:421-456``,
  ``:2758-2767``, ``:2163-2206``, ``:1171-1195``, ``:2946-2954``) and the
  ``THEATERF_*`` masks (``:2960-2962``);
* ``TheaterDataType`` / ``Theaters`` / ``LastTheater`` -- the shipped theater
  suffixes ``Init`` builds its names from (``DEFINES.H:2964-2968``,
  ``CONST.CPP:649-653``, ``EXTERNS.H:403``);
* ``MFCD::Retrieve`` -- flattened to the deterministic name token (FNV-1a,
  forced odd) both halves compute;
* ``Get_Radar_Icon`` -- the radar-icon recorder (arguments recorded, NULL
  answered; the icon is imagery, not this unit's arithmetic);
* ``TFixedIHeapClass<TerrainTypeClass>`` / ``TerrainTypes`` -- the bounded
  heap ``Init_Heap`` copy-constructs the thirty-five static records onto;
* ``TerrainClass`` / ``ObjectClass`` -- the transitory object the two creation
  routines construct, recorded in ``tdatastub.cpp``;
* ``IsTheaterShape`` / ``XYP_COORD`` / ``Pixel_To_Lepton`` / ``XY_Coord`` /
  ``Coord_Whole`` / ``_makepath`` / ``stricmp`` -- the shipped helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the thirty-five shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the three classes, the heap, every table entry, a fresh
   construction, ``From_Name``, both offset lists, the ``Init`` image tokens,
   the one radar request, the two creation records, ``Coord_Fixup`` and the
   heap's ``operator new``/``delete`` round trip.

Usage: prepare_tdata.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "tdata")

PROBE = r"""
#include "tdata.h"
#include <cstdio>
int main(){
  std::printf("size %d %d %d\n",(int)sizeof(AbstractTypeClass),(int)sizeof(ObjectTypeClass),(int)sizeof(TerrainTypeClass));
  std::printf("enum %d %d %d %d %d\n",(int)TERRAIN_NONE,(int)TERRAIN_TREE1,(int)TERRAIN_MINE,(int)TERRAIN_ICE01,(int)TERRAIN_COUNT);
  std::printf("const %d %d %d %d %d %d %d %d\n",(int)MAP_CELL_W,(int)REFRESH_EOL,(int)TXT_TREE,(int)TXT_ROCK,(int)TXT_CRATES,(int)TXT_ICE,(int)TXT_ORE_MINE,(int)XYP_COORD(12,24));
  TerrainTypeClass::Init_Heap();
  std::printf("heap %d %d\n",TerrainTypes.Count(),TerrainTypes.Ptr(0)!=0);
  for(int i=0;i<TERRAIN_COUNT;i++){
    TerrainTypeClass &b=TerrainTypeClass::As_Reference((TerrainType)i);
    std::printf("ref %d type %d name %s full %d rtti %d id %d gfx %d str %d armor %d cbase %u theater %d water %d crush %d stealth %d select %d legal %d insignif %d immune %d sentient %d footprint %d\n",
      i,(int)b.Type,b.IniName,(int)b.FullName,(int)b.RTTI,(int)b.ID,b.GraphicName[0],(int)b.MaxStrength,(int)b.Armor,(unsigned)b.CenterBase,(int)b.Theater,(int)b.IsWaterBased,(int)b.IsCrushable,(int)b.IsStealthy,(int)b.IsSelectable,(int)b.IsLegalTarget,(int)b.IsInsignificant,(int)b.IsImmune,(int)b.IsSentient,(int)b.IsFootprint);
  }
  TerrainTypeClass fresh(TERRAIN_TREE1,THEATERF_INTERIOR,XYP_COORD(3,4),true,true,"ABCDEFGHIJKLMNOPQRSTUVWXYZ",7,0,0);
  std::printf("fresh type %d name %s full %d rtti %d id %d str %d armor %d cbase %u theater %d water %d crush %d stealth %d select %d legal %d insignif %d immune %d sentient %d footprint %d\n",
    (int)fresh.Type,fresh.IniName,(int)fresh.FullName,(int)fresh.RTTI,(int)fresh.ID,(int)fresh.MaxStrength,(int)fresh.Armor,(unsigned)fresh.CenterBase,(int)fresh.Theater,(int)fresh.IsWaterBased,(int)fresh.IsCrushable,(int)fresh.IsStealthy,(int)fresh.IsSelectable,(int)fresh.IsLegalTarget,(int)fresh.IsInsignificant,(int)fresh.IsImmune,(int)fresh.IsSentient,(int)fresh.IsFootprint);
  std::printf("fromname %d %d %d %d\n",(int)TerrainTypeClass::From_Name("t01"),(int)TerrainTypeClass::From_Name("MINE"),(int)TerrainTypeClass::From_Name("nope"),(int)TerrainTypeClass::From_Name(0));
  for(int i=0;i<TERRAIN_COUNT;i++){
    TerrainTypeClass &b=TerrainTypeClass::As_Reference((TerrainType)i);
    short const *o=b.Occupy_List(false); short const *v=b.Overlap_List();
    std::printf("lists %d occ",i); for(int k=0;k<10 && o[k]!=REFRESH_EOL;k++) std::printf(" %d",(int)o[k]); std::printf(" ovl"); for(int k=0;k<10 && v[k]!=REFRESH_EOL;k++) std::printf(" %d",(int)v[k]); std::printf("\n");
  }
  LastTheater=THEATER_NONE; TerrainTypeClass::Init(THEATER_TEMPERATE);
  for(int i=0;i<TERRAIN_COUNT;i++) std::printf("tok %d %u\n",i,(unsigned)(size_t)TerrainTypeClass::As_Reference((TerrainType)i).ImageData);
  std::printf("radar %d %u %d %d %d\n",TdataRadarCalls,(unsigned)TdataRadarShape[0],TdataRadarNum[0],TdataRadarFrames[0],TdataRadarZoom[0]);
  LastTheater=THEATER_TEMPERATE; TerrainTypeClass::Init(THEATER_TEMPERATE);
  std::printf("gated %d\n",TdataRadarCalls);
  ObjectClass *one=TerrainTypeClass::As_Reference(TERRAIN_TREE2).Create_One_Of(0);
  std::printf("one %d %d %d\n",one!=0,TdataCreateType[0],TdataCreateCell[0]);
  bool placed=TerrainTypeClass::As_Reference(TERRAIN_MINE).Create_And_Place((CELL)0x81,HOUSE_NONE);
  std::printf("place %d %d %d %d\n",placed,TdataCreateType[1],TdataCreateCalls,TdataCreateCell[1]);
  std::printf("coord %u %u\n",(unsigned)TerrainTypeClass::As_Reference(TERRAIN_TREE1).Coord_Fixup(0x12345678),(unsigned)TerrainTypeClass::As_Reference(TERRAIN_TREE1).Coord_Fixup(0xFF00FF00));
  int before=TerrainTypes.Count();
  TerrainTypeClass *p = new TerrainTypeClass(TerrainTypeClass::As_Reference(TERRAIN_TREE1));
  int during=TerrainTypes.Count();
  delete p;
  std::printf("heapop %d %d %d\n",before,during,TerrainTypes.Count());
  TerrainTypeClass::One_Time();
  return 0;
}
"""

EXPECTED = (
    'size 36 320 352',
    'enum -1 0 34 20 35',
    'const 128 32767 24 20 220 480 505 16777344',
    'heap 35 1',
    'ref 0 type 0 name T01 full 24 rtti 25 id 0 gfx 0 str 800 armor 1 cbase 28639349 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 1 type 1 name T02 full 24 rtti 25 id 1 gfx 0 str 800 armor 1 cbase 30736501 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 2 type 2 name T03 full 24 rtti 25 id 2 gfx 0 str 800 armor 1 cbase 31457408 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 3 type 3 name T05 full 24 rtti 25 id 3 gfx 0 str 800 armor 1 cbase 28639392 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 4 type 4 name T06 full 24 rtti 25 id 4 gfx 0 str 800 armor 1 cbase 25886891 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 5 type 5 name T07 full 24 rtti 25 id 5 gfx 0 str 800 armor 1 cbase 28639392 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 6 type 6 name T08 full 24 rtti 25 id 6 gfx 0 str 800 armor 1 cbase 15401109 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 7 type 7 name T10 full 24 rtti 25 id 7 gfx 0 str 800 armor 1 cbase 30081291 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 8 type 8 name T11 full 24 rtti 25 id 8 gfx 0 str 800 armor 1 cbase 30736629 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 9 type 9 name T12 full 24 rtti 25 id 9 gfx 0 str 800 armor 1 cbase 25165973 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 10 type 10 name T13 full 24 rtti 25 id 10 gfx 0 str 800 armor 1 cbase 27984075 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 11 type 11 name T14 full 24 rtti 25 id 11 gfx 0 str 800 armor 1 cbase 27984075 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 12 type 12 name T15 full 24 rtti 25 id 12 gfx 0 str 800 armor 1 cbase 27984075 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 13 type 13 name T16 full 24 rtti 25 id 13 gfx 0 str 800 armor 1 cbase 25165963 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 14 type 14 name T17 full 24 rtti 25 id 14 gfx 0 str 800 armor 1 cbase 30736576 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 0 sentient 1 footprint 1',
    'ref 15 type 15 name TC01 full 24 rtti 25 id 15 gfx 0 str 800 armor 1 cbase 28639531 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 16 type 16 name TC02 full 24 rtti 25 id 16 gfx 0 str 800 armor 1 cbase 28639637 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 17 type 17 name TC03 full 24 rtti 25 id 17 gfx 0 str 800 armor 1 cbase 24445280 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 18 type 18 name TC04 full 24 rtti 25 id 18 gfx 0 str 800 armor 1 cbase 34275797 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 19 type 19 name TC05 full 24 rtti 25 id 19 gfx 0 str 800 armor 1 cbase 40567307 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 20 type 20 name ICE01 full 480 rtti 25 id 20 gfx 0 str 800 armor 1 cbase 16777472 theater 2 water 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 21 type 21 name ICE02 full 480 rtti 25 id 21 gfx 0 str 800 armor 1 cbase 16777344 theater 2 water 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 22 type 22 name ICE03 full 480 rtti 25 id 22 gfx 0 str 800 armor 1 cbase 8388864 theater 2 water 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 23 type 23 name ICE04 full 480 rtti 25 id 23 gfx 0 str 800 armor 1 cbase 8388736 theater 2 water 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 24 type 24 name ICE05 full 480 rtti 25 id 24 gfx 0 str 800 armor 1 cbase 8388736 theater 2 water 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 25 type 25 name BOXES01 full 220 rtti 25 id 25 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 26 type 26 name BOXES02 full 220 rtti 25 id 26 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 27 type 27 name BOXES03 full 220 rtti 25 id 27 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 28 type 28 name BOXES04 full 220 rtti 25 id 28 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 29 type 29 name BOXES05 full 220 rtti 25 id 29 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 30 type 30 name BOXES06 full 220 rtti 25 id 30 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 31 type 31 name BOXES07 full 220 rtti 25 id 31 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 32 type 32 name BOXES08 full 220 rtti 25 id 32 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 33 type 33 name BOXES09 full 220 rtti 25 id 33 gfx 0 str 800 armor 1 cbase 16777344 theater 4 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'ref 34 type 34 name MINE full 505 rtti 25 id 34 gfx 0 str 800 armor 1 cbase 16777344 theater 3 water 0 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'fresh type 0 name ABCDEFGHIJKLMNOPQRSTUVW full 7 rtti 25 id 0 str 800 armor 1 cbase 2818080 theater 4 water 1 crush 0 stealth 1 select 0 legal 0 insignif 1 immune 1 sentient 1 footprint 1',
    'fromname 0 34 -1 -1',
    'lists 0 occ 128 ovl 0 129',
    'lists 1 occ 128 ovl 0 129',
    'lists 2 occ 128 ovl 0 129',
    'lists 3 occ 128 ovl 0 129',
    'lists 4 occ 128 ovl 0 129',
    'lists 5 occ 128 ovl 0 129',
    'lists 6 occ 0 ovl 1',
    'lists 7 occ 128 129 ovl 0 1',
    'lists 8 occ 128 129 ovl 0 1',
    'lists 9 occ 128 ovl 0 129',
    'lists 10 occ 128 ovl 0 1 129',
    'lists 11 occ 128 129 ovl 0 1',
    'lists 12 occ 128 129 ovl 0 1',
    'lists 13 occ 128 ovl 0 129',
    'lists 14 occ 128 ovl 0 129',
    'lists 15 occ 128 129 ovl 0 1 130',
    'lists 16 occ 1 128 129 ovl 0 2 130',
    'lists 17 occ 0 1 128 129 ovl 2',
    'lists 18 occ 128 129 130 256 ovl 0 1 2 131 257 258',
    'lists 19 occ 2 128 129 130 257 258 ovl 0 1 131 256 259',
    'lists 20 occ 0 1 128 129 ovl',
    'lists 21 occ 0 128 ovl',
    'lists 22 occ 0 1 ovl',
    'lists 23 occ 0 ovl',
    'lists 24 occ 0 ovl',
    'lists 25 occ 0 ovl',
    'lists 26 occ 0 ovl',
    'lists 27 occ 0 ovl',
    'lists 28 occ 0 ovl',
    'lists 29 occ 0 ovl',
    'lists 30 occ 0 ovl',
    'lists 31 occ 0 ovl',
    'lists 32 occ 0 ovl',
    'lists 33 occ 0 ovl',
    'lists 34 occ 0 ovl',
    'tok 0 2999442923',
    'tok 1 1286697769',
    'tok 2 1733603637',
    'tok 3 1122661239',
    'tok 4 1100634741',
    'tok 5 1305620849',
    'tok 6 3058747335',
    'tok 7 4143090729',
    'tok 8 1982061357',
    'tok 9 3158025871',
    'tok 10 3582751075',
    'tok 11 1886757645',
    'tok 12 398340097',
    'tok 13 3323300547',
    'tok 14 2158162679',
    'tok 15 242798295',
    'tok 16 1927436525',
    'tok 17 459807329',
    'tok 18 3390093551',
    'tok 19 3814818755',
    'tok 20 0',
    'tok 21 0',
    'tok 22 0',
    'tok 23 0',
    'tok 24 0',
    'tok 25 0',
    'tok 26 0',
    'tok 27 0',
    'tok 28 0',
    'tok 29 0',
    'tok 30 0',
    'tok 31 0',
    'tok 32 0',
    'tok 33 0',
    'tok 34 157858781',
    'radar 21 2999442923 0 1 3',
    'gated 21',
    'one 1 1 -1',
    'place 1 34 2 129',
    'coord 302011904 4278255360',
    'heapop 35 36 35'
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "TerrainTypeClass", "RTTI",
    "IniName", "FullName", "GraphicName", "IsCrushable", "IsStealthy",
    "IsSelectable", "IsLegalTarget", "IsInsignificant", "IsImmune",
    "IsSentient", "IsFootprint", "Armor", "MaxStrength", "ImageData",
    "DimensionData", "RadarIcon", "TerrainType", "TERRAIN_NONE",
    "TERRAIN_TREE1", "TERRAIN_MINE", "TERRAIN_COUNT", "ArmorType",
    "ARMOR_WOOD", "ARMOR_STEEL", "HousesType", "HOUSE_NONE", "TheaterType",
    "THEATER_NONE", "THEATER_TEMPERATE", "THEATER_SNOW", "THEATER_INTERIOR",
    "THEATER_COUNT", "THEATERF_TEMPERATE", "THEATERF_SNOW",
    "THEATERF_INTERIOR", "RTTIType", "RTTI_TERRAINTYPE", "TheaterDataType",
    "Theaters", "LastTheater", "MFCD", "Retrieve", "Get_Radar_Icon",
    "TFixedIHeapClass", "TerrainTypes", "TerrainClass", "ObjectClass",
    "IsTheaterShape", "COORDINATE", "CELL", "XYP_COORD", "Pixel_To_Lepton",
    "XY_Coord", "Coord_Whole", "_makepath", "_MAX_FNAME", "_MAX_EXT",
    "_MAX_PATH", "stricmp", "REFRESH_EOL", "MAP_CELL_W",
)

FORBIDDEN = ("function.h", "TechnoClass", "FootClass", "BuildingClass",
             "CCINIClass", "MixFileClass<")


def fail(message: str) -> None:
    raise SystemExit("prepare_tdata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "tdata.cpp").read_text()
    header = (root / "tdata.h").read_text()
    stub = (root / "tdatastub.h").read_text()
    stub_cpp = (root / "tdatastub.cpp").read_text()

    if cpp.count('#include\t"tdata.h"') + cpp.count('#include "tdata.h"') != 1:
        fail("tdata.cpp does not include the routed tdata.h")
    if "function.h" in cpp or "terrain.h" in cpp or "type.h" in cpp:
        fail("tdata.cpp still includes the umbrella or a shipped header")
    if cpp.count("static TerrainTypeClass const ") != 35:
        fail("the shipped table is not thirty-five static entries")
    if cpp.count("new TerrainTypeClass(Tree1Class)") != 1:
        fail("Init_Heap lost the shipped copy construction")
    if cpp.count("new TerrainClass(Type, cell)") != 1:
        fail("Create_And_Place lost the shipped construction")
    if cpp.count("new TerrainClass(Type, -1)") != 1:
        fail("Create_One_Of lost the shipped construction")
    if cpp.count("MFCD::Retrieve(fullname)") != 1:
        fail("Init lost the shipped mixfile branch")
    if cpp.count("Get_Radar_Icon(terrain.Get_Image_Data(), 0, 1, 3)") != 1:
        fail("Init lost the shipped radar-icon request")
    if cpp.count("return(*TerrainTypes.Ptr(type))") != 1:
        fail("As_Reference lost the shipped heap lookup")

    guard = '#ifndef TDATA_H\n#define TDATA_H\n\n#include "tdatastub.h"\n'
    if guard not in header:
        fail("tdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TerrainTypeClass : public ObjectTypeClass",
                   "static TerrainTypeClass & As_Reference(TerrainType type)",
                   "TerrainTypeClass * TFixedIHeapClass::Alloc(void)"):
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

    for needle in ("#ifndef TDATASTUB_H",
                   "TERRAIN_NONE=-1",
                   "class MFCD",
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
                   "void const *Get_Radar_Icon(void const * shapefile",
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
    print("prepare_tdata: function.h routed at tdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
