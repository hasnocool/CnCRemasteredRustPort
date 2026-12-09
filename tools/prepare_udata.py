#!/usr/bin/env python3
"""Normalise the ``udata`` extraction for cpp2rust and pin its closure.

``REDALERT/UDATA.CPP`` is the Red Alert unit-type table. Measured: 645 own
live lines (885 with the umbrella on), class set ``['CCFileClass',
'CCINIClass', 'HouseClass', 'ObjectClass', 'TechnoTypeClass', 'UnitClass',
'UnitTypeClass']``. The unit includes ``function.h``, the umbrella that pulls
in the whole object model, so the extraction routes it at ``udata.h`` and
supplies the reached collaborators in ``udatastub.h`` / ``udatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` / ``TechnoTypeClass`` -- the
  flattened bases (``TYPE.H:44-107`` / ``:180-267`` / ``:318-620``) with the
  shipped constructor bodies (``ABSTRACT.CPP:131-138``, ``OBJECT.CPP:2173-2204``,
  ``TECHNO.CPP:6332-6400``) in ``udata.h``;
* ``RTTIType`` / ``ArmorType`` / ``RemapType`` / ``MZoneType`` / ``SpeedType``
  / ``MissionType`` / ``DirType`` / ``AnimType`` / ``MPHType`` / ``UnitType``
  / ``HousesType`` / ``TheaterType`` -- the shipped enumerations;
* ``TFixedIHeapClass<UnitTypeClass>`` / ``UnitTypes`` -- the bounded heap
  ``Init_Heap`` copy-constructs the fourteen shipped records onto;
* ``CCINIClass`` -- the flat section/entry/value table and the shipped
  ``Get_Bool`` body (``INI.CPP:1075-1097``);
* ``TechnoTypeClass::Read_INI`` -- the recorder for ``TECHNO.CPP``'s body;
* ``UnitClass`` / ``ObjectClass`` -- the transitory object the two creation
  routines construct, recorded in ``udatastub.cpp``;
* ``HouseClass`` / ``HouseTypeClass`` -- the ``Class->House`` chain
  ``Create_One_Of`` follows;
* ``MFCD::Retrieve`` / ``Get_Build_Frame_Width`` / ``Get_Build_Frame_Height``
  -- the asset queries, reduced deterministically;
* ``Cell_Coord`` / ``Random_Pick`` / ``Dir_To_32`` / ``Facing32`` /
  ``_makepath`` / ``sprintf`` / ``stricmp`` / ``max`` / ``min`` -- the shipped
  helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the fourteen shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations, the
   four ``sizeof``s, the heap, every table entry, a fresh construction,
   ``From_Name``, the ``One_Time`` tokens and ``MaxSize``, the four shape
   pointers, ``Dimensions``, ``Max_Pips``, ``Turret_Adjust``, the two creation
   records, both ``Read_INI`` branches and the heap round trip.

Usage: prepare_udata.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "udata")

PROBE = r"""
#include "udata.h"
#include <cstdio>
static void snap(const char*tag,int i,UnitTypeClass const&b){
  std::printf("%s %d",tag,i);
  std::printf(" %d %d %d",(int)b.RTTI,(int)b.ID,(int)b.FullName);
  std::printf(" %d %d %d %d %d %d %d %d",(int)b.IsCrushable,(int)b.IsStealthy,(int)b.IsSelectable,(int)b.IsLegalTarget,(int)b.IsInsignificant,(int)b.IsImmune,(int)b.IsSentient,(int)b.IsFootprint);
  std::printf(" %d %d %u %u %u",(int)b.Armor,(int)b.MaxStrength,(unsigned)(size_t)b.ImageData,(unsigned)(size_t)b.DimensionData,(unsigned)(size_t)b.RadarIcon);
  std::printf(" %d",(int)b.Remap);
  std::printf(" %d %d %d %d %d %d %d %d %d %d %d %d %d",(int)b.IsDoubleOwned,(int)b.IsInvisible,(int)b.IsLeader,(int)b.IsScanner,(int)b.IsNominal,(int)b.IsTheater,(int)b.IsTurretEquipped,(int)b.IsRepairable,(int)b.IsCrew,(int)b.IsRemappable,(int)b.IsCloakable,(int)b.IsSelfHealing,(int)b.IsExploding);
  std::printf(" %d %d %d %d %d %u %d %d %d %d %d %d %u %d %d %u %u %d %d %d %d %d %d %d %d",(int)b.MZone,(int)b.ThreatRange,b.MaxPassengers,b.SightRange,b.Cost,b.Level,(int)b.Prerequisite,b.Risk,b.Reward,(int)b.MaxSpeed,(int)b.Speed,b.MaxAmmo,(int)b.Ownable,(unsigned)(size_t)b.CameoData,b.Rotation,b.ROT,(unsigned)(size_t)b.PrimaryWeapon,(unsigned)(size_t)b.SecondaryWeapon,b.HorizontalOffset,b.VerticalOffset,b.PrimaryOffset,b.PrimaryLateral,b.SecondaryOffset,b.SecondaryLateral,b.Points);
  std::printf(" %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",(int)b.IsCrateGoodie,(int)b.IsCrusher,(int)b.IsToHarvest,(int)b.IsRadarEquipped,(int)b.IsFireAnim,(int)b.IsLockTurret,(int)b.IsGigundo,(int)b.IsAnimating,(int)b.IsJammer,(int)b.IsGapper,(int)b.IsNoFireWhileMoving,(int)b.Type,(int)b.TurretOffset,(int)b.Mission,(int)b.Explosion,b.MaxSize);
}
int main(){
  setvbuf(stdout,NULL,_IONBF,0);
  std::printf("size %d %d %d %d\n",(int)sizeof(AbstractTypeClass),(int)sizeof(ObjectTypeClass),(int)sizeof(TechnoTypeClass),(int)sizeof(UnitTypeClass));
  std::printf("enum %d %d %d %d %d\n",(int)UNIT_NONE,(int)UNIT_HTANK,(int)UNIT_TRUCK,(int)UNIT_COUNT,(int)RTTI_UNITTYPE);
  UnitTypeClass::Init_Heap();
  std::printf("heap %d %d\n",UnitTypes.Count(),UnitTypes.Ptr(0)!=0);
  for(int i=0;i<UNIT_COUNT;i++){ UnitTypeClass &b=UnitTypeClass::As_Reference((UnitType)i); snap("ref",i,b); }
  std::printf("names");
  for(int i=0;i<UNIT_COUNT;i++) std::printf(" %s",UnitTypeClass::As_Reference((UnitType)i).IniName);
  std::printf("\n");
  short occ[2]={64,REFRESH_EOL}; short ovl[3]={0,65,REFRESH_EOL};
  UnitTypeClass fresh(UNIT_LTANK,123,"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",ANIM_FRAG1,REMAP_ALTERNATE,32,48,0,48,0,true,true,true,true,true,true,true,true,true,true,true,true,true,true,32,5,MISSION_HUNT);
  snap("fresh",0,fresh);
  std::printf("freshname %s\n",fresh.IniName);
  std::printf("fromname %d %d %d %d\n",(int)UnitTypeClass::From_Name("v2rl"),(int)UnitTypeClass::From_Name("TRUK"),(int)UnitTypeClass::From_Name("nope"),(int)UnitTypeClass::From_Name(0));
  UnitTypeClass::One_Time();
  for(int i=0;i<UNIT_COUNT;i++){ UnitTypeClass &b=UnitTypeClass::As_Reference((UnitType)i); std::printf("onetime %d %u %u %d\n",i,(unsigned)(size_t)b.CameoData,(unsigned)(size_t)b.ImageData,b.MaxSize); }
  std::printf("shapes %u %u %u %u\n",(unsigned)(size_t)TechnoTypeClass::WakeShapes,(unsigned)(size_t)TechnoTypeClass::TurretShapes,(unsigned)(size_t)TechnoTypeClass::SamShapes,(unsigned)(size_t)TechnoTypeClass::MGunShapes);
  for(int i=0;i<UNIT_COUNT;i++){ UnitTypeClass &b=UnitTypeClass::As_Reference((UnitType)i); int w=0,h=0; b.Dimensions(w,h); std::printf("dims %d %d %d %d\n",i,w,h,b.Max_Pips()); }
  for(int i=0;i<UNIT_COUNT;i++){ UnitTypeClass &b=UnitTypeClass::As_Reference((UnitType)i); int x=100,y=100; b.Turret_Adjust(DIR_N,x,y); std::printf("turretN %d %d %d\n",i,x,y); int x2=100,y2=100; b.Turret_Adjust((DirType)160,x2,y2); std::printf("turret160 %d %d %d\n",i,x2,y2); }
  HouseTypeClass ht; ht.House=HOUSE_USSR; HouseClass hc; hc.Class=&ht;
  ObjectClass *one=UnitTypeClass::As_Reference(UNIT_LTANK).Create_One_Of(&hc);
  std::printf("one %d %d %d\n",one!=0,UdataCreateType[0],UdataCreateHouse[0]);
  ObjectClass *two=UnitTypeClass::As_Reference(UNIT_MCV).Create_One_Of(&hc);
  std::printf("two %d %d %d\n",two!=0,UdataCreateType[1],UdataCreateHouse[1]);
  bool placed=UnitTypeClass::As_Reference(UNIT_APC).Create_And_Place((CELL)0x81,HOUSE_GREECE);
  std::printf("place %d %d %d %d %u %d\n",placed,UdataCreateType[2],UdataCreateHouse[2],UdataUnlimboCalls,UdataUnlimboCoord[0],UdataUnlimboDir[0]);
  {
    UnitTypeClass &b=UnitTypeClass::As_Reference(UNIT_LTANK);
    CCINIClass ini;
    TechnoReadIniAnswer=false; TechnoReadIniCalls=0;
    bool r=b.Read_INI(ini);
    std::printf("ini_false %d %d %d %d\n",r,TechnoReadIniCalls,(int)b.IsNoFireWhileMoving,(int)b.Speed);
    TechnoReadIniAnswer=true;
    r=b.Read_INI(ini);
    std::printf("ini_true %d %d %d %d %d\n",r,TechnoReadIniCalls,(int)b.IsNoFireWhileMoving,(int)b.Speed,(int)b.MZone);
    ini.Put_String("1TNK","NoMovingFire","yes");
    ini.Put_String("1TNK","Tracked","yes");
    r=b.Read_INI(ini);
    std::printf("ini_set %d %d %d %d\n",r,(int)b.IsNoFireWhileMoving,(int)b.Speed,(int)b.MZone);
    UnitTypeClass &c=UnitTypeClass::As_Reference(UNIT_HTANK);
    c.MZone=MZONE_NORMAL; c.IsCrusher=true;
    r=c.Read_INI(ini);
    std::printf("ini_crush %d %d\n",r,(int)c.MZone);
  }
  int before=UnitTypes.Count();
  UnitTypeClass *p=new UnitTypeClass(UnitTypeClass::As_Reference(UNIT_LTANK));
  int during=UnitTypes.Count();
  delete p;
  std::printf("heapop %d %d %d\n",before,during,UnitTypes.Count());
  return 0;
}

"""

EXPECTED = (
    'size 36 320 432 440',
    'enum -1 0 13 14 29',
    'heap 14 1',
    'ref 0 29 0 66 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 1 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 32 192 40 8 64 0 1 1 0 0 0 0 1 0 0 0 0 0 0 14 6 0',
    'ref 1 29 1 64 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 1 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 64 128 24 128 24 0 1 1 0 0 0 0 1 0 0 0 0 1 0 14 2 0',
    'ref 2 29 2 65 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 1 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 48 192 0 192 0 0 1 1 0 0 0 0 1 0 0 0 0 2 0 14 2 0',
    'ref 3 29 3 63 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 1 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 32 192 0 0 0 0 1 1 0 0 0 0 0 0 0 0 0 3 0 14 2 0',
    'ref 4 29 4 78 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 48 48 0 48 0 0 1 1 0 0 0 0 0 0 0 0 0 4 0 14 2 0',
    'ref 5 29 5 429 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 0 0 5 0 14 2 0',
    'ref 6 29 6 68 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 1 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 48 48 0 48 0 0 1 0 0 0 0 0 0 0 0 0 0 6 0 14 2 0',
    'ref 7 29 7 70 0 0 1 1 0 0 1 1 0 0 0 0 0 2 0 0 0 0 1 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 1 1 1 0 0 0 1 0 0 0 0 7 0 9 0 0',
    'ref 8 29 8 71 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 64 96 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 8 0 14 6 0',
    'ref 9 29 9 364 0 1 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 0 1 0 1 0 0 0 0 1 0 0 9 0 14 2 0',
    'ref 10 29 10 395 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 0 1 0 1 0 0 1 0 0 1 0 10 0 14 2 0',
    'ref 11 29 11 125 0 0 1 1 0 0 1 1 0 0 0 0 0 2 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 1 0 0 0 0 11 0 14 0 0',
    'ref 12 29 12 426 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 1 0 0 0 0 12 0 14 2 0',
    'ref 13 29 13 422 0 0 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 13 0 5 2 0',
    'names 4TNK 3TNK 2TNK 1TNK APC MNLY JEEP HARV ARTY MRJ MGG MCV V2RL TRUK',
    'fresh 0 29 3 123 0 1 1 1 1 0 1 1 0 0 0 0 0 2 0 0 0 0 1 0 1 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 2 -1 0 0 32 0 0 0 0 32 48 0 48 0 0 1 1 1 1 1 1 1 1 1 1 0 3 5 14 2 0',
    'freshname ABCDEFGHIJKLMNOPQRSTUVW',
    'fromname 12 13 -1 -1',
    'onetime 0 2959910061 3134381289 8',
    'onetime 1 3364031443 1812699239 8',
    'onetime 2 3830150863 1412956231 8',
    'onetime 3 4063928941 2295337053 8',
    'onetime 4 556789499 1489198047 8',
    'onetime 5 308904551 3298239787 8',
    'onetime 6 1179806763 2928691343 8',
    'onetime 7 2349556937 3936985029 8',
    'onetime 8 1977170215 528601835 8',
    'onetime 9 2602255095 2812018271 8',
    'onetime 10 567714797 3971692073 8',
    'onetime 11 3172643387 1679013663 8',
    'onetime 12 1964132377 4145626537 8',
    'onetime 13 2970952685 3890051549 8',
    'shapes 1737906903 3486221329 3839504755 3970604773',
    'dims 0 6 6 0',
    'dims 1 6 6 0',
    'dims 2 6 6 0',
    'dims 3 6 6 0',
    'dims 4 6 6 0',
    'dims 5 6 6 -1',
    'dims 6 6 6 0',
    'dims 7 6 6 7',
    'dims 8 6 6 0',
    'dims 9 6 6 0',
    'dims 10 6 6 0',
    'dims 11 6 6 0',
    'dims 12 6 6 0',
    'dims 13 6 6 0',
    'turretN 0 100 100',
    'turret160 0 100 100',
    'turretN 1 100 100',
    'turret160 1 100 100',
    'turretN 2 100 100',
    'turret160 2 100 100',
    'turretN 3 100 100',
    'turret160 3 100 100',
    'turretN 4 100 100',
    'turret160 4 100 100',
    'turretN 5 100 100',
    'turret160 5 100 100',
    'turretN 6 100 96',
    'turret160 6 100 96',
    'turretN 7 100 100',
    'turret160 7 100 100',
    'turretN 8 100 100',
    'turret160 8 100 100',
    'turretN 9 100 100',
    'turret160 9 100 100',
    'turretN 10 101 102',
    'turret160 10 103 95',
    'turretN 11 100 100',
    'turret160 11 100 100',
    'turretN 12 100 100',
    'turret160 12 100 100',
    'turretN 13 100 100',
    'turret160 13 100 100',
    'one 1 3 2',
    'two 1 11 2',
    'place 1 4 1 1 25166208 127',
    'ini_false 0 1 0 2',
    'ini_true 1 2 0 2 1',
    'ini_set 1 1 1 1',
    'ini_crush 1 1',
    'heapop 14 15 14'
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "TechnoTypeClass",
    "UnitTypeClass", "RTTI", "IniName", "FullName", "GraphicName",
    "IsCrushable", "IsStealthy", "IsSelectable", "IsLegalTarget",
    "IsInsignificant", "IsImmune", "IsSentient", "IsFootprint", "Armor",
    "MaxStrength", "ImageData", "DimensionData", "RadarIcon", "Remap",
    "IsDoubleOwned", "IsInvisible", "IsLeader", "IsScanner", "IsNominal",
    "IsTheater", "IsTurretEquipped", "IsRepairable", "IsCrew",
    "IsRemappable", "IsCloakable", "IsSelfHealing", "IsExploding", "MZone",
    "ThreatRange", "MaxPassengers", "SightRange", "Cost", "Level",
    "Prerequisite", "Risk", "Reward", "MaxSpeed", "Speed", "MaxAmmo",
    "Ownable", "CameoData", "Rotation", "ROT", "PrimaryWeapon",
    "SecondaryWeapon", "HorizontalOffset", "VerticalOffset",
    "PrimaryOffset", "PrimaryLateral", "SecondaryOffset", "SecondaryLateral",
    "Points", "WakeShapes", "TurretShapes", "SamShapes", "MGunShapes",
    "UnitType", "UNIT_NONE", "UNIT_HTANK", "UNIT_TRUCK", "UNIT_COUNT",
    "HousesType", "HOUSE_NONE", "HOUSE_USSR", "HOUSE_GREECE",
    "TFixedIHeapClass", "UnitTypes", "CCINIClass", "Get_Bool", "Is_Present",
    "TechnoReadIniCalls", "TechnoReadIniAnswer", "UnitClass", "ObjectClass",
    "HouseClass", "HouseTypeClass", "MFCD", "Retrieve",
    "Get_Build_Frame_Width", "Get_Build_Frame_Height", "Cell_Coord",
    "Random_Pick", "Dir_To_32", "Facing32", "_makepath", "_MAX_FNAME",
    "_MAX_EXT", "_MAX_PATH", "stricmp", "max", "min", "REFRESH_EOL",
)

FORBIDDEN = ("function.h", "FootClass", "BuildingClass", "MixFileClass<")


def fail(message: str) -> None:
    raise SystemExit("prepare_udata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "udata.cpp").read_text()
    header = (root / "udata.h").read_text()
    stub = (root / "udatastub.h").read_text()
    stub_cpp = (root / "udatastub.cpp").read_text()

    if cpp.count('#include\t"udata.h"') + cpp.count('#include "udata.h"') != 1:
        fail("udata.cpp does not include the routed udata.h")
    if "function.h" in cpp:
        fail("udata.cpp still includes the umbrella")
    # Twenty-two declarations exist; eight are behind `FIXIT_ANTS` /
    # `FIXIT_CSII` and are not part of the shipped build, which compiles the
    # fourteen the probe checks.
    if cpp.count("static UnitTypeClass const ") != 22:
        fail("the shipped table is not the twenty-two declarations")
    if cpp.count("new UnitTypeClass(UnitHTank)") != 1:
        fail("Init_Heap lost the shipped copy construction")
    if cpp.count("new UnitClass(Type, house)") != 1:
        fail("Create_And_Place lost the shipped construction")
    if cpp.count("new UnitClass(Type, house->Class->House)") != 1:
        fail("Create_One_Of lost the shipped construction")
    # The source carries the `NDEBUG` and debug spellings; the shipped build
    # compiles the two `NDEBUG` ones.
    if cpp.count("MFCD::Retrieve(fullname)") != 4:
        fail("One_Time lost the shipped mixfile branches")
    if cpp.count("return(*UnitTypes.Ptr(type))") != 1:
        fail("As_Reference lost the shipped heap lookup")
    if cpp.count("TechnoTypeClass::Read_INI(ini)") != 1:
        fail("Read_INI lost the shipped base call")

    guard = '#ifndef UDATA_H\n#define UDATA_H\n\n#include "udatastub.h"\n'
    if guard not in header:
        fail("udata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TechnoTypeClass : public ObjectTypeClass",
                   "class UnitTypeClass : public TechnoTypeClass",
                   "static UnitTypeClass & As_Reference(UnitType type)",
                   "UnitTypeClass * TFixedIHeapClass::Alloc(void)"):
        if needle not in header:
            fail("udata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef UDATASTUB_H",
                   "UNIT_NONE=-1",
                   "class MFCD",
                   "class UnitClass : public ObjectClass",
                   "class CCINIClass",
                   "extern unsigned char const Facing32[256]",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("unsigned char const Facing32[256]",
                   "TechnoTypeClass::WakeShapes = 0",
                   "UnitClass::UnitClass(UnitType type, HousesType house)",
                   "bool UnitClass::Unlimbo(COORDINATE pos, DirType dir)",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("udatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("udata.cpp", "udatastub.cpp"):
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
            str(root / "udata.cpp"), str(root / "udatastub.cpp"),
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
    if not (root / "udata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_udata: function.h routed at udata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
