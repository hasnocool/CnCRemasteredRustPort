// Registry + stub leaf implementations for TD IOOBJ.CPP. Translated
// with the unit: both halves run this exact closure, so the
// differential harness compares the module's own pointer-coding
// logic.
#include "ioobjstub.h"

static ObjectClass *RegObjects[128];
static TechnoClass *RegTechnos[128];
static FootClass *RegInfantry[128];
static FootClass *RegUnits[128];
static FootClass *RegAircraft[128];
static BuildingClass *RegBuildings[128];
static AnimClass *RegAnims[128];
static TeamClass *RegTeams[128];
static TeamTypeClass *RegTeamTypes[128];
static TriggerClass *RegTriggers[128];
static TechnoTypeClass *RegTypes[128];
static HouseClass *RegHouses[16];
static int RegKinds[128];
static int CheckPtrCalls = 0;

FactoryListClass Factories;
TriggerListStub HouseTriggers[16];

FileClass::FileClass(void) : Data(NULL), Cap(0), Len(0), Pos(0) {}
FileClass::FileClass(unsigned char *data, int cap) : Data(data), Cap(cap), Len(0), Pos(0) {}

int FileClass::Read(void *buf, int len)
{
	if (!Data || len <= 0) {
		return(0);
	}
	int avail = Cap - Pos;
	int n = len < avail ? len : avail;
	if (n > 0 && buf) {
		memcpy(buf, Data + Pos, (size_t)n);
	}
	Pos += n;
	if (Pos > Len) {
		Len = Pos;
	}
	return(n);
}

int FileClass::Write(void const *buf, int len)
{
	if (!Data || len <= 0) {
		return(0);
	}
	int avail = Cap - Pos;
	int n = len < avail ? len : avail;
	if (n > 0 && buf) {
		memcpy(Data + Pos, buf, (size_t)n);
	}
	Pos += n;
	if (Pos > Len) {
		Len = Pos;
	}
	return(n);
}

bool Read_Object(void *ptr, int class_size, FileClass &file, bool has_vtable)
{
	(void)has_vtable;
	return(file.Read(ptr, class_size) == class_size);
}

bool Write_Object(void *ptr, int class_size, FileClass &file)
{
	return(file.Write(ptr, class_size) == class_size);
}

void Check_Ptr(void *ptr, char const *file, int line)
{
	(void)ptr;
	(void)file;
	(void)line;
	CheckPtrCalls++;
}

int CNC_IOObj_CheckPtrCount(void) { return(CheckPtrCalls); }

StageClass::StageClass(void) {}
void StageClass::Code_Pointers(void) {}
void StageClass::Decode_Pointers(void) {}
FlasherClass::FlasherClass(void) : StageClass() {}
DoorClass::DoorClass(void) : FlasherClass() {}
FlyClass::FlyClass(void) {}
FuseClass::FuseClass(void) {}

ObjectClass::ObjectClass(void) : Id(0), Next(NULL), Trigger(NULL) {}
TARGET ObjectClass::As_Target(void) const { return (TARGET)Id; }

MissionClass::MissionClass(void) : ObjectClass() {}
RadioClass::RadioClass(void) : MissionClass(), Radio(NULL) {}
CargoClass::CargoClass(void) : CargoHold(NULL) {}
HouseClass::HouseClass(void) : Class(NULL), ActLike(0), RemapColor(0), Credits(0), InitCalls(0) {}
void HouseClass::Init_Data(PlayerColorType color, HousesType house, int credits)
{
	(void)color;
	(void)house;
	(void)credits;
	InitCalls++;
}
HouseClass *HouseClass::As_Pointer(HousesType house)
{
	return RegHouses[house & 15];
}
HouseTypeClass::HouseTypeClass(void) : House(0) {}
static HouseTypeClass HouseTypePool[16];
HouseTypeClass &HouseTypeClass::As_Reference(HousesType house)
{
	int idx = (int)house & 15;
	HouseTypePool[idx].House = house;
	return(HouseTypePool[idx]);
}

TechnoClass::TechnoClass(void) : RadioClass(), CargoClass(), DoorClass(), House(NULL) {}
FootClass::FootClass(void) : TechnoClass(), Team(NULL), Member(NULL), IsActive(false) {}
DriveClass::DriveClass(void) : FootClass(), Class(NULL) {}
TurretClass::TurretClass(void) : DriveClass() {}
TarComClass::TarComClass(void) : TurretClass() {}
UnitClass::UnitClass(void) : TarComClass(), TiberiumUnloadRefinery(NULL) {}
InfantryClass::InfantryClass(void) : FootClass(), Class(NULL) {}
AircraftClass::AircraftClass(void) : FootClass(), FlyClass(), Class(NULL) {}
BuildingClass::BuildingClass(void) : TechnoClass(), Class(NULL), Factory(NULL) {}
BulletClass::BulletClass(void) : ObjectClass(), FlyClass(), FuseClass(), Class(NULL), Payback(NULL) {}
AnimClass::AnimClass(void) : ObjectClass(), StageClass(), Class(NULL), Object(NULL), VirtualAnim(NULL) {}
OverlayClass::OverlayClass(void) : ObjectClass(), Class(NULL) {}
SmudgeClass::SmudgeClass(void) : ObjectClass(), Class(NULL) {}
TemplateClass::TemplateClass(void) : ObjectClass(), Class(NULL) {}
TerrainClass::TerrainClass(void) : ObjectClass(), StageClass(), Class(NULL) {}
FactoryClass::FactoryClass(void) : StageClass(), Object(NULL), House(NULL) {}

FactoryListClass::FactoryListClass(void)
{
	for (int i = 0; i < 64; i++) {
		Pool[i] = NULL;
	}
}
int FactoryListClass::ID(FactoryClass *ptr)
{
	for (int i = 0; i < 64; i++) {
		if (Pool[i] == ptr) {
			return(i);
		}
	}
	return(-1);
}
FactoryClass *FactoryListClass::Raw_Ptr(int id)
{
	if (id < 0 || id >= 64) {
		return(NULL);
	}
	return(Pool[id]);
}

TeamClass::TeamClass(void) : Id(0), Class(NULL), House(NULL), Member(NULL) {}
TARGET TeamClass::As_Target(void) const { return (TARGET)Id; }
TechnoTypeClass::TechnoTypeClass(void) : Id(0), Type(0) {}
TARGET TechnoTypeClass::As_Target(void) const { return (TARGET)Id; }
TeamTypeClass::TeamTypeClass(void) : Id(0), ClassCount(0) {
	for (int i = 0; i < 5; i++) { Class[i] = NULL; }
}
TARGET TeamTypeClass::As_Target(void) const { return (TARGET)Id; }
TriggerClass::TriggerClass(void) : Id(0), Team(NULL), House(HOUSE_NONE) {}
TARGET TriggerClass::As_Target(void) const { return (TARGET)Id; }

TriggerListStub::TriggerListStub(void) : Count(0) {
	for (int i = 0; i < 64; i++) { Items[i] = NULL; }
}
void TriggerListStub::Add(TriggerClass *ptr)
{
	if (Count < 64) {
		Items[Count++] = ptr;
	}
}

#define DEFINE_TYPE_CLASS(Name, EnumType) \
	Name::Name(void) : Id(0), Type(0) {} \
	static Name Name##Pool[128]; \
	Name &Name::As_Reference(EnumType type) \
	{ \
		int idx = (int)type & 127; \
		Name##Pool[idx].Id = (int)type; \
		Name##Pool[idx].Type = (int)type; \
		return(Name##Pool[idx]); \
	}
DEFINE_TYPE_CLASS(AircraftTypeClass, AircraftType)
DEFINE_TYPE_CLASS(AnimTypeClass, AnimType)
DEFINE_TYPE_CLASS(BuildingTypeClass, StructType)
DEFINE_TYPE_CLASS(BulletTypeClass, BulletType)
DEFINE_TYPE_CLASS(InfantryTypeClass, InfantryType)
DEFINE_TYPE_CLASS(OverlayTypeClass, OverlayType)
DEFINE_TYPE_CLASS(SmudgeTypeClass, SmudgeType)
DEFINE_TYPE_CLASS(TemplateTypeClass, TemplateType)
DEFINE_TYPE_CLASS(TerrainTypeClass, TerrainType)
DEFINE_TYPE_CLASS(UnitTypeClass, UnitType)

TimerStub::TimerStub(void) : StopCalls(0), StartCalls(0) {}
void TimerStub::Stop(void) { StopCalls++; }
void TimerStub::Start(void) { StartCalls++; }
ScoreClass::ScoreClass(void) : RealTime() {}

LayerClass::LayerClass(void) : ItemCount(0) { Clear(); }
int LayerClass::Count(void) const { return ItemCount; }
ObjectClass *&LayerClass::operator[](int index) { return Items[index]; }
ObjectClass *LayerClass::operator[](int index) const { return Items[index]; }
void LayerClass::Add(ObjectClass *ptr) {
	if (ItemCount < 64) Items[ItemCount++] = ptr;
}
void LayerClass::Clear(void) {
	ItemCount = 0;
	for (int i = 0; i < 64; i++) { Items[i] = NULL; }
}

TechnoClass *As_Techno(TARGET target, bool) {
	return RegTechnos[target & 127];
}
ObjectClass *As_Object(TARGET target, bool) {
	return RegObjects[target & 127];
}
TechnoTypeClass *As_TechnoType(TARGET target) {
	return RegTypes[target & 127];
}
TARGET TechnoType_To_Target(TechnoTypeClass *ptr) {
	return ptr ? ptr->As_Target() : TARGET_NONE;
}
TechnoTypeClass *Target_To_TechnoType(TARGET target) {
	return RegTypes[target & 127];
}
TeamTypeClass *As_TeamType(TARGET target) {
	return RegTeamTypes[target & 127];
}
TeamClass *As_Team(TARGET target, bool) {
	return RegTeams[target & 127];
}
FootClass *As_Infantry(TARGET target, bool) {
	return RegInfantry[target & 127];
}
FootClass *As_Unit(TARGET target, bool) {
	return RegUnits[target & 127];
}
FootClass *As_Aircraft(TARGET target, bool) {
	return RegAircraft[target & 127];
}
AnimClass *As_Animation(TARGET target, bool) {
	return RegAnims[target & 127];
}
BuildingClass *As_Building(TARGET target, bool) {
	return RegBuildings[target & 127];
}
TriggerClass *As_Trigger(TARGET target, bool) {
	return RegTriggers[target & 127];
}
int Target_Kind(TARGET target) {
	return RegKinds[target & 127];
}

void CNC_IOObj_RegisterObject(ObjectClass *ptr) {
	if (ptr) RegObjects[ptr->Id & 127] = ptr;
}
void CNC_IOObj_RegisterTechno(TechnoClass *ptr) {
	if (ptr) { RegTechnos[((ObjectClass *)ptr)->Id & 127] = ptr; RegObjects[((ObjectClass *)ptr)->Id & 127] = (ObjectClass *)ptr; }
}
void CNC_IOObj_RegisterFoot(FootClass *ptr) {
	if (ptr) CNC_IOObj_RegisterTechno((TechnoClass *)ptr);
}
void CNC_IOObj_RegisterInfantry(FootClass *ptr) {
	if (ptr) { RegInfantry[ptr->Id & 127] = ptr; RegKinds[ptr->Id & 127] = KIND_INFANTRY; CNC_IOObj_RegisterFoot(ptr); }
}
void CNC_IOObj_RegisterUnit(FootClass *ptr) {
	if (ptr) { RegUnits[ptr->Id & 127] = ptr; RegKinds[ptr->Id & 127] = KIND_UNIT; CNC_IOObj_RegisterFoot(ptr); }
}
void CNC_IOObj_RegisterAircraft(FootClass *ptr) {
	if (ptr) { RegAircraft[ptr->Id & 127] = ptr; RegKinds[ptr->Id & 127] = KIND_AIRCRAFT; CNC_IOObj_RegisterFoot(ptr); }
}
void CNC_IOObj_RegisterBuilding(BuildingClass *ptr) {
	if (ptr) { RegBuildings[ptr->Id & 127] = ptr; RegKinds[ptr->Id & 127] = KIND_BUILDING; CNC_IOObj_RegisterTechno((TechnoClass *)ptr); }
}
void CNC_IOObj_RegisterAnim(AnimClass *ptr) {
	if (ptr) { RegAnims[ptr->Id & 127] = ptr; RegKinds[ptr->Id & 127] = KIND_ANIM; CNC_IOObj_RegisterObject((ObjectClass *)ptr); }
}
void CNC_IOObj_RegisterTeam(TeamClass *ptr) {
	if (ptr) RegTeams[ptr->Id & 127] = ptr;
}
void CNC_IOObj_RegisterTeamType(TeamTypeClass *ptr) {
	if (ptr) RegTeamTypes[ptr->Id & 127] = ptr;
}
void CNC_IOObj_RegisterTrigger(TriggerClass *ptr) {
	if (ptr) RegTriggers[ptr->Id & 127] = ptr;
}
void CNC_IOObj_RegisterTechnoType(TechnoTypeClass *ptr) {
	if (ptr) RegTypes[ptr->Id & 127] = ptr;
}
void CNC_IOObj_RegisterHouse(int index, HouseClass *ptr) {
	RegHouses[index & 15] = ptr;
}
int CNC_IOObj_HouseIndex(HouseClass *ptr) {
	for (int i = 0; i < 16; i++) {
		if (RegHouses[i] == ptr) {
			return(i);
		}
	}
	return(-1);
}
void CNC_IOObj_ResetRegistry(void) {
	for (int i = 0; i < 128; i++) {
		RegObjects[i] = NULL;
		RegTechnos[i] = NULL;
		RegInfantry[i] = NULL;
		RegUnits[i] = NULL;
		RegAircraft[i] = NULL;
		RegBuildings[i] = NULL;
		RegAnims[i] = NULL;
		RegTeams[i] = NULL;
		RegTeamTypes[i] = NULL;
		RegTriggers[i] = NULL;
		RegTypes[i] = NULL;
		RegKinds[i] = 0;
	}
	for (int i = 0; i < 16; i++) {
		RegHouses[i] = NULL;
		HouseTriggers[i].Count = 0;
		for (int j = 0; j < 64; j++) { HouseTriggers[i].Items[j] = NULL; }
	}
	for (int i = 0; i < 64; i++) { Factories.Pool[i] = NULL; }
	CheckPtrCalls = 0;
}
int CNC_IOObj_TriggerCount(int house) {
	if (house < 0 || house >= 16) {
		return(0);
	}
	return(HouseTriggers[house].Count);
}
TriggerClass *CNC_IOObj_TriggerAt(int house, int index) {
	if (house < 0 || house >= 16 || index < 0 || index >= HouseTriggers[house].Count) {
		return(NULL);
	}
	return(HouseTriggers[house].Items[index]);
}

void DoorClass::Code_Pointers(void) {}
void DoorClass::Decode_Pointers(void) {}
