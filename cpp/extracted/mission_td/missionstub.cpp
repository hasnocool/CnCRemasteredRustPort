// The state and linkage the `mission_td` closure keeps out of the translation.
//
// `MISSION.CPP` reaches one global through `function.h`: the frame clock the
// countdown timer reads. It is declared in `missionstub.h` and defined here,
// so the shipped `mission.cpp` translation unit and the differential harness
// share one instance in the C++ build. The Rust side carries the equivalent
// state in `rust/cnc_mission_td/src/lib.rs`, which is what the harness
// compares against.
//
// `stricmp` is the MSVC CRT `char` case-insensitive compare
// `Mission_From_Name` calls; the Rust side routes the same contract to
// `cnc_support::libcshim::cnc_strcasecmp`.
//
// `TIBERIANDAWN/MISSION.H` declares `Code_Pointers`/`Decode_Pointers` virtual
// but nothing in the Tiberian Dawn tree defines them; the empty bodies exist
// only so the class's vtable links, and the unit never calls them.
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

void MissionClass::Code_Pointers(void)
{
}

void MissionClass::Decode_Pointers(void)
{
}
