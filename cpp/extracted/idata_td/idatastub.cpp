// The behavioural half of the `idata_td` closure.
//
//   * `Weapons` -- the shipped `CONST.CPP:73-102` values for the three fields
//     `TechnoTypeClass` reads; the table is complete so every primary the unit
//     passes is a real entry.
//   * `InfantryClass` -- the object `Create_One_Of`/`Create_And_Place` build.
//     The shipped constructor and limbo placement are `INFANTRY.CPP`, not this
//     unit, so the stub records the type, house, coordinate and direction and
//     answers true from `Unlimbo`.
//   * `Map` / `CellClass` -- the one `Closest_Free_Spot` call (declared
//     reduction 2).
//   * `Buildings` -- empty, so `Who_Can_Build_Me` returns null (declared
//     reduction 3).
//   * `Theaters` / `LastTheater` / `Special` / `Debug_Map` -- the globals the
//     unit reads.
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "idata.h"

#include <ctype.h>

WeaponTypeClass const Weapons[WEAPON_COUNT] = {
	{125, 40, 0x0580},	// WEAPON_RIFLE
	{25, 50, 0x0400},		// WEAPON_CHAIN_GUN
	{1, 7, 0x01C0},		// WEAPON_PISTOL
	{15, 20, 0x0200},		// WEAPON_M16
	{30, 60, 0x0400},		// WEAPON_DRAGON
	{35, 50, 0x0200},		// WEAPON_FLAMETHROWER
	{50, 50, 0x0200},		// WEAPON_FLAME_TONGUE
	{80, 70, 0x0200},		// WEAPON_CHEMSPRAY
	{50, 60, 0x0340},		// WEAPON_GRENADE
	{25, 60, 0x0400},		// WEAPON_75MM
	{30, 50, 0x04C0},		// WEAPON_105MM
	{40, 80, 0x04C0},		// WEAPON_120MM
	{40, 60, 0x0600},		// WEAPON_TURRET_GUN
	{75, 80, 0x0500},		// WEAPON_MAMMOTH_TUSK
	{75, 80, 0x0600},		// WEAPON_MLRS
	{150, 65, 0x0600},	// WEAPON_155MM
	{15, 30, 0x0400},		// WEAPON_M60MG
	{60, 35, 0x0780},		// WEAPON_TOMAHAWK
	{60, 40, 0x0680},		// WEAPON_TOW_TWO
	{100, 20, 0x0480},	// WEAPON_NAPALM
	{200, 90, 0x0780},	// WEAPON_OBELISK_LASER
	{50, 50, 0x0780},		// WEAPON_NIKE
	{100, 200, 0x0A00},	// WEAPON_HONEST_JOHN
	{100, 30, 0x0180},	// WEAPON_STEG
	{155, 30, 0x0180},	// WEAPON_TREX
};

TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT","DESERT","DES"},
	{"JUNGLE","JUNGLE","JUN"},
	{"TEMPERATE","TEMPERAT","TEM"},
	{"WINTER","WINTER","WIN"},
};

TheaterType LastTheater = THEATER_NONE;

bool Debug_Map = false;
SpecialClass Special;

BuildingList Buildings;

int IdataCreateCalls = 0;
int IdataCreateType[32];
int IdataCreateHouse[32];
int IdataUnlimboCalls = 0;
int IdataUnlimboType[32];
unsigned int IdataUnlimboCoord[32];
int IdataUnlimboDir[32];

static CellClass IdataCell;

CellClass & MapClass::operator[](CELL) const
{
	return IdataCell;
}

MapClass Map;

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
