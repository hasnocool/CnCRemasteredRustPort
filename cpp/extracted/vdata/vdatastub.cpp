// The behavioural half of the `vdata` closure.
//
//   * `VesselTypes` -- the fixed heap `INIT.CPP` sizes with
//     `Set_Heap(VESSEL_COUNT)`; the bounded storage is in `vdatastub.h`.
//   * `VesselClass` -- the object `Create_One_Of`/`Create_And_Place` build.
//     The shipped constructor and limbo placement are `VESSEL.CPP`, not this
//     unit, so the stub records the type, house, coordinate and direction and
//     answers true from `Unlimbo`.
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "vdata.h"

#include <ctype.h>

TFixedIHeapClass VesselTypes;

int VdataCreateCalls = 0;
int VdataCreateType[32];
int VdataCreateHouse[32];
int VdataUnlimboCalls = 0;
int VdataUnlimboType[32];
unsigned int VdataUnlimboCoord[32];
int VdataUnlimboDir[32];
int VdataDeleteCalls = 0;

VesselClass::VesselClass(VesselType type, HousesType house)
	: Type(type), House(house)
{
	int index = VdataCreateCalls;
	if (index < 32) {
		VdataCreateType[index] = (int)type;
		VdataCreateHouse[index] = (int)house;
	}
	VdataCreateCalls++;
}

bool VesselClass::Unlimbo(COORDINATE pos, DirType dir)
{
	int index = VdataUnlimboCalls;
	if (index < 32) {
		VdataUnlimboType[index] = (int)Type;
		VdataUnlimboCoord[index] = (unsigned int)pos;
		VdataUnlimboDir[index] = (int)dir;
	}
	VdataUnlimboCalls++;
	return(true);
}

int stricmp(char const *a, char const *b)
{
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return(ca - cb);
		a++;
		b++;
	}
	return(tolower((unsigned char)*a) - tolower((unsigned char)*b));
}
