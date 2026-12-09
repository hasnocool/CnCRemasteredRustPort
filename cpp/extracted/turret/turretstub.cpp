// The behaviour the turret closure carries -- a forward recorder, not a game
// object.
//
// `TURRET.CPP:105-108` is `TurretClass::TurretClass(UnitType classid,
// HousesType house) : DriveClass(classid, house) {}`; the only observable
// effect of the unit's own body is the pair it hands the base constructor.
// This file supplies that base constructor's minimal definition for the C++
// side of the differential harness, recording the pair so the Rust side can be
// compared against it without the game's type tables.
//
// The record layout is repeated verbatim in `cpp/harness/turret_diff.cpp` (one
// definition per translation unit, identical tokens). The accessor is a plain
// C symbol both sides declare.
#include "turret.h"

struct CNC_Turret_BaseRecord {
	int Calls;
	int LastClassId;
	int LastHouse;
};

static CNC_Turret_BaseRecord Record = { 0, -1, -1 };

void TurretBase_Construct(UnitType classid, HousesType house)
{
	Record.Calls++;
	Record.LastClassId = (int)classid;
	Record.LastHouse = (int)house;
}

extern "C" const CNC_Turret_BaseRecord *CNC_Turret_BaseRecord_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Turret_BaseRecord_Reset(void)
{
	Record.Calls = 0;
	Record.LastClassId = -1;
	Record.LastHouse = -1;
}

/* `TURRET.H:44-47` declares these two virtuals but the Red Alert tree never
** defines them. The empty bodies exist only so the class's vtable links; the
** unit never calls them. */
void TurretClass::Code_Pointers(void)
{
}

void TurretClass::Decode_Pointers(void)
{
}
