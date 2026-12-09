// The two definitions the carry closure keeps out of the translation.
//
// The four `As_Reference` lookups are the shipped type-table lookups; `Create`
// computes the pointer into `ttype` but never reads it, so the stub answers a
// per-type singleton and `tools/patch_carry_output.py` asserts the calls are
// still there. `ScenarioInit` is the scenario loader's global; `Create` saves
// it, clears it around an infantry `Unlimbo`, and restores it.
#include "carrystub.h"

int ScenarioInit = 0;

#ifdef CARRY_HARNESS
TechnoClass * CNC_Carry_Last_Techno = 0;
int CNC_Carry_Unlimbo_Scenario = 0;
#endif

UnitTypeClass const & UnitTypeClass::As_Reference(UnitType type)
{
	static UnitTypeClass table[256];
	static bool init = false;
	if (!init) {
		for (int i = 0; i < 256; i++) {
			table[i].Type = (UnitType)i;
		}
		init = true;
	}
	return(table[(unsigned char)type]);
}

InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType type)
{
	static InfantryTypeClass table[256];
	static bool init = false;
	if (!init) {
		for (int i = 0; i < 256; i++) {
			table[i].Type = (InfantryType)i;
		}
		init = true;
	}
	return(table[(unsigned char)type]);
}

BuildingTypeClass const & BuildingTypeClass::As_Reference(StructType type)
{
	static BuildingTypeClass table[256];
	static bool init = false;
	if (!init) {
		for (int i = 0; i < 256; i++) {
			table[i].Type = (StructType)i;
		}
		init = true;
	}
	return(table[(unsigned char)type]);
}

VesselTypeClass const & VesselTypeClass::As_Reference(VesselType type)
{
	static VesselTypeClass table[256];
	static bool init = false;
	if (!init) {
		for (int i = 0; i < 256; i++) {
			table[i].Type = (VesselType)i;
		}
		init = true;
	}
	return(table[(unsigned char)type]);
}
