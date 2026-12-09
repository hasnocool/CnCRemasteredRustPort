// The behaviour `logic.cpp`'s closure carries -- fixture recorders, not the
// game.
//
// `REDALERT/LOGIC.CPP` is the module: the mission-timer voice reminders, the
// trigger scan, shadow growth, team/object AI, the time-quake damage pass, map
// logic, factory AI, the house scan and the trigger-list purge. The object
// model calls it makes are the closure declared in `logicstub.h`. This file
// supplies them for the C++ side of the differential harness, recording what
// was asked for so the Rust side can be compared against it without a game, a
// screen, or a scenario.
//
// The record layout is repeated verbatim in `cpp/harness/logic_diff.cpp` and in
// `rust/cnc_logic/src/lib.rs`; the accessor is a plain C symbol.
#include "logic.h"

#define CNC_LOGIC_EVENTS 512

struct CNC_Logic_Record {
	int fade_ai;
	int trigger_springs;
	int trigger_deletes;
	int speak_calls;
	int speak_last;
	int sound_effect;
	int shake;
	int map_logic;
	int map_redraw;
	int map_encroach;
	int recalc;
	int object_ai;
	int team_ai;
	int factory_ai;
	int house_ai;
	int take_damage_calls;
	int take_damage_total;
	int vortex_ai;
	int event_count;
	int events[CNC_LOGIC_EVENTS];
};

static CNC_Logic_Record Record;

enum {
	EV_OBJECT_AI = 1,
	EV_TEAM_AI,
	EV_FACTORY_AI,
	EV_HOUSE_AI,
	EV_SPRING,
	EV_SPEAK,
	EV_SOUND,
	EV_SHAKE,
	EV_MAP_LOGIC,
	EV_MAP_REDRAW,
	EV_ENCROACH,
	EV_RECALC,
	EV_TAKE_DAMAGE,
	EV_TRIGGER_DELETE,
	EV_FADE,
	EV_VORTEX
};

static void RecordEvent(int kind, int id)
{
	if (Record.event_count < CNC_LOGIC_EVENTS) {
		Record.events[Record.event_count] = kind * 100000 + id;
	}
	Record.event_count++;
}

/* `EXTERNS.H:156,164,201,251,266,302,316,343`. */
cnc_long Frame = 0;
ScenarioClass Scen;
SpecialClass Special;
RulesClass Rule;
DynamicVectorClass<TriggerClass *> LogicTriggers;
bool TimeQuake = false;
ChronalVortexClass ChronalVortex;
HouseClass * PlayerPtr = 0;
SessionClass Session;
MapClass Map;
TFixedIHeapClass<TeamClass> Teams;
TFixedIHeapClass<FactoryClass> Factories;
int LogicTriggerID = 0;

/* Fixture state the harness owns. */
static HouseClass HouseStore[HOUSE_COUNT];
static bool HousePresent[HOUSE_COUNT];
static ObjectClass ObjectStore[128];
static int ObjectCount = 0;
static TriggerClass TriggerStore[64];
static bool TriggerPresent[64];
static NodeNameType NodeStore[16];
static int NodeCount = 0;
static LogicClass * ActiveLogic = 0;
static int RemoveOnAI = -1;
static int SpringTrueTrigger = -1;
static int SpringTrueEvent = -1;

ObjectClass::ObjectClass(void)
{
	IsActive = 0;
	IsInLimbo = 0;
	IsRecentlyCreated = 0;
	Strength = 0;
	Type.MaxStrength = 0;
	FixtureId = 0;
}

void ObjectClass::AI(void)
{
	Record.object_ai++;
	RecordEvent(EV_OBJECT_AI, FixtureId);
	if (ActiveLogic != 0 && FixtureId == RemoveOnAI) {
		for (int index = 0; index < ActiveLogic->Count(); index++) {
			if ((*ActiveLogic)[index] == this) {
				ActiveLogic->Delete(index);
				break;
			}
		}
	}
}

int ObjectClass::Take_Damage(int & damage, int, WarheadType, TechnoClass *, bool)
{
	Record.take_damage_calls++;
	Record.take_damage_total += damage;
	RecordEvent(EV_TAKE_DAMAGE, damage);
	return(0);
}

bool TriggerClass::Spring(TEventType event)
{
	Record.trigger_springs++;
	RecordEvent(EV_SPRING, (int)event);
	return(FixtureId == SpringTrueTrigger && (int)event == SpringTrueEvent);
}

void TeamClass::AI(void)
{
	Record.team_ai++;
	RecordEvent(EV_TEAM_AI, FixtureId);
}

void FactoryClass::AI(void)
{
	Record.factory_ai++;
	RecordEvent(EV_FACTORY_AI, FixtureId);
}

void HouseClass::AI(void)
{
	Record.house_ai++;
	RecordEvent(EV_HOUSE_AI, FixtureId);
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	if (house < 0 || house >= HOUSE_COUNT) return(0);
	if (!HousePresent[house]) return(0);
	return(&HouseStore[house]);
}

void HouseClass::Recalc_Attributes(void)
{
	Record.recalc++;
	RecordEvent(EV_RECALC, 0);
}

void ScenarioClass::Do_Fade_AI(void)
{
	Record.fade_ai++;
	RecordEvent(EV_FADE, 0);
}

void MapClass::Flag_To_Redraw(bool complete)
{
	Record.map_redraw++;
	RecordEvent(EV_MAP_REDRAW, complete ? 1 : 0);
}

void MapClass::Encroach_Shadow(HouseClass * house)
{
	Record.map_encroach++;
	RecordEvent(EV_ENCROACH, house != 0 ? house->FixtureId : -1);
}

void MapClass::Logic(void)
{
	Record.map_logic++;
	RecordEvent(EV_MAP_LOGIC, 0);
}

void ChronalVortexClass::AI(void)
{
	Record.vortex_ai++;
	RecordEvent(EV_VORTEX, 0);
}

int Sound_Effect(VocType voc)
{
	Record.sound_effect++;
	RecordEvent(EV_SOUND, (int)voc);
	return(0);
}

void Speak(VoxType voice)
{
	Record.speak_calls++;
	Record.speak_last = (int)voice;
	RecordEvent(EV_SPEAK, (int)voice);
}

void Shake_The_Screen(int shakes)
{
	Record.shake++;
	RecordEvent(EV_SHAKE, shakes);
}

TriggerClass * As_Trigger(TARGET target)
{
	if (!Is_Target_Trigger(target)) return(0);
	int value = (int)(((cnc_ulong)target) & 0x00FFFFFFU);
	if (value < 0 || value >= 64) return(0);
	if (!TriggerPresent[value]) return(0);
	return(&TriggerStore[value]);
}

/* ---------------------------------------------------------------------------
 * The fixture entry points the differential harness drives.
 * ------------------------------------------------------------------------- */

extern "C" const CNC_Logic_Record * CNC_LogicCpp_Record(void)
{
	return(&Record);
}

extern "C" void CNC_LogicCpp_Reset(void)
{
	Record = CNC_Logic_Record();
	Frame = 0;
	Scen.MissionTimer = 0;
	Scen.MissionTimer.Started = 0xFFFFFFFFU;
	Scen.ShroudTimer = 0;
	Scen.ShroudTimer.Started = 0xFFFFFFFFU;
	Scen.IsBridgeChanged = 0;
	Scen.IsGlobalChanged = 0;
	Special.IsShadowGrow = 0;
	Rule.ShroudRate.Raw = 0;
	Rule.QuakeDamagePercent.Raw = 0;
	Session.Type = GAME_NORMAL;
	Session.Players.ActiveCount = 0;
	Map.FlasherTimer = 0;
	Teams.ActiveCount = 0;
	Factories.ActiveCount = 0;
	LogicTriggers.ActiveCount = 0;
	LogicTriggerID = 0;
	TimeQuake = false;
	PlayerPtr = 0;
	ActiveLogic = 0;
	RemoveOnAI = -1;
	SpringTrueTrigger = -1;
	SpringTrueEvent = -1;
	ObjectCount = 0;
	NodeCount = 0;
	for (int i = 0; i < HOUSE_COUNT; i++) {
		HouseStore[i] = HouseClass();
		HouseStore[i].FixtureId = i;
		HousePresent[i] = false;
	}
	for (int i = 0; i < 64; i++) {
		TriggerStore[i] = TriggerClass();
		TriggerStore[i].FixtureId = i;
		TriggerPresent[i] = false;
	}
}

extern "C" void CNC_LogicCpp_Set_Frame(int frame)
{
	Frame = frame;
}

extern "C" void CNC_LogicCpp_Set_Game(int game)
{
	Session.Type = (GameType)game;
}

extern "C" void CNC_LogicCpp_Set_Flags(int global, int bridge)
{
	Scen.IsGlobalChanged = global != 0;
	Scen.IsBridgeChanged = bridge != 0;
}

extern "C" void CNC_LogicCpp_Set_Shadow(int grow, unsigned rate_raw)
{
	Special.IsShadowGrow = grow != 0;
	Rule.ShroudRate.Raw = rate_raw;
}

extern "C" void CNC_LogicCpp_Set_Quake(int on, unsigned percent_raw)
{
	TimeQuake = on != 0;
	Rule.QuakeDamagePercent.Raw = percent_raw;
}

extern "C" void CNC_LogicCpp_Set_Timer(int which, unsigned delay, unsigned started)
{
	CDTimerClass<FrameTimerClass> & timer = which == 0 ? Scen.MissionTimer : Scen.ShroudTimer;
	timer.DelayTime = delay;
	timer.Started = started;
}

extern "C" void CNC_LogicCpp_Set_House(int house, int present, int active, int human)
{
	if (house < 0 || house >= HOUSE_COUNT) return;
	HousePresent[house] = present != 0;
	HouseStore[house].IsActive = active != 0;
	HouseStore[house].IsHuman = human != 0;
}

extern "C" void CNC_LogicCpp_Set_Player_Ptr(int house)
{
	PlayerPtr = HouseClass::As_Pointer((HousesType)house);
}

extern "C" void CNC_LogicCpp_Add_Player(int house)
{
	if (NodeCount >= 16) return;
	NodeStore[NodeCount].Player.ID = (HousesType)house;
	Session.Players.Items[Session.Players.ActiveCount] = &NodeStore[NodeCount];
	Session.Players.ActiveCount++;
	NodeCount++;
}

extern "C" void CNC_LogicCpp_Add_Team(int id)
{
	if (Teams.ActiveCount >= 64) return;
	static TeamClass store[64];
	store[Teams.ActiveCount].FixtureId = id;
	Teams.Items[Teams.ActiveCount] = &store[Teams.ActiveCount];
	Teams.ActiveCount++;
}

extern "C" void CNC_LogicCpp_Add_Factory(int id)
{
	if (Factories.ActiveCount >= 64) return;
	static FactoryClass store[64];
	store[Factories.ActiveCount].FixtureId = id;
	Factories.Items[Factories.ActiveCount] = &store[Factories.ActiveCount];
	Factories.ActiveCount++;
}

extern "C" void CNC_LogicCpp_Add_Trigger(int id)
{
	if (id < 0 || id >= 64) return;
	TriggerStore[id].FixtureId = id;
	TriggerPresent[id] = true;
	LogicTriggers.Items[LogicTriggers.ActiveCount] = &TriggerStore[id];
	LogicTriggers.ActiveCount++;
}

extern "C" void CNC_LogicCpp_Set_Spring_True(int trigger, int event)
{
	SpringTrueTrigger = trigger;
	SpringTrueEvent = event;
}

extern "C" void CNC_LogicCpp_Set_Remove_On_AI(int id)
{
	RemoveOnAI = id;
}

extern "C" void CNC_LogicCpp_Set_Active_Logic(LogicClass * logic)
{
	ActiveLogic = logic;
}

extern "C" void CNC_LogicCpp_Add_Object(LogicClass * logic, int id, int active,
                                        int limbo, int recently, int strength,
                                        int max_strength)
{
	if (ObjectCount >= 128) return;
	ObjectClass * object = &ObjectStore[ObjectCount++];
	object->FixtureId = id;
	object->IsActive = active != 0;
	object->IsInLimbo = limbo != 0;
	object->IsRecentlyCreated = recently != 0;
	object->Strength = (short)strength;
	object->Type.MaxStrength = (unsigned short)max_strength;
	logic->Items[logic->ActiveCount] = object;
	logic->ActiveCount++;
}

extern "C" void CNC_LogicCpp_Detach(LogicClass * logic, int kind, int value)
{
	logic->Detach(Build_Target((RTTIType)kind, value), true);
}

extern "C" void CNC_LogicCpp_Clear_Recently(LogicClass * logic)
{
	logic->Clear_Recently_Created_Bits();
}

extern "C" int CNC_LogicCpp_Map_Flasher(void)
{
	return(Map.FlasherTimer);
}

extern "C" unsigned CNC_LogicCpp_Timer_Value(int which)
{
	CDTimerClass<FrameTimerClass> & timer = which == 0 ? Scen.MissionTimer : Scen.ShroudTimer;
	return(timer.Value());
}

extern "C" int CNC_LogicCpp_Timer_Active(int which)
{
	CDTimerClass<FrameTimerClass> & timer = which == 0 ? Scen.MissionTimer : Scen.ShroudTimer;
	return(timer.Is_Active() ? 1 : 0);
}

extern "C" int CNC_LogicCpp_Logic_Count(LogicClass * logic)
{
	return(logic->Count());
}

extern "C" int CNC_LogicCpp_Trigger_Count(void)
{
	return(LogicTriggers.Count());
}

extern "C" int CNC_LogicCpp_Trigger_Id(int index)
{
	if (index < 0 || index >= LogicTriggers.Count()) return(-1);
	return(LogicTriggers[index]->FixtureId);
}

extern "C" int CNC_LogicCpp_Object_Recently(LogicClass * logic, int index)
{
	if (index < 0 || index >= logic->Count()) return(-1);
	return((*logic)[index]->IsRecentlyCreated != 0);
}

extern "C" int CNC_LogicCpp_Object_Id(LogicClass * logic, int index)
{
	if (index < 0 || index >= logic->Count()) return(-1);
	return((*logic)[index]->FixtureId);
}

extern "C" int CNC_LogicCpp_House_AI_Calls(int house)
{
	(void)house;
	return(Record.house_ai);
}
