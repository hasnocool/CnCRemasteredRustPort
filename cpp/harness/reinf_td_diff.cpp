// Differential harness for the Tiberian Dawn reinforcements unit.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/reinf_td \
//     -isystem cpp/win32shim cpp/harness/reinf_td_diff.cpp \
//     cpp/extracted/reinf_td/reinf.cpp cpp/extracted/reinf_td/reinfstub.cpp \
//     rust/target/release/libcnc_reinf_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_reinf_td_diff

#include <cstdint>
#include <cstdio>
#include <cstring>

#include "reinf.h"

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
	long SetReinfDelay_LastDelay;
	int SomethingAttached_Calls;
	int SomethingAttached_Return;
	int CellGenerallyClear_Calls;
	int CellGenerallyClear_Return;
	int BuildingAsTarget_Calls;
	unsigned BuildingAsTarget_Return;
};

bool Do_Reinforcements(TeamTypeClass * teamtype);
bool Create_Special_Reinforcement(HouseClass * house, TechnoTypeClass const * type, TechnoTypeClass const * another, TeamMissionType mission, int argument);
int Create_Air_Reinforcement(HouseClass *house, AircraftType air, int number, MissionType mission, TARGET tarcom, TARGET navcom);

extern "C" {
const CNC_Reinf_Record *CNC_Reinf_Record_Get(void);
void CNC_Reinf_Record_Reset(void);
int CNC_Reinf_NewObject(int,int);
void *CNC_Reinf_ObjPtr(int);
TechnoTypeClass const *CNC_Reinf_TypePtr(int);
AircraftTypeClass const *CNC_Reinf_AirTypePtr(int);
UnitTypeClass const *CNC_Reinf_UnitTypePtr(int);
HouseClass *CNC_Reinf_HousePtr(int);
void CNC_Reinf_SetNext(int,int);
void CNC_Reinf_SetStrength(int,int);
void CNC_Reinf_SetIsALoaner(int,int);
int CNC_Reinf_GetIsALoaner(int);
void CNC_Reinf_SetType(int,int,int,int,int);
void CNC_Reinf_SetAircraftType(int,int,int,int,int,int,int);
void CNC_Reinf_SetUnitType(int,int,int,int,int);
void CNC_Reinf_SetObjectTypePtr(int,int);
void CNC_Reinf_SetObjectAircraftClass(int,int);
void CNC_Reinf_SetObjectUnitClass(int,int);
void CNC_Reinf_QueueCreate(int);
void CNC_Reinf_SetHouse(int,int,int,int);
void CNC_Reinf_SetTeamAddReturn(int);
void CNC_Reinf_SetMapCalcCellReturn(int);
void CNC_Reinf_SetMapInRadarReturn(int);
void CNC_Reinf_SetUnlimboReturn(int);
void CNC_Reinf_SetCanEnterReturn(int);
void CNC_Reinf_SetRandomPickReturn(int);
void CNC_Reinf_SetFindDockingBayReturn(int);
void CNC_Reinf_SetDockingCoordReturn(unsigned);
void CNC_Reinf_SetGreatestThreatReturn(unsigned);
void CNC_Reinf_SetSomethingAttachedReturn(int);
void CNC_Reinf_SetCellGenerallyClearReturn(int);
void CNC_Reinf_SetBuildingAsTargetReturn(unsigned);
void CNC_Reinf_SetMapCellBounds(int,int,int,int);
void CNC_Reinf_SetSpecialModernBalance(int);
void CNC_Reinf_SetGameToPlay(int);
int CNC_Reinf_GetScenarioInit(void);
int CNC_Reinf_ObjNextId(int);
void CNC_Reinf_SetObjectHouse(int,int);

void cnc_reinf_td_record_reset(void);
const CNC_Reinf_Record *cnc_reinf_td_record_get(void);
int cnc_reinf_td_new_object(int,unsigned char);
void *cnc_reinf_td_object_ptr(int);
int cnc_reinf_td_obj_id_of(const void*);
void cnc_reinf_td_set_next(int,int);
int cnc_reinf_td_obj_next_id(int);
void cnc_reinf_td_set_strength(int,int);
void cnc_reinf_td_set_is_loaner(int,int);
int cnc_reinf_td_get_is_loaner(int);
void cnc_reinf_td_set_is_locked(int,int);
int cnc_reinf_td_get_is_locked(int);
void cnc_reinf_td_set_object_house(int,int);
void cnc_reinf_td_set_type(int,int,int8_t,int,int);
void cnc_reinf_td_set_aircraft_type(int,int8_t,int,int8_t,int,int,int);
void cnc_reinf_td_set_unit_type(int,int8_t,int,int8_t,int);
const void *cnc_reinf_td_type_ptr(int);
const void *cnc_reinf_td_aircraft_type_ptr(int);
const void *cnc_reinf_td_unit_type_ptr(int);
void cnc_reinf_td_set_object_type_ptr(int,int);
void cnc_reinf_td_set_object_aircraft_class(int,int);
void cnc_reinf_td_set_object_unit_class(int,int);
void cnc_reinf_td_queue_create(int);
void cnc_reinf_td_set_house(int,int8_t,int8_t,int);
void *cnc_reinf_td_house_ptr(int);
int cnc_reinf_td_get_scenario_init(void);
void cnc_reinf_td_set_team_add_return(int);
void cnc_reinf_td_set_map_calc_cell_return(int);
void cnc_reinf_td_set_map_in_radar_return(int);
void cnc_reinf_td_set_unlimbo_return(int);
void cnc_reinf_td_set_can_enter_return(int);
void cnc_reinf_td_set_random_pick_return(int);
void cnc_reinf_td_set_find_docking_bay_return(int);
void cnc_reinf_td_set_docking_coord_return(unsigned);
void cnc_reinf_td_set_greatest_threat_return(unsigned);
void cnc_reinf_td_set_something_attached_return(int);
void cnc_reinf_td_set_cell_generally_clear_return(int);
void cnc_reinf_td_set_building_as_target_return(unsigned);
void cnc_reinf_td_set_map_cell_bounds(int,int,int,int);
void cnc_reinf_td_set_special_modern_balance(int);
void cnc_reinf_td_set_game_to_play(unsigned char);
void *cnc_reinf_td_teamtype_create(void);
void cnc_reinf_td_teamtype_set_house(void*,int8_t);
void cnc_reinf_td_teamtype_set_class_count(void*,int);
void cnc_reinf_td_teamtype_set_mission_count(void*,int);
void cnc_reinf_td_teamtype_set_class(void*,int,const void*);
void cnc_reinf_td_teamtype_set_desired_num(void*,int,int);
void cnc_reinf_td_teamtype_set_mission(void*,int,int8_t,int);
int cnc_reinf_td_teamtype_get_mission_count(const void*);
int8_t cnc_reinf_td_teamtype_get_mission_type(const void*,int);
int cnc_reinf_td_teamtype_get_mission_argument(const void*,int);
int cnc_reinf_td_teamtype_get_class_count(const void*);
unsigned cnc_reinf_td_do_reinforcements(void*);
unsigned cnc_reinf_td_create_special(void*,const void*,const void*,int8_t,int);
int cnc_reinf_td_create_air(void*,int8_t,int,int8_t,unsigned,unsigned);
}

static int Checks = 0;
static int Failures = 0;

#define CHECK_EQ(name, got, want) do { \
	Checks++; \
	long long g_ = (long long)(got); long long w_ = (long long)(want); \
	if (g_ != w_) { Failures++; printf("FAIL %s: got %lld want %lld\n", name, g_, w_); } \
} while (0)

static void ResetBoth(void)
{
	CNC_Reinf_Record_Reset();
	cnc_reinf_td_record_reset();
}

static void CheckRecords(const char *name)
{
	const CNC_Reinf_Record *a = CNC_Reinf_Record_Get();
	const CNC_Reinf_Record *b = cnc_reinf_td_record_get();
	char buf[160];
#define RC(field) do { snprintf(buf,sizeof buf,"%s.%s",name,#field); CHECK_EQ(buf,a->field,b->field); } while(0)
	RC(TeamCtor_Calls); RC(TeamForceActive_Calls); RC(TeamAdd_Calls); RC(TeamAdd_Return); RC(TeamAdd_LastId);
	RC(CreateOneOf_Calls); RC(CreateOneOf_LastHouseId); RC(HouseAsPointer_Calls); RC(HouseAsPointer_LastHouse);
	RC(GetQuantity_Calls); RC(GetQuantity_LastStruct); RC(GetQuantity_Return);
	RC(MapCalcCell_Calls); RC(MapCalcCell_LastSource); RC(MapCalcCell_LastOrigin); RC(MapCalcCell_LastArg3);
	RC(MapCalcCell_LastSpeed); RC(MapCalcCell_Return);
	RC(MapInRadar_Calls); RC(MapInRadar_Return);
	RC(ExitObject_Calls); RC(ExitObject_Return);
	RC(Attach_Calls); RC(Attach_LastFootId); RC(Attach_LastThisId);
	RC(AssignMission_Calls); RC(AssignMission_LastMission);
	RC(AssignDest_Calls); RC(AssignDest_LastTarget);
	RC(AssignTarget_Calls); RC(AssignTarget_LastTarget);
	RC(Commence_Calls);
	RC(Unlimbo_Calls); RC(Unlimbo_LastCoord); RC(Unlimbo_LastDir); RC(Unlimbo_Return);
	RC(CanEnter_Calls); RC(CanEnter_LastCell); RC(CanEnter_Return);
	RC(DeleteFoot_Calls); RC(DeleteTechno_Calls); RC(DeleteTeam_Calls); RC(DeleteTeamType_Calls);
	RC(Speak_Calls); RC(Speak_LastVox); RC(Speak_LastCoord); RC(Speak_HouseNull);
	RC(RandomPick_Calls); RC(RandomPick_Return);
	RC(AircraftCount_Calls); RC(AircraftPtr_Calls);
	RC(TeamCtor_LastHouseId);
	RC(FindDockingBay_Calls); RC(FindDockingBay_LastStruct); RC(FindDockingBay_LastKeepOnly); RC(FindDockingBay_ReturnId);
	RC(DockingCoord_Calls); RC(DockingCoord_Return);
	RC(GreatestThreat_Calls); RC(GreatestThreat_LastThreat); RC(GreatestThreat_Return);
	RC(SetReinfDelay_Calls); RC(SetReinfDelay_LastDelay);
	RC(SomethingAttached_Calls); RC(SomethingAttached_Return);
	RC(CellGenerallyClear_Calls); RC(CellGenerallyClear_Return);
	RC(BuildingAsTarget_Calls); RC(BuildingAsTarget_Return);
#undef RC
}

static void SetHouseBoth(int house,int edge,int player)
{
	CNC_Reinf_SetHouse(house,house,edge,player);
	cnc_reinf_td_set_house(house,(int8_t)house,(int8_t)edge,player);
}

static void SetTypeBoth(int index,int transporter,int rtti)
{
	CNC_Reinf_SetType(index,0,SPEED_FOOT,transporter,rtti);
	cnc_reinf_td_set_type(index,0,SPEED_FOOT,transporter,rtti);
}

static void SetAirTypeBoth(int index,int type,int transporter,int maxspeed,int fixedwing)
{
	CNC_Reinf_SetAircraftType(index,type,0,SPEED_WINGED,transporter,maxspeed,fixedwing);
	cnc_reinf_td_set_aircraft_type(index,(int8_t)type,0,SPEED_WINGED,transporter,maxspeed,fixedwing);
}

static void SetUnitTypeBoth(int index,int type,int transporter)
{
	CNC_Reinf_SetUnitType(index,type,0,SPEED_TRACK,transporter);
	cnc_reinf_td_set_unit_type(index,(int8_t)type,0,SPEED_TRACK,transporter);
}

int main(void)
{
	// --- null / empty teamtype ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	{
		CHECK_EQ("null.cpp",Do_Reinforcements(NULL)?1:0,0);
		CHECK_EQ("null.rs",cnc_reinf_td_do_reinforcements(NULL),0);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 0;
		bool okc = Do_Reinforcements(ttc);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,0);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("empty.ok",okr,okc?1:0);
	}
	CheckRecords("null");

	// --- north placement, no team ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetTypeBoth(1,0,RTTI_INFANTRYTYPE);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_td_set_map_calc_cell_return(500);
	{
		int oc = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		CNC_Reinf_SetObjectTypePtr(oc,1);
		CNC_Reinf_QueueCreate(oc);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 1;
		ttc->Class[0] = CNC_Reinf_TypePtr(1);
		ttc->DesiredNum[0] = 1;
		ttc->MissionCount = 0;
		bool okc = Do_Reinforcements(ttc);

		int orr = cnc_reinf_td_new_object(0,RTTI_INFANTRY);
		cnc_reinf_td_set_object_type_ptr(orr,1);
		cnc_reinf_td_queue_create(orr);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,1);
		cnc_reinf_td_teamtype_set_class(ttr,0,cnc_reinf_td_type_ptr(1));
		cnc_reinf_td_teamtype_set_desired_num(ttr,0,1);
		cnc_reinf_td_teamtype_set_mission_count(ttr,0);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("north.ok",okr,okc?1:0);
		CHECK_EQ("north.scenarioinit",cnc_reinf_td_get_scenario_init(),CNC_Reinf_GetScenarioInit());
	}
	CheckRecords("north");

	// --- ground transport + passengers, north with team ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetTypeBoth(0,1,RTTI_UNITTYPE);
	SetTypeBoth(1,0,RTTI_INFANTRYTYPE);
	SetUnitTypeBoth(0,UNIT_HTANK,0);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_td_set_map_calc_cell_return(500);
	{
		int tc = CNC_Reinf_NewObject(2,RTTI_UNIT);
		CNC_Reinf_SetObjectUnitClass(tc,0);
		CNC_Reinf_SetObjectTypePtr(tc,0);
		int p1 = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		int p2 = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		CNC_Reinf_QueueCreate(tc); CNC_Reinf_QueueCreate(p1); CNC_Reinf_QueueCreate(p2);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 2;
		ttc->Class[0] = CNC_Reinf_TypePtr(0);
		ttc->DesiredNum[0] = 1;
		ttc->Class[1] = CNC_Reinf_TypePtr(1);
		ttc->DesiredNum[1] = 2;
		ttc->MissionCount = 1;
		ttc->MissionList[0].Mission = TMISSION_UNLOAD;
		bool okc = Do_Reinforcements(ttc);
		CHECK_EQ("transport.cpp_loaner",CNC_Reinf_GetIsALoaner(tc),0);

		int tr = cnc_reinf_td_new_object(2,RTTI_UNIT);
		cnc_reinf_td_set_object_unit_class(tr,0);
		cnc_reinf_td_set_object_type_ptr(tr,0);
		int q1 = cnc_reinf_td_new_object(0,RTTI_INFANTRY);
		int q2 = cnc_reinf_td_new_object(0,RTTI_INFANTRY);
		cnc_reinf_td_queue_create(tr); cnc_reinf_td_queue_create(q1); cnc_reinf_td_queue_create(q2);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,2);
		cnc_reinf_td_teamtype_set_class(ttr,0,cnc_reinf_td_type_ptr(0));
		cnc_reinf_td_teamtype_set_desired_num(ttr,0,1);
		cnc_reinf_td_teamtype_set_class(ttr,1,cnc_reinf_td_type_ptr(1));
		cnc_reinf_td_teamtype_set_desired_num(ttr,1,2);
		cnc_reinf_td_teamtype_set_mission_count(ttr,1);
		cnc_reinf_td_teamtype_set_mission(ttr,0,TMISSION_UNLOAD,0);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("transport.ok",okr,okc?1:0);
		CHECK_EQ("transport.loaner",cnc_reinf_td_get_is_loaner(tr),CNC_Reinf_GetIsALoaner(tc));
	}
	CheckRecords("transport");

	// --- air cargo, no docking bay ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetAirTypeBoth(AIRCRAFT_CARGO,AIRCRAFT_CARGO,1,10,1);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_td_set_map_calc_cell_return(500);
	{
		int jc = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(jc,AIRCRAFT_CARGO);
		CNC_Reinf_QueueCreate(jc);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 1;
		ttc->Class[0] = CNC_Reinf_AirTypePtr(AIRCRAFT_CARGO);
		ttc->DesiredNum[0] = 1;
		ttc->MissionCount = 0;
		bool okc = Do_Reinforcements(ttc);

		int jr = cnc_reinf_td_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_td_set_object_aircraft_class(jr,AIRCRAFT_CARGO);
		cnc_reinf_td_queue_create(jr);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,1);
		cnc_reinf_td_teamtype_set_class(ttr,0,cnc_reinf_td_aircraft_type_ptr(AIRCRAFT_CARGO));
		cnc_reinf_td_teamtype_set_desired_num(ttr,0,1);
		cnc_reinf_td_teamtype_set_mission_count(ttr,0);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("aircargo.ok",okr,okc?1:0);
	}
	CheckRecords("aircargo");

	// --- air A10 pair shares greatest-threat target ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetAirTypeBoth(AIRCRAFT_A10,AIRCRAFT_A10,0,10,1);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_td_set_map_calc_cell_return(500);
	CNC_Reinf_SetGreatestThreatReturn(777); cnc_reinf_td_set_greatest_threat_return(777);
	{
		int j1 = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(j1,AIRCRAFT_A10);
		int j2 = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(j2,AIRCRAFT_A10);
		CNC_Reinf_QueueCreate(j1); CNC_Reinf_QueueCreate(j2);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 1;
		ttc->Class[0] = CNC_Reinf_AirTypePtr(AIRCRAFT_A10);
		ttc->DesiredNum[0] = 2;
		ttc->MissionCount = 0;
		bool okc = Do_Reinforcements(ttc);

		int k1 = cnc_reinf_td_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_td_set_object_aircraft_class(k1,AIRCRAFT_A10);
		int k2 = cnc_reinf_td_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_td_set_object_aircraft_class(k2,AIRCRAFT_A10);
		cnc_reinf_td_queue_create(k1); cnc_reinf_td_queue_create(k2);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,1);
		cnc_reinf_td_teamtype_set_class(ttr,0,cnc_reinf_td_aircraft_type_ptr(AIRCRAFT_A10));
		cnc_reinf_td_teamtype_set_desired_num(ttr,0,2);
		cnc_reinf_td_teamtype_set_mission_count(ttr,0);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("a10.ok",okr,okc?1:0);
	}
	CheckRecords("a10");

	// --- air cargo with docking bay + ModernBalance timing ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetAirTypeBoth(AIRCRAFT_CARGO,AIRCRAFT_CARGO,1,10,1);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_td_set_map_calc_cell_return(500);
	CNC_Reinf_SetMapCellBounds(0,0,128,128); cnc_reinf_td_set_map_cell_bounds(0,0,128,128);
	CNC_Reinf_SetSpecialModernBalance(1); cnc_reinf_td_set_special_modern_balance(1);
	CNC_Reinf_SetDockingCoordReturn(XY_Coord(30000,1000)); cnc_reinf_td_set_docking_coord_return(XY_Coord(30000,1000));
	CNC_Reinf_SetBuildingAsTargetReturn(4242); cnc_reinf_td_set_building_as_target_return(4242);
	{
		int bc = CNC_Reinf_NewObject(3,RTTI_BUILDING);
		CNC_Reinf_SetFindDockingBayReturn(bc); cnc_reinf_td_set_find_docking_bay_return(bc);
		int jc = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(jc,AIRCRAFT_CARGO);
		CNC_Reinf_QueueCreate(jc);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 1;
		ttc->Class[0] = CNC_Reinf_AirTypePtr(AIRCRAFT_CARGO);
		ttc->DesiredNum[0] = 1;
		ttc->MissionCount = 1;
		ttc->MissionList[0].Mission = TMISSION_UNLOAD;
		bool okc = Do_Reinforcements(ttc);
		CHECK_EQ("dock.cpp_arg",ttc->MissionList[0].Argument,4242);

		int br = cnc_reinf_td_new_object(3,RTTI_BUILDING);
		cnc_reinf_td_set_find_docking_bay_return(br);
		int jr = cnc_reinf_td_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_td_set_object_aircraft_class(jr,AIRCRAFT_CARGO);
		cnc_reinf_td_queue_create(jr);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,1);
		cnc_reinf_td_teamtype_set_class(ttr,0,cnc_reinf_td_aircraft_type_ptr(AIRCRAFT_CARGO));
		cnc_reinf_td_teamtype_set_desired_num(ttr,0,1);
		cnc_reinf_td_teamtype_set_mission_count(ttr,1);
		cnc_reinf_td_teamtype_set_mission(ttr,0,TMISSION_UNLOAD,0);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("dock.ok",okr,okc?1:0);
		CHECK_EQ("dock.r_arg",cnc_reinf_td_teamtype_get_mission_argument(ttr,0),ttc->MissionList[0].Argument);
	}
	CheckRecords("dock");

	// --- shipping (gunboat) ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetUnitTypeBoth(UNIT_GUNBOAT,UNIT_GUNBOAT,0);
	CNC_Reinf_SetMapCalcCellReturn(600); cnc_reinf_td_set_map_calc_cell_return(600);
	CNC_Reinf_SetMapCellBounds(10,20,128,128); cnc_reinf_td_set_map_cell_bounds(10,20,128,128);
	{
		int uc = CNC_Reinf_NewObject(2,RTTI_UNIT);
		CNC_Reinf_SetObjectUnitClass(uc,UNIT_GUNBOAT);
		CNC_Reinf_QueueCreate(uc);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 1;
		ttc->Class[0] = CNC_Reinf_UnitTypePtr(UNIT_GUNBOAT);
		ttc->DesiredNum[0] = 1;
		ttc->MissionCount = 1;
		bool okc = Do_Reinforcements(ttc);
		CHECK_EQ("ship.cpp_loaner",CNC_Reinf_GetIsALoaner(uc),1);

		int ur = cnc_reinf_td_new_object(2,RTTI_UNIT);
		cnc_reinf_td_set_object_unit_class(ur,UNIT_GUNBOAT);
		cnc_reinf_td_queue_create(ur);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,1);
		cnc_reinf_td_teamtype_set_class(ttr,0,cnc_reinf_td_unit_type_ptr(UNIT_GUNBOAT));
		cnc_reinf_td_teamtype_set_desired_num(ttr,0,1);
		cnc_reinf_td_teamtype_set_mission_count(ttr,1);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("ship.ok",okr,okc?1:0);
		CHECK_EQ("ship.loaner",cnc_reinf_td_get_is_loaner(ur),CNC_Reinf_GetIsALoaner(uc));
	}
	CheckRecords("ship");

	// --- beach (hover) ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetUnitTypeBoth(UNIT_HOVER,UNIT_HOVER,1);
	CNC_Reinf_SetMapCalcCellReturn(700); cnc_reinf_td_set_map_calc_cell_return(700);
	CNC_Reinf_SetMapCellBounds(10,20,128,128); cnc_reinf_td_set_map_cell_bounds(10,20,128,128);
	{
		int uc = CNC_Reinf_NewObject(2,RTTI_UNIT);
		CNC_Reinf_SetObjectUnitClass(uc,UNIT_HOVER);
		((TechnoClass *)CNC_Reinf_ObjPtr(uc))->IsLocked = 1;
		CNC_Reinf_QueueCreate(uc);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->ClassCount = 1;
		ttc->Class[0] = CNC_Reinf_UnitTypePtr(UNIT_HOVER);
		ttc->DesiredNum[0] = 1;
		ttc->MissionCount = 0;
		bool okc = Do_Reinforcements(ttc);
		CHECK_EQ("beach.cpp_locked",((TechnoClass *)CNC_Reinf_ObjPtr(uc))->IsLocked,0);

		int ur = cnc_reinf_td_new_object(2,RTTI_UNIT);
		cnc_reinf_td_set_object_unit_class(ur,UNIT_HOVER);
		cnc_reinf_td_set_is_locked(ur,1);
		cnc_reinf_td_queue_create(ur);
		void *ttr = cnc_reinf_td_teamtype_create();
		cnc_reinf_td_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_td_teamtype_set_class_count(ttr,1);
		cnc_reinf_td_teamtype_set_class(ttr,0,cnc_reinf_td_unit_type_ptr(UNIT_HOVER));
		cnc_reinf_td_teamtype_set_desired_num(ttr,0,1);
		cnc_reinf_td_teamtype_set_mission_count(ttr,0);
		unsigned okr = cnc_reinf_td_do_reinforcements(ttr);
		CHECK_EQ("beach.ok",okr,okc?1:0);
		CHECK_EQ("beach.locked",cnc_reinf_td_get_is_locked(ur),0);
	}
	CheckRecords("beach");

	// --- Create_Special_Reinforcement (east, movecell) ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_EAST,1);
	SetTypeBoth(1,0,RTTI_INFANTRYTYPE);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_td_set_map_calc_cell_return(500);
	{
		int oc = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		CNC_Reinf_SetObjectTypePtr(oc,1);
		CNC_Reinf_QueueCreate(oc);
		bool okc = Create_Special_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),
			CNC_Reinf_TypePtr(1),NULL,TMISSION_NONE,0);
		int orr = cnc_reinf_td_new_object(0,RTTI_INFANTRY);
		cnc_reinf_td_set_object_type_ptr(orr,1);
		cnc_reinf_td_queue_create(orr);
		unsigned okr = cnc_reinf_td_create_special(cnc_reinf_td_house_ptr(HOUSE_GOOD),
			cnc_reinf_td_type_ptr(1),NULL,TMISSION_NONE,0);
		CHECK_EQ("special.ok",okr,okc?1:0);
		bool failc = Create_Special_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),
			CNC_Reinf_TypePtr(1),NULL,TMISSION_NONE,0);
		unsigned failr = cnc_reinf_td_create_special(cnc_reinf_td_house_ptr(HOUSE_GOOD),
			cnc_reinf_td_type_ptr(1),NULL,TMISSION_NONE,0);
		CHECK_EQ("special.fail",failr,failc?1:0);
	}
	CheckRecords("special");

	// --- Create_Special south hover-lander scan (no clear land) ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_SOUTH,1);
	SetTypeBoth(1,0,RTTI_INFANTRYTYPE);
	SetUnitTypeBoth(UNIT_HOVER,UNIT_HOVER,1);
	CNC_Reinf_SetMapCalcCellReturn(700); cnc_reinf_td_set_map_calc_cell_return(700);
	CNC_Reinf_SetMapCellBounds(10,20,5,128); cnc_reinf_td_set_map_cell_bounds(10,20,5,128);
	CNC_Reinf_SetCellGenerallyClearReturn(0); cnc_reinf_td_set_cell_generally_clear_return(0);
	{
		int ic = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		CNC_Reinf_QueueCreate(ic);
		int hc = CNC_Reinf_NewObject(2,RTTI_UNIT);
		CNC_Reinf_SetObjectUnitClass(hc,UNIT_HOVER);
		CNC_Reinf_QueueCreate(hc);
		bool okc = Create_Special_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),
			CNC_Reinf_TypePtr(1),NULL,TMISSION_NONE,0);
		int ir = cnc_reinf_td_new_object(0,RTTI_INFANTRY);
		cnc_reinf_td_queue_create(ir);
		int hr = cnc_reinf_td_new_object(2,RTTI_UNIT);
		cnc_reinf_td_set_object_unit_class(hr,UNIT_HOVER);
		cnc_reinf_td_queue_create(hr);
		unsigned okr = cnc_reinf_td_create_special(cnc_reinf_td_house_ptr(HOUSE_GOOD),
			cnc_reinf_td_type_ptr(1),NULL,TMISSION_NONE,0);
		CHECK_EQ("hover.ok",okr,okc?1:0);
	}
	CheckRecords("hover");

	// --- Create_Air_Reinforcement ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetAirTypeBoth(AIRCRAFT_ORCA,AIRCRAFT_ORCA,0,10,1);
	CNC_Reinf_SetMapCalcCellReturn(700); cnc_reinf_td_set_map_calc_cell_return(700);
	{
		int j1 = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(j1,AIRCRAFT_ORCA);
		int j2 = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(j2,AIRCRAFT_ORCA);
		CNC_Reinf_QueueCreate(j1); CNC_Reinf_QueueCreate(j2);
		int nc = Create_Air_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),AIRCRAFT_ORCA,2,
			MISSION_ATTACK,55,66);
		int k1 = cnc_reinf_td_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_td_set_object_aircraft_class(k1,AIRCRAFT_ORCA);
		int k2 = cnc_reinf_td_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_td_set_object_aircraft_class(k2,AIRCRAFT_ORCA);
		cnc_reinf_td_queue_create(k1); cnc_reinf_td_queue_create(k2);
		int nr = cnc_reinf_td_create_air(cnc_reinf_td_house_ptr(HOUSE_GOOD),AIRCRAFT_ORCA,2,
			MISSION_ATTACK,55,66);
		CHECK_EQ("air.count",nr,nc);
		CHECK_EQ("air.loaner",cnc_reinf_td_get_is_loaner(k1),CNC_Reinf_GetIsALoaner(j1));
	}
	CheckRecords("air");

	// --- Create_Air failure (unlimbo fails) ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	SetAirTypeBoth(AIRCRAFT_ORCA,AIRCRAFT_ORCA,0,10,1);
	CNC_Reinf_SetMapCalcCellReturn(700); cnc_reinf_td_set_map_calc_cell_return(700);
	CNC_Reinf_SetUnlimboReturn(0); cnc_reinf_td_set_unlimbo_return(0);
	{
		int jc = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(jc,AIRCRAFT_ORCA);
		CNC_Reinf_QueueCreate(jc);
		int nc = Create_Air_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),AIRCRAFT_ORCA,1,
			MISSION_ATTACK,0,0);
		int jr = cnc_reinf_td_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_td_set_object_aircraft_class(jr,AIRCRAFT_ORCA);
		cnc_reinf_td_queue_create(jr);
		int nr = cnc_reinf_td_create_air(cnc_reinf_td_house_ptr(HOUSE_GOOD),AIRCRAFT_ORCA,1,
			MISSION_ATTACK,0,0);
		CHECK_EQ("airfail.count",nr,nc);
	}
	CheckRecords("airfail");

	printf("reinf_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
