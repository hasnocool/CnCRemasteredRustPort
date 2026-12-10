// Differential harness for the Tiberian Dawn `TurretClass`.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/turret_td \
//     -isystem cpp/win32shim cpp/harness/turret_td_diff.cpp \
//     cpp/extracted/turret_td/turret.cpp cpp/extracted/turret_td/turretstub.cpp \
//     rust/target/release/libcnc_turret_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_turret_td_diff

#include <cstdint>
#include <cstdio>
#include <cstring>

#define protected public
#include "turret.h"
#undef protected

struct CNC_TurretTd_Record {
	int DriveAI_Calls;
	int DriveFireAt_Calls;
	int DriveFireAt_LastTarget;
	int DriveFireAt_LastWhich;
	int DriveFireAt_ReturnNull;
	int DriveCanFire_Calls;
	int DriveCanFire_LastTarget;
	int DriveCanFire_LastWhich;
	int DriveCanFire_Return;
	int DriveUnlimbo_Calls;
	unsigned DriveUnlimbo_LastCoord;
	int DriveUnlimbo_LastDir;
	int DriveUnlimbo_Return;
	int Mark_Calls;
	int Mark_Last;
	int TargetLegal_Calls;
	int TargetLegal_Last;
	int TargetLegal_Return;
	int AsCoord_Calls;
	int AsCoord_Last;
	unsigned AsCoord_Value;
	int DriveCtor_Calls;
	int DriveCtor_LastClassId;
	int DriveCtor_LastHouse;
};

extern "C" {
const CNC_TurretTd_Record *CNC_TurretTd_Record_Get(void);
void CNC_TurretTd_Record_Reset(void);
void CNC_TurretTd_Set_Frame(long);
void CNC_TurretTd_Set_UnitType(int,int,int,int,int,int,int,int,int);
void CNC_TurretTd_Set_Weapon(int,int);
void CNC_TurretTd_Set_BulletHoming(int,int);
void CNC_TurretTd_Set_DriveFireAt_ReturnNull(int);
void CNC_TurretTd_Set_DriveCanFire_Return(int);
void CNC_TurretTd_Set_DriveUnlimbo_Return(int);
void CNC_TurretTd_Set_TargetLegal_Return(int);
void CNC_TurretTd_Set_AsCoord_Value(unsigned);
int CNC_TurretTd_DummyBullet_Marker(void);

void *cnc_turret_td_create(int8_t,int8_t);
void *cnc_turret_td_create_default(void);
void cnc_turret_td_destroy(void*);
unsigned cnc_turret_td_ok_to_move(void*,unsigned char);
void cnc_turret_td_ai(void*);
void *cnc_turret_td_fire_at(void*,uint16_t,int);
unsigned char cnc_turret_td_can_fire(const void*,uint16_t,int);
void cnc_turret_td_fire_data(const void*,int,unsigned*,int*);
unsigned cnc_turret_td_fire_coord(const void*,int);
unsigned cnc_turret_td_unlimbo(void*,unsigned,unsigned char);
unsigned char cnc_turret_td_fire_direction(const void*);
void cnc_turret_td_set_coord(void*,unsigned);
void cnc_turret_td_set_primary_facing(void*,unsigned char,unsigned char);
void cnc_turret_td_set_secondary_facing(void*,unsigned char,unsigned char);
void cnc_turret_td_set_tarcom(void*,uint16_t);
void cnc_turret_td_set_navcom(void*,uint16_t);
void cnc_turret_td_set_is_rotating(void*,unsigned);
void cnc_turret_td_set_is_firing(void*,unsigned);
void cnc_turret_td_set_is_second_shot(void*,unsigned);
void cnc_turret_td_set_is_turret_locked_down(void*,unsigned);
void cnc_turret_td_set_reload(void*,long,long);
long cnc_turret_td_get_reload_time(const void*);
long cnc_turret_td_get_reload_started(const void*);
long cnc_turret_td_get_reload_delay(const void*);
unsigned char cnc_turret_td_get_secondary_current(const void*);
unsigned char cnc_turret_td_get_secondary_desired(const void*);
unsigned char cnc_turret_td_get_primary_current(const void*);
unsigned cnc_turret_td_get_is_rotating(const void*);
void cnc_turret_td_record_reset(void);
const CNC_TurretTd_Record *cnc_turret_td_record_get(void);
void cnc_turret_td_set_frame(long);
void cnc_turret_td_set_unit_type(int,int8_t,int,int,int,int,int,int8_t,int8_t);
void cnc_turret_td_set_weapon(int,int8_t);
void cnc_turret_td_set_bullet_homing(int,int);
void cnc_turret_td_set_drive_fire_at_return_null(int);
void cnc_turret_td_set_drive_can_fire_return(int);
void cnc_turret_td_set_drive_unlimbo_return(int);
void cnc_turret_td_set_target_legal_return(int);
void cnc_turret_td_set_as_coord_value(unsigned);
void *cnc_turret_td_dummy_bullet(void);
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
	CNC_TurretTd_Record_Reset();
	cnc_turret_td_record_reset();
	CNC_TurretTd_Set_Frame(1000);
	cnc_turret_td_set_frame(1000);
}

static void CheckRecords(const char *name)
{
	const CNC_TurretTd_Record *a = CNC_TurretTd_Record_Get();
	const CNC_TurretTd_Record *b = cnc_turret_td_record_get();
	char buf[128];
#define RC(field) do { snprintf(buf,sizeof buf,"%s.%s",name,#field); CHECK_EQ(buf,a->field,b->field); } while(0)
	RC(DriveAI_Calls); RC(DriveFireAt_Calls); RC(DriveFireAt_LastTarget); RC(DriveFireAt_LastWhich);
	RC(DriveFireAt_ReturnNull); RC(DriveCanFire_Calls); RC(DriveCanFire_LastTarget); RC(DriveCanFire_LastWhich);
	RC(DriveCanFire_Return); RC(DriveUnlimbo_Calls); RC(DriveUnlimbo_LastCoord); RC(DriveUnlimbo_LastDir);
	RC(DriveUnlimbo_Return); RC(Mark_Calls); RC(Mark_Last); RC(TargetLegal_Calls); RC(TargetLegal_Last);
	RC(TargetLegal_Return); RC(AsCoord_Calls); RC(AsCoord_Last); RC(AsCoord_Value);
	RC(DriveCtor_Calls); RC(DriveCtor_LastClassId); RC(DriveCtor_LastHouse);
#undef RC
}

static void SetUnitBoth(int index,int type,int te,int lock,int radar,int rot,int off,int prim,int sec)
{
	CNC_TurretTd_Set_UnitType(index,type,te,lock,radar,rot,off,prim,sec);
	cnc_turret_td_set_unit_type(index,(int8_t)type,te,lock,radar,rot,off,(int8_t)prim,(int8_t)sec);
}

int main(void)
{
	// --- normal + default constructors ---
	ResetBoth();
	SetUnitBoth(UNIT_MTANK,UNIT_MTANK,1,0,0,3,0,0,1);
	{
		TurretClass c(UNIT_MTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MTANK,HOUSE_GOOD);
		CHECK_EQ("ctor.reload_started.cpp",(long)c.Reload.Started,1000);
		CHECK_EQ("ctor.reload_started.rs",cnc_turret_td_get_reload_started(r),1000);
		CHECK_EQ("ctor.reload_delay",cnc_turret_td_get_reload_delay(r),(long)c.Reload.DelayTime);
		CHECK_EQ("ctor.sec_cur",(long)cnc_turret_td_get_secondary_current(r),(long)c.SecondaryFacing.Current());
		CHECK_EQ("ctor.pri_cur",(long)cnc_turret_td_get_primary_current(r),(long)c.PrimaryFacing.Current());
		cnc_turret_td_destroy(r);
	}
	CheckRecords("ctor");
	ResetBoth();
	{
		TurretClass c;
		void *r = cnc_turret_td_create_default();
		CHECK_EQ("dctor.delay",cnc_turret_td_get_reload_delay(r),(long)c.Reload.DelayTime);
		CHECK_EQ("dctor.sec",(long)cnc_turret_td_get_secondary_current(r),(long)c.SecondaryFacing.Current());
		cnc_turret_td_destroy(r);
	}
	CheckRecords("dctor");

	// --- Ok_To_Move ---
	ResetBoth();
	SetUnitBoth(UNIT_MTANK,UNIT_MTANK,1,1,0,3,0,0,0);
	{
		TurretClass c(UNIT_MTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MTANK,HOUSE_GOOD);
		c.IsRotating = 1; cnc_turret_td_set_is_rotating(r,1);
		CHECK_EQ("otm.rot",cnc_turret_td_ok_to_move(r,DIR_E), c.Ok_To_Move(DIR_E)?1:0);
		c.IsRotating = 0; cnc_turret_td_set_is_rotating(r,0);
		c.SecondaryFacing.Set_Desired(DIR_N); cnc_turret_td_set_secondary_facing(r,DIR_N,DIR_N);
		CHECK_EQ("otm.diff",cnc_turret_td_ok_to_move(r,DIR_E), c.Ok_To_Move(DIR_E)?1:0);
		CHECK_EQ("otm.desired",(long)cnc_turret_td_get_secondary_desired(r),(long)c.SecondaryFacing.Desired());
		CHECK_EQ("otm.ok",cnc_turret_td_ok_to_move(r,DIR_N), c.Ok_To_Move(DIR_N)?1:0);
		cnc_turret_td_destroy(r);
	}
	CheckRecords("otm");

	// --- AI radar ---
	ResetBoth();
	SetUnitBoth(UNIT_MTANK,UNIT_MTANK,0,0,1,3,0,0,0);
	{
		TurretClass c(UNIT_MTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MTANK,HOUSE_GOOD);
		c.AI(); cnc_turret_td_ai(r);
		CHECK_EQ("ai_radar.cur",(long)cnc_turret_td_get_secondary_current(r),(long)c.SecondaryFacing.Current());
		cnc_turret_td_destroy(r);
	}
	CheckRecords("ai_radar");

	// --- AI turret rotation ---
	ResetBoth();
	SetUnitBoth(UNIT_MTANK,UNIT_MTANK,1,0,0,3,0,0,0);
	{
		TurretClass c(UNIT_MTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MTANK,HOUSE_GOOD);
		c.SecondaryFacing.Set_Desired(DIR_E); cnc_turret_td_set_secondary_facing(r,DIR_N,DIR_E);
		c.AI(); cnc_turret_td_ai(r);
		CHECK_EQ("ai_rot.cur",(long)cnc_turret_td_get_secondary_current(r),(long)c.SecondaryFacing.Current());
		CHECK_EQ("ai_rot.flag",cnc_turret_td_get_is_rotating(r),(long)c.IsRotating);
		cnc_turret_td_destroy(r);
	}
	CheckRecords("ai_rot");

	// --- Fire_At MSAM ---
	ResetBoth();
	CNC_TurretTd_Set_Frame(2000); cnc_turret_td_set_frame(2000);
	SetUnitBoth(UNIT_MSAM,UNIT_MSAM,1,0,0,3,0,0,0);
	CNC_TurretTd_Set_Weapon(0,BULLET_HE); cnc_turret_td_set_weapon(0,BULLET_HE);
	CNC_TurretTd_Set_DriveFireAt_ReturnNull(0); cnc_turret_td_set_drive_fire_at_return_null(0);
	{
		TurretClass c(UNIT_MSAM,HOUSE_BAD);
		void *r = cnc_turret_td_create(UNIT_MSAM,HOUSE_BAD);
		BulletClass *bc = c.Fire_At(42,0);
		void *br = cnc_turret_td_fire_at(r,42,0);
		CHECK_EQ("fire_msam.cpp_nonnull",bc!=NULL,br!=NULL);
		CHECK_EQ("fire_msam.delay",cnc_turret_td_get_reload_delay(r),(long)c.Reload.DelayTime);
		CHECK_EQ("fire_msam.started",cnc_turret_td_get_reload_started(r),(long)c.Reload.Started);
		CHECK_EQ("fire_msam.time",cnc_turret_td_get_reload_time(r),(long)c.Reload.Time());
		cnc_turret_td_destroy(r);
	}
	CheckRecords("fire_msam");

	// --- Can_Fire branches ---
	ResetBoth();
	SetUnitBoth(UNIT_MTANK,UNIT_MTANK,0,0,0,3,0,0,0);
	{
		TurretClass c(UNIT_MTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MTANK,HOUSE_GOOD);
		CHECK_EQ("canfire.moving",cnc_turret_td_can_fire(r,5,0),(long)c.Can_Fire(5,0));
		cnc_turret_td_destroy(r);
	}
	CheckRecords("canfire_moving");

	ResetBoth();
	SetUnitBoth(UNIT_MTANK,UNIT_MTANK,1,0,0,3,0,0,0);
	CNC_TurretTd_Set_Weapon(0,BULLET_HE); cnc_turret_td_set_weapon(0,BULLET_HE);
	CNC_TurretTd_Set_BulletHoming(BULLET_HE,0); cnc_turret_td_set_bullet_homing(BULLET_HE,0);
	{
		TurretClass c(UNIT_MTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MTANK,HOUSE_GOOD);
		c.IsRotating = 1; cnc_turret_td_set_is_rotating(r,1);
		CHECK_EQ("canfire.rotating",cnc_turret_td_can_fire(r,5,0),(long)c.Can_Fire(5,0));
		CNC_TurretTd_Set_BulletHoming(BULLET_HE,1); cnc_turret_td_set_bullet_homing(BULLET_HE,1);
		c.IsRotating = 0; cnc_turret_td_set_is_rotating(r,0);
		c.Coord = XY_Coord(1000,2000); cnc_turret_td_set_coord(r,XY_Coord(1000,2000));
		CNC_TurretTd_Set_AsCoord_Value(XY_Coord(1000,2100)); cnc_turret_td_set_as_coord_value(XY_Coord(1000,2100));
		CHECK_EQ("canfire.homing_facing",cnc_turret_td_can_fire(r,5,0),(long)c.Can_Fire(5,0));
		cnc_turret_td_destroy(r);
	}
	CheckRecords("canfire_rot");

	// --- Fire_Data / Fire_Coord ---
	ResetBoth();
	SetUnitBoth(UNIT_HTANK,UNIT_HTANK,1,0,0,3,0,0,0);
	{
		TurretClass c(UNIT_HTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_HTANK,HOUSE_GOOD);
		c.Coord = XY_Coord(1000,2000); cnc_turret_td_set_coord(r,XY_Coord(1000,2000));
		FireDataType dc = c.Fire_Data(0);
		unsigned rc = 0; int rd = 0; cnc_turret_td_fire_data(r,0,&rc,&rd);
		CHECK_EQ("firedata.center",(long)rc,(long)dc.Center);
		CHECK_EQ("firedata.dist",(long)rd,(long)dc.Distance);
		CHECK_EQ("firecoord.htank",(long)cnc_turret_td_fire_coord(r,1),(long)c.Fire_Coord(1));
		c.IsSecondShot = 1; cnc_turret_td_set_is_second_shot(r,1);
		CHECK_EQ("firecoord.htank2",(long)cnc_turret_td_fire_coord(r,1),(long)c.Fire_Coord(1));
		cnc_turret_td_destroy(r);
	}
	CheckRecords("firedata");

	ResetBoth();
	SetUnitBoth(UNIT_FTANK,UNIT_FTANK,1,0,0,3,0,0,0);
	{
		TurretClass c(UNIT_FTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_FTANK,HOUSE_GOOD);
		c.Coord = XY_Coord(1000,2000); cnc_turret_td_set_coord(r,XY_Coord(1000,2000));
		c.IsSecondShot = 1; cnc_turret_td_set_is_second_shot(r,1);
		CHECK_EQ("firecoord.ftank",(long)cnc_turret_td_fire_coord(r,0),(long)c.Fire_Coord(0));
		c.IsSecondShot = 0; cnc_turret_td_set_is_second_shot(r,0);
		CHECK_EQ("firecoord.ftank1",(long)cnc_turret_td_fire_coord(r,0),(long)c.Fire_Coord(0));
		cnc_turret_td_destroy(r);
	}
	CheckRecords("firecoord_ftank");

	// --- Unlimbo ---
	ResetBoth();
	SetUnitBoth(UNIT_MTANK,UNIT_MTANK,1,0,0,3,0,0,0);
	{
		TurretClass c(UNIT_MTANK,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MTANK,HOUSE_GOOD);
		CHECK_EQ("unlimbo.ok",cnc_turret_td_unlimbo(r,12345,DIR_E), c.Unlimbo(12345,DIR_E)?1:0);
		CHECK_EQ("unlimbo.sec",(long)cnc_turret_td_get_secondary_current(r),(long)c.SecondaryFacing.Current());
		CNC_TurretTd_Set_DriveUnlimbo_Return(0); cnc_turret_td_set_drive_unlimbo_return(0);
		CHECK_EQ("unlimbo.fail",cnc_turret_td_unlimbo(r,999,DIR_W), c.Unlimbo(999,DIR_W)?1:0);
		CHECK_EQ("unlimbo.sec2",(long)cnc_turret_td_get_secondary_current(r),(long)c.SecondaryFacing.Current());
		cnc_turret_td_destroy(r);
	}
	CheckRecords("unlimbo");

	// --- Fire_Direction ---
	ResetBoth();
	SetUnitBoth(UNIT_MSAM,UNIT_MSAM,1,0,0,3,0,0,0);
	{
		TurretClass c(UNIT_MSAM,HOUSE_GOOD);
		void *r = cnc_turret_td_create(UNIT_MSAM,HOUSE_GOOD);
		c.SecondaryFacing.Set((DirType)32); cnc_turret_td_set_secondary_facing(r,32,32);
		CHECK_EQ("fdir.msam",cnc_turret_td_fire_direction(r),(long)c.Fire_Direction());
		cnc_turret_td_destroy(r);
	}
	CheckRecords("fdir");

	printf("turret_td_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
