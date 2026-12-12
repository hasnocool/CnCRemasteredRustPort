#!/usr/bin/env python3
"""Normalise the ``bdata`` extraction and pin its closure.

``REDALERT/BDATA.CPP`` is the Red Alert building-type table. Measured: 2998
own live lines, class set ``['AircraftTypeClass', 'BuildingClass',
'BuildingTypeClass', 'CCINIClass', 'FootClass', 'HouseClass', 'ObjectClass',
'SmudgeTypeClass', 'TechnoClass', 'TechnoTypeClass', 'UnitTypeClass']``.
The unit includes ``function.h``; the extraction routes it at ``bdata.h`` and
supplies the reached collaborators in ``bdatastub.h`` / ``bdatastub.cpp``.
The probe below is the shipped source over the shipped declaration plus that
stub, so every pinned line is the shipped table and method result.
"""
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "bdata"
CLANG = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I."]

PROBE = r"""#include "bdata.h"
#include <cstdio>
#include <cstdint>
#include <cstring>

static int64_t list_hash(short const * list)
{
	if (list == NULL) return 0;
	uint32_t hash = 2166136261U;
	for (int i = 0; i < 512; i++) {
		int v = (int)list[i];
		hash ^= (uint32_t)(v & 0xFF); hash *= 16777619U;
		hash ^= (uint32_t)((v >> 8) & 0xFF); hash *= 16777619U;
		if (v == 32767) break;
	}
	return (int64_t)hash;
}

static void snap(BuildingTypeClass const * b, int64_t * o)
{
	o[0]=(int64_t)b->RTTI; o[1]=(int64_t)b->ID; o[2]=(int64_t)b->FullName;
	o[3]=(int64_t)b->IsCrushable; o[4]=(int64_t)b->IsStealthy; o[5]=(int64_t)b->IsSelectable;
	o[6]=(int64_t)b->IsLegalTarget; o[7]=(int64_t)b->IsInsignificant; o[8]=(int64_t)b->IsImmune;
	o[9]=(int64_t)b->IsSentient; o[10]=(int64_t)b->IsFootprint; o[11]=(int64_t)b->Armor;
	o[12]=(int64_t)b->MaxStrength; o[13]=(int64_t)(uintptr_t)b->ImageData;
	o[14]=(int64_t)(uintptr_t)b->DimensionData; o[15]=(int64_t)(uintptr_t)b->RadarIcon;
	o[16]=(int64_t)b->Remap; o[17]=(int64_t)b->IsDoubleOwned; o[18]=(int64_t)b->IsInvisible;
	o[19]=(int64_t)b->IsLeader; o[20]=(int64_t)b->IsScanner; o[21]=(int64_t)b->IsNominal;
	o[22]=(int64_t)b->IsTheater; o[23]=(int64_t)b->IsTurretEquipped; o[24]=(int64_t)b->IsRepairable;
	o[25]=(int64_t)b->IsCrew; o[26]=(int64_t)b->IsRemappable; o[27]=(int64_t)b->IsCloakable;
	o[28]=(int64_t)b->IsSelfHealing; o[29]=(int64_t)b->IsExploding; o[30]=(int64_t)b->MZone;
	o[31]=(int64_t)b->ThreatRange; o[32]=(int64_t)b->MaxPassengers; o[33]=(int64_t)b->SightRange;
	o[34]=(int64_t)b->Cost; o[35]=(int64_t)b->Level; o[36]=(int64_t)b->Prerequisite;
	o[37]=(int64_t)b->Risk; o[38]=(int64_t)b->Reward; o[39]=(int64_t)b->MaxSpeed;
	o[40]=(int64_t)b->Speed; o[41]=(int64_t)b->MaxAmmo; o[42]=(int64_t)b->Ownable;
	o[43]=(int64_t)(uintptr_t)b->CameoData; o[44]=(int64_t)b->Rotation; o[45]=(int64_t)b->ROT;
	o[46]=(int64_t)(uintptr_t)b->PrimaryWeapon; o[47]=(int64_t)(uintptr_t)b->SecondaryWeapon;
	o[48]=(int64_t)b->HorizontalOffset; o[49]=(int64_t)b->VerticalOffset;
	o[50]=(int64_t)b->PrimaryOffset; o[51]=(int64_t)b->PrimaryLateral;
	o[52]=(int64_t)b->SecondaryOffset; o[53]=(int64_t)b->SecondaryLateral; o[54]=(int64_t)b->Points;
	o[55]=(int64_t)b->IsBase; o[56]=(int64_t)b->IsFake; o[57]=(int64_t)b->IsBibbed;
	o[58]=(int64_t)b->IsWall; o[59]=(int64_t)b->IsSimpleDamage; o[60]=(int64_t)b->IsCaptureable;
	o[61]=(int64_t)b->IsRegulated; o[62]=(int64_t)b->IsPowered; o[63]=(int64_t)b->IsUnsellable;
	o[64]=(int64_t)b->FoundationFace; o[65]=(int64_t)b->Adjacent; o[66]=(int64_t)b->ToBuild;
	o[67]=(int64_t)b->ExitCoordinate;
	o[68]=b->ExitList ? (int64_t)b->ExitList[0] : 0;
	o[69]=(int64_t)b->Type; o[70]=(int64_t)b->StartFace;
	o[71]=(int64_t)b->Capacity; o[72]=(int64_t)b->Power; o[73]=(int64_t)b->Drain;
	o[74]=(int64_t)b->Size;
	for (int i=0;i<6;i++){o[75+i*3]=(int64_t)b->Anims[i].Start;o[76+i*3]=(int64_t)b->Anims[i].Count;o[77+i*3]=(int64_t)b->Anims[i].Rate;}
	o[93]=list_hash(b->OccupyList); o[94]=list_hash(b->OverlapList);
	o[95]=(int64_t)(uintptr_t)b->BuildupData;
}

static void line(const char * tag, int i, BuildingTypeClass const * b)
{
	int64_t o[96]; snap(b,o);
	std::printf("%s %d", tag, i);
	for (int k=0;k<96;k++) std::printf(" %lld",(long long)o[k]);
	std::printf("\n");
}

int main()
{
	std::printf("size %d %d %d %d\n",(int)sizeof(AbstractTypeClass),(int)sizeof(ObjectTypeClass),(int)sizeof(TechnoTypeClass),(int)sizeof(BuildingTypeClass));
	std::printf("enum %d %d %d %d %d %d %d %d %d\n",(int)STRUCT_NONE,(int)STRUCT_COUNT,(int)STRUCT_FIRST,(int)RTTI_BUILDINGTYPE,(int)BSIZE_COUNT,(int)BSTATE_COUNT,(int)ARMOR_COUNT,(int)HOUSE_NEUTRAL,(int)THEATER_COUNT);
	BuildingTypes.Set_Heap(STRUCT_COUNT);
	BuildingTypeClass::Init_Heap();
	std::printf("heap %d %d\n",BuildingTypes.Count(),(int)STRUCT_COUNT);
	int picks[] = {0, 28, 83};
	for (int i=0;i<3;i++){ int t=picks[i]; BuildingTypeClass const &b=BuildingTypeClass::As_Reference((StructType)t); line("ref",t,&b); }
	for (int i=0;i<3;i++){ int t=picks[i]; BuildingTypeClass const &b=BuildingTypeClass::As_Reference((StructType)t); std::printf("name %d %s\n",t,b.IniName); }
	for (int i=0;i<3;i++){ int t=picks[i]; BuildingTypeClass const &b=BuildingTypeClass::As_Reference((StructType)t); SmudgeType bib=SMUDGE_NONE; CELL cell=0; bool ok=b.Bib_And_Offset(bib,cell); short const *occ=b.Occupy_List(false); std::printf("method %d %d %d %d %d %d %d %d %d %d\n",t,b.Width(),b.Height(false),b.Height(true),b.Max_Pips(),b.Raw_Cost(),b.Cost_Of(),b.Full_Name(),(int)ok,(int)occ[0],(int)list_hash(occ)); }
	BuildingTypeClass::One_Time();
	for (int i=0;i<3;i++){ int t=picks[i]; BuildingTypeClass const &b=BuildingTypeClass::As_Reference((StructType)t); line("one",t,&b); }
	BuildingTypeClass::Init(THEATER_TEMPERATE);
	for (int i=0;i<3;i++){ int t=picks[i]; BuildingTypeClass const &b=BuildingTypeClass::As_Reference((StructType)t); line("theater",t,&b); }
	for (int i=0;i<3;i++){ int t=picks[i]; BuildingTypeClass const &b=BuildingTypeClass::As_Reference((StructType)t); std::printf("from %d %d %d\n",t,(int)BuildingTypeClass::From_Name(b.IniName),(int)BuildingTypeClass::From_Name("BOGUS")); }
	for (int i=0;i<3;i++){ int t=picks[i]; BuildingTypeClass copy=BuildingTypeClass::As_Reference((StructType)t); CCINIClass ini; bool ok=copy.Read_INI(ini); int64_t o[96]; snap(&copy,o); std::printf("ini %d %d",t,(int)ok); for(int k=0;k<96;k++) std::printf(" %lld",(long long)o[k]); std::printf("\n"); }
	for (int i=0;i<3;i++){ int t=picks[i]; CNC_BData_Record.Constructed=0;CNC_BData_Record.UnlimboCalls=0; bool ok=BuildingTypeClass::As_Reference((StructType)t).Create_And_Place(1234,HOUSE_GOOD); std::printf("place %d %d %d %d %d %u %d\n",t,(int)ok,CNC_BData_Record.Constructed,CNC_BData_Record.ConstructType,CNC_BData_Record.UnlimboCalls,CNC_BData_Record.UnlimboCoord,CNC_BData_Record.UnlimboDir); }
	for (int i=0;i<3;i++){ int t=picks[i]; CNC_BData_Record.Constructed=0; bool ok=(BuildingTypeClass::As_Reference((StructType)t).Create_One_Of(&CNC_DefaultHouse)!=NULL); std::printf("oneof %d %d %d %d %d\n",t,(int)ok,CNC_BData_Record.Constructed,CNC_BData_Record.ConstructType,CNC_BData_Record.ConstructHouse); }
	for (int i=0;i<3;i++){ int t=picks[i]; CNC_BData_Record.IncomingCalls=0; bool ok=BuildingTypeClass::As_Reference((StructType)t).Flush_For_Placement(5,&CNC_DefaultHouse); std::printf("flush %d %d %d\n",t,(int)ok,CNC_BData_Record.IncomingCalls); }
	COORDINATE c=0x12345678U; COORDINATE fixedc=BuildingTypeClass::As_Reference(STRUCT_PILLBOX).Coord_Fixup(c); std::printf("fixup %u %u\n",(unsigned)fixedc,(unsigned)Coord_Whole(c));
	short const *op=BuildingTypeClass::As_Reference(STRUCT_PILLBOX).Occupy_List(true); std::printf("occupyt %d %d\n",(int)op[0],(int)list_hash(op));
	return 0;
}
"""

EXPECTED = (
    'size 36 320 432 576',
    'enum -1 84 0 6 9 6 5 10 3',
    'heap 84 84',
    'ref 0 6 0 425 0 0 1 1 0 0 1 1 0 0 0 0 0 2 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 1 0 1 0 0 -1 1 0 0 0 0 0 0 0 0 3 0 1 0 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 4254250419 0 0',
    'ref 28 6 28 412 0 0 1 1 0 0 1 1 0 0 0 0 0 2 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 -1 1 31 25166187 256 28 0 0 0 0 6 0 1 0 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1951351499 1360917283 0',
    'ref 83 6 83 457 0 1 0 1 1 0 1 1 0 0 0 0 0 2 0 0 0 0 1 0 0 1 0 0 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 0 -1 1 0 0 0 83 0 0 0 0 0 0 1 0 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1528165739 0 0',
    'name 0 ATEK',
    'name 28 SPEN',
    'name 83 BRL3',
    'method 0 2 2 2 0 0 0 425 0 0',
    'method 28 3 3 3 0 0 0 412 0 0',
    'method 83 1 1 1 0 0 0 457 0 0',
    'one 0 6 0 425 0 0 1 1 0 0 1 1 0 0 4170983351 0 0 2 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 1 0 1 0 0 -1 1 0 0 0 0 0 0 0 0 3 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 4254250419 0 2492469849',
    'one 28 6 28 412 0 0 1 1 0 0 1 1 0 0 2151483183 0 0 2 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 -1 1 31 25166187 256 28 0 0 0 0 6 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1951351499 1360917283 2514951129',
    'one 83 6 83 457 0 1 0 1 1 0 1 1 0 0 960378579 0 0 2 0 0 0 0 1 0 0 1 0 0 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 0 -1 1 0 0 0 83 0 0 0 0 0 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1528165739 0 252835221',
    'theater 0 6 0 425 0 0 1 1 0 0 1 1 0 0 4170983351 0 0 2 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 1 0 1 0 0 -1 1 0 0 0 0 0 0 0 0 3 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 4254250419 0 2492469849',
    'theater 28 6 28 412 0 0 1 1 0 0 1 1 0 0 2151483183 0 0 2 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 -1 1 31 25166187 256 28 0 0 0 0 6 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1951351499 1360917283 2514951129',
    'theater 83 6 83 457 0 1 0 1 1 0 1 1 0 0 960378579 0 0 2 0 0 0 0 1 0 0 1 0 0 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 -1 -1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 0 -1 1 0 0 0 83 0 0 0 0 0 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1528165739 0 252835221',
    'from 0 0 -1',
    'from 28 28 -1',
    'from 83 83 -1',
    'ini 0 1 6 0 425 1 0 1 1 0 0 1 1 1 179 4170983351 0 0 2 0 1 0 1 0 0 0 1 0 1 0 0 0 0 72 883 383 835 308 15420 261 261 255 4 476 64789 0 1 19 0 0 0 0 0 0 0 0 261 0 0 1 0 1 1 1 0 1 -1 232 0 0 0 0 0 615 931 0 3 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 4254250419 0 2492469849',
    'ini 28 1 6 28 412 0 0 1 1 0 0 1 1 2 944 2151483183 0 0 2 1 0 0 0 0 0 0 0 1 1 1 1 1 0 851 976 902 208 89 36411 398 398 255 -1 959 49772 0 1 454 0 0 0 0 0 0 0 0 398 1 0 0 0 0 0 0 1 0 -1 87 31 25166187 256 28 0 342 678 0 6 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1951351499 1360917283 2514951129',
    'ini 83 1 6 83 457 1 1 0 1 1 0 1 1 2 207 960378579 0 0 2 0 1 0 1 1 0 0 1 0 0 0 0 0 0 972 663 867 39 280 64544 825 825 255 4 432 47033 0 1 287 0 0 0 0 0 0 0 0 825 0 0 1 0 1 1 0 0 1 -1 860 0 0 0 83 0 131 927 0 0 0 5 18 0 1 0 0 1 0 0 0 0 0 1 0 0 1 0 1528165739 0 252835221',
    'place 0 1 1 0 1 159404672 0',
    'place 28 1 1 28 1 159404672 0',
    'place 83 1 1 83 1 159404672 0',
    'oneof 0 1 1 0 10',
    'oneof 28 1 1 28 10',
    'oneof 83 1 1 83 10',
    'flush 0 1 2',
    'flush 28 1 3',
    'flush 83 1 1',
    'fixup 302011904 302011904',
    'occupyt 0 1528165739',
)

def fail(message: str) -> None:
    raise SystemExit("prepare_bdata: " + message)

def assert_text(root: Path) -> None:
    cpp = (root / "bdata.cpp").read_text(encoding="latin-1")
    header = (root / "bdata.h").read_text(encoding="ascii")
    stub = (root / "bdatastub.h").read_text(encoding="ascii")
    stub_cpp = (root / "bdatastub.cpp").read_text(encoding="ascii")
    if cpp.count('#include\t"bdata.h"') + cpp.count('#include "bdata.h"') != 1:
        fail("bdata.cpp does not include the routed bdata.h")
    if "function.h" in cpp:
        fail("bdata.cpp still includes function.h")
    if cpp.count("static BuildingTypeClass const ") != 87:
        fail("the shipped table is not the 87 textual records")
    if cpp.count("new BuildingTypeClass(") != 87:
        fail("Init_Heap is not the 87 textual allocations")
    if "void BuildingTypeClass::Init_Heap(void)" not in cpp:
        fail("Init_Heap is missing")
    if "void BuildingTypeClass::One_Time(void)" not in cpp:
        fail("One_Time is missing")
    if "void BuildingTypeClass::Init(TheaterType theater)" not in cpp:
        fail("Init is missing")
    if "class TechnoTypeClass : public ObjectTypeClass" not in header:
        fail("TechnoTypeClass does not derive from ObjectTypeClass")
    if "class BuildingTypeClass : public TechnoTypeClass" not in header:
        fail("BuildingTypeClass does not derive from TechnoTypeClass")
    if "extern void const * LightningShapes;" not in stub:
        fail("LightningShapes is not the shipped global")
    if "class FootClass : public TechnoClass" not in stub:
        fail("FootClass does not derive from TechnoClass")
    if "struct CNC_BDataRecord" not in stub:
        fail("the recorder is missing")

def compile_extraction(root: Path) -> None:
    for unit in ("bdata.cpp", "bdatastub.cpp"):
        result = subprocess.run(CLANG + ["-c", unit, "-o", "/tmp/bdata_prepare.o"],
                                cwd=root, capture_output=True, text=True)
        if result.returncode != 0:
            fail("%s does not compile:\n%s" % (unit, result.stderr))

def probe(root: Path) -> None:
    source = root / "bdata_probe.cpp"
    source.write_text(PROBE)
    result = subprocess.run(CLANG + [str(source), "bdata.cpp", "bdatastub.cpp",
                                     "-o", "/tmp/bdata_prepare_probe"],
                            cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        fail("the probe does not compile:\n" + result.stderr)
    run = subprocess.run(["/tmp/bdata_prepare_probe"], cwd=root,
                         capture_output=True, text=True)
    if run.returncode != 0:
        fail("the probe does not run:\n" + run.stderr)
    lines = run.stdout.splitlines()
    if len(lines) != len(EXPECTED):
        fail("the probe emitted %d lines, expected %d" % (len(lines), len(EXPECTED)))
    for got, want in zip(lines, EXPECTED):
        if got != want:
            fail("the probe line is %r, expected %r" % (got, want))

def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not (root / "bdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)
    assert_text(root)
    # Pin-aware: regen pins after prepare, so pin here too (idempotent)
    # or the probe sizes above would flip between first/second regen.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    compile_extraction(root)
    probe(root)
    print("prepare_bdata: function.h routed at bdata.h; 0 errors, "
          "%d probe lines verified" % len(EXPECTED))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
