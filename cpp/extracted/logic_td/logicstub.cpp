#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The behaviour `logic.cpp`'s closure carries -- fixture recorders, not the
// game.
//
// `LOGIC.CPP:120-260` is the module: crate regeneration, team/object AI,
// the second house-scan pass, map logic, factory AI and the house AI dispatch.
// The object model calls it makes are the closure declared in `logicstub.h`.
// This file supplies them for the C++ side of the differential harness,
// recording what was asked for so the Rust side can be compared against it
// without a game, a screen, or a scenario.
//
// The record layout is repeated verbatim in `cpp/harness/logic_td_diff.cpp`
// and in `rust/cnc_logic_td/src/lib.rs`; the accessor is a plain C symbol.
#include "logic.h"

struct CNC_Logic_Record {
	int TeamAICalls;
	int TeamAI[16];

	int ObjectAICalls;
	int ObjectAI[32];

	int CrateCalls;
	int MapLogicCalls;

	int FactoryAICalls;
	int FactoryAI[16];

	int HouseAICalls;
	int HouseAI[16];

	int RandomCalls;
	int RandomLow[8];
	int RandomHigh[8];

	int EventCalls;
	int Event[64];
};

static CNC_Logic_Record Record;

static void RecordEvent(int kind, int id)
{
	if (Record.EventCalls < 64) {
		Record.Event[Record.EventCalls] = (kind << 16) | (id & 0xFFFF);
	}
	Record.EventCalls++;
}

/* `EXTERNS.H:91-92,112,123/125,141-154`. */
GameType GameToPlay = GAME_NORMAL;
bool CrateMaker = false;
MapClass Map;
cnc_long Frame = 0;
TCountDownTimerClass CrateTimer;
TFixedIHeapClass<UnitClass> Units;
TFixedIHeapClass<InfantryClass> Infantry;
TFixedIHeapClass<AircraftClass> Aircraft;
TFixedIHeapClass<BuildingClass> Buildings;
TFixedIHeapClass<TeamClass> Teams;
TFixedIHeapClass<FactoryClass> Factories;

/* Fixture state the harness owns. */
static HouseClass HouseStore[HOUSE_COUNT];
static bool HousePresent[HOUSE_COUNT];
static int FixtureRandom = 0;
static LogicClass *ActiveLogic = 0;
static int RemoveOnAI = -1;

ObjectClass::ObjectClass(void)
{
	IsLocked = 0;
	IsDiscoveredByPlayer = 0;
	IsInLimbo = 0;
	IsRecentlyCreated = 0;
	House = 0;
	Class = 0;
	FixtureId = -1;
}

void ObjectClass::AI(void)
{
	if (Record.ObjectAICalls < 32) {
		Record.ObjectAI[Record.ObjectAICalls] = FixtureId;
	}
	Record.ObjectAICalls++;
	RecordEvent(2, FixtureId);

	/* The deleted-object correction in `LogicClass::AI` is observable only if
	** an object can remove itself during its own AI. This is the fixture's
	** stand-in for the game's destructor. */
	if (FixtureId == RemoveOnAI && ActiveLogic != 0) {
		for (int index = 0; index < ActiveLogic->ActiveCount; index++) {
			if (ActiveLogic->Items[index] == this) {
				for (int i = index; i < ActiveLogic->ActiveCount - 1; i++) {
					ActiveLogic->Items[i] = ActiveLogic->Items[i+1];
				}
				ActiveLogic->ActiveCount--;
				break;
			}
		}
	}
}

void TeamClass::AI(void)
{
	if (Record.TeamAICalls < 16) {
		Record.TeamAI[Record.TeamAICalls] = FixtureId;
	}
	Record.TeamAICalls++;
	RecordEvent(1, FixtureId);
}

void FactoryClass::AI(void)
{
	if (Record.FactoryAICalls < 16) {
		Record.FactoryAI[Record.FactoryAICalls] = FixtureId;
	}
	Record.FactoryAICalls++;
	RecordEvent(5, FixtureId);
}

HouseClass::HouseClass(void)
{
	IsActive = 0;
	IsHuman = 0;
	NewUScan = 0;
	NewActiveUScan = 0;
	NewIScan = 0;
	NewActiveIScan = 0;
	NewAScan = 0;
	NewActiveAScan = 0;
	NewBScan = 0;
	NewActiveBScan = 0;
	FixtureId = -1;
}

void HouseClass::AI(void)
{
	if (Record.HouseAICalls < 16) {
		Record.HouseAI[Record.HouseAICalls] = FixtureId;
	}
	Record.HouseAICalls++;
	RecordEvent(6, FixtureId);
}

HouseClass *HouseClass::As_Pointer(HousesType house)
{
	int index = (int)house;
	if (index < 0 || index >= HOUSE_COUNT) {
		return(0);
	}
	return(HousePresent[index] ? &HouseStore[index] : 0);
}

void HouseClass::Recalc_Attributes(void)
{
}

int MapClass::Place_Random_Crate(void)
{
	Record.CrateCalls++;
	RecordEvent(3, 0);
	return(true);
}

void MapClass::Logic(void)
{
	Record.MapLogicCalls++;
	RecordEvent(4, 0);
}

int IRandom(int minval, int maxval)
{
	if (Record.RandomCalls < 8) {
		Record.RandomLow[Record.RandomCalls] = minval;
		Record.RandomHigh[Record.RandomCalls] = maxval;
	}
	Record.RandomCalls++;
	RecordEvent(7, FixtureRandom);
	return(FixtureRandom);
}

extern "C" const CNC_Logic_Record *CNC_LogicCpp_Record(void)
{
	return(&Record);
}

extern "C" void CNC_LogicCpp_Reset(void)
{
	Record = CNC_Logic_Record();
	GameToPlay = GAME_NORMAL;
	CrateMaker = false;
	Frame = 0;
	CrateTimer = 0;
	FixtureRandom = 0;
	ActiveLogic = 0;
	RemoveOnAI = -1;

	Units.ActiveCount = 0;
	Infantry.ActiveCount = 0;
	Aircraft.ActiveCount = 0;
	Buildings.ActiveCount = 0;
	Teams.ActiveCount = 0;
	Factories.ActiveCount = 0;

	for (int index = 0; index < HOUSE_COUNT; index++) {
		HouseStore[index] = HouseClass();
		HousePresent[index] = false;
	}
}

extern "C" void CNC_LogicCpp_Set_Game(int game)
{
	GameToPlay = (GameType)game;
}

extern "C" void CNC_LogicCpp_Set_CrateMaker(int on)
{
	CrateMaker = on != 0;
}

extern "C" void CNC_LogicCpp_Set_Frame(int frame)
{
	Frame = frame;
}

extern "C" void CNC_LogicCpp_Set_CrateTimer(int delay)
{
	CrateTimer = delay;
}

extern "C" void CNC_LogicCpp_Set_Random(int value)
{
	FixtureRandom = value;
}

extern "C" void CNC_LogicCpp_Set_Remove_On_AI(int id)
{
	RemoveOnAI = id;
}

extern "C" void CNC_LogicCpp_Set_Active_Logic(LogicClass *logic)
{
	ActiveLogic = logic;
}

extern "C" void CNC_LogicCpp_Set_House(int house, int present, int active, int human)
{
	if (house < 0 || house >= HOUSE_COUNT) {
		return;
	}
	HousePresent[house] = present != 0;
	HouseStore[house].FixtureId = house;
	HouseStore[house].IsActive = active != 0;
	HouseStore[house].IsHuman = human != 0;
}

extern "C" cnc_ulong CNC_LogicCpp_House_Scan(int house, int which)
{
	if (house < 0 || house >= HOUSE_COUNT) {
		return(0);
	}
	HouseClass &pointer = HouseStore[house];
	switch (which) {
		case 0: return(pointer.NewUScan);
		case 1: return(pointer.NewActiveUScan);
		case 2: return(pointer.NewIScan);
		case 3: return(pointer.NewActiveIScan);
		case 4: return(pointer.NewAScan);
		case 5: return(pointer.NewActiveAScan);
		case 6: return(pointer.NewBScan);
		default: return(pointer.NewActiveBScan);
	}
}

extern "C" cnc_long CNC_LogicCpp_Timer_Value(void)
{
	return(CrateTimer.Time());
}
