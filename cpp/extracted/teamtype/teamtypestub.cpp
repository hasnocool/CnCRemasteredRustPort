#include "teamtype.h"
int ScenarioInit = 0;
int NewINIFormat = 0;
static int RandomPickValue = 0;
static bool RandomPickSet = false;
void CNC_RandomPick_Set(int v) { RandomPickValue = v; RandomPickSet = true; }
int Random_Pick(int low, int high) {
	if (high < low) return low;
	int v = RandomPickSet ? RandomPickValue : low;
	if (v < low) v = low;
	if (v > high) v = high;
	return v;
}
// ---- type tables (narrowed to reached names) ----
static InfantryTypeClass const *InfPtrs[INFANTRY_COUNT];
static UnitTypeClass const *UnitPtrs[UNIT_COUNT];
static VesselTypeClass const *VesselPtrs[VESSEL_COUNT];
static AircraftTypeClass const *AirPtrs[AIRCRAFT_COUNT];
static HouseTypeClass const *HousePtrs[HOUSE_COUNT];
static HouseClass HouseObjs[HOUSE_COUNT];
static bool TablesInit = false;
static void SetIni(char *dst, const char *src) { strncpy(dst, src, 9); dst[8]='\0'; }
static void InitTables(void) {
	if (TablesInit) return; TablesInit = true;
	static InfantryTypeClass inf[INFANTRY_COUNT];
	static const char *inames[INFANTRY_COUNT] = {"E1","E2","E3","E4","ENGY","TANY","SPY","THIEF","MEDIC","GENERAL","DOG","C1","C2","C3","C4","C5","C6","C7","C8","C9","C10","EINSTEIN","DELPHI","CHAN"};
	for (int i = 0; i < INFANTRY_COUNT; i++) { inf[i].Type = (InfantryType)i; inf[i].IRTTI = RTTI_INFANTRYTYPE; inf[i].IType = i; SetIni(inf[i].IniName, inames[i]); InfPtrs[i] = &inf[i]; }
	static UnitTypeClass unt[UNIT_COUNT];
	static const char *unames[UNIT_COUNT] = {"HTNK","MTNK","MTNK2","LTNK","APC","MINELAY","JEEP","HARV","ARTY","MRJ","MGG","MCV","V2RL","TRUCK"};
	for (int i = 0; i < UNIT_COUNT; i++) { unt[i].Type = (UnitType)i; unt[i].IRTTI = RTTI_UNITTYPE; unt[i].IType = i; SetIni(unt[i].IniName, unames[i]); UnitPtrs[i] = &unt[i]; }
	static VesselTypeClass ves[VESSEL_COUNT];
	static const char *vnames[VESSEL_COUNT] = {"SS","DD","CA","TRAN","PT"};
	for (int i = 0; i < VESSEL_COUNT; i++) { ves[i].Type = (VesselType)i; ves[i].IRTTI = RTTI_VESSELTYPE; ves[i].IType = i; SetIni(ves[i].IniName, vnames[i]); VesselPtrs[i] = &ves[i]; }
	static AircraftTypeClass air[AIRCRAFT_COUNT];
	static const char *anames[AIRCRAFT_COUNT] = {"TRAN","BADGER","U2","MIG","YAK","LONGBOW","HIND"};
	for (int i = 0; i < AIRCRAFT_COUNT; i++) { air[i].Type = (AircraftType)i; air[i].IRTTI = RTTI_AIRCRAFTTYPE; air[i].IType = i; SetIni(air[i].IniName, anames[i]); AirPtrs[i] = &air[i]; }
	static HouseTypeClass ht[HOUSE_COUNT];
	static const char *hnames[HOUSE_COUNT] = {"Spain","Greece","USSR","England","Ukraine","Germany","France","Turkey","GoodGuy","BadGuy","Neutral","Special","Multi1","Multi2","Multi3","Multi4","Multi5","Multi6","Multi7","Multi8"};
	for (int i = 0; i < HOUSE_COUNT; i++) { ht[i].House = (HousesType)i; ht[i].IniName = hnames[i]; HousePtrs[i] = &ht[i]; HouseObjs[i].Class = &ht[i]; }
}
InfantryType InfantryTypeClass::From_Name(char const *name) {
	InitTables();
	if (name) for (InfantryType t = INFANTRY_FIRST; t < INFANTRY_COUNT; t++) if (stricmp(InfPtrs[t]->IniName, name) == 0) return t;
	return INFANTRY_NONE;
}
InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType t) { InitTables(); return *InfPtrs[t]; }
UnitType UnitTypeClass::From_Name(char const *name) {
	InitTables();
	if (name) for (UnitType t = UNIT_FIRST; t < UNIT_COUNT; t++) if (stricmp(UnitPtrs[t]->IniName, name) == 0) return t;
	return UNIT_NONE;
}
UnitTypeClass const & UnitTypeClass::As_Reference(UnitType t) { InitTables(); return *UnitPtrs[t]; }
VesselType VesselTypeClass::From_Name(char const *name) {
	InitTables();
	if (name) for (VesselType t = VESSEL_FIRST; t < VESSEL_COUNT; t++) if (stricmp(VesselPtrs[t]->IniName, name) == 0) return t;
	return VESSEL_NONE;
}
VesselTypeClass const & VesselTypeClass::As_Reference(VesselType t) { InitTables(); return *VesselPtrs[t]; }
AircraftType AircraftTypeClass::From_Name(char const *name) {
	InitTables();
	if (name) for (AircraftType t = AIRCRAFT_FIRST; t < AIRCRAFT_COUNT; t++) if (stricmp(AirPtrs[t]->IniName, name) == 0) return t;
	return AIRCRAFT_NONE;
}
AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType t) { InitTables(); return *AirPtrs[t]; }
HousesType HouseTypeClass::From_Name(char const *name) {
	InitTables();
	if (name) for (HousesType h = HOUSE_FIRST; h < HOUSE_COUNT; h++) if (stricmp(HousePtrs[h]->IniName, name) == 0) return h;
	return HOUSE_NONE;
}
HouseTypeClass const & HouseTypeClass::As_Reference(HousesType h) { InitTables(); return *HousePtrs[h]; }
HouseClass * HouseClass::As_Pointer(HousesType h) { InitTables(); if ((int)h < 0 || (int)h >= HOUSE_COUNT) return 0; return &HouseObjs[h]; }
// ---- TeamClass recorder ----
static void *RecA[64]; static void *RecB[64]; static int RecCount = 0;
void CNC_Team_Record(int kind, void *a, void *b) { (void)kind; if (RecCount < 64) { RecA[RecCount] = a; RecB[RecCount] = b; RecCount++; } }
int CNC_Team_Record_Count(void) { return RecCount; }
void *CNC_Team_Record_A(int i) { return RecA[i]; }
void *CNC_Team_Record_B(int i) { return RecB[i]; }
TeamClass::TeamClass(TeamTypeClass const *cls, HouseClass *house) : Class(cls), House(house) { CNC_Team_Record(1, (void*)this, (void*)cls); }
TeamClass::~TeamClass(void) { Teams.Unregister(this); }
// ---- TeamTypes heap ----
static TeamTypeClass HeapStorage[TEAMTYPE_MAX];
TeamTypeHeap::TeamTypeHeap(void) { for (int i = 0; i < TEAMTYPE_MAX; i++) { Active[i] = false; Slots[i] = &HeapStorage[i]; } }
void *TeamTypeHeap::Allocate(void) { for (int i = 0; i < TEAMTYPE_MAX; i++) if (!Active[i]) { Active[i] = true; return Slots[i]; } return 0; }
int TeamTypeHeap::Free(TeamTypeClass *p) { int id = ID(p); if (id >= 0) Active[id] = false; return 0; }
void TeamTypeHeap::Free_All(void) { for (int i = 0; i < TEAMTYPE_MAX; i++) Active[i] = false; }
int TeamTypeHeap::Count(void) const { int n = 0; for (int i = 0; i < TEAMTYPE_MAX; i++) if (Active[i]) n++; return n; }
TeamTypeClass *TeamTypeHeap::Ptr(int index) const { int n = -1; for (int i = 0; i < TEAMTYPE_MAX; i++) if (Active[i]) { n++; if (n == index) return Slots[i]; } return 0; }
int TeamTypeHeap::ID(TeamTypeClass const *p) const { for (int i = 0; i < TEAMTYPE_MAX; i++) if (Slots[i] == p) return i; return -1; }
TeamTypeHeap TeamTypes;
// ---- TriggerTypes heap ----
static TriggerTypeClass TriggerStorage[64];
TriggerTypeHeap::TriggerTypeHeap(void) { for (int i = 0; i < 64; i++) Slots[i] = &TriggerStorage[i]; }
TriggerTypeClass *TriggerTypeHeap::Ptr(int id) const { if (id < 0 || id >= 64) return 0; return Slots[id]; }
int TriggerTypeHeap::Logical_ID(TriggerCCPtr const & t) const { return t.ID; }
int TriggerTypeHeap::ID(TriggerTypeClass const *p) const { for (int i = 0; i < 64; i++) if (Slots[i] == p) return i; return -1; }
TriggerTypeHeap TriggerTypes;
TriggerTypeClass * As_TriggerType(TARGET a) { if (!Is_Target_TriggerType(a)) return 0; return TriggerTypes.Ptr((int)Target_Value(a)); }
int CNC_TriggerType_ID(TriggerTypeClass const *p) { return TriggerTypes.ID(p); }
// ---- Teams heap ----
void TeamHeap::Unregister(TeamClass *p) { for (int i = 0; i < ActiveCount; i++) if (P[i] == p) { for (int j = i; j + 1 < ActiveCount; j++) P[j] = P[j+1]; ActiveCount--; break; } }
TeamHeap Teams;
// ---- INI store ----
struct IniEntry { char Section[32]; char Entry[64]; char Value[512]; bool Used; };
static IniEntry IniStore[128];
static int FindIni(const char *s, const char *e) { for (int i = 0; i < 128; i++) if (IniStore[i].Used && strcmp(IniStore[i].Section, s) == 0 && strcmp(IniStore[i].Entry, e) == 0) return i; return -1; }
void CNC_INI_Set(const char *section, const char *entry, const char *value) {
	int idx = FindIni(section, entry);
	if (idx < 0) { for (int i = 0; i < 128; i++) if (!IniStore[i].Used) { idx = i; break; } }
	if (idx < 0) return;
	strncpy(IniStore[idx].Section, section, 31); IniStore[idx].Section[31] = '\0';
	strncpy(IniStore[idx].Entry, entry, 63); IniStore[idx].Entry[63] = '\0';
	strncpy(IniStore[idx].Value, value ? value : "", 511); IniStore[idx].Value[511] = '\0';
	IniStore[idx].Used = true;
}
void CNC_INI_ClearAll(void) { for (int i = 0; i < 128; i++) IniStore[i].Used = false; }
int CNC_INI_Count(void) { int n=0; for (int i=0;i<128;i++) if (IniStore[i].Used) n++; return n; }
const char *CNC_INI_Section(int i) { int n=-1; for (int j=0;j<128;j++) if (IniStore[j].Used) { n++; if (n==i) return IniStore[j].Section; } return ""; }
const char *CNC_INI_Entry(int i) { int n=-1; for (int j=0;j<128;j++) if (IniStore[j].Used) { n++; if (n==i) return IniStore[j].Entry; } return ""; }
const char *CNC_INI_Value(int i) { int n=-1; for (int j=0;j<128;j++) if (IniStore[j].Used) { n++; if (n==i) return IniStore[j].Value; } return ""; }
int CCINIClass::Entry_Count(char const *section) { int n=0; for (int i=0;i<128;i++) if (IniStore[i].Used && strcmp(IniStore[i].Section, section)==0) n++; return n; }
char const * CCINIClass::Get_Entry(char const *section, int index) { int n=-1; for (int j=0;j<128;j++) if (IniStore[j].Used && strcmp(IniStore[j].Section, section)==0) { n++; if (n==index) return IniStore[j].Entry; } return ""; }
bool CCINIClass::Get_String(char const *section, char const *entry, char const *def, char *buf, int len) {
	int idx = FindIni(section, entry);
	const char *v = idx >= 0 ? IniStore[idx].Value : (def ? def : "");
	if (buf && len > 0) { strncpy(buf, v, len - 1); buf[len - 1] = '\0'; }
	return idx >= 0;
}
void CCINIClass::Clear(char const *section) { for (int i=0;i<128;i++) if (IniStore[i].Used && strcmp(IniStore[i].Section, section)==0) IniStore[i].Used = false; }
bool CCINIClass::Put_String(char const *section, char const *entry, char const *value) { CNC_INI_Set(section, entry, value); return true; }
extern "C" int CNC_TeamType_RecType_Get(int i) { return RecCount > i ? 1 : 0; }
extern "C" void CNC_TeamType_RecReset(void) { RecCount = 0; }
extern "C" void CNC_TeamType_ScenarioInit_Set(int v) { ScenarioInit = v; }
extern "C" int CNC_TeamType_ScenarioInit_Get(void) { return ScenarioInit; }
extern "C" void CNC_TeamType_NewINIFormat_Set(int v) { NewINIFormat = v; }
extern "C" int CNC_TeamType_NewINIFormat_Get(void) { return NewINIFormat; }
extern "C" void CNC_TeamType_RandomPick_Set(int v) { CNC_RandomPick_Set(v); }
