// The synthetic type database and digest helper for the `ccini` harness.
//
// The game's real `*TypeClass` tables live outside this unit. The unit only
// reads a name and, for the reverse direction, the `Name()`/`IniName` of a
// type. This file implements the same small, deterministic tables the Rust
// crate's `lib.rs` implements, so the differential harness compares the
// unit's conversions against identical inputs on both sides.
//
// `Calculate_Digest` is the one closure member that is real code: the shipped
// `Calculate_Message_Digest` serialises the database through a `SHAPipe`, and
// `shapipe.cpp`/`sha.cpp`/`pipe.cpp` are compiled into the harness for it.
#include "ccini.h"

#include <string.h>

#include "shapipe.h"

// `TriggerTypeClass` is opaque to the unit; the harness only passes pointers
// from `Trigger_From_Name` back into `Put_TriggerType`.
class TriggerTypeClass {
	public:
		char Name[32];
};

namespace {

template <typename T, int N>
T from_name(char const * const (&names)[N], char const * name, T none)
{
	if (name == 0) return none;
	for (int i = 0; i < N; i++) {
		if (stricmp(name, names[i]) == 0) return (T)i;
	}
	return none;
}

template <typename T, int N>
char const * name_of(char const * const (&names)[N], T value, char const * none)
{
	int index = (int)value;
	if (index < 0 || index >= N) return none;
	return names[index];
}

char const * const BUILDINGS[] = {
	"GAP", "WEAP", "POWER", "REFINERY", "BARRACKS"
};
char const * const UNITS[] = {
	"HTANK", "MTANK", "JEEP", "MCV"
};
char const * const BULLETS[] = {
	"INVISIBLE", "CANNON", "TORPEDO", "FIREBALL"
};
char const * const OVERLAYS[] = {
	"SANDBAG_WALL", "BRICK_WALL", "WOOD_WALL"
};
char const * const HOUSES[] = {
	"SPAIN", "GREECE", "USSR", "ENGLAND", "UKRAINE", "GERMANY",
	"FRANCE", "TURKEY", "GOOD", "BAD", "NEUTRAL"
};
char const * const TERRAINS[] = {
	"TREE1", "TREE2", "CLUMP1"
};
char const * const THEATERS[] = {
	"TEMPERATE", "SNOW", "INTERIOR"
};
char const * const THEMES[] = {
	"BIGF", "CRUS", "FAC1"
};
char const * const SOURCES[] = {
	"NORTH", "EAST", "SOUTH", "WEST", "AIR"
};
char const * const CRATES[] = {
	"MONEY", "UNIT", "CLOAK", "ARMOR"
};
char const * const VQS[] = {
	"AAGUN", "MIG", "BATTLE"
};
char const * const VOCS[] = {
	"GIRL_OKAY", "GIRL_YEAH", "ACKNOWL", "AFFIRM"
};
char const * const ANIMS[] = {
	"FBALL1", "SMOKE_PUFF", "MOVE_FLASH"
};
char const * const WARHEADS[] = {
	"SA", "HE", "AP", "FIRE", "HOLLOW_POINT", "TESLA", "DOG", "NUKE"
};
char const * const WEAPONS[] = {
	"COLT45", "VULCAN", "RIFLE", "DRAGON", "SCUD"
};
char const * const ARMORS[] = {
	"NONE", "WOOD", "ALUMINUM", "STEEL", "CONCRETE"
};

TriggerTypeClass triggers[] = {
	{ "TRIGGER1" }, { "TRIGGER2" }, { "TRIGGER3" }
};

} // namespace

int stricmp(char const * a, char const * b)
{
	return strcasecmp(a, b);
}

StructType Building_From_Name(char const * name)
{
	return from_name(BUILDINGS, name, STRUCT_NONE);
}

char const * Building_IniName(StructType type)
{
	return name_of(BUILDINGS, type, "");
}

UnitType Unit_From_Name(char const * name)
{
	return from_name(UNITS, name, UNIT_NONE);
}

char const * Unit_Name(UnitType type)
{
	return name_of(UNITS, type, "<none>");
}

BulletType Bullet_From_Name(char const * name)
{
	return from_name(BULLETS, name, BULLET_NONE);
}

char const * Bullet_Name(BulletType type)
{
	return name_of(BULLETS, type, "<none>");
}

OverlayType Overlay_From_Name(char const * name)
{
	return from_name(OVERLAYS, name, OVERLAY_NONE);
}

char const * Overlay_Name(OverlayType type)
{
	return name_of(OVERLAYS, type, "<none>");
}

HousesType House_From_Name(char const * name)
{
	return from_name(HOUSES, name, HOUSE_NONE);
}

char const * House_Name(HousesType house)
{
	return name_of(HOUSES, house, "<none>");
}

TerrainType Terrain_From_Name(char const * name)
{
	return from_name(TERRAINS, name, TERRAIN_NONE);
}

char const * Terrain_Name(TerrainType type)
{
	return name_of(TERRAINS, type, "<none>");
}

TheaterType Theater_From_Name(char const * name)
{
	return from_name(THEATERS, name, THEATER_NONE);
}

char const * Theater_Name(TheaterType type)
{
	return name_of(THEATERS, type, "<none>");
}

ThemeType Theme_From_Name(char const * name)
{
	return from_name(THEMES, name, THEME_NONE);
}

char const * Theme_Base_Name(ThemeType theme)
{
	return name_of(THEMES, theme, "<none>");
}

SourceType Source_From_Name(char const * name)
{
	return from_name(SOURCES, name, SOURCE_NONE);
}

char const * Source_Name(SourceType source)
{
	return name_of(SOURCES, source, "<none>");
}

CrateType Crate_From_Name(char const * name)
{
	return from_name(CRATES, name, (CrateType)0xff);
}

char const * Crate_Name(CrateType crate)
{
	return name_of(CRATES, crate, "<none>");
}

VQType VQ_From_Name(char const * name)
{
	return from_name(VQS, name, VQ_NONE);
}

char const * VQ_Name(VQType vq)
{
	return name_of(VQS, vq, "<none>");
}

VocType Voc_From_Name(char const * name)
{
	return from_name(VOCS, name, VOC_NONE);
}

char const * Voc_Name(VocType voc)
{
	return name_of(VOCS, voc, "<none>");
}

AnimType Anim_From_Name(char const * name)
{
	return from_name(ANIMS, name, ANIM_NONE);
}

char const * Anim_Name(AnimType anim)
{
	return name_of(ANIMS, anim, "<none>");
}

WarheadType Warhead_From_Name(char const * name)
{
	return from_name(WARHEADS, name, WARHEAD_NONE);
}

char const * Warhead_Name(WarheadType warhead)
{
	return name_of(WARHEADS, warhead, "<none>");
}

WeaponType Weapon_From_Name(char const * name)
{
	return from_name(WEAPONS, name, WEAPON_NONE);
}

char const * Weapon_Name(WeaponType weapon)
{
	return name_of(WEAPONS, weapon, "<none>");
}

ArmorType Armor_From_Name(char const * name)
{
	return from_name(ARMORS, name, ARMOR_NONE);
}

char const * Armor_Name(ArmorType armor)
{
	return name_of(ARMORS, armor, "<none>");
}

int32_t Owner_From_Name(char const * name)
{
	if (name == 0) return 0;
	if (stricmp(name, "allies") == 0) return HOUSEF_ALLIES;
	if (stricmp(name, "soviet") == 0) return HOUSEF_SOVIET;
	HousesType house = House_From_Name(name);
	if (house == HOUSE_NONE) return 0;
	return (int32_t)(1L << house);
}

TriggerTypeClass * Trigger_From_Name(char const * name)
{
	if (name == 0) return 0;
	for (unsigned i = 0; i < sizeof(triggers) / sizeof(triggers[0]); i++) {
		if (stricmp(name, triggers[i].Name) == 0) return &triggers[i];
	}
	return 0;
}

char const * Trigger_Name(TriggerTypeClass const * trigger)
{
	return trigger == 0 ? "" : trigger->Name;
}

void Calculate_Digest(CCINIClass const * self, unsigned char * out)
{
	SHAPipe sha;
	((CCINIClass *)self)->Save(sha, false);
	sha.Result(out);
}
