// The behavioural half of the `idata` closure.
//
//   * `InfantryTypes` -- the fixed heap `INIT.CPP` sizes with
//     `Set_Heap(INFANTRY_COUNT)`; the bounded storage is in `idatastub.h`.
//   * `InfantryClass` -- the object `Create_One_Of`/`Create_And_Place` build.
//     The shipped constructor and limbo placement are `INFANTRY.CPP`, not this
//     unit, so the stub records the type, house, coordinate and direction and
//     answers true from `Unlimbo`.
//   * `Map` -- the cell array `Create_And_Place` indexes; `CellClass`
//     answers the cell's centre.
//   * `CCINIClass::Get_Bool` -- records the section/entry and returns the
//     shipped default.
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "idata.h"

#include <ctype.h>

TFixedIHeapClass InfantryTypes;

unsigned char const RemapCiv2[256] = {0};
unsigned char const RemapCiv4[256] = {0};
unsigned char const RemapCiv5[256] = {0};
unsigned char const RemapCiv6[256] = {0};
unsigned char const RemapCiv7[256] = {0};
unsigned char const RemapCiv8[256] = {0};
unsigned char const RemapCiv9[256] = {0};
unsigned char const RemapCiv10[256] = {0};

MapClass Map;

bool Debug_Map = false;
RulesClassStub Rule = { false };

int IdataCreateCalls = 0;
int IdataCreateType[32];
int IdataCreateHouse[32];
int IdataUnlimboCalls = 0;
int IdataUnlimboType[32];
unsigned int IdataUnlimboCoord[32];
int IdataUnlimboDir[32];
int IdataDeleteCalls = 0;

int IdataIniCalls = 0;
char IdataIniSection[8][32];
char IdataIniEntry[8][32];
int IdataIniDefault[8];

InfantryClass::InfantryClass(InfantryType type, HousesType house)
	: Type(type), House(house)
{
	int index = IdataCreateCalls;
	if (index < 32) {
		IdataCreateType[index] = (int)type;
		IdataCreateHouse[index] = (int)house;
	}
	IdataCreateCalls++;
}

bool InfantryClass::Unlimbo(COORDINATE pos, DirType dir)
{
	int index = IdataUnlimboCalls;
	if (index < 32) {
		IdataUnlimboType[index] = (int)Type;
		IdataUnlimboCoord[index] = (unsigned int)pos;
		IdataUnlimboDir[index] = (int)dir;
	}
	IdataUnlimboCalls++;
	return(true);
}

bool CCINIClass::Get_Bool(char const * section, char const * entry, bool defvalue)
{
	int index = IdataIniCalls;
	if (index < 8) {
		strncpy(IdataIniSection[index], section ? section : "", 31);
		IdataIniSection[index][31] = '\0';
		strncpy(IdataIniEntry[index], entry ? entry : "", 31);
		IdataIniEntry[index][31] = '\0';
		IdataIniDefault[index] = defvalue ? 1 : 0;
	}
	IdataIniCalls++;
	return(defvalue);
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
