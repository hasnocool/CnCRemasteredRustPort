// The closure `REDALERT/RULES.CPP` needs from the object model -- implementation.
//
// This translation unit is translated with `rules.cpp`, exactly as `menus`
// translates its recorder TU: the Rust closure and the C++ closure are the same
// code, so the differential harness compares the module's own logic rather than
// two hand-written approximations of it.
//
// The typed INI getters are backed by a deterministic table of section/entry/
// value strings (`Stub_INI_Set`). The type heaps, the theme table, the vortex
// setters, the ground table and the free name lookups are recorders: they count
// and store the arguments the unit passes, which is what the harness compares.
#include "rules.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

// ---------------------------------------------------------------------------
// The synthetic INI database.
// ---------------------------------------------------------------------------

struct StubINIEntry {
	char Section[64];
	char Entry[64];
	char Value[128];
};

#define STUB_INI_MAX 512

static StubINIEntry StubINI[STUB_INI_MAX];
static int StubINICount;

void Stub_INI_Clear(void)
{
	StubINICount = 0;
	memset(StubINI, 0, sizeof(StubINI));
}

void Stub_INI_Set(char const * section, char const * entry, char const * value)
{
	if (StubINICount >= STUB_INI_MAX) return;
	StubINIEntry & e = StubINI[StubINICount++];
	snprintf(e.Section, sizeof(e.Section), "%s", section ? section : "");
	snprintf(e.Entry, sizeof(e.Entry), "%s", entry ? entry : "");
	snprintf(e.Value, sizeof(e.Value), "%s", value ? value : "");
}

static StubINIEntry * Stub_INI_Find(char const * section, char const * entry)
{
	for (int i = 0; i < StubINICount; i++) {
		if (strcasecmp(StubINI[i].Section, section ? section : "") != 0) continue;
		if (entry == 0 || strcasecmp(StubINI[i].Entry, entry) == 0) return &StubINI[i];
	}
	return 0;
}

// ---------------------------------------------------------------------------
// The recorder.
// ---------------------------------------------------------------------------

struct RulesStubRecord {
	int WarheadTypeClassNews;
	int WeaponTypeClassNews;
	int BulletTypeClassNews;
	int UnitTypeClassNews;
	int InfantryTypeClassNews;
	int VesselTypeClassNews;
	int AircraftTypeClassNews;
	int BuildingTypeClassNews;

	int WarheadTypeClassReadINI;
	int WeaponTypeClassReadINI;
	int BulletTypeClassReadINI;
	int UnitTypeClassReadINI;
	int InfantryTypeClassReadINI;
	int VesselTypeClassReadINI;
	int AircraftTypeClassReadINI;
	int BuildingTypeClassReadINI;

	int HouseReadINI;
	int MissionReadINI;

	int ThemeSets;
	int ThemeScenario[THEME_COUNT];
	int ThemeOwners[THEME_COUNT];

	int VortexRange;
	int VortexSpeed;
	int VortexDamage;

	int GroundSets;
	int AnimFromNameCalls;
	int OwnerFromNameCalls;
	int StrTrimCalls;
};

RulesStubRecord StubRecord;

// ---------------------------------------------------------------------------
// The typed INI getters.
// ---------------------------------------------------------------------------

bool CCINIClass::Is_Present(char const * section) const
{
	return Stub_INI_Find(section, 0) != 0;
}

bool CCINIClass::Is_Present(char const * section, char const * entry) const
{
	return Stub_INI_Find(section, entry) != 0;
}

int CCINIClass::Get_Int(char const * section, char const * entry, int defvalue) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	return e ? atoi(e->Value) : defvalue;
}

bool CCINIClass::Get_Bool(char const * section, char const * entry, bool defvalue) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	if (e == 0) return defvalue;
	char c = e->Value[0];
	if (c == 'y' || c == 'Y' || c == 't' || c == 'T') return true;
	if (c == 'n' || c == 'N' || c == 'f' || c == 'F') return false;
	return atoi(e->Value) != 0;
}

fixed CCINIClass::Get_Fixed(char const * section, char const * entry, fixed defvalue) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	return e ? fixed(e->Value) : defvalue;
}

fixed CCINIClass::Get_Fixed(char const * section, char const * entry, int defvalue) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	return e ? fixed(e->Value) : fixed(defvalue);
}

fixed CCINIClass::Get_Fixed(char const * section, char const * entry, char const * defvalue) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	return e ? fixed(e->Value) : fixed(defvalue);
}

LEPTON CCINIClass::Get_Lepton(char const * section, char const * entry, LEPTON defvalue) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	return e ? (LEPTON)atoi(e->Value) : defvalue;
}

MPHType CCINIClass::Get_MPHType(char const * section, char const * entry, MPHType defvalue) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	return e ? (MPHType)atoi(e->Value) : defvalue;
}

UnitType CCINIClass::Get_UnitType(char const * section, char const * entry, UnitType defvalue) const
{
	static char const * const names[] = {
		"UNIT_HTANK", "UNIT_MTANK", "UNIT_MTANK2", "UNIT_LTANK", "UNIT_APC",
		"UNIT_MINELAYER", "UNIT_JEEP", "UNIT_HARVESTER", "UNIT_ARTY",
		"UNIT_MRJ", "UNIT_MGG", "UNIT_MCV", "UNIT_V2_LAUNCHER", "UNIT_TRUCK",
	};
	StubINIEntry * e = Stub_INI_Find(section, entry);
	if (e == 0) return defvalue;
	for (int i = 0; i < (int)(sizeof(names) / sizeof(names[0])); i++) {
		if (strcasecmp(e->Value, names[i]) == 0) return (UnitType)i;
	}
	if (strcasecmp(e->Value, "UNIT_NONE") == 0) return UNIT_NONE;
	return defvalue;
}

CrateType CCINIClass::Get_CrateType(char const * section, char const * entry, CrateType defvalue) const
{
	static char const * const names[] = {
		"CRATE_MONEY", "CRATE_UNIT", "CRATE_PARA_BOMB", "CRATE_HEAL_BASE",
		"CRATE_CLOAK", "CRATE_EXPLOSION", "CRATE_NAPALM", "CRATE_SQUAD",
		"CRATE_DARKNESS", "CRATE_REVEAL", "CRATE_SONAR", "CRATE_ARMOR",
		"CRATE_SPEED", "CRATE_FIREPOWER", "CRATE_ICBM", "CRATE_TIMEQUAKE",
		"CRATE_INVULN", "CRATE_VORTEX",
	};
	StubINIEntry * e = Stub_INI_Find(section, entry);
	if (e == 0) return defvalue;
	for (int i = 0; i < (int)(sizeof(names) / sizeof(names[0])); i++) {
		if (strcasecmp(e->Value, names[i]) == 0) return (CrateType)i;
	}
	return defvalue;
}

int CCINIClass::Get_String(char const * section, char const * entry,
                           char const * defvalue, char * buffer, int size) const
{
	StubINIEntry * e = Stub_INI_Find(section, entry);
	char const * value = e ? e->Value : (defvalue ? defvalue : "");
	if (buffer != 0 && size > 0) {
		snprintf(buffer, size, "%s", value);
	}
	return e != 0;
}

// ---------------------------------------------------------------------------
// The type heaps and their type classes.
// ---------------------------------------------------------------------------

#define DEFINE_TYPE_CLASS(name)                                      \
	name::name(char const * n) { (void)n; StubRecord.name##News++; } \
	void name::Read_INI(CCINIClass & ini) { (void)ini; StubRecord.name##ReadINI++; }

DEFINE_TYPE_CLASS(WarheadTypeClass)
DEFINE_TYPE_CLASS(WeaponTypeClass)
DEFINE_TYPE_CLASS(BulletTypeClass)
DEFINE_TYPE_CLASS(UnitTypeClass)
DEFINE_TYPE_CLASS(InfantryTypeClass)
DEFINE_TYPE_CLASS(VesselTypeClass)
DEFINE_TYPE_CLASS(AircraftTypeClass)
DEFINE_TYPE_CLASS(BuildingTypeClass)

#undef DEFINE_TYPE_CLASS

#define DEFINE_TYPE_HEAP(heap, type)                                 \
	int heap##_Heap::Count(void) const { return StubRecord.type##News; } \
	type * heap##_Heap::Ptr(int index) const {                       \
		(void)index;                                                 \
		static type dummy;                                           \
		return &dummy;                                               \
	}                                                                \
	void heap##_Heap::Set_Heap(int count) { (void)count; }           \
	heap##_Heap heap;

DEFINE_TYPE_HEAP(Warheads, WarheadTypeClass)
DEFINE_TYPE_HEAP(Weapons, WeaponTypeClass)
DEFINE_TYPE_HEAP(BulletTypes, BulletTypeClass)
DEFINE_TYPE_HEAP(UnitTypes, UnitTypeClass)
DEFINE_TYPE_HEAP(InfantryTypes, InfantryTypeClass)
DEFINE_TYPE_HEAP(VesselTypes, VesselTypeClass)
DEFINE_TYPE_HEAP(AircraftTypes, AircraftTypeClass)
DEFINE_TYPE_HEAP(BuildingTypes, BuildingTypeClass)

#undef DEFINE_TYPE_HEAP

HouseTypeClass & HouseTypeClass::As_Reference(HousesType house)
{
	(void)house;
	static HouseTypeClass dummy;
	return dummy;
}

void HouseTypeClass::Read_INI(CCINIClass & ini)
{
	(void)ini;
	StubRecord.HouseReadINI++;
}

void MissionControlClass::Read_INI(CCINIClass & ini)
{
	(void)ini;
	StubRecord.MissionReadINI++;
}

// ---------------------------------------------------------------------------
// Theme, vortex, special.
// ---------------------------------------------------------------------------

char const * ThemeClass::Base_Name(ThemeType theme) const
{
	static char const * const names[THEME_COUNT] = {
		"BIGF", "CRUS", "FAC1", "FAC2", "HELL", "RUN1", "SMSH", "TREN",
		"WORK", "AWAIT", "DENSE_R", "FOGGER1A", "MUD1A", "RADIO2",
		"ROLLOUT", "SNAKE", "TERMINAT", "TWIN", "VECTOR1A", "MAP", "SCORE",
		"INTRO", "CREDITS", "2ND_HAND", "ARAZOID", "BACKSTAB", "CHAOS2",
		"SHUT_IT", "TWINMIX1", "UNDER3", "VR2",
	};
	int index = (int)theme;
	if (index < 0 || index >= THEME_COUNT) return "";
	return names[index];
}

void ThemeClass::Set_Theme_Data(ThemeType theme, int scenario, int owners)
{
	int index = (int)theme;
	if (index < 0 || index >= THEME_COUNT) return;
	StubRecord.ThemeSets++;
	StubRecord.ThemeScenario[index] = scenario;
	StubRecord.ThemeOwners[index] = owners;
}

void ChronalVortexClass::Set_Range(int range)
{
	StubRecord.VortexRange = range;
}

void ChronalVortexClass::Set_Speed(MPHType speed)
{
	StubRecord.VortexSpeed = (int)speed;
}

void ChronalVortexClass::Set_Damage(int damage)
{
	StubRecord.VortexDamage = damage;
}

// ---------------------------------------------------------------------------
// The globals.
// ---------------------------------------------------------------------------

GroundType Ground[LAND_COUNT];
MissionControlClass MissionControl[MISSION_COUNT];
ThemeClass Theme;
ChronalVortexClass ChronalVortex;
SpecialClass Special;
RulesClass Rule;

int CrateData[CRATE_COUNT];
char const * const CrateNames[CRATE_COUNT] = {
	"Money", "Unit", "ParaBomb", "HealBase", "Cloak", "Explosion",
	"Napalm", "Squad", "Darkness", "Reveal", "Sonar", "Armor", "Speed",
	"Firepower", "ICBM", "TimeQuake", "Invuln", "Vortex",
};
int CrateShares[CRATE_COUNT];
AnimType CrateAnims[CRATE_COUNT];

// ---------------------------------------------------------------------------
// The free helpers.
// ---------------------------------------------------------------------------

AnimType Anim_From_Name(char const * name)
{
	StubRecord.AnimFromNameCalls++;
	if (name == 0) return ANIM_NONE;
	if (strcasecmp(name, "FBALL1") == 0) return ANIM_FBALL1;
	if (strcasecmp(name, "FBALL_FADE") == 0) return ANIM_FBALL_FADE;
	if (strcasecmp(name, "FRAG1") == 0) return ANIM_FRAG1;
	if (strcasecmp(name, "VEH_HIT1") == 0) return ANIM_VEH_HIT1;
	if (strcasecmp(name, "VEH_HIT2") == 0) return ANIM_VEH_HIT2;
	if (strcasecmp(name, "VEH_HIT3") == 0) return ANIM_VEH_HIT3;
	if (strcasecmp(name, "ART_EXP1") == 0) return ANIM_ART_EXP1;
	return ANIM_NONE;
}

int Owner_From_Name(char const * text)
{
	StubRecord.OwnerFromNameCalls++;
	if (text == 0) return 0;
	if (strcasecmp(text, "Allies") == 0) return HOUSEF_ALLIES;
	if (strcasecmp(text, "Soviet") == 0) return HOUSEF_SOVIET;
	if (strcasecmp(text, "Others") == 0) return HOUSEF_OTHERS;
	return 0;
}

void strtrim(char * buffer)
{
	StubRecord.StrTrimCalls++;
	if (buffer == 0) return;
	char * start = buffer;
	while (*start != 0 && (*start == ' ' || *start == '\t')) start++;
	char * end = start + strlen(start);
	while (end > start && (end[-1] == ' ' || end[-1] == '\t')) end--;
	memmove(buffer, start, (size_t)(end - start));
	buffer[end - start] = 0;
}
