#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Recorder/config TU for the reinf closure (Tiberian Dawn). Mirrors
// `rust/cnc_reinf_td/src/lib.rs` record for record.
#include "reinf.h"
#include <string.h>

MapClass Map = {};
SpecialStub Special = {};
GameType GameToPlay = GAME_NORMAL;
ScenStub Scen = {};
HouseClass * PlayerPtr = NULL;
int ScenarioInit = 0;
bool IsTanyaDead = false;
AircraftList Aircraft = {};

static CellClass CellTable[MAP_CELL_W * MAP_CELL_W] = {};
static TechnoTypeClass TypeTable[16] = {};
static AircraftTypeClass AirTypeTable[16] = {};
static UnitTypeClass UnitTypeTable[16] = {};
static HouseClass HouseTable[32] = {};
static HouseTypeClass HouseTypeTable[32] = {};
static bool HouseRegistered[32] = {};

struct ObjEntry {
	void * Ptr;
	int Kind; // 0 Foot 1 Aircraft 2 Unit 3 Building 4 Infantry
};
static ObjEntry ObjTable[32] = {};
static int ObjCount = 0;
static int CreateQueue[32] = {};
static int CreateQueueLen = 0;
static int CreateQueuePos = 0;
static AircraftClass * AircraftTable[16] = {};
static int AircraftCountReg = 0;

struct CNC_Reinf_Record {
	int TeamCtor_Calls;
	int TeamForceActive_Calls;
	int TeamAdd_Calls;
	int TeamAdd_Return;
	int TeamAdd_LastId;
	int CreateOneOf_Calls;
	int CreateOneOf_LastHouseId;
	int HouseAsPointer_Calls;
	int HouseAsPointer_LastHouse;
	int GetQuantity_Calls;
	int GetQuantity_LastStruct;
	int GetQuantity_Return;
	int MapCalcCell_Calls;
	int MapCalcCell_LastSource;
	int MapCalcCell_LastOrigin;
	int MapCalcCell_LastArg3;
	int MapCalcCell_LastSpeed;
	int MapCalcCell_Return;
	int MapInRadar_Calls;
	int MapInRadar_Return;
	int ExitObject_Calls;
	int ExitObject_Return;
	int Attach_Calls;
	int Attach_LastFootId;
	int Attach_LastThisId;
	int AssignMission_Calls;
	int AssignMission_LastMission;
	int AssignDest_Calls;
	unsigned AssignDest_LastTarget;
	int AssignTarget_Calls;
	unsigned AssignTarget_LastTarget;
	int Commence_Calls;
	int Unlimbo_Calls;
	unsigned Unlimbo_LastCoord;
	int Unlimbo_LastDir;
	int Unlimbo_Return;
	int CanEnter_Calls;
	int CanEnter_LastCell;
	int CanEnter_Return;
	int DeleteFoot_Calls;
	int DeleteTechno_Calls;
	int DeleteTeam_Calls;
	int DeleteTeamType_Calls;
	int Speak_Calls;
	int Speak_LastVox;
	unsigned Speak_LastCoord;
	int Speak_HouseNull;
	int RandomPick_Calls;
	int RandomPick_Return;
	int AircraftCount_Calls;
	int AircraftPtr_Calls;
	int TeamCtor_LastHouseId;
	int FindDockingBay_Calls;
	int FindDockingBay_LastStruct;
	int FindDockingBay_LastKeepOnly;
	int FindDockingBay_ReturnId;
	int DockingCoord_Calls;
	unsigned DockingCoord_Return;
	int GreatestThreat_Calls;
	int GreatestThreat_LastThreat;
	unsigned GreatestThreat_Return;
	int SetReinfDelay_Calls;
	cnc_long SetReinfDelay_LastDelay;
	int SomethingAttached_Calls;
	int SomethingAttached_Return;
	int CellGenerallyClear_Calls;
	int CellGenerallyClear_Return;
	int BuildingAsTarget_Calls;
	unsigned BuildingAsTarget_Return;
};

static CNC_Reinf_Record Record = {};

static int ObjIdOf(void const * ptr)
{
	if (!ptr) return -1;
	for (int i = 0; i < ObjCount; i++) {
		if (ObjTable[i].Ptr == ptr) return i;
	}
	return -1;
}

static int HouseIdOf(HouseClass const * house)
{
	if (!house) return -1;
	for (int i = 0; i < 32; i++) {
		if (&HouseTable[i] == house) return i;
	}
	return -1;
}

FootClass * TechnoTypeClass::Create_One_Of(HouseClass * house) const
{
	Record.CreateOneOf_Calls++;
	Record.CreateOneOf_LastHouseId = HouseIdOf(house);
	if (CreateQueuePos >= CreateQueueLen) return NULL;
	int id = CreateQueue[CreateQueuePos++];
	if (id < 0 || id >= ObjCount) return NULL;
	return (FootClass *)ObjTable[id].Ptr;
}

AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType type)
{
	return AirTypeTable[(int)type];
}

int HouseClass::Get_Quantity(StructType type) const
{
	Record.GetQuantity_Calls++;
	Record.GetQuantity_LastStruct = (int)type;
	return Record.GetQuantity_Return;
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	Record.HouseAsPointer_Calls++;
	Record.HouseAsPointer_LastHouse = (int)house;
	if ((int)house < 0 || (int)house >= 32 || !HouseRegistered[(int)house]) return NULL;
	return &HouseTable[(int)house];
}

TeamClass::TeamClass(TeamTypeClass const * teamtype, HouseClass * house)
{
	(void)teamtype;
	Record.TeamCtor_Calls++;
	Record.TeamCtor_LastHouseId = HouseIdOf(house);
}

void TeamClass::Force_Active(void)
{
	Record.TeamForceActive_Calls++;
}

bool TeamClass::Add(FootClass * foot)
{
	Record.TeamAdd_Calls++;
	Record.TeamAdd_LastId = ObjIdOf(foot);
	return Record.TeamAdd_Return != 0;
}

int TechnoClass::Exit_Object(TechnoClass * techno)
{
	(void)techno;
	Record.ExitObject_Calls++;
	return Record.ExitObject_Return;
}

void TechnoClass::Attach(FootClass * foot)
{
	Record.Attach_Calls++;
	Record.Attach_LastFootId = ObjIdOf(foot);
	Record.Attach_LastThisId = ObjIdOf(this);
}

void TechnoClass::Assign_Mission(MissionType mission)
{
	Record.AssignMission_Calls++;
	Record.AssignMission_LastMission = (int)mission;
}

void TechnoClass::Assign_Destination(TARGET target)
{
	Record.AssignDest_Calls++;
	Record.AssignDest_LastTarget = (unsigned)target;
}

void TechnoClass::Assign_Target(TARGET target)
{
	Record.AssignTarget_Calls++;
	Record.AssignTarget_LastTarget = (unsigned)target;
}

void TechnoClass::Commence(void)
{
	Record.Commence_Calls++;
}

bool TechnoClass::Unlimbo(COORDINATE coord, DirType dir)
{
	Record.Unlimbo_Calls++;
	Record.Unlimbo_LastCoord = (unsigned)coord;
	Record.Unlimbo_LastDir = (int)dir;
	return Record.Unlimbo_Return != 0;
}

MoveType TechnoClass::Can_Enter_Cell(CELL cell, FacingType facing)
{
	(void)facing;
	Record.CanEnter_Calls++;
	Record.CanEnter_LastCell = (int)cell;
	return (MoveType)Record.CanEnter_Return;
}

void FootClass::operator delete(void * ptr)
{
	Record.DeleteFoot_Calls++;
	::operator delete(ptr);
}

void TechnoClass::operator delete(void * ptr)
{
	Record.DeleteTechno_Calls++;
	::operator delete(ptr);
}

void TeamClass::operator delete(void * ptr)
{
	Record.DeleteTeam_Calls++;
	::operator delete(ptr);
}

void TeamTypeClass::operator delete(void * ptr)
{
	Record.DeleteTeamType_Calls++;
	::operator delete(ptr);
}

CellClass * CellClass::Adjacent_Cell(FacingType facing) const
{
	int idx = (int)(this - CellTable);
	int x = Cell_X((CELL)idx);
	int y = Cell_Y((CELL)idx);
	int nx = x;
	int ny = y;
	switch ((int)facing) {
		case FACING_N: ny -= 1; break;
		case FACING_NE: ny -= 1; nx += 1; break;
		case FACING_E: nx += 1; break;
		case FACING_SE: ny += 1; nx += 1; break;
		case FACING_S: ny += 1; break;
		case FACING_SW: ny += 1; nx -= 1; break;
		case FACING_W: nx -= 1; break;
		case FACING_NW: ny -= 1; nx -= 1; break;
		default: break;
	}
	if (nx < 0 || ny < 0 || nx >= MAP_CELL_W || ny >= MAP_CELL_W) return NULL;
	return &CellTable[ny * MAP_CELL_W + nx];
}

CellClass & MapClass::operator[](CELL cell)
{
	if (cell < 0 || cell >= MAP_CELL_W * MAP_CELL_W) cell = 0;
	return CellTable[(int)cell];
}

CELL MapClass::Calculated_Cell(SourceType source, HousesType house)
{
	Record.MapCalcCell_Calls++;
	Record.MapCalcCell_LastSource = (int)source;
	Record.MapCalcCell_LastOrigin = (int)house;
	Record.MapCalcCell_LastArg3 = -99;
	Record.MapCalcCell_LastSpeed = -99;
	return (CELL)Record.MapCalcCell_Return;
}

bool CellClass::Is_Generally_Clear(void)
{
	Record.CellGenerallyClear_Calls++;
	return Record.CellGenerallyClear_Return != 0;
}

UnitTypeClass const & UnitTypeClass::As_Reference(UnitType type)
{
	int index = (int)type;
	if (index < 0 || index >= 16) index = 0;
	return UnitTypeTable[index];
}

BuildingClass const * AircraftClass::Find_Docking_Bay(StructType type, bool keeponly) const
{
	Record.FindDockingBay_Calls++;
	Record.FindDockingBay_LastStruct = (int)type;
	Record.FindDockingBay_LastKeepOnly = keeponly ? 1 : 0;
	int id = Record.FindDockingBay_ReturnId;
	if (id < 0 || id >= ObjCount) return NULL;
	return (BuildingClass const *)ObjTable[id].Ptr;
}

COORDINATE BuildingClass::Docking_Coord(void) const
{
	Record.DockingCoord_Calls++;
	return (COORDINATE)Record.DockingCoord_Return;
}

TARGET BuildingClass::As_Target(void) const
{
	Record.BuildingAsTarget_Calls++;
	return (TARGET)Record.BuildingAsTarget_Return;
}

bool AircraftClass::Is_Something_Attached(void) const
{
	Record.SomethingAttached_Calls++;
	return Record.SomethingAttached_Return != 0;
}

TARGET AircraftClass::Greatest_Threat(int threat)
{
	Record.GreatestThreat_Calls++;
	Record.GreatestThreat_LastThreat = threat;
	return (TARGET)Record.GreatestThreat_Return;
}

void AircraftClass::Set_Reinforcement_Delay(cnc_long delay)
{
	Record.SetReinfDelay_Calls++;
	Record.SetReinfDelay_LastDelay = delay;
}

bool MapClass::In_Radar(CELL cell) const
{
	(void)cell;
	Record.MapInRadar_Calls++;
	return Record.MapInRadar_Return != 0;
}

int AircraftList::Count(void) const
{
	Record.AircraftCount_Calls++;
	return AircraftCountReg;
}

AircraftClass * AircraftList::Ptr(int index) const
{
	Record.AircraftPtr_Calls++;
	if (index < 0 || index >= AircraftCountReg) return NULL;
	return AircraftTable[index];
}

DirType Random_Pick(DirType low, DirType high)
{
	(void)low;
	(void)high;
	Record.RandomPick_Calls++;
	return (DirType)Record.RandomPick_Return;
}

void Speak(int vox, HouseClass * house, COORDINATE coord)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = vox;
	Record.Speak_LastCoord = (unsigned)coord;
	Record.Speak_HouseNull = house ? 0 : 1;
}

extern "C" {

void CNC_Reinf_Record_Reset(void)
{
	CNC_Reinf_Record empty = {};
	empty.TeamAdd_Return = 1;
	empty.ExitObject_Return = 2;
	empty.Unlimbo_Return = 1;
	empty.CanEnter_Return = 0; // MOVE_OK
	empty.FindDockingBay_ReturnId = -1;
	empty.CellGenerallyClear_Return = 1;
	Record = empty;
	ObjCount = 0;
	CreateQueueLen = 0;
	CreateQueuePos = 0;
	AircraftCountReg = 0;
	for (int i = 0; i < 32; i++) HouseRegistered[i] = false;
	PlayerPtr = NULL;
	ScenarioInit = 0;
	Map.MapCellX = 0;
	Map.MapCellY = 0;
	Map.MapCellWidth = 0;
	Map.MapCellHeight = 0;
	Special.ModernBalance = 0;
	GameToPlay = GAME_NORMAL;
	IsTanyaDead = false;
	memset(&Scen, 0, sizeof Scen);
	for (int i = 0; i < MAP_CELL_W * MAP_CELL_W; i++) {
		CellTable[i].BuildingPtr = NULL;
		CellTable[i].UnitPtr = NULL;
	}
}

const CNC_Reinf_Record *CNC_Reinf_Record_Get(void)
{
	return &Record;
}

int CNC_Reinf_NewObject(int kind, int rtti)
{
	void * ptr = NULL;
	switch (kind) {
		case 1: ptr = new AircraftClass(); break;
		case 2: ptr = new UnitClass(); break;
		case 3: ptr = new BuildingClass(); break;
		case 4: ptr = new InfantryClass(); break;
		default: ptr = new FootClass(); break;
	}
	((ObjectClass *)ptr)->RTTI = (RTTIType)rtti;
	((ObjectClass *)ptr)->Next = NULL;
	((ObjectClass *)ptr)->Strength = 0;
	int id = ObjCount++;
	ObjTable[id].Ptr = ptr;
	ObjTable[id].Kind = kind;
	return id;
}

void CNC_Reinf_SetNext(int id, int next_id)
{
	((ObjectClass *)ObjTable[id].Ptr)->Next =
		next_id >= 0 ? (ObjectClass *)ObjTable[next_id].Ptr : NULL;
}

void CNC_Reinf_SetStrength(int id, int value)
{
	((ObjectClass *)ObjTable[id].Ptr)->Strength = value;
}

void CNC_Reinf_SetIsALoaner(int id, int value)
{
	((TechnoClass *)ObjTable[id].Ptr)->IsALoaner = (unsigned)value;
}

int CNC_Reinf_GetIsALoaner(int id)
{
	return (int)((TechnoClass *)ObjTable[id].Ptr)->IsALoaner;
}

void CNC_Reinf_SetIsInitiated(int id, int value)
{
	((FootClass *)ObjTable[id].Ptr)->IsInitiated = (unsigned)value;
}

int CNC_Reinf_GetIsInitiated(int id)
{
	return (int)((FootClass *)ObjTable[id].Ptr)->IsInitiated;
}

void CNC_Reinf_SetType(int index, int maxpass, int speed, int transporter, int type_rtti)
{
	TypeTable[index].MaxPassengersValue = maxpass;
	TypeTable[index].Speed = (SpeedType)speed;
	TypeTable[index].IsTransporter = (unsigned)transporter;
	TypeTable[index].TypeRTTI = (RTTIType)type_rtti;
}

void CNC_Reinf_SetAircraftType(int index, int type, int maxpass, int speed, int transporter, int maxspeed, int fixedwing)
{
	AirTypeTable[index].Type = (AircraftType)type;
	AirTypeTable[index].MaxPassengersValue = maxpass;
	AirTypeTable[index].Speed = (SpeedType)speed;
	AirTypeTable[index].IsTransporter = (unsigned)transporter;
	AirTypeTable[index].TypeRTTI = RTTI_AIRCRAFTTYPE;
	AirTypeTable[index].MaxSpeed = maxspeed;
	AirTypeTable[index].IsFixedWing = (unsigned)fixedwing;
}

void CNC_Reinf_SetUnitType(int index, int type, int maxpass, int speed, int transporter)
{
	UnitTypeTable[index].Type = (UnitType)type;
	UnitTypeTable[index].MaxPassengersValue = maxpass;
	UnitTypeTable[index].Speed = (SpeedType)speed;
	UnitTypeTable[index].IsTransporter = (unsigned)transporter;
	UnitTypeTable[index].TypeRTTI = RTTI_UNITTYPE;
}

void CNC_Reinf_SetObjectTypePtr(int id, int type_index)
{
	((TechnoClass *)ObjTable[id].Ptr)->TypePtr = &TypeTable[type_index];
}

void CNC_Reinf_SetObjectAircraftClass(int id, int air_index)
{
	((AircraftClass *)ObjTable[id].Ptr)->Class = &AirTypeTable[air_index];
}

void CNC_Reinf_SetObjectUnitClass(int id, int unit_index)
{
	((UnitClass *)ObjTable[id].Ptr)->Class = &UnitTypeTable[unit_index];
}

void CNC_Reinf_SetObjectHouse(int id, int house_index)
{
	((TechnoClass *)ObjTable[id].Ptr)->House = &HouseTable[house_index];
}

void CNC_Reinf_SetIsOwnedByPlayer(int id, int value)
{
	((AircraftClass *)ObjTable[id].Ptr)->IsOwnedByPlayer = (unsigned)value;
}

void CNC_Reinf_SetPassenger(int id, int passenger)
{
	((AircraftClass *)ObjTable[id].Ptr)->Passenger = (InfantryType)passenger;
}

int CNC_Reinf_GetPassenger(int id)
{
	return (int)((AircraftClass *)ObjTable[id].Ptr)->Passenger;
}

void CNC_Reinf_QueueCreate(int id)
{
	CreateQueue[CreateQueueLen++] = id;
}

void CNC_Reinf_SetHouse(int index, int house, int edge, int is_player)
{
	HouseTypeTable[index].House = (HousesType)house;
	HouseTable[index].Class = &HouseTypeTable[index];
	HouseTable[index].Edge = (SourceType)edge;
	HouseTable[index].Control.Edge = (SourceType)edge;
	HouseRegistered[index] = true;
	if (is_player) PlayerPtr = &HouseTable[index];
}

void CNC_Reinf_SetWaypoint(int index, int value)
{
	Scen.Waypoint[index] = value;
}

void CNC_Reinf_SetCellBuilding(int cell, int object_id)
{
	CellTable[cell].BuildingPtr = object_id >= 0 ? (BuildingClass *)ObjTable[object_id].Ptr : NULL;
}

void CNC_Reinf_SetCellUnit(int cell, int object_id)
{
	CellTable[cell].UnitPtr = object_id >= 0 ? (UnitClass *)ObjTable[object_id].Ptr : NULL;
}

void CNC_Reinf_RegisterAircraft(int object_id)
{
	AircraftTable[AircraftCountReg++] = (AircraftClass *)ObjTable[object_id].Ptr;
}

void CNC_Reinf_SetIsTanyaDead(int value) { IsTanyaDead = value != 0; }
int CNC_Reinf_GetScenarioInit(void) { return ScenarioInit; }

void CNC_Reinf_SetTeamAddReturn(int value) { Record.TeamAdd_Return = value; }
void CNC_Reinf_SetGetQuantityReturn(int value) { Record.GetQuantity_Return = value; }
void CNC_Reinf_SetMapCalcCellReturn(int value) { Record.MapCalcCell_Return = value; }
void CNC_Reinf_SetMapInRadarReturn(int value) { Record.MapInRadar_Return = value; }
void CNC_Reinf_SetExitObjectReturn(int value) { Record.ExitObject_Return = value; }
void CNC_Reinf_SetUnlimboReturn(int value) { Record.Unlimbo_Return = value; }
void CNC_Reinf_SetCanEnterReturn(int value) { Record.CanEnter_Return = value; }
void CNC_Reinf_SetRandomPickReturn(int value) { Record.RandomPick_Return = value; }
void CNC_Reinf_SetFindDockingBayReturn(int value) { Record.FindDockingBay_ReturnId = value; }
void CNC_Reinf_SetDockingCoordReturn(unsigned value) { Record.DockingCoord_Return = value; }
void CNC_Reinf_SetGreatestThreatReturn(unsigned value) { Record.GreatestThreat_Return = value; }
void CNC_Reinf_SetSomethingAttachedReturn(int value) { Record.SomethingAttached_Return = value; }
void CNC_Reinf_SetCellGenerallyClearReturn(int value) { Record.CellGenerallyClear_Return = value; }
void CNC_Reinf_SetBuildingAsTargetReturn(unsigned value) { Record.BuildingAsTarget_Return = value; }
void CNC_Reinf_SetMapCellBounds(int x, int y, int w, int h)
{
	Map.MapCellX = x;
	Map.MapCellY = y;
	Map.MapCellWidth = w;
	Map.MapCellHeight = h;
}
void CNC_Reinf_SetSpecialModernBalance(int value) { Special.ModernBalance = (unsigned)value; }
void CNC_Reinf_SetGameToPlay(int value) { GameToPlay = (GameType)value; }

void *CNC_Reinf_ObjPtr(int id)
{
	return ObjTable[id].Ptr;
}

TechnoTypeClass const *CNC_Reinf_TypePtr(int index)
{
	return &TypeTable[index];
}

UnitTypeClass const *CNC_Reinf_UnitTypePtr(int index)
{
	return &UnitTypeTable[index];
}

AircraftTypeClass const *CNC_Reinf_AirTypePtr(int index)
{
	return &AirTypeTable[index];
}

HouseClass *CNC_Reinf_HousePtr(int index)
{
	return &HouseTable[index];
}

int CNC_Reinf_ObjNextId(int id)
{
	ObjectClass * next = ((ObjectClass *)ObjTable[id].Ptr)->Next;
	return ObjIdOf(next);
}

} /* extern "C" */
