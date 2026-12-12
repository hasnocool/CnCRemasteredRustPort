// Differential harness for the Red Alert `FootClass`.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/foot \
//     -isystem cpp/win32shim cpp/harness/foot_td_diff.cpp \
//     cpp/extracted/foot/foot.cpp cpp/extracted/foot/footstub.cpp \
//     rust/target/release/libcnc_foot.a -lpthread -ldl -lm \
//     -o /tmp/cnc_foot_diff

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstddef>

#define protected public
#define private public
#include "footstub.h"
#undef private
#undef protected

struct CNC_Foot_Record {
	int HouseRefund_Calls;
	int HouseRefund_LastMoney;
	int MapPickUp_Calls;
	int MapPickUp_LastCell;
	int MapPickUp_LastObjNonNull;
	int MapPlaceDown_Calls;
	int MapPlaceDown_LastCell;
	int MapPlaceDown_LastObjNonNull;
	int MapRefresh_Calls;
	int MapRefresh_LastCell;
	int MapRefresh_ListNonNull;
	int MapPixelCoord_Return;
	int MapPixelCoord_Calls;
	int MapPixelCoord_LastX;
	int MapPixelCoord_LastY;
	int GoodieCheck_Calls;
	int GoodieCheck_LastObjNonNull;
	int GoodieCheck_LastSteel;
	int GoodieCheck_Return;
	int GetTrigger_Calls;
	int GetTrigger_ReturnNonNull;
	int TriggerSpring_Calls;
	int TriggerSpring_LastEvent;
	int TriggerSpring_LastCell;
	int TriggerSpring_LastObjNonNull;
	int TriggerSpring_Return;
	int TeamRemove_Calls;
	int TeamRemove_LastObjNonNull;
	int TeamTookDamage_Calls;
	int TeamTookDamage_LastObjNonNull;
	int TeamTookDamage_LastResult;
	int TeamTookDamage_LastSourceNonNull;
	int TechnoLimbo_Calls;
	int TechnoLimbo_Return;
	int TechnoCanDemolish_Calls;
	int TechnoCanDemolish_Return;
	int TechnoDeleteThis_Calls;
	int SetMission_Calls;
	int SetMission_Last;
	int IRandom_Calls;
	int IRandom_LastMin;
	int IRandom_LastMax;
	int IRandom_Return;
	int MouseX_Calls;
	int MouseX_Return;
	int MouseY_Calls;
	int MouseY_Return;
	int OutListAdd_Calls;
	int OutListAdd_LastType;
	int OutListAdd_LastHouse;
	int OutListAdd_LastCoord;
	int OutListAdd_LastData;
	int OverlapList_Calls;
	int TargetLegal_Calls;
	int TargetLegal_Last;
	int TargetLegal_Return;
	int Speak_Calls;
	int Speak_LastVox;
	int Speak_LastHouseNonNull;
	int Speak_LastCoord;
	int AsTargetCell_Calls;
	int AsTargetCell_Last;
	int AsTargetCoord_Calls;
	int AsTargetCoord_Last;
	int AsTechno_Calls;
	int AsTechno_Last;
	int AsCoord_Calls;
	int AsCoord_Last;
	int AsCell_Calls;
	int AsCell_Last;
	int Nearby_Calls;
	int Calculated_Calls;
};

extern "C" {
const CNC_Foot_Record *CNC_Foot_Record_Get(void);
void CNC_Foot_Record_Reset(void);
void CNC_Foot_Set_Frame(int);
void CNC_Foot_Set_GameActive(int);
void CNC_Foot_Set_SpecialFlag(int);
void CNC_Foot_Set_MPlayerBlitz(int);
void CNC_Foot_Set_MPlayerBases(int);
void CNC_Foot_Set_MapPixelCoord_Return(unsigned);
void CNC_Foot_Set_GoodieCheck_Return(int);
void CNC_Foot_Set_GetTrigger_ReturnNonNull(int);
void CNC_Foot_Set_TriggerSpring_Return(int);
void CNC_Foot_Set_TechnoLimbo_Return(int);
void CNC_Foot_Set_TechnoCanDemolish_Return(int);
void CNC_Foot_Set_IRandom_Return(int);
void CNC_Foot_Set_MouseX_Return(int);
void CNC_Foot_Set_MouseY_Return(int);
void CNC_Foot_Set_TargetLegal_Return(int);
void CNC_Foot_Set_PlayerPtr(void*);

void *cnc_foot_create(int8_t);
void *cnc_foot_create_default(void);
void cnc_foot_destroy(void*);
unsigned cnc_foot_flag_word(const void*);
void cnc_foot_set_flag_word(void*,unsigned);
unsigned cnc_foot_flag_word_bytes(void);
void cnc_foot_record_reset(void);
void cnc_foot_record_get(CNC_Foot_Record*);
void cnc_foot_set_frame(int);
void cnc_foot_set_game_active(int);
void cnc_foot_set_special_flag(int);
void cnc_foot_set_mplayer_blitz(int);
void cnc_foot_set_mplayer_bases(int);
void cnc_foot_set_player_ptr(void*);
void cnc_foot_set_game_to_play(unsigned char);
void cnc_foot_set_options_death_announce(unsigned);
void cnc_foot_set_special(unsigned,unsigned);
void cnc_foot_set_target_legal_return(int);
void cnc_foot_set_goodie_check_return(int);
void cnc_foot_set_irandom_return(int);
void cnc_foot_set_techno_limbo_return(int);
void cnc_foot_set_techno_can_demolish_return(int);
void *cnc_foot_house_create(void);
void cnc_foot_house_destroy(void*);
void cnc_foot_house_set_max_unit(void*,unsigned);
void cnc_foot_house_set_is_human(void*,unsigned);
void cnc_foot_house_set_act_like(void*,int8_t);
void *cnc_foot_team_create(void);
void cnc_foot_team_destroy(void*);
void cnc_foot_set_coord(void*,unsigned);
unsigned cnc_foot_get_coord(const void*);
void cnc_foot_set_house(void*,void*);
void cnc_foot_set_tarcom(void*,uint16_t);
uint16_t cnc_foot_get_tarcom(const void*);
void cnc_foot_set_navcom(void*,uint16_t);
uint16_t cnc_foot_get_navcom(const void*);
void cnc_foot_set_suspended_navcom(void*,uint16_t);
uint16_t cnc_foot_get_suspended_navcom(const void*);
void cnc_foot_set_archive_target(void*,uint16_t);
uint16_t cnc_foot_get_archive_target(const void*);
unsigned char cnc_foot_get_group(const void*);
void cnc_foot_set_team(void*,void*);
int cnc_foot_get_team_nonnull(const void*);
void cnc_foot_set_speed_value(void*,unsigned char);
unsigned char cnc_foot_get_speed_value(const void*);
void cnc_foot_set_flag(void*,unsigned,unsigned);
void cnc_foot_set_is_active(void*,unsigned);
unsigned cnc_foot_get_flag(const void*,unsigned);
void cnc_foot_set_mission_value(void*,int8_t);
int8_t cnc_foot_get_mission_value(const void*);
void cnc_foot_set_suspended_mission_value(void*,int8_t);
int8_t cnc_foot_get_suspended_mission_value(const void*);
void cnc_foot_set_mission_queue_value(void*,int8_t);
void cnc_foot_set_path(void*,unsigned long,int8_t);
int8_t cnc_foot_get_path(const void*,unsigned long);
void cnc_foot_set_head_to_coord(void*,unsigned);
unsigned cnc_foot_get_head_to_coord(const void*);
void cnc_foot_set_path_delay(void*,int,int);
int cnc_foot_get_path_delay_started(const void*);
int cnc_foot_get_path_delay_delay(const void*);
int cnc_foot_get_try_try_again(const void*);
void cnc_foot_set_speed(void*,int);
int cnc_foot_mark(void*,unsigned char);
int cnc_foot_basic_path(void*);
int cnc_foot_mission_move(void*);
int cnc_foot_mission_capture(void*);
int cnc_foot_mission_attack(void*);
int cnc_foot_mission_guard(void*);
int cnc_foot_mission_hunt(void*);
int cnc_foot_mission_timed_hunt(void*);
int cnc_foot_mission_enter(void*);
int cnc_foot_mission_guard_area(void*);
int cnc_foot_stop_driver(void*);
int cnc_foot_start_driver(void*,unsigned*);
unsigned cnc_foot_sort_y(const void*);
void cnc_foot_stun(void*);
void cnc_foot_approach_target(void*);
int cnc_foot_unlimbo(void*,unsigned,unsigned char);
void cnc_foot_assign_mission(void*,int8_t);
int cnc_foot_limbo(void*);
unsigned char cnc_foot_take_damage(void*,int*,int,int8_t,void*,int);
void cnc_foot_per_cell_process(void*,int);
void cnc_foot_override_mission(void*,int8_t,uint16_t,uint16_t);
int cnc_foot_restore_mission(void*);
unsigned char cnc_foot_receive_message(void*,void*,unsigned char,int*);
void cnc_foot_assign_destination(void*,uint16_t);
void cnc_foot_detach_all(void*,int);
void cnc_foot_detach(void*,uint16_t,int);
int cnc_foot_rescue_mission(void*,uint16_t);
void cnc_foot_death_announcement(const void*,const void*);
int cnc_foot_offload_tiberium_bail(void*);
unsigned char cnc_foot_can_enter_cell(const void*,int16_t,int8_t);
int cnc_foot_can_demolish(const void*);
void cnc_foot_sell_back(void*,int);
unsigned cnc_foot_likely_coord(const void*);
}

static int Checks = 0;
static int Failures = 0;

#define CHECK_EQ(name, got, want) do { \
	Checks++; \
	long long g_ = (long long)(got); long long w_ = (long long)(want); \
	if (g_ != w_) { Failures++; printf("FAIL %s: got %lld want %lld\n", name, g_, w_); } \
} while (0)

static CNC_Foot_Record RecordB;

static void ResetBoth(void)
{
	CNC_Foot_Record_Reset();
	cnc_foot_record_reset();
	CNC_Foot_Set_Frame(1000);
	cnc_foot_set_frame(1000);
	CNC_Foot_Set_GameActive(0);
	cnc_foot_set_game_active(0);
	CNC_Foot_Set_SpecialFlag(0);
	cnc_foot_set_special_flag(0);
	CNC_Foot_Set_MPlayerBlitz(0);
	cnc_foot_set_mplayer_blitz(0);
	CNC_Foot_Set_MPlayerBases(0);
	cnc_foot_set_mplayer_bases(0);
	CNC_Foot_Set_TargetLegal_Return(0);
	cnc_foot_set_target_legal_return(0);
	CNC_Foot_Set_GoodieCheck_Return(1);
	cnc_foot_set_goodie_check_return(1);
	CNC_Foot_Set_IRandom_Return(0);
	cnc_foot_set_irandom_return(0);
	CNC_Foot_Set_TechnoLimbo_Return(1);
	cnc_foot_set_techno_limbo_return(1);
	CNC_Foot_Set_TechnoCanDemolish_Return(1);
	cnc_foot_set_techno_can_demolish_return(1);
	cnc_foot_set_game_to_play(GAME_NORMAL);
	cnc_foot_set_options_death_announce(0);
	cnc_foot_set_special(0,0);
	GameToPlay = GAME_NORMAL;
}

static void CheckRecords(const char *name)
{
	const CNC_Foot_Record *a = CNC_Foot_Record_Get();
	cnc_foot_record_get(&RecordB);
	const CNC_Foot_Record *b = &RecordB;
	char buf[160];
#define RC(field) do { snprintf(buf,sizeof buf,"%s.%s",name,#field); CHECK_EQ(buf,a->field,b->field); } while(0)
	RC(HouseRefund_Calls); RC(HouseRefund_LastMoney);
	RC(MapPickUp_Calls); RC(MapPickUp_LastCell); RC(MapPickUp_LastObjNonNull);
	RC(MapPlaceDown_Calls); RC(MapPlaceDown_LastCell); RC(MapPlaceDown_LastObjNonNull);
	RC(MapRefresh_Calls); RC(MapRefresh_LastCell); RC(MapRefresh_ListNonNull);
	RC(MapPixelCoord_Return); RC(MapPixelCoord_Calls); RC(MapPixelCoord_LastX); RC(MapPixelCoord_LastY);
	RC(GoodieCheck_Calls); RC(GoodieCheck_LastObjNonNull); RC(GoodieCheck_LastSteel); RC(GoodieCheck_Return);
	RC(GetTrigger_Calls); RC(GetTrigger_ReturnNonNull);
	RC(TriggerSpring_Calls); RC(TriggerSpring_LastEvent); RC(TriggerSpring_LastCell); RC(TriggerSpring_Return);
	RC(TeamRemove_Calls); RC(TeamRemove_LastObjNonNull);
	RC(TeamTookDamage_Calls); RC(TeamTookDamage_LastObjNonNull); RC(TeamTookDamage_LastResult); RC(TeamTookDamage_LastSourceNonNull);
	RC(TechnoLimbo_Calls); RC(TechnoLimbo_Return);
	RC(TechnoCanDemolish_Calls); RC(TechnoCanDemolish_Return);
	RC(TechnoDeleteThis_Calls);
	RC(SetMission_Calls); RC(SetMission_Last);
	RC(IRandom_Calls); RC(IRandom_LastMin); RC(IRandom_LastMax); RC(IRandom_Return);
	RC(MouseX_Calls); RC(MouseX_Return); RC(MouseY_Calls); RC(MouseY_Return);
	RC(OutListAdd_Calls); RC(OutListAdd_LastType); RC(OutListAdd_LastHouse); RC(OutListAdd_LastCoord); RC(OutListAdd_LastData);
	RC(OverlapList_Calls);
	RC(TargetLegal_Calls); RC(TargetLegal_Last); RC(TargetLegal_Return);
	RC(Speak_Calls); RC(Speak_LastVox); RC(Speak_LastHouseNonNull); RC(Speak_LastCoord);
	RC(AsTargetCell_Calls); RC(AsTargetCell_Last);
	RC(AsTargetCoord_Calls); RC(AsTargetCoord_Last);
	RC(AsTechno_Calls); RC(AsTechno_Last);
	RC(AsCoord_Calls); RC(AsCoord_Last);
	RC(AsCell_Calls); RC(AsCell_Last);
#undef RC
}

static HouseClass HouseCpp;
static void *HouseRs;
static HouseClass House2Cpp;
static void *House2Rs;
static TeamClass TeamCpp;
static void *TeamRs;

static void SetupHouses(unsigned cur)
{
	memset(&HouseCpp, 0, sizeof(HouseCpp));
	memset(&House2Cpp, 0, sizeof(House2Cpp));
	PlayerPtr = &HouseCpp;
	CNC_Foot_Set_PlayerPtr(&HouseCpp);
	HouseRs = cnc_foot_house_create();
	cnc_foot_set_player_ptr(HouseRs);
	House2Rs = cnc_foot_house_create();
	memset(&TeamCpp, 0, sizeof(TeamCpp));
	TeamRs = cnc_foot_team_create();
}

static void TeardownHouses(void)
{
	cnc_foot_house_destroy(HouseRs);
	cnc_foot_house_destroy(House2Rs);
	cnc_foot_team_destroy(TeamRs);
	HouseRs = House2Rs = TeamRs = 0;
}

int main(void)
{
	// --- normal constructor ---
	ResetBoth(); SetupHouses(5);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		CHECK_EQ("ctor.speed", cnc_foot_get_speed_value(r), (long)c.Speed);
		CHECK_EQ("ctor.navcom", cnc_foot_get_navcom(r), (long)c.NavCom);
		CHECK_EQ("ctor.group", cnc_foot_get_group(r), (long)c.Group);
		CHECK_EQ("ctor.path0", cnc_foot_get_path(r,0), (long)c.Path[0]);
		CHECK_EQ("ctor.try", cnc_foot_get_try_try_again(r), (long)c.TryTryAgain);
		CHECK_EQ("ctor.pd_started", cnc_foot_get_path_delay_started(r), (long)c.PathDelay.Started);
		CHECK_EQ("ctor.pd_delay", cnc_foot_get_path_delay_delay(r), (long)c.PathDelay.DelayTime);
		CHECK_EQ("ctor.headto", cnc_foot_get_head_to_coord(r), (long)c.HeadToCoord);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("ctor");

	// --- destructor (GameActive on/off) ---
	ResetBoth(); SetupHouses(5);
	CNC_Foot_Set_GameActive(1); cnc_foot_set_game_active(1);
	{
		FootClass *c = new FootClass(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		delete c;
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("dtor_active");

	ResetBoth(); SetupHouses(5);
	{
		FootClass *c = new FootClass(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		delete c;
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("dtor_inactive");

	// --- Set_Speed / Sort_Y / Likely_Coord ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Set_Speed(300); cnc_foot_set_speed(r,300);
		CHECK_EQ("speed.300", cnc_foot_get_speed_value(r), (long)c.Speed);
		CHECK_EQ("speed.300_val", (long)c.Speed, 44);
		c.Set_Speed(-1); cnc_foot_set_speed(r,-1);
		CHECK_EQ("speed.neg", cnc_foot_get_speed_value(r), (long)c.Speed);
		c.Coord = XY_Coord(100,200); cnc_foot_set_coord(r,XY_Coord(100,200));
		CHECK_EQ("sorty.normal", cnc_foot_sort_y(r), (long)c.Sort_Y());
		CHECK_EQ("sorty.normal_val", (long)c.Sort_Y(), (long)(XY_Coord(100,200) + 0x00300000L));
		c.IsUnloading = 1; cnc_foot_set_flag(r,7,1);
		CHECK_EQ("sorty.unload", cnc_foot_sort_y(r), (long)c.Sort_Y());
		CHECK_EQ("sorty.unload_val", (long)c.Sort_Y(), (long)(XY_Coord(100,200) + 0x01000000L));
		c.IsUnloading = 0; cnc_foot_set_flag(r,7,0);
		CHECK_EQ("likely.coord", cnc_foot_likely_coord(r), (long)c.Likely_Coord());
		c.HeadToCoord = 0x12345678; cnc_foot_set_head_to_coord(r,0x12345678);
		CHECK_EQ("likely.headto", cnc_foot_likely_coord(r), (long)c.Likely_Coord());
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("speed_sorty");

	// --- Stop_Driver / Start_Driver ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		CHECK_EQ("stop.empty", cnc_foot_stop_driver(r), c.Stop_Driver()?1:0);
		c.HeadToCoord = 777; cnc_foot_set_head_to_coord(r,777);
		c.Set_Speed(9); cnc_foot_set_speed(r,9);
		c.IsDriving = 1; cnc_foot_set_flag(r,6,1);
		CHECK_EQ("stop.full", cnc_foot_stop_driver(r), c.Stop_Driver()?1:0);
		CHECK_EQ("stop.headto", cnc_foot_get_head_to_coord(r), (long)c.HeadToCoord);
		CHECK_EQ("stop.speed", cnc_foot_get_speed_value(r), (long)c.Speed);
		CHECK_EQ("stop.driving", cnc_foot_get_flag(r,6), (long)c.IsDriving);
		COORDINATE h1 = XY_Coord(10,20); COORDINATE h2 = h1;
		CHECK_EQ("start.ok", cnc_foot_start_driver(r,&h2), c.Start_Driver(h1)?1:0);
		CHECK_EQ("start.headto", cnc_foot_get_head_to_coord(r), (long)c.HeadToCoord);
		CHECK_EQ("start.driving", cnc_foot_get_flag(r,6), (long)c.IsDriving);
		CNC_Foot_Set_GoodieCheck_Return(0); cnc_foot_set_goodie_check_return(0);
		COORDINATE h3 = XY_Coord(30,40); COORDINATE h4 = h3;
		CHECK_EQ("start.no_goodie", cnc_foot_start_driver(r,&h4), c.Start_Driver(h3)?1:0);
		CHECK_EQ("start.no_goodie_headto", cnc_foot_get_head_to_coord(r), (long)c.HeadToCoord);
		CHECK_EQ("start.no_goodie_driving", cnc_foot_get_flag(r,6), (long)c.IsDriving);
		COORDINATE h5 = 0; COORDINATE h6 = 0;
		CHECK_EQ("start.zero", cnc_foot_start_driver(r,&h6), c.Start_Driver(h5)?1:0);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("driver");

	// --- mission delays (illegal targets) ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		long cr_move = (long)c.Mission_Move();
		CHECK_EQ("move.ret", cnc_foot_mission_move(r), cr_move);
		// Stub MissionControl table is zeroed, so Normal_Delay==0 and the
		// illegal-target early path returns 1 (both sides agree, see .ret).
		CHECK_EQ("move.ret_val", cr_move, 1);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("mission_move");

	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.Coord = XY_Coord(100,200); cnc_foot_set_coord(r,XY_Coord(100,200));
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		long cr_capture = (long)c.Mission_Capture();
		CHECK_EQ("capture.ret", cnc_foot_mission_capture(r), cr_capture);
		CHECK_EQ("capture.ret_val", cr_capture, 0);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("mission_capture");

	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		// Stub TechnoClass ctor leaves TarCom uninitialized; pin both sides.
		c.TarCom = 0; cnc_foot_set_tarcom(r,0);
		long cr_attack = (long)c.Mission_Attack();
		CHECK_EQ("attack.ret", cnc_foot_mission_attack(r), cr_attack);
		CHECK_EQ("attack.ret_val", cr_attack, 0);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("mission_attack");

	ResetBoth(); SetupHouses(0);
	CNC_Foot_Set_IRandom_Return(3); cnc_foot_set_irandom_return(3);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		long cr_guard = (long)c.Mission_Guard();
		CHECK_EQ("guard.ret", cnc_foot_mission_guard(r), cr_guard);
		CHECK_EQ("guard.ret_val", cr_guard, 0);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("mission_guard");

	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		long cr_hunt = (long)c.Mission_Hunt();
		CHECK_EQ("hunt.ret", cnc_foot_mission_hunt(r), cr_hunt);
		CHECK_EQ("hunt.ret_val", cr_hunt, 0);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("mission_hunt");

	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.ArchiveTarget = 55; cnc_foot_set_archive_target(r,55);
		c.MissionQueue = MISSION_NONE; cnc_foot_set_mission_queue_value(r,MISSION_NONE);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		long cr_enter = (long)c.Mission_Enter();
		CHECK_EQ("enter.ret", cnc_foot_mission_enter(r), cr_enter);
		CHECK_EQ("enter.ret_val", cr_enter, 0);
		CHECK_EQ("enter.archive", cnc_foot_get_archive_target(r), (long)c.ArchiveTarget);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("mission_enter");

	ResetBoth(); SetupHouses(0);
	CNC_Foot_Set_IRandom_Return(1); cnc_foot_set_irandom_return(1);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.Coord = XY_Coord(100,200); cnc_foot_set_coord(r,XY_Coord(100,200));
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.TarCom = 0; cnc_foot_set_tarcom(r,0);
		long cr_guardarea = (long)c.Mission_Guard_Area();
		CHECK_EQ("guardarea.ret", cnc_foot_mission_guard_area(r), cr_guardarea);
		CHECK_EQ("guardarea.ret_val", cr_guardarea, 1);
		CHECK_EQ("guardarea.archive", cnc_foot_get_archive_target(r), (long)c.ArchiveTarget);
		CHECK_EQ("guardarea.coord", cnc_foot_get_coord(r), (long)c.Coord);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("mission_guard_area");

	// --- Assign_Mission / Assign_Destination / Override / Restore ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Path[0] = FACING_E; cnc_foot_set_path(r,0,FACING_E);
		CHECK_EQ("assign.path0", cnc_foot_get_path(r,0), (long)c.Path[0]);
		CHECK_EQ("assign.mission", cnc_foot_get_mission_value(r), (long)c.Mission);
		c.Assign_Destination(99); cnc_foot_assign_destination(r,99);
		CHECK_EQ("assign.navcom", cnc_foot_get_navcom(r), (long)c.NavCom);
		c.Override_Mission(MISSION_GUARD, 11, 22); cnc_foot_override_mission(r,MISSION_GUARD,11,22);
		CHECK_EQ("override.suspended_navcom", cnc_foot_get_suspended_navcom(r), (long)c.SuspendedNavCom);
		CHECK_EQ("override.mission", cnc_foot_get_mission_value(r), (long)c.Mission);
		CHECK_EQ("override.suspended_mission", cnc_foot_get_suspended_mission_value(r), (long)c.SuspendedMission);
		CHECK_EQ("override.navcom", cnc_foot_get_navcom(r), (long)c.NavCom);
		CHECK_EQ("restore.ret", cnc_foot_restore_mission(r), c.Restore_Mission()?1:0);
		CHECK_EQ("restore.navcom", cnc_foot_get_navcom(r), (long)c.NavCom);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("assign_override");

	// --- Detach / Detach_All / Limbo ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.ArchiveTarget = 42; cnc_foot_set_archive_target(r,42);
		c.SuspendedNavCom = 42; cnc_foot_set_suspended_navcom(r,42);
		c.SuspendedMission = MISSION_HUNT; cnc_foot_set_suspended_mission_value(r,MISSION_HUNT);
		c.NavCom = 42; cnc_foot_set_navcom(r,42);
		c.Path[0] = FACING_E; cnc_foot_set_path(r,0,FACING_E);
		c.Detach(42,false); cnc_foot_detach(r,42,0);
		CHECK_EQ("detach.archive", cnc_foot_get_archive_target(r), (long)c.ArchiveTarget);
		CHECK_EQ("detach.suspended_navcom", cnc_foot_get_suspended_navcom(r), (long)c.SuspendedNavCom);
		CHECK_EQ("detach.suspended_mission", cnc_foot_get_suspended_mission_value(r), (long)c.SuspendedMission);
		CHECK_EQ("detach.navcom", cnc_foot_get_navcom(r), (long)c.NavCom);
		CHECK_EQ("detach.path0", cnc_foot_get_path(r,0), (long)c.Path[0]);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("detach");

	ResetBoth(); SetupHouses(0);
	CNC_Foot_Set_SpecialFlag(1); cnc_foot_set_special_flag(1);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.ArchiveTarget = 42; cnc_foot_set_archive_target(r,42);
		c.Detach(42,false); cnc_foot_detach(r,42,0);
		CHECK_EQ("detach_sp.archive", cnc_foot_get_archive_target(r), (long)c.ArchiveTarget);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("detach_special");

	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Team = &TeamCpp; cnc_foot_set_team(r,TeamRs);
		c.Detach_All(true); cnc_foot_detach_all(r,1);
		CHECK_EQ("detachall.team_cpp", c.Team!=NULL, 0);
		CHECK_EQ("detachall.team_rs", cnc_foot_get_team_nonnull(r), 0);
		c.Team = &TeamCpp; cnc_foot_set_team(r,TeamRs);
		CHECK_EQ("limbo.ret", cnc_foot_limbo(r), c.Limbo()?1:0);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("detachall_limbo");

	// --- Sell_Back ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.HeadToCoord = 5; cnc_foot_set_head_to_coord(r,5);
		c.Sell_Back(0); cnc_foot_sell_back(r,0);
		CHECK_EQ("sell0.headto", cnc_foot_get_head_to_coord(r), (long)c.HeadToCoord);
		FootClass *hc = new FootClass(RTTI_NONE, 0, HOUSE_GOOD);
		hc->HeadToCoord = 5; hc->IsActive = 1; cnc_foot_set_head_to_coord(r,5);
		hc->Sell_Back(1); cnc_foot_sell_back(r,1);
		// RA shipped Sell_Back ends in `delete this`: both objects are freed
		// inside the calls above, so no field reads or destroy follow.
		r = 0;
		TeardownHouses();
	}
	CheckRecords("sell_back");

	// --- Can_Demolish / Can_Enter_Cell / Offload / Rescue ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		CHECK_EQ("demolish.ret", cnc_foot_can_demolish(r), c.Can_Demolish()?1:0);
		CHECK_EQ("enter.ret", cnc_foot_can_enter_cell(r,123,FACING_N), (long)c.Can_Enter_Cell(123,FACING_N));
		CHECK_EQ("enter.ret_val", (long)c.Can_Enter_Cell(123,FACING_N), (long)MOVE_OK);
		CHECK_EQ("offload.ret", cnc_foot_offload_tiberium_bail(r), (long)c.Offload_Tiberium_Bail());
		CHECK_EQ("rescue.illegal", cnc_foot_rescue_mission(r,77), (long)c.Rescue_Mission(77));
		CNC_Foot_Set_TargetLegal_Return(1); cnc_foot_set_target_legal_return(1);
		c.TarCom = 77; cnc_foot_set_tarcom(r,77);
		CHECK_EQ("rescue.same", cnc_foot_rescue_mission(r,77), (long)c.Rescue_Mission(77));
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("demolish_etc");

	// --- Death_Announcement ---
	ResetBoth(); SetupHouses(0);
	cnc_foot_set_game_to_play(GAME_GLYPHX_MULTIPLAYER);
	Session.Type = GAME_GLYPHX_MULTIPLAYER;
	HouseCpp.IsHuman = 1; cnc_foot_house_set_is_human(HouseRs,1);
	House2Cpp.IsHuman = 1; cnc_foot_house_set_is_human(House2Rs,1);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.House = &House2Cpp; cnc_foot_set_house(r,House2Rs);
		c.Death_Announcement(NULL); cnc_foot_death_announcement(r,NULL);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("death_announce");

	// --- Per_Cell_Process / Receive_Message / Unlimbo / Take_Damage / Mark / Basic_Path ---
	ResetBoth(); SetupHouses(0);
	{
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		void *r = cnc_foot_create(HOUSE_GOOD);
		c.IsActive = 1; cnc_foot_set_is_active(r,1);
		c.Mission = MISSION_MOVE; cnc_foot_set_mission_value(r,MISSION_MOVE);
		c.Coord = XY_Coord(100,200); cnc_foot_set_coord(r,XY_Coord(100,200));
		c.Per_Cell_Process(PCP_DURING); cnc_foot_per_cell_process(r,1);
		c.NavCom = 77; cnc_foot_set_navcom(r,77);
		int p1 = -1, p2 = -1;
		CHECK_EQ("radio.ret", cnc_foot_receive_message(r,NULL,RADIO_NEED_TO_MOVE,&p2), (long)c.Receive_Message(NULL,RADIO_NEED_TO_MOVE,p1));
		CHECK_EQ("radio.param", p2, p1);
		CHECK_EQ("unlimbo.ret", cnc_foot_unlimbo(r,999,DIR_E), c.Unlimbo(999,DIR_E)?1:0);
		CHECK_EQ("unlimbo.coord", cnc_foot_get_coord(r), (long)c.Coord);
		CHECK_EQ("unlimbo.path0", cnc_foot_get_path(r,0), (long)c.Path[0]);
		int d1 = 10, d2 = 10;
		CHECK_EQ("damage.ret", cnc_foot_take_damage(r,&d2,5,0,NULL,0), (long)c.Take_Damage(d1,5,(WarheadType)0,NULL,false));
		CHECK_EQ("damage.val", d2, d1);
		CHECK_EQ("mark.ret", cnc_foot_mark(r,MARK_CHANGE), c.Mark(MARK_CHANGE)?1:0);
		CHECK_EQ("basicpath.ret", cnc_foot_basic_path(r), c.Basic_Path()?1:0);
		CHECK_EQ("basicpath.path0", cnc_foot_get_path(r,0), (long)c.Path[0]);
		cnc_foot_destroy(r);
		TeardownHouses();
	}
	CheckRecords("misc");

	// --- FOOT.H:64..155 packed bitfield word (FOOT.H:64 IsScanLimited ..
	// FOOT.H:155 IsMovingOntoBridge, 13x `unsigned :1`) -------------------
	// The shipped C++ declares one contiguous same-type bitfield run, so
	// MSVC x86 packs all 13 flags into a single unsigned allocation unit;
	// this toolchain lays the same run out byte-packed immediately before
	// ArmorBias. Pin that layout truth, then prove the Rust side's single
	// `Bits` word decodes, isolates and round-trips all 13 flags.
	std::printf("==> the FOOT.H 13-flag packed bitfield word\n");
	static_assert(sizeof(FootClass) == 776,
		"FootClass size drifted; the 13-bit IsScanLimited..IsMovingOntoBridge run must stay one unsigned container");
	static_assert(offsetof(FootClass, Crew) == 384,
		"Crew must sit at 384; TechnoClass's own 13 one-bit flags occupy the bytes before ArmorBias at 386..388");
	static_assert(offsetof(FootClass, ArmorBias) == 388,
		"ArmorBias pins TechnoClass's 13-flag run right after Crew");
	static_assert(offsetof(FootClass, Speed) == 644,
		"Speed must follow the FOOT.H flag run (640..642 byte-packed) plus 2 bytes of int alignment at 644");
	static_assert(offsetof(FootClass, HeadToCoord) == 756,
		"HeadToCoord pins the Foot tail offset");
	static_assert(offsetof(FootClass, SaveLoadPadding) == 760 &&
		sizeof(FootClass) - offsetof(FootClass, SaveLoadPadding) == 16,
		"the Foot tail SaveLoadPadding must stay the last 16 bytes");
	ResetBoth(); SetupHouses(0);
	{
		// which-to-bit map: cnc_foot_set_flag's `which` follows the
		// wrapper's IsInitiated-first order; the word's bit positions
		// follow the FOOT.H declaration order IsScanLimited-first.
		static const unsigned which_bit[13] =
			{1, 2, 3, 4, 5, 6, 7, 8, 0, 9, 10, 11, 12};
		void *r = cnc_foot_create_default();
		CHECK_EQ("bf.word_bytes", cnc_foot_flag_word_bytes(), 4u);
		CHECK_EQ("bf.word_init", cnc_foot_flag_word(r), 0u);
		for (unsigned which = 0; which < 13; which++) {
			cnc_foot_set_flag_word(r, 0);
			cnc_foot_set_flag(r, which, 1);
			char nm[64];
			snprintf(nm, sizeof nm, "bf.set%u", which);
			CHECK_EQ(nm, cnc_foot_get_flag(r, which), 1u);
			unsigned others = 0;
			for (unsigned j = 0; j < 13; j++)
				if (j != which) others |= cnc_foot_get_flag(r, j);
			snprintf(nm, sizeof nm, "bf.set%u.others", which);
			CHECK_EQ(nm, others, 0u);
			snprintf(nm, sizeof nm, "bf.set%u.word", which);
			CHECK_EQ(nm, cnc_foot_flag_word(r), 1u << which_bit[which]);
			cnc_foot_set_flag(r, which, 0);
			snprintf(nm, sizeof nm, "bf.clr%u", which);
			CHECK_EQ(nm, cnc_foot_get_flag(r, which), 0u);
			snprintf(nm, sizeof nm, "bf.clr%u.word", which);
			CHECK_EQ(nm, cnc_foot_flag_word(r), 0u);
		}
		cnc_foot_set_flag_word(r, 0x1555u);	// 0b1010101010101, 13 flags
		for (unsigned which = 0; which < 13; which++) {
			char nm[64];
			snprintf(nm, sizeof nm, "bf.pat%u", which);
			CHECK_EQ(nm, cnc_foot_get_flag(r, which),
				(0x1555u >> which_bit[which]) & 1u);
		}
		CHECK_EQ("bf.pat.mask", cnc_foot_flag_word(r) & 0x1FFFu, 0x1555u);
		cnc_foot_set_flag_word(r, 0x1FFFu);
		unsigned all = 0;
		for (unsigned which = 0; which < 13; which++)
			all |= cnc_foot_get_flag(r, which);
		CHECK_EQ("bf.all", all, 1u);
		cnc_foot_set_flag_word(r, 0);
		unsigned any = 0;
		for (unsigned which = 0; which < 13; which++)
			any |= cnc_foot_get_flag(r, which);
		CHECK_EQ("bf.zero", any, 0u);

		// C++ truth: the same bit pattern through the shipped bitfields
		// lands in exactly the run bytes (the 2 bytes before Speed),
		// with no neighbour clobbered.
		FootClass c(RTTI_NONE, 0, HOUSE_GOOD);
		c.IsScanLimited = 1;
		c.IsDriving = 1;
		unsigned short run = 0;
		memcpy(&run, reinterpret_cast<const char *>(&c) +
			offsetof(FootClass, Speed) - 4, sizeof run);	// run bytes 640..642
		run &= 0x1FFFu;	// the 5 trailing run bits are padding: indeterminate
		CHECK_EQ("bf.cpp.run", run, (unsigned)((1u << 0) | (1u << 7)));
		CHECK_EQ("bf.cpp.scan", (unsigned)c.IsScanLimited, 1u);
		CHECK_EQ("bf.cpp.drive", (unsigned)c.IsDriving, 1u);
		CHECK_EQ("bf.cpp.init", (unsigned)c.IsInitiated, 0u);
		CHECK_EQ("bf.cpp.moving", (unsigned)c.IsMovingOntoBridge, 0u);
		unsigned sbraw = 0;
		memcpy(&sbraw, &c.SpeedBias, sizeof sbraw);
		CHECK_EQ("bf.cpp.speedbias", sbraw, 1u);	// fixed(1) = Whole 1, untouched by the run
		// and the Rust word mirrors the C++ run for the same flags
		cnc_foot_set_flag_word(r, run);
		CHECK_EQ("bf.cross.scan", cnc_foot_get_flag(r, 8), (unsigned)c.IsScanLimited);
		CHECK_EQ("bf.cross.drive", cnc_foot_get_flag(r, 6), (unsigned)c.IsDriving);
		CHECK_EQ("bf.cross.init", cnc_foot_get_flag(r, 0), (unsigned)c.IsInitiated);
		cnc_foot_destroy(r);
		TeardownHouses();
	}

	printf("foot_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
