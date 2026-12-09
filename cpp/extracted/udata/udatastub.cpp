// The behavioural half of the `udata` closure.
//
//   * `Facing32` -- the shipped direction table (`CONST.CPP:537-545`).
//   * `TechnoTypeClass`'s four special shape pointers (`TECHNO.CPP:149-152`).
//   * `UnitTypes` -- the fixed heap `INIT.CPP` sizes with `Set_Heap(UNIT_COUNT)`;
//     the bounded storage is in `udatastub.h`.
//   * `TechnoTypeClass::Read_INI` -- the base call `UnitTypeClass::Read_INI`
//     makes. Its body belongs to `TECHNO.CPP`, so the recorder counts the call
//     and answers the scripted boolean (declared reduction 2).
//   * `UnitClass` -- the object `Create_One_Of`/`Create_And_Place` build. The
//     shipped constructor and limbo placement are `UNIT.CPP`, not this unit,
//     so the stub records the type, house, coordinate and direction and
//     answers true from `Unlimbo` (declared reduction 4).
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "udata.h"

#include <ctype.h>

unsigned char const Facing32[256] = {
	0,0,0,0,0,1,1,1,1,1,1,1,1,1,2,2,2,2,2,2,2,2,3,3,3,3,3,3,3,3,3,3,
	3,4,4,4,4,4,4,5,5,5,5,5,5,5,6,6,6,6,6,6,6,7,7,7,7,7,7,7,8,8,8,8,
	8,8,8,9,9,9,9,9,9,9,10,10,10,10,10,10,10,11,11,11,11,11,11,11,12,12,12,12,12,12,12,12,
	13,13,13,13,13,13,13,13,14,14,14,14,14,14,14,14,14,15,15,15,15,15,15,15,15,15,16,16,16,16,16,16,
	16,16,16,16,16,17,17,17,17,17,17,17,17,17,18,18,18,18,18,18,18,18,18,19,19,19,19,19,19,19,19,19,
	19,20,20,20,20,20,20,21,21,21,21,21,21,21,22,22,22,22,22,22,22,23,23,23,23,23,23,23,24,24,24,24,
	24,24,24,25,25,25,25,25,25,25,26,26,26,26,26,26,26,27,27,27,27,27,27,27,28,28,28,28,28,28,28,28,
	29,29,29,29,29,29,29,29,30,30,30,30,30,30,30,30,30,31,31,31,31,31,31,31,31,31,0,0,0,0,0,0
};

void const * TechnoTypeClass::WakeShapes = 0;
void const * TechnoTypeClass::TurretShapes = 0;
void const * TechnoTypeClass::SamShapes = 0;
void const * TechnoTypeClass::MGunShapes = 0;

TFixedIHeapClass UnitTypes;

int TechnoReadIniCalls = 0;
bool TechnoReadIniAnswer = true;

int UdataCreateCalls = 0;
int UdataCreateType[32];
int UdataCreateHouse[32];
int UdataUnlimboCalls = 0;
int UdataUnlimboType[32];
unsigned int UdataUnlimboCoord[32];
int UdataUnlimboDir[32];

UnitClass::UnitClass(UnitType type, HousesType house) : Type(type), House(house)
{
	int index = UdataCreateCalls;
	if (index < 32) {
		UdataCreateType[index] = (int)type;
		UdataCreateHouse[index] = (int)house;
	}
	UdataCreateCalls++;
}

bool UnitClass::Unlimbo(COORDINATE pos, DirType dir)
{
	int index = UdataUnlimboCalls;
	if (index < 32) {
		UdataUnlimboType[index] = (int)Type;
		UdataUnlimboCoord[index] = (unsigned int)pos;
		UdataUnlimboDir[index] = (int)dir;
	}
	UdataUnlimboCalls++;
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
