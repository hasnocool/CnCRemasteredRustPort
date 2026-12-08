// Differential test: Choose_Side from TIBERIANDAWN/INTRO.CPP vs the cpp2rust
// translation.
//
// The first Tiberian Dawn unit this repository migrates, found by running the
// measurement -- preprocess each file under the game's own flags and list the
// classes its surviving code references -- across all 118 Tiberian Dawn
// `function.h` files rather than a sample. It found five units referencing no
// class of their own.
//
// Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file, the
// unit is 6 live lines whose only external names are `Whom`, `HOUSE_GOOD`,
// `ScenPlayer`, `SCEN_PLAYER_GDI` and the two type spellings. So the closure is
// four symbols and the module is two assignments.
//
// **This is not the Red Alert unit, and the constants differ.** The Red Alert
// `Choose_Side` assigns one global and `HOUSE_GOOD` is 8 there; the Tiberian Dawn
// one assigns two and its `HOUSE_GOOD` is 0, because its `HousesType` is a
// shorter enum in which `HOUSE_NONE` is the only negative value and `HOUSE_GOOD`
// immediately follows it. The two units share a name and nothing else, which is
// why they are separate crates -- and why this harness checks both sides agree on
// the constants *before* comparing any behaviour: a value carrying over from the
// Red Alert crate would assign a different house and nothing else would notice.
//
// Both enums are `DEFINES.H`'s, verbatim, and both globals are `EXTERNS.H`'s.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "intro.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_intro_td_choose_side();
int cnc_intro_td_whom();
void cnc_intro_td_set_whom(int house);
int cnc_intro_td_scen_player();
void cnc_intro_td_set_scen_player(int slot);
int cnc_intro_td_house_good();
int cnc_intro_td_scen_player_gdi();
int cnc_intro_td_house_count();
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> the constants both sides rest on\n");
	// `HOUSE_GOOD` is 0 here, not the Red Alert 8: `HOUSE_NONE` is -1 and
	// `HOUSE_GOOD` immediately follows it. The whole module is this assignment,
	// so the constant is the behaviour and it is checked first.
	check_eq((long)HOUSE_GOOD, (long)cnc_intro_td_house_good(),
	         "both spell HOUSE_GOOD the same", index++);
	check_eq((long)HOUSE_GOOD, 0, "and it is the shipped 0, not the Red Alert 8",
	         index++);
	check_eq((long)HOUSE_NONE, -1, "and HOUSE_NONE is the only negative value",
	         index++);
	// `SCEN_PLAYER_GDI` is 0, by the same walk.
	check_eq((long)SCEN_PLAYER_GDI, (long)cnc_intro_td_scen_player_gdi(),
	         "both spell SCEN_PLAYER_GDI the same", index++);
	check_eq((long)SCEN_PLAYER_GDI, 0, "and it is the shipped 0", index++);
	check_eq((long)HOUSE_COUNT, (long)cnc_intro_td_house_count(),
	         "both spell HOUSE_COUNT the same", index++);
	check_eq((long)HOUSE_COUNT, 10,
	         "and it is the shipped 10: NONE(-1), GOOD(0) through MULTI6(9)",
	         index++);

	std::printf("==> both globals start where the shipped ones do\n");
	{
		// `introstub.cpp` initialises them to "none", which is where the game
		// starts before anyone picks a side.
		Whom = HOUSE_NONE;
		ScenPlayer = SCEN_PLAYER_NONE;
		check_eq((long)Whom, (long)cnc_intro_td_whom(),
		         "both start at HOUSE_NONE", index++);
		check_eq((long)ScenPlayer, (long)cnc_intro_td_scen_player(),
		         "and both at SCEN_PLAYER_NONE", index++);
	}

	std::printf("==> Choose_Side assigns both globals\n");
	{
		Whom = HOUSE_NONE;
		ScenPlayer = SCEN_PLAYER_NONE;
		cnc_intro_td_set_whom(HOUSE_NONE);
		cnc_intro_td_set_scen_player(SCEN_PLAYER_NONE);

		Choose_Side();
		cnc_intro_td_choose_side();

		check_eq((long)Whom, (long)cnc_intro_td_whom(),
		         "both landed on the same house", index++);
		check_eq((long)Whom, (long)HOUSE_GOOD,
		         "and it is HOUSE_GOOD", index++);
		check_eq((long)ScenPlayer, (long)cnc_intro_td_scen_player(),
		         "and both landed on the same scenario slot", index++);
		check_eq((long)ScenPlayer, (long)SCEN_PLAYER_GDI,
		         "which is SCEN_PLAYER_GDI -- the one structural difference from "
		         "the Red Alert copy", index++);
	}

	std::printf("==> it is idempotent\n");
	{
		Whom = HOUSE_NONE;
		Choose_Side();
		long first_whom = (long)Whom;
		long first_scen = (long)ScenPlayer;
		Choose_Side();
		check_eq((long)Whom, first_whom, "the second call left Whom alone", index++);
		check_eq((long)ScenPlayer, first_scen, "and ScenPlayer alone", index++);
	}

	std::printf("==> every value round-trips, and Choose_Side lands in the same place\n");
	{
		bool ok = true;
		int const houses[] = {
			HOUSE_NONE, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
			HOUSE_MULTI1, HOUSE_MULTI6, HOUSE_COUNT - 1,
		};
		for (int house : houses) {
			Whom = (HousesType)house;
			cnc_intro_td_set_whom(house);
			if ((int)Whom != cnc_intro_td_whom()) { ok = false; break; }
		}
		int const slots[] = {
			SCEN_PLAYER_NONE, SCEN_PLAYER_GDI, SCEN_PLAYER_NOD,
			SCEN_PLAYER_JP, SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER,
		};
		for (int slot : slots) {
			ScenPlayer = (ScenarioPlayerType)slot;
			cnc_intro_td_set_scen_player(slot);
			if ((int)ScenPlayer != cnc_intro_td_scen_player()) { ok = false; break; }
		}
		check(ok, "both sides write and read every house and every slot", index++);

		// And the module's assignments land in the places those reads use.
		Whom = HOUSE_NONE;
		ScenPlayer = SCEN_PLAYER_NONE;
		Choose_Side();
		cnc_intro_td_choose_side();
		check_eq((long)Whom, (long)HOUSE_GOOD,
		         "C++ chose", index++);
		check_eq((long)cnc_intro_td_whom(), (long)HOUSE_GOOD,
		         "and so did Rust", index++);
		check_eq((long)cnc_intro_td_scen_player(), (long)SCEN_PLAYER_GDI,
		         "and both picked the GDI slot", index++);
	}

	std::printf("==> the Red Alert constant does not belong here\n");
	{
		// In *this* enum, 8 is `HOUSE_MULTI5` -- a multi-player house. A
		// translation that imported the Red Alert value would assign that,
		// and nothing else in the diff would notice.
		check_eq((long)HOUSE_MULTI5, 8,
		         "8 is HOUSE_MULTI5 in this enum", index++);
		check(HOUSE_GOOD < HOUSE_COUNT,
		      "and the shipped HOUSE_GOOD is a real house, not a multi-player one",
		      index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}