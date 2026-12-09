#include "bdata.h"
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
