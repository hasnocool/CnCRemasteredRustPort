// The behaviour the tarcom closure carries -- forward recorders, not a game
// object model.
//
// `TarComClass::AI` (`TARCOM.CPP:74-172`) reads the unit descriptor, asks the
// turret base to fire, steers the primary and secondary facings, and plays the
// weapon sound. Every one of those base services is recorded here so the
// differential harness can compare the exact arguments and return values the
// shipped body produced without the game's type tables.
//
// The record layout and the config layout are repeated verbatim in
// `rust/cnc_tarcom_td/src/lib.rs` (one `#[repr(C)]` pair per side).
#include "tarcom.h"

UnitTypeClass CNC_UnitType;
WeaponTypeClass Weapons[WEAPON_COUNT];

static CNC_TarCom_Config Config;
static CNC_TarCom_Record Record;

static void Reset_Config(void)
{
	Config.WhatAmI = RTTI_UNIT;
	Config.DirectionTarCom = 0;
	Config.DirectionNavCom = 0;
	Config.TargetLegalTarCom = 0;
	Config.TargetLegalNavCom = 0;
	Config.FirePrimary = FIRE_OK;
	Config.FireSecondary = FIRE_OK;
	Config.FireAtResult = 0;
	Config.UnitType = UNIT_NONE;
	Config.Primary = WEAPON_NONE;
	Config.Secondary = WEAPON_NONE;
	Config.IsFireAnim = 0;
	Config.IsLockTurret = 0;
	Config.IsTurretEquipped = 0;
	Config.Speed = SPEED_NONE;
	for (int i = 0; i < WEAPON_COUNT; i++) {
		Config.WeaponSound[i] = -1;
	}
}

static void Reset_Record(void)
{
	Record.BaseConstructCalls = 0;
	Record.BaseConstructClass = -1;
	Record.BaseConstructHouse = -1;
	Record.BaseAICalls = 0;
	Record.CanFireCalls = 0;
	Record.FireAtCalls = 0;
	Record.SoundCalls = 0;
	Record.DirectionCalls = 0;
	Record.TargetLegalCalls = 0;
	Record.WhatAmICalls = 0;
	Record.WhatAmIResult = -1;
	Record.DoUncloakCalls = 0;
	for (int i = 0; i < 16; i++) {
		Record.CanFireWhich[i] = -1;
		Record.CanFireResult[i] = -1;
		Record.FireAtTarget[i] = -1;
		Record.FireAtWhich[i] = -1;
		Record.FireAtResult[i] = -1;
		Record.SoundVoc[i] = -1;
		Record.SoundCoord[i] = -1;
		Record.DirectionTarget[i] = -1;
		Record.DirectionResult[i] = -1;
		Record.TargetLegalTarget[i] = -1;
		Record.TargetLegalResult[i] = -1;
	}
}

static void Apply_Config(void)
{
	CNC_UnitType.Type = (UnitType)Config.UnitType;
	CNC_UnitType.Primary = (WeaponType)Config.Primary;
	CNC_UnitType.Secondary = (WeaponType)Config.Secondary;
	CNC_UnitType.IsFireAnim = Config.IsFireAnim;
	CNC_UnitType.IsLockTurret = Config.IsLockTurret;
	CNC_UnitType.IsTurretEquipped = Config.IsTurretEquipped;
	CNC_UnitType.Speed = (SpeedType)Config.Speed;

	for (int i = 0; i < WEAPON_COUNT; i++) {
		Weapons[i].Sound = (VocType)Config.WeaponSound[i];
	}
}

extern "C" CNC_TarCom_Config *CNC_TarCom_Config_Get(void)
{
	return &Config;
}

extern "C" CNC_TarCom_Record *CNC_TarCom_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_TarCom_Config_Reset(void)
{
	Reset_Config();
}

extern "C" void CNC_TarCom_Record_Reset(void)
{
	Reset_Record();
}

extern "C" void CNC_TarCom_Apply(void)
{
	Apply_Config();
}

extern "C" void CNC_TarCom_Base_Construct(int classid, int house)
{
	Record.BaseConstructCalls++;
	Record.BaseConstructClass = classid;
	Record.BaseConstructHouse = house;
}

extern "C" void CNC_TarCom_Base_AI(void)
{
	Record.BaseAICalls++;
}

extern "C" int CNC_TarCom_What_Am_I(void)
{
	Record.WhatAmICalls++;
	Record.WhatAmIResult = Config.WhatAmI;
	return Config.WhatAmI;
}

extern "C" int CNC_TarCom_Direction(int target)
{
	int i = Record.DirectionCalls;
	if (i >= 0 && i < 16) {
		Record.DirectionTarget[i] = target;
		Record.DirectionResult[i] = Config.DirectionTarCom;
	}
	Record.DirectionCalls++;
	return Config.DirectionTarCom;
}

extern "C" void CNC_TarCom_Do_Uncloak(void)
{
	Record.DoUncloakCalls++;
}

extern "C" int CNC_TarCom_Can_Fire(int target, int which)
{
	int result = (which == 0) ? Config.FirePrimary : Config.FireSecondary;
	int i = Record.CanFireCalls;
	if (i >= 0 && i < 16) {
		Record.CanFireWhich[i] = which;
		Record.CanFireResult[i] = result;
	}
	Record.CanFireCalls++;
	(void)target;
	return result;
}

extern "C" void *CNC_TarCom_Fire_At(int target, int which)
{
	int result = Config.FireAtResult;
	int i = Record.FireAtCalls;
	if (i >= 0 && i < 16) {
		Record.FireAtTarget[i] = target;
		Record.FireAtWhich[i] = which;
		Record.FireAtResult[i] = result;
	}
	Record.FireAtCalls++;
	return result ? (void *)1 : (void *)0;
}

extern "C" int CNC_TarCom_Target_Legal(int target)
{
	int result;
	if (target == (int)CNC_TARCOM_TARGET) {
		result = Config.TargetLegalTarCom;
	} else if (target == (int)CNC_NAVCOM_TARGET) {
		result = Config.TargetLegalNavCom;
	} else {
		result = target == 0 ? 0 : 1;
	}
	int i = Record.TargetLegalCalls;
	if (i >= 0 && i < 16) {
		Record.TargetLegalTarget[i] = target;
		Record.TargetLegalResult[i] = result;
	}
	Record.TargetLegalCalls++;
	return result;
}

extern "C" void CNC_TarCom_Sound_Effect(int voc, unsigned int coord, int variation)
{
	int i = Record.SoundCalls;
	if (i >= 0 && i < 16) {
		Record.SoundVoc[i] = voc;
		Record.SoundCoord[i] = (int)coord;
	}
	Record.SoundCalls++;
	(void)variation;
}

extern "C" void CNC_TarCom_Init(void)
{
	Reset_Config();
	Reset_Record();
	Apply_Config();
}

/* `TARCOM.H:44-47` declares these two virtuals but `TARCOM.CPP` never defines
** them. The empty bodies exist only so the class's vtable links; the unit never
** calls them. */
void TarComClass::Code_Pointers(void)
{
}

void TarComClass::Decode_Pointers(void)
{
}
