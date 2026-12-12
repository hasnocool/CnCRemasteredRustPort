#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
#include "team.h"
cnc_long Frame = 0;
bool GameActive = true;
int ScenarioInit = 0;
CNCRec CNC_Rec[512];
int CNC_RecN = 0;
bool CNC_MissionRecruitable[64];
HouseClass CNC_Houses[HOUSE_COUNT];
MapClass Map;
TeamFormDataStruct TeamFormData[HOUSE_COUNT];
ScenarioClass Scen;
RulesClass Rule;
SessionClass Session;
TeamHeap Teams;
CNCList<BuildingClass> Buildings;
CNCList<InfantryClass> Infantry;
CNCList<UnitClass> Units;
CNCList<AircraftClass> Aircraft;
CNCList<VesselClass> Vessels;
CNCList<TriggerClass> LogicTriggers;
struct CNCInit { CNCInit(void) { for (int i = 0; i < 64; i++) CNC_MissionRecruitable[i] = true; } } CNC_InitObj;
static unsigned char TeamPool[CNC_TEAM_MAX][sizeof(TeamClass)];
static ObjectClass * CNC_TargetReg[32][1024];
static int CNC_TargetRegN = 0;
void CNC_Register(ObjectClass * obj) {
	if (obj == 0) return;
	int kind = (int)obj->RTTI;
	int id = obj->ID;
	if (kind >= 0 && kind < 32 && id >= 0 && id < 1024) CNC_TargetReg[kind][id] = obj;
	CNC_TargetRegN++;
}
static ObjectClass * CNC_FindTarget(TARGET target) {
	int kind = (int)Target_Kind(target);
	int id = Target_Value(target);
	if (kind < 0 || kind >= 32 || id < 0 || id >= 1024) return 0;
	return CNC_TargetReg[kind][id];
}
TechnoClass * As_Techno(TARGET target, bool check_active) {
	ObjectClass * obj = CNC_FindTarget(target);
	if (obj == 0) return 0;
	if (check_active && !obj->IsActive) return 0;
	return (TechnoClass *)obj;
}
bool Target_Legal(TARGET target) {
	if (target == TARGET_NONE) return false;
	if (Is_Target_Cell(target)) return true;
	ObjectClass * obj = CNC_FindTarget(target);
	if (obj != 0) return obj->IsActive != 0;
	return true;
}
COORDINATE As_Coord(TARGET target) {
	if (!Target_Legal(target)) return 0;
	if (Is_Target_Cell(target)) return Cell_Coord((CELL)Target_Value(target));
	ObjectClass * obj = CNC_FindTarget(target);
	if (obj != 0) return obj->Target_Coord();
	return 0;
}
CELL As_Cell(TARGET target) { return Coord_Cell(As_Coord(target)); }
TARGET As_Target(CELL cell) { return Build_Target(RTTI_CELL, (int)cell); }
TARGET As_Target(COORDINATE coord) { return Build_Target(RTTI_CELL, (int)Coord_Cell(coord)); }
bool Percent_Chance(int percent) { (void)percent; return false; }
void Sound_Effect(int sound, COORDINATE coord) { (void)sound; (void)coord; }
int AbstractClass::Distance(TARGET target) const { return ::Distance(0, As_Coord(target)); }
int ObjectClass::Distance(TARGET target) const { return ::Distance(Coord, As_Coord(target)); }
int ObjectClass::Distance(COORDINATE coord) const { return ::Distance(Coord, coord); }
int ObjectClass::Distance(AbstractClass const * obj) const { return ::Distance(Coord, obj->Target_Coord()); }
HouseClass * HouseClass::As_Pointer(HousesType h) { if ((int)h < 0 || (int)h >= HOUSE_COUNT) return 0; return &CNC_Houses[(int)h]; }
void * TeamHeap::Allocate(void) { for (int i = 0; i < CNC_TEAM_MAX; i++) if (!Active[i]) { Active[i] = true; return TeamPool[i]; } return 0; }
int TeamHeap::Free(TeamClass * p) { int id = ID(p); if (id >= 0) Active[id] = false; return 0; }
void TeamHeap::Free_All(void) { for (int i = 0; i < CNC_TEAM_MAX; i++) Active[i] = false; }
int TeamHeap::Count(void) const { int n = 0; for (int i = 0; i < CNC_TEAM_MAX; i++) if (Active[i]) n++; return n; }
TeamClass * TeamHeap::Ptr(int index) const { int n = -1; for (int i = 0; i < CNC_TEAM_MAX; i++) if (Active[i]) { n++; if (n == index) return (TeamClass *)TeamPool[i]; } return 0; }
int TeamHeap::ID(TeamClass const * p) const { for (int i = 0; i < CNC_TEAM_MAX; i++) if ((TeamClass *)TeamPool[i] == p) return i; return -1; }
extern "C" void CNC_Team_RecReset(void) { CNC_RecN = 0; }
extern "C" int CNC_Team_RecCount(void) { return CNC_RecN; }
extern "C" int CNC_Team_RecKind(int i) { return CNC_Rec[i].Kind; }
extern "C" void *CNC_Team_RecObj(int i) { return CNC_Rec[i].Obj; }
extern "C" cnc_long CNC_Team_RecA(int i) { return CNC_Rec[i].A; }
extern "C" cnc_long CNC_Team_RecB(int i) { return CNC_Rec[i].B; }
extern "C" void CNC_Team_FrameSet(cnc_long v) { Frame = v; }
extern "C" void CNC_Team_GameActiveSet(int v) { GameActive = v != 0; }
extern "C" void CNC_Team_ScenarioInitSet(int v) { ScenarioInit = v; }
extern "C" void CNC_Team_SessionTypeSet(int v) { Session.Type = (GameType)v; }
extern "C" void CNC_Team_RuleSet(int stray, int suspend_delay, int patrol_time, int iron_duration) { Rule.StrayDistance = stray; Rule.SuspendDelay = suspend_delay; Rule.PatrolTime = patrol_time; Rule.IronCurtainDuration = iron_duration; }
extern "C" void CNC_Team_MissionRecruitableSet(int m, int v) { if (m >= 0 && m < 64) CNC_MissionRecruitable[m] = v != 0; }
extern "C" void CNC_Team_TargetRegClear(void) { for (int i = 0; i < 32; i++) for (int j = 0; j < 1024; j++) CNC_TargetReg[i][j] = 0; }
