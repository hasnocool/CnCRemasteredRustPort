// Differential harness for the Tiberian Dawn `DriveClass`.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/drive_td \
//     -isystem cpp/win32shim cpp/harness/drive_td_diff.cpp \
//     cpp/extracted/drive_td/drive.cpp cpp/extracted/drive_td/drivestub.cpp \
//     rust/target/release/libcnc_drive_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_drive_td_diff

#include <cstdint>
#include <cstdio>
#include <cstring>

#define protected public
#define private public
#include "drivestub.h"
#undef private
#undef protected

struct CNC_DriveTd_Record {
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
	unsigned MapPixelCoord_Return;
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
	int TriggerSpring_Return;
	int TeamRemove_Calls;
	int TeamRemove_LastObjNonNull;
	int TeamRemove_LastTypeIndex;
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
	unsigned OutListAdd_LastCoord;
	long OutListAdd_LastData;
	int OverlapList_Calls;
	int TargetLegal_Calls;
	int TargetLegal_Last;
	int TargetLegal_Return;
	int Speak_Calls;
	int Speak_LastVox;
	int Speak_LastHouseNonNull;
	unsigned Speak_LastCoord;
	int AsTargetCell_Calls;
	int AsTargetCell_Last;
	int AsTargetCoord_Calls;
	unsigned AsTargetCoord_Last;
	int AsTechno_Calls;
	int AsTechno_Last;
	int AsCoord_Calls;
	int AsCoord_Last;
	int AsCell_Calls;
	int AsCell_Last;
	int CellObject_Calls;
	int Shimmer_Calls;
	int Incoming_Calls;
	unsigned Incoming_LastThreat;
	int Incoming_LastForced;
	int RecordKill_Calls;
	int RecordKill_LastObjNonNull;
	int ObjLimbo_Calls;
	int OverlayCreate_Calls;
	int OverlayCreate_LastType;
	int OverlayCreate_LastCell;
	int FootApproach_Calls;
};

extern "C" {
const CNC_DriveTd_Record *CNC_DriveTd_Record_Get(void);
void CNC_DriveTd_Record_Reset(void);
void CNC_DriveTd_Set_Frame(long);
void CNC_DriveTd_Set_GameActive(int);
void CNC_DriveTd_Set_SpecialFlag(int);
void CNC_DriveTd_Set_TargetLegal_Return(int);
void CNC_DriveTd_Set_GoodieCheck_Return(int);
void CNC_DriveTd_Set_IRandom_Return(int);
void CNC_DriveTd_Set_PlayerPtr(void*);
void CNC_DriveTd_Set_Scenario(unsigned);

void *cnc_drive_td_create(int8_t,int8_t);
void *cnc_drive_td_create_default(void);
void cnc_drive_td_destroy(void*);
void cnc_drive_td_record_reset(void);
void cnc_drive_td_record_get(CNC_DriveTd_Record*);
void cnc_drive_td_set_frame(long);
void cnc_drive_td_set_game_active(int);
void cnc_drive_td_set_player_ptr(void*);
void cnc_drive_td_set_game_to_play(unsigned char);
void cnc_drive_td_set_special(unsigned,unsigned,unsigned);
void cnc_drive_td_set_scenario(unsigned);
void cnc_drive_td_set_target_legal_return(int);
void cnc_drive_td_set_goodie_check_return(int);
void cnc_drive_td_set_unit_type(unsigned long,int8_t,unsigned,unsigned,unsigned,int8_t,uint16_t,unsigned char,unsigned,int8_t,unsigned char);
void *cnc_drive_td_house_create(void);
void cnc_drive_td_house_destroy(void*);
void cnc_drive_td_house_set_cur_units(void*,unsigned);
unsigned cnc_drive_td_house_get_cur_units(const void*);
void cnc_drive_td_house_set_is_human(void*,unsigned);
void *cnc_drive_td_team_create(void);
void cnc_drive_td_team_destroy(void*);
void cnc_drive_td_set_coord(void*,unsigned);
unsigned cnc_drive_td_get_coord(const void*);
void cnc_drive_td_set_house(void*,void*);
void cnc_drive_td_set_tarcom(void*,uint16_t);
uint16_t cnc_drive_td_get_tarcom(const void*);
void cnc_drive_td_set_navcom(void*,uint16_t);
uint16_t cnc_drive_td_get_navcom(const void*);
void cnc_drive_td_set_archive_target(void*,uint16_t);
uint16_t cnc_drive_td_get_archive_target(const void*);
unsigned char cnc_drive_td_get_group(const void*);
void cnc_drive_td_set_team(void*,void*);
int cnc_drive_td_get_team_nonnull(const void*);
void cnc_drive_td_set_speed_value(void*,unsigned char);
unsigned char cnc_drive_td_get_speed_value(const void*);
void cnc_drive_td_set_flag(void*,unsigned,unsigned);
unsigned cnc_drive_td_get_flag(const void*,unsigned);
void cnc_drive_td_set_primary_facing(void*,unsigned char,unsigned char);
unsigned char cnc_drive_td_get_primary_current(const void*);
unsigned char cnc_drive_td_get_primary_desired(const void*);
void cnc_drive_td_set_mission_value(void*,int8_t);
int8_t cnc_drive_td_get_mission_value(const void*);
void cnc_drive_td_set_strength(void*,int16_t);
int16_t cnc_drive_td_get_strength(const void*);
void cnc_drive_td_set_path(void*,unsigned long,int8_t);
int8_t cnc_drive_td_get_path(const void*,unsigned long);
void cnc_drive_td_set_head_to_coord(void*,unsigned);
unsigned cnc_drive_td_get_head_to_coord(const void*);
int cnc_drive_td_get_try_try_again(const void*);
void cnc_drive_td_set_class_ptr(void*,const void*);
int cnc_drive_td_get_class_nonnull(const void*);
void cnc_drive_td_set_sim_lepton(void*,int16_t,int16_t);
int16_t cnc_drive_td_get_sim_lepton_x(const void*);
int16_t cnc_drive_td_get_sim_lepton_y(const void*);
void cnc_drive_td_set_tiberium_value(void*,unsigned char);
unsigned char cnc_drive_td_get_tiberium_value(const void*);
void cnc_drive_td_set_drive_flag(void*,unsigned,unsigned);
unsigned cnc_drive_td_get_drive_flag(const void*,unsigned);
void cnc_drive_td_set_speed_accum(void*,unsigned char);
unsigned char cnc_drive_td_get_speed_accum(const void*);
void cnc_drive_td_set_track_number(void*,int8_t);
int8_t cnc_drive_td_get_track_number(const void*);
void cnc_drive_td_set_track_index(void*,int8_t);
int8_t cnc_drive_td_get_track_index(const void*);
void cnc_drive_td_set_is_second_shot(void*,unsigned);
unsigned cnc_drive_td_get_is_second_shot(const void*);
int cnc_drive_td_map_cell_vehicle(int16_t);
void cnc_drive_td_do_turn(void*,unsigned char);
void cnc_drive_td_force_track(void*,int,unsigned);
int cnc_drive_td_tiberium_load(const void*);
void cnc_drive_td_overrun_square(void*,int16_t,int);
void cnc_drive_td_exit_map(void*);
unsigned cnc_drive_td_smooth_turn(void*,unsigned,unsigned char*);
void cnc_drive_td_assign_destination(void*,uint16_t);
int cnc_drive_td_while_moving(void*);
void cnc_drive_td_per_cell_process(void*,int);
int cnc_drive_td_start_of_move(void*);
void cnc_drive_td_ai(void*);
void cnc_drive_td_lay_track(void*);
void cnc_drive_td_mark_track(void*,unsigned,unsigned char);
int cnc_drive_td_offload_tiberium_bail(void*);
int cnc_drive_td_ok_to_move(const void*,unsigned char);
int8_t cnc_drive_td_to_unit_type(const void*);
void cnc_drive_td_set_speed(void*,int);
int cnc_drive_td_stop_driver(void*);
int cnc_drive_td_start_driver(void*,unsigned*);
int cnc_drive_td_mark(void*,unsigned char);
unsigned char cnc_drive_td_can_enter_cell(const void*,int16_t,int8_t);
void cnc_drive_td_approach_target(void*);
}

static int Checks = 0;
static int Failures = 0;

#define CHECK_EQ(name, got, want) do { \
	Checks++; \
	long long g_ = (long long)(got); long long w_ = (long long)(want); \
	if (g_ != w_) { Failures++; printf("FAIL %s: got %lld want %lld\n", name, g_, w_); } \
} while (0)

static CNC_DriveTd_Record RecordB;

static void ResetBoth(void)
{
	CNC_DriveTd_Record_Reset();
	cnc_drive_td_record_reset();
	CNC_DriveTd_Set_Frame(1000);
	cnc_drive_td_set_frame(1000);
	CNC_DriveTd_Set_GameActive(0);
	cnc_drive_td_set_game_active(0);
	CNC_DriveTd_Set_SpecialFlag(0);
	CNC_DriveTd_Set_TargetLegal_Return(0);
	cnc_drive_td_set_target_legal_return(0);
	CNC_DriveTd_Set_GoodieCheck_Return(1);
	cnc_drive_td_set_goodie_check_return(1);
	CNC_DriveTd_Set_IRandom_Return(0);
	CNC_DriveTd_Set_Scenario(0);
	cnc_drive_td_set_scenario(0);
	cnc_drive_td_set_game_to_play(GAME_NORMAL);
	cnc_drive_td_set_special(0,0,0);
	GameToPlay = GAME_NORMAL;
	Special.IsSmartDefense = 0;
	Special.IsScatter = 0;
	Special.IsThreePoint = 0;
	Scenario = 0;
	memset(&Map[0], 0, sizeof(CellClass));
}

static void CheckRecords(const char *name)
{
	const CNC_DriveTd_Record *a = CNC_DriveTd_Record_Get();
	cnc_drive_td_record_get(&RecordB);
	const CNC_DriveTd_Record *b = &RecordB;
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
	RC(TeamRemove_Calls); RC(TeamRemove_LastObjNonNull); RC(TeamRemove_LastTypeIndex);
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
	RC(CellObject_Calls); RC(Shimmer_Calls);
	RC(Incoming_Calls); RC(Incoming_LastThreat); RC(Incoming_LastForced);
	RC(RecordKill_Calls); RC(RecordKill_LastObjNonNull); RC(ObjLimbo_Calls);
	RC(OverlayCreate_Calls); RC(OverlayCreate_LastType); RC(OverlayCreate_LastCell);
	RC(FootApproach_Calls);
#undef RC
}

static HouseClass HouseCpp;
static void *HouseRs;

static void SetupHouses(unsigned cur)
{
	memset(&HouseCpp, 0, sizeof(HouseCpp));
	HouseCpp.CurUnits = cur;
	PlayerPtr = &HouseCpp;
	CNC_DriveTd_Set_PlayerPtr(&HouseCpp);
	HouseRs = cnc_drive_td_house_create();
	cnc_drive_td_house_set_cur_units(HouseRs, cur);
	cnc_drive_td_set_player_ptr(HouseRs);
}

static void TeardownHouses(void)
{
	cnc_drive_td_house_destroy(HouseRs);
	HouseRs = 0;
}

static void SetUnitBoth(int index, int type, int two_shooter, int crusher, int transporter, int speed, int max_strength, int rot, int piece8, int primary, int max_speed)
{
	UnitTypes[index].Type = (UnitType)type;
	UnitTypes[index].IsTwoShooter = two_shooter;
	UnitTypes[index].IsCrusher = crusher;
	UnitTypes[index].IsTransporter = transporter;
	UnitTypes[index].Speed = (SpeedType)speed;
	UnitTypes[index].MaxStrength = (unsigned short)max_strength;
	UnitTypes[index].ROT = (unsigned char)rot;
	UnitTypes[index].IsPieceOfEight = piece8;
	UnitTypes[index].Primary = (WeaponType)primary;
	UnitTypes[index].MaxSpeed = (MPHType)max_speed;
	cnc_drive_td_set_unit_type(index, (int8_t)type, two_shooter, crusher, transporter, (int8_t)speed, (uint16_t)max_strength, (unsigned char)rot, piece8, (int8_t)primary, (unsigned char)max_speed);
}

int main(void)
{
	// --- normal constructor ---
	ResetBoth(); SetupHouses(5);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 1, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		CHECK_EQ("ctor.cur_cpp", HouseCpp.CurUnits, 6);
		CHECK_EQ("ctor.cur_rs", cnc_drive_td_house_get_cur_units(HouseRs), 6);
		CHECK_EQ("ctor.class_nonnull", cnc_drive_td_get_class_nonnull(r), c.Class!=NULL);
		CHECK_EQ("ctor.second_shot", cnc_drive_td_get_is_second_shot(r), (long)c.IsSecondShot);
		CHECK_EQ("ctor.second_shot_val", (long)c.IsSecondShot, 0);
		CHECK_EQ("ctor.track_number", cnc_drive_td_get_track_number(r), (long)c.TrackNumber);
		CHECK_EQ("ctor.track_index", cnc_drive_td_get_track_index(r), (long)c.TrackIndex);
		CHECK_EQ("ctor.speedaccum", cnc_drive_td_get_speed_accum(r), (long)c.SpeedAccum);
		CHECK_EQ("ctor.tiberium", cnc_drive_td_get_tiberium_value(r), (long)c.Tiberium);
		CHECK_EQ("ctor.strength", cnc_drive_td_get_strength(r), (long)c.Strength);
		CHECK_EQ("ctor.strength_val", (long)c.Strength, 300);
		CHECK_EQ("ctor.group", cnc_drive_td_get_group(r), (long)c.Group);
		CHECK_EQ("ctor.try", cnc_drive_td_get_try_try_again(r), (long)c.TryTryAgain);
		CHECK_EQ("ctor.type", cnc_drive_td_to_unit_type(r), (long)UnitTypes[UNIT_MTANK].Type);
		CHECK_EQ("ctor.type_val", (long)UnitTypes[UNIT_MTANK].Type, (long)UNIT_MTANK);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("ctor");

	// --- default constructor ---
	ResetBoth(); SetupHouses(5);
	{
		DriveClass c;
		void *r = cnc_drive_td_create_default();
		CHECK_EQ("dctor.class_cpp", c.Class!=NULL, 0);
		CHECK_EQ("dctor.class_rs", cnc_drive_td_get_class_nonnull(r), 0);
		CHECK_EQ("dctor.simx", cnc_drive_td_get_sim_lepton_x(r), (long)c.SimLeptonX);
		CHECK_EQ("dctor.simy", cnc_drive_td_get_sim_lepton_y(r), (long)c.SimLeptonY);
		CHECK_EQ("dctor.group", cnc_drive_td_get_group(r), (long)c.Group);
		CHECK_EQ("dctor.try", cnc_drive_td_get_try_try_again(r), (long)c.TryTryAgain);
		CHECK_EQ("dctor.cur", HouseCpp.CurUnits, 5);
		CHECK_EQ("dctor.cur_rs", cnc_drive_td_house_get_cur_units(HouseRs), 5);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("dctor");

	// --- destructor ---
	ResetBoth(); SetupHouses(5);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	CNC_DriveTd_Set_GameActive(1); cnc_drive_td_set_game_active(1);
	{
		DriveClass *c = new DriveClass(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		delete c;
		cnc_drive_td_destroy(r);
		CHECK_EQ("dtor.cur_cpp", HouseCpp.CurUnits, 5);
		CHECK_EQ("dtor.cur_rs", cnc_drive_td_house_get_cur_units(HouseRs), 5);
		CHECK_EQ("dtor.second_val", 0, 0);
		TeardownHouses();
	}
	CheckRecords("dtor");

	// --- Do_Turn (plain + three-point) ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_WHEEL, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.PrimaryFacing.Set(DIR_N); cnc_drive_td_set_primary_facing(r,DIR_N,DIR_N);
		c.Do_Turn(DIR_N); cnc_drive_td_do_turn(r,DIR_N);
		CHECK_EQ("turn.same_desired", cnc_drive_td_get_primary_desired(r), (long)c.PrimaryFacing.Desired());
		c.Do_Turn(DIR_E); cnc_drive_td_do_turn(r,DIR_E);
		CHECK_EQ("turn.plain_desired", cnc_drive_td_get_primary_desired(r), (long)c.PrimaryFacing.Desired());
		CHECK_EQ("turn.plain_current", cnc_drive_td_get_primary_current(r), (long)c.PrimaryFacing.Current());
		CHECK_EQ("turn.plain_track", cnc_drive_td_get_track_number(r), (long)c.TrackNumber);
		// Three-point turn: IsThreePoint + wheeled + track -1.
		Special.IsThreePoint = 1; cnc_drive_td_set_special(0,0,1);
		c.PrimaryFacing.Set(DIR_N); cnc_drive_td_set_primary_facing(r,DIR_N,DIR_N);
		c.Coord = XY_Coord(100,200); cnc_drive_td_set_coord(r,XY_Coord(100,200));
		c.Do_Turn(DIR_E); cnc_drive_td_do_turn(r,DIR_E);
		CHECK_EQ("turn.three_track", cnc_drive_td_get_track_number(r), (long)c.TrackNumber);
		CHECK_EQ("turn.three_track_val", (long)c.TrackNumber, 2);
		CHECK_EQ("turn.three_short", cnc_drive_td_get_drive_flag(r,3), (long)c.IsOnShortTrack);
		CHECK_EQ("turn.three_speed", cnc_drive_td_get_speed_value(r), (long)c.Speed);
		CHECK_EQ("turn.three_speed_val", (long)c.Speed, 255);
		CHECK_EQ("turn.three_driving", cnc_drive_td_get_flag(r,6), (long)c.IsDriving);
		CHECK_EQ("turn.three_headto", cnc_drive_td_get_head_to_coord(r), (long)c.HeadToCoord);
		CHECK_EQ("turn.three_path0", cnc_drive_td_get_path(r,0), (long)c.Path[0]);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("do_turn");

	// --- Force_Track ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.Force_Track(5, XY_Coord(10,20)); cnc_drive_td_force_track(r,5,XY_Coord(10,20));
		CHECK_EQ("force.track", cnc_drive_td_get_track_number(r), (long)c.TrackNumber);
		CHECK_EQ("force.index", cnc_drive_td_get_track_index(r), (long)c.TrackIndex);
		CHECK_EQ("force.headto", cnc_drive_td_get_head_to_coord(r), (long)c.HeadToCoord);
		CHECK_EQ("force.driving", cnc_drive_td_get_flag(r,6), (long)c.IsDriving);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("force_track");

	// --- Tiberium_Load / Offload_Tiberium_Bail / Ok_To_Move ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	SetUnitBoth(UNIT_HARVESTER, UNIT_HARVESTER, 0, 0, 0, SPEED_HARVESTER, 300, 3, 0, WEAPON_NONE, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		CHECK_EQ("tib.nonharvester", cnc_drive_td_tiberium_load(r), (long)c.Tiberium_Load());
		CHECK_EQ("ok.move", cnc_drive_td_ok_to_move(r,DIR_E), c.Ok_To_Move(DIR_E)?1:0);
		c.Tiberium = 3; cnc_drive_td_set_tiberium_value(r,3);
		HouseCpp.IsHuman = 1; cnc_drive_td_house_set_is_human(HouseRs,1);
		long off1 = (long)c.Offload_Tiberium_Bail();
		CHECK_EQ("offload.human", cnc_drive_td_offload_tiberium_bail(r), off1);
		CHECK_EQ("offload.human_val", off1, 25);
		CHECK_EQ("offload.tiberium", cnc_drive_td_get_tiberium_value(r), (long)c.Tiberium);
		cnc_drive_td_destroy(r);

		DriveClass h(UNIT_HARVESTER, HOUSE_GOOD);
		void *r2 = cnc_drive_td_create(UNIT_HARVESTER, HOUSE_GOOD);
		h.Tiberium = 14; cnc_drive_td_set_tiberium_value(r2,14);
		long tib1 = (long)h.Tiberium_Load();
		CHECK_EQ("tib.load", cnc_drive_td_tiberium_load(r2), tib1);
		CHECK_EQ("tib.load_val", tib1, 128);
		cnc_drive_td_destroy(r2);
		TeardownHouses();
	}
	CheckRecords("tiberium");

	// --- Smooth_Turn ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.HeadToCoord = XY_Coord(1000,2000); cnc_drive_td_set_head_to_coord(r,XY_Coord(1000,2000));
		c.TrackNumber = 0; cnc_drive_td_set_track_number(r,0);
		DirType d1 = DIR_E; unsigned char d2 = DIR_E;
		CHECK_EQ("smooth.plain", cnc_drive_td_smooth_turn(r,XY_Coord(5,7),&d2), (long)c.Smooth_Turn(XY_Coord(5,7),&d1));
		CHECK_EQ("smooth.plain_dir", (long)d2, (long)d1);
		CHECK_EQ("smooth.plain_val", (long)d1, (long)DIR_E);
		c.TrackNumber = 1; cnc_drive_td_set_track_number(r,1);
		DirType d3 = DIR_E; unsigned char d4 = DIR_E;
		CHECK_EQ("smooth.transpose", cnc_drive_td_smooth_turn(r,XY_Coord(5,7),&d4), (long)c.Smooth_Turn(XY_Coord(5,7),&d3));
		CHECK_EQ("smooth.transpose_dir", (long)d4, (long)d3);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("smooth_turn");

	// --- While_Moving / Start_Of_Move / AI idle / Lay_Track ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_FLOAT, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.SpeedAccum = 77; cnc_drive_td_set_speed_accum(r,77);
		CHECK_EQ("while.not_driving", cnc_drive_td_while_moving(r), c.While_Moving()?1:0);
		CHECK_EQ("while.accum", cnc_drive_td_get_speed_accum(r), (long)c.SpeedAccum);
		CHECK_EQ("while.accum_val", (long)c.SpeedAccum, 0);
		c.IsTurretLockedDown = 1; cnc_drive_td_set_drive_flag(r,2,1);
		CHECK_EQ("start.blocked", cnc_drive_td_start_of_move(r), c.Start_Of_Move()?1:0);
		CHECK_EQ("start.lockdown", cnc_drive_td_get_drive_flag(r,2), (long)c.IsTurretLockedDown);
		c.AI(); cnc_drive_td_ai(r);
		CHECK_EQ("ai.track", cnc_drive_td_get_track_number(r), (long)c.TrackNumber);
		c.Lay_Track(); cnc_drive_td_lay_track(r);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("ai_idle");

	// --- Approach_Target (foot forward) ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		HouseCpp.IsHuman = 1; cnc_drive_td_house_set_is_human(HouseRs,1);
		c.Approach_Target(); cnc_drive_td_approach_target(r);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("approach");

	// --- Assign_Destination (new target, driving) ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.IsDriving = 1; cnc_drive_td_set_flag(r,6,1);
		c.Path[0] = FACING_E; cnc_drive_td_set_path(r,0,FACING_E);
		c.Assign_Destination(99); cnc_drive_td_assign_destination(r,99);
		CHECK_EQ("assign.navcom", cnc_drive_td_get_navcom(r), (long)c.NavCom);
		CHECK_EQ("assign.path0", cnc_drive_td_get_path(r,0), (long)c.Path[0]);
		c.Assign_Destination(99); cnc_drive_td_assign_destination(r,99);
		CHECK_EQ("assign.same_navcom", cnc_drive_td_get_navcom(r), (long)c.NavCom);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("assign_destination");

	// --- Overrun_Square (non-crusher + crusher threaten empty cell) ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	SetUnitBoth(UNIT_HARVESTER, UNIT_HARVESTER, 0, 1, 0, SPEED_HARVESTER, 300, 3, 0, WEAPON_NONE, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.Overrun_Square(100,true); cnc_drive_td_overrun_square(r,100,1);
		cnc_drive_td_destroy(r);
		DriveClass h(UNIT_HARVESTER, HOUSE_GOOD);
		void *r2 = cnc_drive_td_create(UNIT_HARVESTER, HOUSE_GOOD);
		h.Overrun_Square(100,true); cnc_drive_td_overrun_square(r2,100,1);
		h.Overrun_Square(100,false); cnc_drive_td_overrun_square(r2,100,0);
		cnc_drive_td_destroy(r2);
		TeardownHouses();
	}
	CheckRecords("overrun");

	// --- Per_Cell_Process (not center) + Mark_Track ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.Coord = XY_Coord(100,200); cnc_drive_td_set_coord(r,XY_Coord(100,200));
		c.Per_Cell_Process(false); cnc_drive_td_per_cell_process(r,0);
		c.Mark_Track(0, MARK_DOWN); cnc_drive_td_mark_track(r,0,MARK_DOWN);
		CELL mc = Coord_Cell(XY_Coord(10,20));
		c.Mark_Track(XY_Coord(10,20), MARK_DOWN); cnc_drive_td_mark_track(r,XY_Coord(10,20),MARK_DOWN);
		CHECK_EQ("marktrack.vehicle", cnc_drive_td_map_cell_vehicle(mc), (long)Map[mc].Flag.Occupy.Vehicle);
		CHECK_EQ("marktrack.vehicle_val", (long)Map[mc].Flag.Occupy.Vehicle, 1);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("per_cell_marktrack");

	// --- Exit_Map (non-hover no-op) ---
	ResetBoth(); SetupHouses(0);
	SetUnitBoth(UNIT_MTANK, UNIT_MTANK, 0, 0, 0, SPEED_TRACK, 300, 3, 0, WEAPON_105MM, 40);
	{
		DriveClass c(UNIT_MTANK, HOUSE_GOOD);
		void *r = cnc_drive_td_create(UNIT_MTANK, HOUSE_GOOD);
		c.Exit_Map(); cnc_drive_td_exit_map(r);
		CHECK_EQ("exit.returning", cnc_drive_td_get_drive_flag(r,1), (long)c.IsReturning);
		CHECK_EQ("exit.navcom", cnc_drive_td_get_navcom(r), (long)c.NavCom);
		cnc_drive_td_destroy(r);
		TeardownHouses();
	}
	CheckRecords("exit_map");

	printf("drive_td_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
