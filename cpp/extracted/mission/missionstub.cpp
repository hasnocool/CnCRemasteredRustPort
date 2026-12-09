// The state the `mission` closure keeps out of the translation -- the Red
// Alert copy.
//
// `MISSION.CPP` reaches two globals through `function.h`: the `Missions` name
// table (`EXTERNS.H:367`, defined by `CONST.CPP:80-103`) and the
// `MissionControl` table (`GLOBALS.CPP:222`). Both are defined here so the
// shipped `mission.cpp` translation unit and the differential harness share
// one instance in the C++ build; the Rust side carries the equivalent state in
// `rust/cnc_mission/src/lib.rs`.
//
// `CCINIClass` is the fixture table the three reached readers consult. The
// reader semantics are the shipped ones: `Is_Present` is the section/entry
// test, `Get_Bool` the `Y/T/1` / `N/F/0` switch, and `Get_Fixed` the ASCII
// `fixed` parse. The harness fills the table through the two C entry points
// below; the Rust side exposes the same two.
#include "mission.h"

cnc_long Frame = 0;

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

char const * Missions[MISSION_COUNT] = {
	"Sleep",
	"Attack",
	"Move",
	"QMove",
	"Retreat",
	"Guard",
	"Sticky",
	"Enter",
	"Capture",
	"Harvest",
	"Area Guard",
	"Return",
	"Stop",
	"Ambush",
	"Hunt",
	"Unload",
	"Sabotage",
	"Construction",
	"Selling",
	"Repair",
	"Rescue",
	"Missile",
	"Harmless"
};

MissionControlClass MissionControl[MISSION_COUNT];

namespace {

struct INIEntry {
	char Section[32];
	char Entry[32];
	char Value[128];
};

INIEntry IniEntries[32];
int IniCount = 0;

INIEntry const * Find(char const * section, char const * entry)
{
	if (section == NULL || entry == NULL) return(NULL);
	for (int i = 0; i < IniCount; i++) {
		if (strcmp(IniEntries[i].Section, section) == 0 &&
		    strcmp(IniEntries[i].Entry, entry) == 0) {
			return(&IniEntries[i]);
		}
	}
	return(NULL);
}

} // namespace

bool CCINIClass::Is_Present(char const * section, char const * entry) const
{
	if (section == NULL) return(false);
	for (int i = 0; i < IniCount; i++) {
		if (strcmp(IniEntries[i].Section, section) == 0) {
			if (entry == NULL) return(true);
			if (strcmp(IniEntries[i].Entry, entry) == 0) return(true);
		}
	}
	return(false);
}

bool CCINIClass::Get_Bool(char const * section, char const * entry,
                          bool defvalue) const
{
	INIEntry const * found = Find(section, entry);
	if (found != NULL) {
		switch (toupper((unsigned char)found->Value[0])) {
			case 'Y':
			case 'T':
			case '1':
				return(true);

			case 'N':
			case 'F':
			case '0':
				return(false);
		}
	}
	return(defvalue);
}

fixed CCINIClass::Get_Fixed(char const * section, char const * entry,
                            fixed defvalue) const
{
	INIEntry const * found = Find(section, entry);
	if (found != NULL) {
		return(fixed(found->Value));
	}
	return(defvalue);
}

extern "C" void CNC_Mission_Ini_Reset(void)
{
	IniCount = 0;
}

extern "C" void CNC_Mission_Ini_Set(char const * section, char const * entry,
                                    char const * value)
{
	if (section == NULL || entry == NULL || value == NULL) return;
	if (IniCount >= 32) return;
	INIEntry * slot = &IniEntries[IniCount++];
	strncpy(slot->Section, section, sizeof(slot->Section) - 1);
	strncpy(slot->Entry, entry, sizeof(slot->Entry) - 1);
	strncpy(slot->Value, value, sizeof(slot->Value) - 1);
	slot->Section[sizeof(slot->Section) - 1] = 0;
	slot->Entry[sizeof(slot->Entry) - 1] = 0;
	slot->Value[sizeof(slot->Value) - 1] = 0;
}
