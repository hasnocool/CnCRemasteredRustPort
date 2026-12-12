#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "saveload_td.h"
MapClass Map;
LogicClass Logic;
ScoreClass Score;
BaseClass Base;
HeapStub Houses, TeamTypes, Teams, Triggers, Aircraft, Anims, Buildings, Bullets, Infantry, Overlays, Smudges, Templates, Terrains, Units, Factories;
SelectedObjectsType CurrentObject;
HouseClass *PlayerPtr = 0;
unsigned Scenario = 0;
cnc_long Frame = 0;
char WinMovie[_MAX_FNAME+_MAX_EXT] = {0};
char LoseMovie[_MAX_FNAME+_MAX_EXT] = {0};
char BriefMovie[_MAX_FNAME+_MAX_EXT] = {0};
char ActionMovie[_MAX_FNAME+_MAX_EXT] = {0};
char BriefingText[512] = {0};
CELL Waypoint[28] = {0};
ScenarioDirType ScenDir = SCEN_DIR_NONE;
ScenarioVarType ScenVar = SCEN_VAR_NONE;
int CarryOverMoney = 0;
int CarryOverPercent = 0;
unsigned BuildLevel = 0;
CELL Views[4] = {0};
int EndCountDown = 0;
bool RunningAsDLL = false;
int RequiredCD = -2;
GameType GameToPlay = GAME_NORMAL;
int ScenarioInit = 0;
HousesType Whom = HOUSE_NONE;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_NONE;
char ScenarioName[_MAX_FNAME+_MAX_EXT] = {0};
bool DLLSave(FileClass &) { CNC_Record_Call("DLLSave"); return true; }
bool DLLLoad(FileClass &) { CNC_Record_Call("DLLLoad"); return true; }
void DLL_Code_Pointers(void) { CNC_Record_Call("DLL_Code_Pointers"); }
void DLL_Decode_Pointers(void) { CNC_Record_Call("DLL_Decode_Pointers"); }
// ---- record log ----
static char RecLog[256][64];
static int RecN = 0;
void CNC_Record_Call(const char *what) { if (RecN < 256) { strncpy(RecLog[RecN], what, 63); RecLog[RecN][63]='\0'; RecN++; } }
int CNC_Record_Count(void) { return RecN; }
const char *CNC_Record_At(int i) { return (i >= 0 && i < RecN) ? RecLog[i] : ""; }
void CNC_Record_Clear(void) { RecN = 0; }
void Call_Back(void) { CNC_Record_Call("Call_Back"); }
void Clear_Scenario(void) { CNC_Record_Call("Clear_Scenario"); }
void Fixup_Scenario(void) { CNC_Record_Call("Fixup_Scenario"); }
static int ForceCDResult = 1;
bool Force_CD_Available(int cd) { char b[64]; snprintf(b, sizeof b, "Force_CD_Available:%d", cd); CNC_Record_Call(b); return ForceCDResult != 0; }
void Prog_End(char const *msg, bool alert) { char b[128]; snprintf(b, sizeof b, "Prog_End:%s:%d", msg, alert?1:0); CNC_Record_Call(b); }
void Check_Ptr(void *ptr, char const *file, int line) { char b[128]; snprintf(b, sizeof b, "Check_Ptr:%d:%s:%d", ptr!=0, file?file:"", line); CNC_Record_Call(b); }
void Set_Scenario_Name(char *name, unsigned scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var) {
	char b[128]; snprintf(b, sizeof b, "Set_Scenario_Name:%u:%d:%d:%d", scenario, (int)player, (int)dir, (int)var); CNC_Record_Call(b);
	if (name) snprintf(name, 512, "SCEN%03u", scenario);
}
extern "C" void CNC_ForceCD_Set(int v) { ForceCDResult = v; }
extern "C" int CNC_ForceCD_Get(void) { return ForceCDResult; }
// ---- houses ----
static HouseTypeClass HouseTypeObjs[HOUSE_COUNT];
static HouseClass HouseObjs[HOUSE_COUNT];
static bool HouseInitDone = false;
static void InitHouses(void) {
	if (HouseInitDone) return; HouseInitDone = true;
	static const char *names[HOUSE_COUNT] = {"GoodGuy","BadGuy","Neutral","Special","Multi1","Multi2","Multi3","Multi4","Multi5","Multi6"};
	for (int i = 0; i < HOUSE_COUNT; i++) { HouseTypeObjs[i].House = (HousesType)i; HouseTypeObjs[i].IniName = names[i]; HouseObjs[i].Class = &HouseTypeObjs[i]; HouseObjs[i].ActLike = (HousesType)i; }
}
HouseClass * HouseClass::As_Pointer(HousesType h) { InitHouses(); if ((int)h < 0 || (int)h >= HOUSE_COUNT) return 0; return &HouseObjs[h]; }
void HouseClass::Init_Data(int color, HousesType like, int credits) { char b[96]; snprintf(b, sizeof b, "Init_Data:%d:%d:%d", color, (int)like, credits); CNC_Record_Call(b); RemapColor = color; ActLike = like; Credits = credits; }
void HouseClass::Init_Unit_Trackers(void) { CNC_Record_Call("Init_Unit_Trackers"); }
// ---- techno type tables ----
static void SetIni(char *dst, const char *src) { strncpy(dst, src, 9); dst[8]='\0'; }
static InfantryTypeClass InfTable[INFANTRY_COUNT];
static UnitTypeClass UnitTable[UNIT_COUNT];
static AircraftTypeClass AirTable[AIRCRAFT_COUNT];
static BuildingTypeClass BldTable[STRUCT_COUNT];
static bool TechInitDone = false;
static void InitTech(void) {
	if (TechInitDone) return; TechInitDone = true;
	static const char *inames[INFANTRY_COUNT] = {"E1","E2","E3","E4","E5","E6","RAMBO","","","","","","","","","","","","",""};
	for (int i = 0; i < INFANTRY_COUNT; i++) { InfTable[i].Type = (InfantryType)i; InfTable[i].IRTTI = RTTI_INFANTRYTYPE; InfTable[i].IType = i; SetIni(InfTable[i].IniName, inames[i]); }
	static const char *unames[UNIT_COUNT] = {"HTNK","MTNK","LTNK","STNK","FTNK","","APC","MLRS","JEEP","BUGGY","HARV","ARTY","MSAM","HOVR","MHQ","GBOT","MCV","BIKE","TRIC","TREX","RAPT","STEG"};
	for (int i = 0; i < UNIT_COUNT; i++) { UnitTable[i].Type = (UnitType)i; UnitTable[i].IRTTI = RTTI_UNITTYPE; UnitTable[i].IType = i; SetIni(UnitTable[i].IniName, unames[i]); }
	static const char *anames[AIRCRAFT_COUNT] = {"TRAN","A10","HELI","C17","ORCA"};
	for (int i = 0; i < AIRCRAFT_COUNT; i++) { AirTable[i].Type = (AircraftType)i; AirTable[i].IRTTI = RTTI_AIRCRAFTTYPE; AirTable[i].IType = i; SetIni(AirTable[i].IniName, anames[i]); }
	for (int i = 0; i < STRUCT_COUNT; i++) { BldTable[i].Type = (StructType)i; BldTable[i].IRTTI = RTTI_BUILDINGTYPE; BldTable[i].IType = i; BldTable[i].IniName[0]='\0'; }
}
InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType t) { InitTech(); return InfTable[t]; }
UnitTypeClass const & UnitTypeClass::As_Reference(UnitType t) { InitTech(); return UnitTable[t]; }
AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType t) { InitTech(); return AirTable[t]; }
BuildingTypeClass const & BuildingTypeClass::As_Reference(StructType t) { InitTech(); return BldTable[t]; }
// ---- ObjectClass helpers ----
static short const OccupyList[] = {0, 32767};
short const * ObjectTypeClass::Occupy_List(bool) const { return OccupyList; }
static ObjectClass AsObjStorage;
ObjectClass * As_Object(TARGET target) { AsObjStorage.ITarget = target; return &AsObjStorage; }
// ---- heap / map / logic recorders ----
static bool HeapSaveCommon(const char *name, int id, FileClass &file, bool fail) {
	char b[96]; snprintf(b, sizeof b, "Save:%s", name); CNC_Record_Call(b);
	if (fail) return false;
	return file.Write(&id, sizeof(id)) == (int)sizeof(id);
}
static bool HeapLoadCommon(const char *name, int id, FileClass &file, bool fail) {
	char b[96]; snprintf(b, sizeof b, "Load:%s", name); CNC_Record_Call(b);
	if (fail) return false;
	int v = 0;
	if (file.Read(&v, sizeof(v)) != (int)sizeof(v)) return false;
	return v == id;
}
bool HeapStub::Save(FileClass &file) { return HeapSaveCommon(Name, Id, file, FailSave); }
bool HeapStub::Load(FileClass &file) { return HeapLoadCommon(Name, Id, file, FailLoad); }
void HeapStub::Code_Pointers(void) { char b[96]; snprintf(b, sizeof b, "Code:%s", Name); CNC_Record_Call(b); }
void HeapStub::Decode_Pointers(void) { char b[96]; snprintf(b, sizeof b, "Decode:%s", Name); CNC_Record_Call(b); }
bool LayerClass::Save(FileClass &file) { return HeapSaveCommon("Layer", 900, file, false); }
bool LayerClass::Load(FileClass &file) { return HeapLoadCommon("Layer", 900, file, false); }
void LayerClass::Code_Pointers(void) { CNC_Record_Call("Code:Layer"); }
void LayerClass::Decode_Pointers(void) { CNC_Record_Call("Decode:Layer"); }
bool MapClass::Save(FileClass &file) { return HeapSaveCommon("Map", 800, file, false); }
bool MapClass::Load(FileClass &file) { return HeapLoadCommon("Map", 800, file, false); }
void MapClass::Code_Pointers(void) { CNC_Record_Call("Code:Map"); }
void MapClass::Decode_Pointers(void) { CNC_Record_Call("Decode:Map"); }
void MapClass::Set_Cursor_Shape(short const *shape) { char b[64]; snprintf(b, sizeof b, "Set_Cursor_Shape:%d", shape!=0); CNC_Record_Call(b); }
void MapClass::Init_IO(void) { CNC_Record_Call("Map.Init_IO"); }
void MapClass::Flag_To_Redraw(bool v) { char b[64]; snprintf(b, sizeof b, "Flag_To_Redraw:%d", v?1:0); CNC_Record_Call(b); }
bool LogicClass::Save(FileClass &file) { return HeapSaveCommon("Logic", 910, file, false); }
bool LogicClass::Load(FileClass &file) { return HeapLoadCommon("Logic", 910, file, false); }
void LogicClass::Code_Pointers(void) { CNC_Record_Call("Code:Logic"); }
void LogicClass::Decode_Pointers(void) { CNC_Record_Call("Decode:Logic"); }
bool ScoreClass::Save(FileClass &file) { return HeapSaveCommon("Score", 920, file, false); }
bool ScoreClass::Load(FileClass &file) { return HeapLoadCommon("Score", 920, file, false); }
void ScoreClass::Code_Pointers(void) { CNC_Record_Call("Code:Score"); }
void ScoreClass::Decode_Pointers(void) { CNC_Record_Call("Decode:Score"); }
bool BaseClass::Save(FileClass &file) { return HeapSaveCommon("Base", 930, file, false); }
bool BaseClass::Load(FileClass &file) { return HeapLoadCommon("Base", 930, file, false); }
void BaseClass::Code_Pointers(void) { CNC_Record_Call("Code:Base"); }
void BaseClass::Decode_Pointers(void) { CNC_Record_Call("Decode:Base"); }
static bool HeapNamesInit = false;
static void InitHeapNames(void) {
	if (HeapNamesInit) return; HeapNamesInit = true;
	Houses.Name="Houses"; Houses.Id=100;
	TeamTypes.Name="TeamTypes"; TeamTypes.Id=101;
	Teams.Name="Teams"; Teams.Id=102;
	Triggers.Name="Triggers"; Triggers.Id=103;
	Aircraft.Name="Aircraft"; Aircraft.Id=104;
	Anims.Name="Anims"; Anims.Id=105;
	Buildings.Name="Buildings"; Buildings.Id=106;
	Bullets.Name="Bullets"; Bullets.Id=107;
	Infantry.Name="Infantry"; Infantry.Id=108;
	Overlays.Name="Overlays"; Overlays.Id=109;
	Smudges.Name="Smudges"; Smudges.Id=110;
	Templates.Name="Templates"; Templates.Id=111;
	Terrains.Name="Terrains"; Terrains.Id=112;
	Units.Name="Units"; Units.Id=113;
	Factories.Name="Factories"; Factories.Id=114;
}
extern "C" void CNC_HeapNames_Init(void) { InitHeapNames(); }
extern "C" void CNC_Heap_FailSave_Set(int heap_index, int v) {
	InitHeapNames();
	HeapStub *h[15] = {&Houses,&TeamTypes,&Teams,&Triggers,&Aircraft,&Anims,&Buildings,&Bullets,&Infantry,&Overlays,&Smudges,&Templates,&Terrains,&Units,&Factories};
	if (heap_index >= 0 && heap_index < 15) h[heap_index]->FailSave = v!=0;
}
extern "C" void CNC_Heap_FailLoad_Set(int heap_index, int v) {
	InitHeapNames();
	HeapStub *h[15] = {&Houses,&TeamTypes,&Teams,&Triggers,&Aircraft,&Anims,&Buildings,&Bullets,&Infantry,&Overlays,&Smudges,&Templates,&Terrains,&Units,&Factories};
	if (heap_index >= 0 && heap_index < 15) h[heap_index]->FailLoad = v!=0;
}
extern "C" void CNC_Heap_FailClear(void) {
	InitHeapNames();
	HeapStub *h[15] = {&Houses,&TeamTypes,&Teams,&Triggers,&Aircraft,&Anims,&Buildings,&Bullets,&Infantry,&Overlays,&Smudges,&Templates,&Terrains,&Units,&Factories};
	for (int i=0;i<15;i++) { h[i]->FailSave=false; h[i]->FailLoad=false; }
}
// ---- in-memory files ----
struct MemFile { char Name[64]; unsigned char Data[262144]; cnc_long Len; bool Used; };
static MemFile MemFiles[16];
static int FailOpenFlag = 0;
static int FailWriteFlag = 0;
void CNC_File_FailOpen_Set(int v) { FailOpenFlag = v; }
void CNC_File_FailWrite_Set(int v) { FailWriteFlag = v; }
static MemFile *FindFile(const char *name, bool create) {
	for (int i = 0; i < 16; i++) if (MemFiles[i].Used && strcmp(MemFiles[i].Name, name) == 0) return &MemFiles[i];
	if (!create) return 0;
	for (int i = 0; i < 16; i++) if (!MemFiles[i].Used) { MemFiles[i].Used = true; MemFiles[i].Len = 0; strncpy(MemFiles[i].Name, name, 63); MemFiles[i].Name[63]='\0'; return &MemFiles[i]; }
	return 0;
}
void CNC_File_Put(const char *name, const unsigned char *data, cnc_long len) {
	MemFile *f = FindFile(name, true);
	if (!f) return;
	if (len > 262144) len = 262144;
	memcpy(f->Data, data, len); f->Len = len;
}
cnc_long CNC_File_Get(const char *name, unsigned char *buf, cnc_long cap) {
	MemFile *f = FindFile(name, false);
	if (!f) return -1;
	cnc_long n = f->Len < cap ? f->Len : cap;
	memcpy(buf, f->Data, n);
	return f->Len;
}
void CNC_File_ClearAll(void) { for (int i = 0; i < 16; i++) MemFiles[i].Used = false; }
int CNC_File_Exists(const char *name) { return FindFile(name, false) != 0; }
int FileClass::Open(char const *filename, int rights) {
	InitHeapNames();
	if (FailOpenFlag) return 0;
	strncpy(Name, filename, 63); Name[63]='\0';
	Mode = rights;
	if (rights == WRITE) { MemFile *f = FindFile(Name, true); if (!f) return 0; f->Len = 0; }
	else { if (!FindFile(Name, false)) return 0; }
	Pos = 0; IsOpen = true;
	return 1;
}
int FileClass::Open(int rights) { return Open("SAVEGAME.000", rights); }
cnc_long FileClass::Seek(cnc_long pos, int dir) { if (dir == SEEK_CUR) Pos += pos; else Pos = pos; return Pos; }
cnc_long FileClass::Size(void) { MemFile *f = FindFile(Name, false); return f ? f->Len : 0; }
int FileClass::Read(void *buf, int size) {
	MemFile *f = FindFile(Name, false);
	if (!f || !IsOpen) return 0;
	cnc_long avail = f->Len - Pos;
	if (avail < 0) avail = 0;
	int n = size < avail ? size : (int)avail;
	memcpy(buf, f->Data + Pos, n);
	Pos += n;
	return n;
}
int FileClass::Write(const void *buf, int size) {
	if (FailWriteFlag) return 0;
	MemFile *f = FindFile(Name, false);
	if (!f || !IsOpen) return 0;
	if (Pos + size > 262144) return 0;
	memcpy(f->Data + Pos, buf, size);
	Pos += size;
	if (Pos > f->Len) f->Len = Pos;
	return size;
}
void FileClass::Close(void) { IsOpen = false; }
cnc_ulong CNC_SaveVersion(void) {
	return (cnc_ulong)(DESCRIP_MAX + 0x01000003 + (
		sizeof(AircraftClass) + sizeof(AircraftTypeClass) + sizeof(AnimClass) + sizeof(AnimTypeClass) +
		sizeof(BuildingClass) + sizeof(BuildingTypeClass) + sizeof(BulletClass) + sizeof(BulletTypeClass) +
		sizeof(HouseClass) + sizeof(HouseTypeClass) + sizeof(InfantryClass) + sizeof(InfantryTypeClass) +
		sizeof(OverlayClass) + sizeof(OverlayTypeClass) + sizeof(SmudgeClass) + sizeof(SmudgeTypeClass) +
		sizeof(TeamClass) + sizeof(TeamTypeClass) + sizeof(TemplateClass) + sizeof(TemplateTypeClass) +
		sizeof(TerrainClass) + sizeof(TerrainTypeClass) + sizeof(UnitClass) + sizeof(UnitTypeClass) +
		sizeof(MouseClass) + sizeof(CellClass) + sizeof(FactoryClass) + sizeof(BaseClass) +
		sizeof(LayerClass) + sizeof(BriefingText) + sizeof(Waypoint)));
}
