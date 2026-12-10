// Differential harness for the Red Alert reinforcements unit.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/reinf \
//     -isystem cpp/win32shim cpp/harness/reinf_diff.cpp \
//     cpp/extracted/reinf/reinf.cpp cpp/extracted/reinf/reinfstub.cpp \
//     rust/target/release/libcnc_reinf.a -lpthread -ldl -lm \
//     -o /tmp/cnc_reinf_diff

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
};

bool Do_Reinforcements(TeamTypeClass const * teamtype);
bool Create_Special_Reinforcement(HouseClass * house, TechnoTypeClass const * type, TechnoTypeClass const * another, TeamMissionType mission, int argument);
int Create_Air_Reinforcement(HouseClass * house, AircraftType air, int number, MissionType mission, TARGET tarcom, TARGET navcom, InfantryType passenger);
bool _Need_To_Take(AircraftClass const * air);

extern "C" {
const CNC_Reinf_Record *CNC_Reinf_Record_Get(void);
void CNC_Reinf_Record_Reset(void);
int CNC_Reinf_NewObject(int,int);
void *CNC_Reinf_ObjPtr(int);
TechnoTypeClass const *CNC_Reinf_TypePtr(int);
AircraftTypeClass const *CNC_Reinf_AirTypePtr(int);
HouseClass *CNC_Reinf_HousePtr(int);
void CNC_Reinf_SetNext(int,int);
void CNC_Reinf_SetStrength(int,int);
void CNC_Reinf_SetIsALoaner(int,int);
int CNC_Reinf_GetIsALoaner(int);
void CNC_Reinf_SetIsInitiated(int,int);
int CNC_Reinf_GetIsInitiated(int);
void CNC_Reinf_SetType(int,int,int);
void CNC_Reinf_SetAircraftType(int,int,int,int);
void CNC_Reinf_SetUnitType(int,int,int,int);
void CNC_Reinf_SetObjectTypePtr(int,int);
void CNC_Reinf_SetObjectAircraftClass(int,int);
void CNC_Reinf_SetObjectUnitClass(int,int);
void CNC_Reinf_SetPassenger(int,int);
void CNC_Reinf_SetIsOwnedByPlayer(int,int);
int CNC_Reinf_GetPassenger(int);
void CNC_Reinf_QueueCreate(int);
void CNC_Reinf_SetHouse(int,int,int,int);
void CNC_Reinf_SetWaypoint(int,int);
void CNC_Reinf_SetCellBuilding(int,int);
void CNC_Reinf_SetCellUnit(int,int);
void CNC_Reinf_RegisterAircraft(int);
void CNC_Reinf_SetIsTanyaDead(int);
int CNC_Reinf_GetScenarioInit(void);
void CNC_Reinf_SetTeamAddReturn(int);
void CNC_Reinf_SetGetQuantityReturn(int);
void CNC_Reinf_SetMapCalcCellReturn(int);
void CNC_Reinf_SetMapInRadarReturn(int);
void CNC_Reinf_SetExitObjectReturn(int);
void CNC_Reinf_SetUnlimboReturn(int);
void CNC_Reinf_SetCanEnterReturn(int);
void CNC_Reinf_SetRandomPickReturn(int);
int CNC_Reinf_ObjNextId(int);
void CNC_Reinf_SetObjectHouse(int,int);

void cnc_reinf_record_reset(void);
const CNC_Reinf_Record *cnc_reinf_record_get(void);
int cnc_reinf_new_object(int,unsigned char);
void *cnc_reinf_object_ptr(int);
int cnc_reinf_obj_id_of(const void*);
void cnc_reinf_set_next(int,int);
int cnc_reinf_obj_next_id(int);
void cnc_reinf_set_strength(int,int);
void cnc_reinf_set_is_loaner(int,int);
int cnc_reinf_get_is_loaner(int);
void cnc_reinf_set_is_initiated(int,int);
int cnc_reinf_get_is_initiated(int);
void cnc_reinf_set_object_house(int,int);
void cnc_reinf_set_type(int,int,int8_t);
void cnc_reinf_set_aircraft_type(int,int8_t,int,int8_t);
void cnc_reinf_set_unit_type(int,int8_t,int,int8_t);
const void *cnc_reinf_type_ptr(int);
const void *cnc_reinf_aircraft_type_ptr(int);
void cnc_reinf_set_object_type_ptr(int,int);
void cnc_reinf_set_object_aircraft_class(int,int);
void cnc_reinf_set_object_unit_class(int,int);
void cnc_reinf_set_passenger(int,int8_t);
void cnc_reinf_set_is_owned_by_player(int,int);
int8_t cnc_reinf_get_passenger(int);
void cnc_reinf_queue_create(int);
void cnc_reinf_set_house(int,int8_t,int8_t,int);
void *cnc_reinf_house_ptr(int);
void cnc_reinf_set_waypoint(int,int);
void cnc_reinf_set_cell_building(int,int);
void cnc_reinf_set_cell_unit(int,int);
void cnc_reinf_register_aircraft(int);
void cnc_reinf_set_is_tanya_dead(int);
int cnc_reinf_get_scenario_init(void);
void cnc_reinf_set_team_add_return(int);
void cnc_reinf_set_get_quantity_return(int);
void cnc_reinf_set_map_calc_cell_return(int);
void cnc_reinf_set_map_in_radar_return(int);
void cnc_reinf_set_exit_object_return(int);
void cnc_reinf_set_unlimbo_return(int);
void cnc_reinf_set_can_enter_return(int);
void cnc_reinf_set_random_pick_return(int);
void *cnc_reinf_teamtype_create(void);
void cnc_reinf_teamtype_set_house(void*,int8_t);
void cnc_reinf_teamtype_set_origin(void*,int);
void cnc_reinf_teamtype_set_class_count(void*,int);
void cnc_reinf_teamtype_set_mission_count(void*,int);
void cnc_reinf_teamtype_set_member(void*,int,const void*,int);
void cnc_reinf_teamtype_set_mission(void*,int,int8_t,int);
int cnc_reinf_teamtype_get_mission_count(const void*);
int8_t cnc_reinf_teamtype_get_mission_type(const void*,int);
int cnc_reinf_teamtype_get_mission_value(const void*,int);
int cnc_reinf_teamtype_get_class_count(const void*);
const char *cnc_reinf_teamtype_get_ini_name(const void*);
unsigned cnc_reinf_do_reinforcements(const void*);
unsigned cnc_reinf_create_special(void*,const void*,const void*,int8_t,int);
int cnc_reinf_create_air(void*,int8_t,int,int8_t,unsigned,unsigned,int8_t);
unsigned cnc_reinf_need_to_take(const void*);
unsigned cnc_reinf_pop_group(void*,void*);
void *cnc_reinf_create_group(const void*);
unsigned cnc_reinf_consists_only_infantry(const void*);
void *cnc_reinf_who_can_pop_out(int16_t);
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
	cnc_reinf_record_reset();
}

static void CheckRecords(const char *name)
{
	const CNC_Reinf_Record *a = CNC_Reinf_Record_Get();
	const CNC_Reinf_Record *b = cnc_reinf_record_get();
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
#undef RC
}

static void SetHouseBoth(int house,int edge,int player)
{
	CNC_Reinf_SetHouse(house,house,edge,player);
	cnc_reinf_set_house(house,(int8_t)house,(int8_t)edge,player);
}

int main(void)
{
	// --- _Need_To_Take ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	CNC_Reinf_SetAircraftType(AIRCRAFT_YAK,AIRCRAFT_YAK,0,SPEED_WINGED);
	cnc_reinf_set_aircraft_type(AIRCRAFT_YAK,AIRCRAFT_YAK,0,SPEED_WINGED);
	CNC_Reinf_SetGetQuantityReturn(1); cnc_reinf_set_get_quantity_return(1);
	{
		int me_c = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(me_c,AIRCRAFT_YAK);
		CNC_Reinf_SetObjectHouse(me_c,HOUSE_GOOD);
		int me_r = cnc_reinf_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_set_object_aircraft_class(me_r,AIRCRAFT_YAK);
		cnc_reinf_set_object_house(me_r,HOUSE_GOOD);
		CHECK_EQ("need.take",cnc_reinf_need_to_take(cnc_reinf_object_ptr(me_r)),
			_Need_To_Take((AircraftClass const *)CNC_Reinf_ObjPtr(me_c))?1:0);
		int other_c = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(other_c,AIRCRAFT_YAK);
		CNC_Reinf_SetObjectHouse(other_c,HOUSE_GOOD);
		((AircraftClass *)CNC_Reinf_ObjPtr(other_c))->IsOwnedByPlayer = 1;
		CNC_Reinf_RegisterAircraft(other_c);
		int other_r = cnc_reinf_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_set_object_aircraft_class(other_r,AIRCRAFT_YAK);
		cnc_reinf_set_object_house(other_r,HOUSE_GOOD);
		cnc_reinf_set_is_owned_by_player(other_r,1);
		cnc_reinf_register_aircraft(other_r);
		CHECK_EQ("need.skip",cnc_reinf_need_to_take(cnc_reinf_object_ptr(me_r)),
			_Need_To_Take((AircraftClass const *)CNC_Reinf_ObjPtr(me_c))?1:0);
	}
	CheckRecords("need");

	// --- _Create_Group (via Do_Reinforcements on both sides) ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	CNC_Reinf_SetType(0,4,SPEED_WINGED); cnc_reinf_set_type(0,4,SPEED_WINGED);
	CNC_Reinf_SetType(1,0,SPEED_WINGED); cnc_reinf_set_type(1,0,SPEED_WINGED);
	CNC_Reinf_SetAircraftType(AIRCRAFT_TRANSPORT,AIRCRAFT_TRANSPORT,4,SPEED_WINGED);
	cnc_reinf_set_aircraft_type(AIRCRAFT_TRANSPORT,AIRCRAFT_TRANSPORT,4,SPEED_WINGED);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_set_map_calc_cell_return(500);
	{
		int tc = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(tc,AIRCRAFT_TRANSPORT);
		CNC_Reinf_SetObjectTypePtr(tc,0);
		int pc = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		int nc = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		CNC_Reinf_QueueCreate(tc); CNC_Reinf_QueueCreate(pc); CNC_Reinf_QueueCreate(nc);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->Origin = -1;
		ttc->ClassCount = 2;
		ttc->Members[0].Class = CNC_Reinf_TypePtr(0);
		ttc->Members[0].Quantity = 1;
		ttc->Members[1].Class = CNC_Reinf_TypePtr(1);
		ttc->Members[1].Quantity = 2;
		ttc->MissionCount = 1;
		ttc->MissionList[0].Mission = TMISSION_UNLOAD;
		bool okc = Do_Reinforcements(ttc);
		CHECK_EQ("group.cpp_loaner",CNC_Reinf_GetIsALoaner(tc),1);
		CHECK_EQ("group.cpp_plain_next",CNC_Reinf_ObjNextId(nc),pc);

		int tr = cnc_reinf_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_set_object_aircraft_class(tr,AIRCRAFT_TRANSPORT);
		cnc_reinf_set_object_type_ptr(tr,0);
		int pr = cnc_reinf_new_object(0,RTTI_INFANTRY);
		int nr = cnc_reinf_new_object(0,RTTI_INFANTRY);
		cnc_reinf_queue_create(tr); cnc_reinf_queue_create(pr); cnc_reinf_queue_create(nr);
		void *ttr = cnc_reinf_teamtype_create();
		cnc_reinf_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_teamtype_set_origin(ttr,-1);
		cnc_reinf_teamtype_set_class_count(ttr,2);
		cnc_reinf_teamtype_set_member(ttr,0,cnc_reinf_type_ptr(0),1);
		cnc_reinf_teamtype_set_member(ttr,1,cnc_reinf_type_ptr(1),2);
		cnc_reinf_teamtype_set_mission_count(ttr,1);
		cnc_reinf_teamtype_set_mission(ttr,0,TMISSION_UNLOAD,0);
		unsigned okr = cnc_reinf_do_reinforcements(ttr);
		CHECK_EQ("group.ok",okr,okc?1:0);
		CHECK_EQ("group.loaner",cnc_reinf_get_is_loaner(tr),CNC_Reinf_GetIsALoaner(tc));
		CHECK_EQ("group.plain_next",cnc_reinf_obj_next_id(nr),pr);
		CHECK_EQ("group.initiated",cnc_reinf_get_is_initiated(tr),1);
	}
	CheckRecords("group");

	// --- _Pop_Group_Out_Of_Object (via Rust ABI + C++ Do_Reinf pop path) ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	CNC_Reinf_SetType(1,0,SPEED_WINGED); cnc_reinf_set_type(1,0,SPEED_WINGED);
	{
		int inf_c = CNC_Reinf_NewObject(4,RTTI_INFANTRY);
		CNC_Reinf_QueueCreate(inf_c);
		int host_c = CNC_Reinf_NewObject(3,RTTI_BUILDING);
		CNC_Reinf_SetStrength(host_c,5);
		CNC_Reinf_SetWaypoint(3,1000);
		CNC_Reinf_SetCellBuilding(1000,host_c);
		CNC_Reinf_SetExitObjectReturn(2);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->Origin = 3;
		ttc->ClassCount = 1;
		ttc->Members[0].Class = CNC_Reinf_TypePtr(1);
		ttc->Members[0].Quantity = 1;
		ttc->MissionCount = 1;
		ttc->MissionList[0].Mission = TMISSION_UNLOAD;
		bool okc = Do_Reinforcements(ttc);

		int inf_r = cnc_reinf_new_object(4,RTTI_INFANTRY);
		cnc_reinf_queue_create(inf_r);
		int host_r = cnc_reinf_new_object(3,RTTI_BUILDING);
		cnc_reinf_set_strength(host_r,5);
		cnc_reinf_set_waypoint(3,1000);
		cnc_reinf_set_cell_building(1000,host_r);
		cnc_reinf_set_exit_object_return(2);
		void *ttr = cnc_reinf_teamtype_create();
		cnc_reinf_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_teamtype_set_origin(ttr,3);
		cnc_reinf_teamtype_set_class_count(ttr,1);
		cnc_reinf_teamtype_set_member(ttr,0,cnc_reinf_type_ptr(1),1);
		cnc_reinf_teamtype_set_mission_count(ttr,1);
		cnc_reinf_teamtype_set_mission(ttr,0,TMISSION_UNLOAD,0);
		unsigned okr = cnc_reinf_do_reinforcements(ttr);
		CHECK_EQ("pop.ok",okr,okc?1:0);
	}
	CheckRecords("pop");

	// --- _Who_Can_Pop_Out_Of (Rust ABI vs C++ via Do_Reinf infantry path) ---
	// Covered indirectly above; direct Rust pin:
	ResetBoth();
	CNC_Reinf_SetUnitType(0,0,2,SPEED_WINGED); cnc_reinf_set_unit_type(0,0,2,SPEED_WINGED);
	{
		int b = cnc_reinf_new_object(3,RTTI_BUILDING);
		cnc_reinf_set_strength(b,5);
		int u = cnc_reinf_new_object(2,RTTI_UNIT);
		cnc_reinf_set_strength(u,5);
		cnc_reinf_set_object_unit_class(u,0);
		cnc_reinf_set_cell_building(1000,b);
		CHECK_EQ("who.building",cnc_reinf_obj_id_of(cnc_reinf_who_can_pop_out(1000)),b);
		cnc_reinf_set_cell_unit(1001,u);
		CHECK_EQ("who.unit",cnc_reinf_obj_id_of(cnc_reinf_who_can_pop_out(1000)),u);
	}

	// --- Do_Reinforcements placement ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	CNC_Reinf_SetType(1,0,SPEED_WINGED); cnc_reinf_set_type(1,0,SPEED_WINGED);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_set_map_calc_cell_return(500);
	{
		int oc = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		CNC_Reinf_SetObjectTypePtr(oc,1);
		CNC_Reinf_QueueCreate(oc);
		TeamTypeClass *ttc = new TeamTypeClass();
		ttc->House = HOUSE_GOOD;
		ttc->Origin = -1;
		ttc->ClassCount = 1;
		ttc->Members[0].Class = CNC_Reinf_TypePtr(1);
		ttc->Members[0].Quantity = 1;
		ttc->MissionCount = 0;
		bool okc = Do_Reinforcements(ttc);
		CHECK_EQ("doreinf.missioncount",ttc->MissionCount,1);
		CHECK_EQ("doreinf.missiontype",(long)ttc->MissionList[0].Mission,(long)TMISSION_ATT_WAYPT);

		int orr = cnc_reinf_new_object(0,RTTI_INFANTRY);
		cnc_reinf_set_object_type_ptr(orr,1);
		cnc_reinf_queue_create(orr);
		void *ttr = cnc_reinf_teamtype_create();
		cnc_reinf_teamtype_set_house(ttr,HOUSE_GOOD);
		cnc_reinf_teamtype_set_origin(ttr,-1);
		cnc_reinf_teamtype_set_class_count(ttr,1);
		cnc_reinf_teamtype_set_member(ttr,0,cnc_reinf_type_ptr(1),1);
		cnc_reinf_teamtype_set_mission_count(ttr,0);
		unsigned okr = cnc_reinf_do_reinforcements(ttr);
		CHECK_EQ("doreinf.ok",okr,okc?1:0);
		CHECK_EQ("doreinf.r_missioncount",cnc_reinf_teamtype_get_mission_count(ttr),1);
		CHECK_EQ("doreinf.r_missiontype",cnc_reinf_teamtype_get_mission_type(ttr,0),TMISSION_ATT_WAYPT);
		CHECK_EQ("doreinf.r_missionvalue",cnc_reinf_teamtype_get_mission_value(ttr,0),-1);
	}
	CheckRecords("doreinf");

	// --- Create_Special_Reinforcement ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_EAST,1);
	CNC_Reinf_SetType(1,0,SPEED_WINGED); cnc_reinf_set_type(1,0,SPEED_WINGED);
	CNC_Reinf_SetMapCalcCellReturn(500); cnc_reinf_set_map_calc_cell_return(500);
	{
		int oc = CNC_Reinf_NewObject(0,RTTI_INFANTRY);
		CNC_Reinf_SetObjectTypePtr(oc,1);
		CNC_Reinf_QueueCreate(oc);
		bool okc = Create_Special_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),
			CNC_Reinf_TypePtr(1),NULL,TMISSION_NONE,0);
		int orr = cnc_reinf_new_object(0,RTTI_INFANTRY);
		cnc_reinf_set_object_type_ptr(orr,1);
		cnc_reinf_queue_create(orr);
		unsigned okr = cnc_reinf_create_special(cnc_reinf_house_ptr(HOUSE_GOOD),
			cnc_reinf_type_ptr(1),NULL,TMISSION_NONE,0);
		CHECK_EQ("special.ok",okr,okc?1:0);
		bool failc = Create_Special_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),
			CNC_Reinf_TypePtr(1),NULL,TMISSION_NONE,0);
		unsigned failr = cnc_reinf_create_special(cnc_reinf_house_ptr(HOUSE_GOOD),
			cnc_reinf_type_ptr(1),NULL,TMISSION_NONE,0);
		CHECK_EQ("special.fail",failr,failc?1:0);
	}
	CheckRecords("special");

	// --- Create_Air_Reinforcement ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	CNC_Reinf_SetAircraftType(AIRCRAFT_YAK,AIRCRAFT_YAK,0,SPEED_WINGED);
	cnc_reinf_set_aircraft_type(AIRCRAFT_YAK,AIRCRAFT_YAK,0,SPEED_WINGED);
	CNC_Reinf_SetMapCalcCellReturn(700); cnc_reinf_set_map_calc_cell_return(700);
	{
		int jc = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(jc,AIRCRAFT_YAK);
		CNC_Reinf_QueueCreate(jc);
		int nc = Create_Air_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),AIRCRAFT_YAK,1,
			MISSION_ATTACK,55,66,INFANTRY_NONE);
		int jr = cnc_reinf_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_set_object_aircraft_class(jr,AIRCRAFT_YAK);
		cnc_reinf_queue_create(jr);
		int nr = cnc_reinf_create_air(cnc_reinf_house_ptr(HOUSE_GOOD),AIRCRAFT_YAK,1,
			MISSION_ATTACK,55,66,INFANTRY_NONE);
		CHECK_EQ("air.count",nr,nc);
		CHECK_EQ("air.loaner",cnc_reinf_get_is_loaner(jr),CNC_Reinf_GetIsALoaner(jc));
		CNC_Reinf_SetIsTanyaDead(1); cnc_reinf_set_is_tanya_dead(1);
		int nc2 = Create_Air_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),AIRCRAFT_YAK,2,
			MISSION_ATTACK,0,0,INFANTRY_TANYA);
		int nr2 = cnc_reinf_create_air(cnc_reinf_house_ptr(HOUSE_GOOD),AIRCRAFT_YAK,2,
			MISSION_ATTACK,0,0,INFANTRY_TANYA);
		CHECK_EQ("air.tanya",nr2,nc2);
	}
	CheckRecords("air");

	// --- Create_Air failure ---
	ResetBoth();
	SetHouseBoth(HOUSE_GOOD,SOURCE_NORTH,1);
	CNC_Reinf_SetAircraftType(AIRCRAFT_YAK,AIRCRAFT_YAK,0,SPEED_WINGED);
	cnc_reinf_set_aircraft_type(AIRCRAFT_YAK,AIRCRAFT_YAK,0,SPEED_WINGED);
	CNC_Reinf_SetMapCalcCellReturn(700); cnc_reinf_set_map_calc_cell_return(700);
	CNC_Reinf_SetUnlimboReturn(0); cnc_reinf_set_unlimbo_return(0);
	{
		int jc = CNC_Reinf_NewObject(1,RTTI_AIRCRAFT);
		CNC_Reinf_SetObjectAircraftClass(jc,AIRCRAFT_YAK);
		CNC_Reinf_QueueCreate(jc);
		int nc = Create_Air_Reinforcement(CNC_Reinf_HousePtr(HOUSE_GOOD),AIRCRAFT_YAK,1,
			MISSION_ATTACK,0,0,INFANTRY_NONE);
		int jr = cnc_reinf_new_object(1,RTTI_AIRCRAFT);
		cnc_reinf_set_object_aircraft_class(jr,AIRCRAFT_YAK);
		cnc_reinf_queue_create(jr);
		int nr = cnc_reinf_create_air(cnc_reinf_house_ptr(HOUSE_GOOD),AIRCRAFT_YAK,1,
			MISSION_ATTACK,0,0,INFANTRY_NONE);
		CHECK_EQ("airfail.count",nr,nc);
	}
	CheckRecords("airfail");

	printf("reinf_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
