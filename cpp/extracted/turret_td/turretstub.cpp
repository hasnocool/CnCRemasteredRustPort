#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Recorder/config TU for the turret_td closure. The reached DriveClass
// methods and the As_Coord/Target_Legal hooks record their arguments here
// and return harness-configurable values; the Rust side mirrors this exact
// record in `rust/cnc_turret_td/src/lib.rs`.
#include "turret.h"

cnc_long Frame = 1000;

WeaponTypeClass const Weapons[64] = {};
BulletTypeClass const BulletTypes[64] = {};
static BulletClass DummyBullet = { 77 };
static UnitTypeClass UnitTypeTable[64] = {};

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

static CNC_TurretTd_Record Record = { 0,0,0,0,1, 0,0,0,0, 0,0,0,1, 0,0, 0,0,1, 0,0,0, 0,-1,-1 };

UnitTypeClass const * CNC_TurretTd_UnitType_Ptr(UnitType classid)
{
	if ((int)classid < 0 || (int)classid >= 64) return NULL;
	return &UnitTypeTable[(int)classid];
}

void CNC_TurretTd_Drive_Construct(UnitType classid, HousesType house)
{
	Record.DriveCtor_Calls++;
	Record.DriveCtor_LastClassId = (int)classid;
	Record.DriveCtor_LastHouse = (int)house;
}

COORDINATE As_Coord(TARGET target)
{
	Record.AsCoord_Calls++;
	Record.AsCoord_Last = (int)target;
	return (COORDINATE)Record.AsCoord_Value;
}

bool Target_Legal(TARGET target)
{
	Record.TargetLegal_Calls++;
	Record.TargetLegal_Last = (int)target;
	return Record.TargetLegal_Return != 0;
}

BulletTypeClass const & BulletTypeClass::As_Reference(BulletType type)
{
	return BulletTypes[(int)type];
}

void DriveClass::AI(void)
{
	Record.DriveAI_Calls++;
}

BulletClass * DriveClass::Fire_At(TARGET target, int which)
{
	Record.DriveFireAt_Calls++;
	Record.DriveFireAt_LastTarget = (int)target;
	Record.DriveFireAt_LastWhich = which;
	if (Record.DriveFireAt_ReturnNull) return NULL;
	return &DummyBullet;
}

FireErrorType DriveClass::Can_Fire(TARGET target, int which) const
{
	Record.DriveCanFire_Calls++;
	Record.DriveCanFire_LastTarget = (int)target;
	Record.DriveCanFire_LastWhich = which;
	return (FireErrorType)Record.DriveCanFire_Return;
}

bool DriveClass::Unlimbo(COORDINATE coord, DirType dir)
{
	Record.DriveUnlimbo_Calls++;
	Record.DriveUnlimbo_LastCoord = (unsigned)coord;
	Record.DriveUnlimbo_LastDir = (int)dir;
	return Record.DriveUnlimbo_Return != 0;
}

bool DriveClass::Mark(MarkType mark)
{
	Record.Mark_Calls++;
	Record.Mark_Last = (int)mark;
	return true;
}

/* `TURRET.H` declares these two virtuals; `TURRET.CPP` never defines them.
** Empty bodies exist only so the vtable links; the unit never calls them. */
void TurretClass::Code_Pointers(void)
{
}

void TurretClass::Decode_Pointers(void)
{
}

extern "C" {

void CNC_TurretTd_Record_Reset(void)
{
	Record.DriveAI_Calls = 0;
	Record.DriveFireAt_Calls = 0;
	Record.DriveFireAt_LastTarget = 0;
	Record.DriveFireAt_LastWhich = 0;
	Record.DriveFireAt_ReturnNull = 1;
	Record.DriveCanFire_Calls = 0;
	Record.DriveCanFire_LastTarget = 0;
	Record.DriveCanFire_LastWhich = 0;
	Record.DriveCanFire_Return = 0;
	Record.DriveUnlimbo_Calls = 0;
	Record.DriveUnlimbo_LastCoord = 0;
	Record.DriveUnlimbo_LastDir = 0;
	Record.DriveUnlimbo_Return = 1;
	Record.Mark_Calls = 0;
	Record.Mark_Last = 0;
	Record.TargetLegal_Calls = 0;
	Record.TargetLegal_Last = 0;
	Record.TargetLegal_Return = 1;
	Record.AsCoord_Calls = 0;
	Record.AsCoord_Last = 0;
	Record.AsCoord_Value = 0;
	Record.DriveCtor_Calls = 0;
	Record.DriveCtor_LastClassId = -1;
	Record.DriveCtor_LastHouse = -1;
}

const CNC_TurretTd_Record *CNC_TurretTd_Record_Get(void)
{
	return &Record;
}

void CNC_TurretTd_Set_Frame(cnc_long value)
{
	Frame = value;
}

cnc_long CNC_TurretTd_Get_Frame(void)
{
	return Frame;
}

void CNC_TurretTd_Set_UnitType(int index, int type, int turret_equipped, int lock_turret,
	int radar_equipped, int rot, int turret_offset, int primary, int secondary)
{
	UnitTypeClass &u = UnitTypeTable[index];
	u.Type = (UnitType)type;
	u.IsTurretEquipped = (unsigned)turret_equipped;
	u.IsLockTurret = (unsigned)lock_turret;
	u.IsRadarEquipped = (unsigned)radar_equipped;
	u.ROT = (unsigned char)rot;
	u.TurretOffset = (signed char)turret_offset;
	u.Primary = (WeaponType)primary;
	u.Secondary = (WeaponType)secondary;
}

void CNC_TurretTd_Set_Weapon(int index, int fires)
{
	((WeaponTypeClass *)Weapons)[index].Fires = (BulletType)fires;
}

void CNC_TurretTd_Set_BulletHoming(int index, int homing)
{
	((BulletTypeClass *)BulletTypes)[index].IsHoming = (unsigned)homing;
}

void CNC_TurretTd_Set_DriveFireAt_ReturnNull(int value)
{
	Record.DriveFireAt_ReturnNull = value;
}

void CNC_TurretTd_Set_DriveCanFire_Return(int value)
{
	Record.DriveCanFire_Return = value;
}

void CNC_TurretTd_Set_DriveUnlimbo_Return(int value)
{
	Record.DriveUnlimbo_Return = value;
}

void CNC_TurretTd_Set_TargetLegal_Return(int value)
{
	Record.TargetLegal_Return = value;
}

void CNC_TurretTd_Set_AsCoord_Value(unsigned value)
{
	Record.AsCoord_Value = value;
}

int CNC_TurretTd_DummyBullet_Marker(void)
{
	return DummyBullet.Dummy;
}

} /* extern "C" */
