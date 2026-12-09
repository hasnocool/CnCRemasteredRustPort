// The behavioural half of the `udata_td` closure.
//
//   * `Weapons` -- `CONST.CPP:73-100`, the shipped attack/ROF/range values the
//     `TechnoTypeClass` constructor reads.
//   * `Theaters` / `LastTheater` -- `CONST.CPP:282-287` / `EXTERNS.H:403`.
//   * `Buildings` -- the fixed heap `Who_Can_Build_Me` walks; the probe and the
//     harness populate it.
//   * `UnitClass` -- the object `Create_One_Of`/`Create_And_Place` build. The
//     shipped constructor and limbo placement are `UNIT.CPP`, not this unit,
//     so the stub records the type, house, coordinate and direction and
//     answers true from `Unlimbo`.
//   * `HouseClass::Can_Build` -- the shipped legality table is `HOUSE.CPP`,
//     not this unit; the stub answers true.
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "udata.h"

#include <ctype.h>

/* `CONST.CPP:73-100`: attack, ROF, range, in `WeaponType` order. */
WeaponTypeClass const Weapons[WEAPON_COUNT] = {
	{125, 40, 0x0580},	// WEAPON_RIFLE
	{25, 50, 0x0400},	// WEAPON_CHAIN_GUN
	{1, 7, 0x01C0},		// WEAPON_PISTOL
	{15, 20, 0x0200},	// WEAPON_M16
	{30, 60, 0x0400},	// WEAPON_DRAGON
	{35, 50, 0x0200},	// WEAPON_FLAMETHROWER
	{50, 50, 0x0200},	// WEAPON_FLAME_TONGUE
	{80, 70, 0x0200},	// WEAPON_CHEMSPRAY
	{50, 60, 0x0340},	// WEAPON_GRENADE
	{25, 60, 0x0400},	// WEAPON_75MM
	{30, 50, 0x04C0},	// WEAPON_105MM
	{40, 80, 0x04C0},	// WEAPON_120MM
	{40, 60, 0x0600},	// WEAPON_TURRET_GUN
	{75, 80, 0x0500},	// WEAPON_MAMMOTH_TUSK
	{75, 80, 0x0600},	// WEAPON_MLRS
	{150, 65, 0x0600},	// WEAPON_155MM
	{15, 30, 0x0400},	// WEAPON_M60MG
	{60, 35, 0x0780},	// WEAPON_TOMAHAWK
	{60, 40, 0x0680},	// WEAPON_TOW_TWO
	{100, 20, 0x0480},	// WEAPON_NAPALM
	{200, 90, 0x0780},	// WEAPON_OBELISK_LASER
	{50, 50, 0x0780},	// WEAPON_NIKE
	{100, 200, 0x0A00},	// WEAPON_HONEST_JOHN
	{100, 30, 0x0180},	// WEAPON_STEG
	{155, 30, 0x0180},	// WEAPON_TREX
};

/* `CONST.CPP:282-287`, verbatim. */
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT","DESERT","DES"},
	{"JUNGLE","JUNGLE","JUN"},
	{"TEMPERATE","TEMPERAT","TEM"},
	{"WINTER","WINTER","WIN"}
};

TheaterType LastTheater = THEATER_NONE;

BuildingHeap Buildings;

int UdataCreateCalls = 0;
int UdataCreateType[32];
int UdataCreateHouse[32];
int UdataUnlimboCalls = 0;
int UdataUnlimboType[32];
unsigned int UdataUnlimboCoord[32];
int UdataUnlimboDir[32];
int UdataDeleteCalls = 0;

UnitClass::UnitClass(UnitType type, HousesType house)
	: Type(type), House(house)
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

bool HouseClass::Can_Build(UnitType, HousesType) const
{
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
