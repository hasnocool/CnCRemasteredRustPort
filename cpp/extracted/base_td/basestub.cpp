// The state and linkage the `base_td` closure keeps out of the translation.
//
// `BASE.CPP` reaches three globals through the umbrella: the map the lookup
// indexes, and the two type tables `From_Name`/`As_Reference` walk. They are
// declared in `basestub.h` and defined here, so the shipped `base.cpp`
// translation unit and the differential harness share one instance in the C++
// build. The Rust side carries the equivalent state in
// `rust/cnc_base_td/src/generated.rs`, which is what the harness compares
// against.
//
// The two tables carry the shipped short names read off `BDATA.CPP` and
// `HDATA.CPP`. The shipped tables are built from the rules at run time; the
// fixture only needs the names, and the harness can overwrite any slot.
//
// `stricmp` is the MSVC CRT `char` case-insensitive compare both `From_Name`
// bodies call; the Rust side routes the same contract to
// `cnc_support::libcshim::cnc_strcasecmp`.
//
// The four `WW*PrivateProfile*` calls are not defined here: `PROFILE.CPP`
// supplies them, and the harness links `cpp/extracted/profile_td/profile.cpp`
// so both sides run the shipped INI parser.
#include "base.h"

MapClass Map;

BuildingTypeClass BuildingTypes[STRUCT_COUNT];
HouseTypeClass HouseTypes[HOUSE_COUNT];

int stricmp(char const *a, char const *b)
{
	unsigned char const * left = (unsigned char const *)a;
	unsigned char const * right = (unsigned char const *)b;

	while (*left != 0 && *right != 0) {
		int l = *left;
		int r = *right;
		if (l >= 'A' && l <= 'Z') l += 'a' - 'A';
		if (r >= 'A' && r <= 'Z') r += 'a' - 'A';
		if (l != r) return (l - r);
		left++;
		right++;
	}
	return ((int)*left - (int)*right);
}

namespace {

struct BaseTablesInit {
	BaseTablesInit(void);
};

BaseTablesInit TheBaseTables;

BaseTablesInit::BaseTablesInit(void)
{
	for (int i = 0; i < STRUCT_COUNT; i++) {
		BuildingTypes[i].Type = (StructType)i;
		BuildingTypes[i].IniName = 0;
	}

	/* `BDATA.CPP`'s shipped short names, by `StructType`. */
	BuildingTypes[STRUCT_WEAP].IniName = "WEAP";
	BuildingTypes[STRUCT_GTOWER].IniName = "GTWR";
	BuildingTypes[STRUCT_ATOWER].IniName = "ATWR";
	BuildingTypes[STRUCT_OBELISK].IniName = "OBLI";
	BuildingTypes[STRUCT_RADAR].IniName = "HQ";
	BuildingTypes[STRUCT_TURRET].IniName = "GUN";
	BuildingTypes[STRUCT_CONST].IniName = "FACT";
	BuildingTypes[STRUCT_REFINERY].IniName = "PROC";
	BuildingTypes[STRUCT_STORAGE].IniName = "SILO";
	BuildingTypes[STRUCT_HELIPAD].IniName = "HPAD";
	BuildingTypes[STRUCT_SAM].IniName = "SAM";
	BuildingTypes[STRUCT_AIRSTRIP].IniName = "AFLD";
	BuildingTypes[STRUCT_POWER].IniName = "NUKE";
	BuildingTypes[STRUCT_ADVANCED_POWER].IniName = "NUK2";
	BuildingTypes[STRUCT_HOSPITAL].IniName = "HOSP";
	BuildingTypes[STRUCT_BARRACKS].IniName = "PYLE";
	BuildingTypes[STRUCT_TANKER].IniName = "ARCO";
	BuildingTypes[STRUCT_REPAIR].IniName = "FIX";
	BuildingTypes[STRUCT_BIO_LAB].IniName = "BIO";
	BuildingTypes[STRUCT_HAND].IniName = "HAND";
	BuildingTypes[STRUCT_TEMPLE].IniName = "TMPL";
	BuildingTypes[STRUCT_EYE].IniName = "EYE";
	BuildingTypes[STRUCT_MISSION].IniName = "MISS";

	/* `HDATA.CPP:43-...`'s shipped house names. */
	HouseTypes[HOUSE_GOOD].IniName = "GoodGuy";
	HouseTypes[HOUSE_BAD].IniName = "BadGuy";
	HouseTypes[HOUSE_NEUTRAL].IniName = "Neutral";
	HouseTypes[HOUSE_JP].IniName = "Special";
	HouseTypes[HOUSE_MULTI1].IniName = "Multi1";
	HouseTypes[HOUSE_MULTI2].IniName = "Multi2";
	HouseTypes[HOUSE_MULTI3].IniName = "Multi3";
	HouseTypes[HOUSE_MULTI4].IniName = "Multi4";
	HouseTypes[HOUSE_MULTI5].IniName = "Multi5";
	HouseTypes[HOUSE_MULTI6].IniName = "Multi6";
}

} // namespace
