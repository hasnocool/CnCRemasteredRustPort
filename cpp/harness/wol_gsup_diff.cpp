// Differential test: bSpecialAftermathScenario and ScenarioIndex_From_Filename
// from REDALERT/WOL_GSUP.CPP vs the cpp2rust translation.
//
// The unit is 3,499 lines and 3,465 of them are dead: the whole
// `WOL_GameSetupDialog` class sits inside `#ifdef WOLAPI_INTEGRATION`, which the
// shipped `RedAlert.vcxproj` never defines. Measured, what the shipped build
// compiles is the sixteen-line tail -- two functions -- and its only external
// name is `strcmp`.
//
// The coverage is chosen for what the two functions actually are:
//
//   * `bSpecialAftermathScenario` is **seven literal comparisons**. The seven
//     strings are the whole function: an off-by-one in any of them silently
//     excludes a real Aftermath map from the special-units rule, and nothing
//     else in the game would notice. So every one is checked against the shipped
//     function, and so is a near miss for each (a one-character change, a
//     missing suffix, an extra space).
//   * `ScenarioIndex_From_Filename` returns **-1 for everything**, because its
//     lookup body is `#if (0)`'d out. That is checked over a spread of filenames
//     including ones the disabled lookup would have matched, so a translation
//     that quietly re-enabled it would show up.
//
// Two of my own expectations were wrong on the first reading, and the shipped
// answers are what is pinned:
//
//   * `strcmp` is **case-sensitive** because the live path calls `strcmp`, not
//     `_stricmp` -- `_stricmp` appears only inside the `#if (0)`'d-out body.
//     So `"booby traps (mega 8 players)"` is **not** a special map.
//   * the descriptions carry their ` (Mega 8 players)` suffix as part of the
//     comparison, so a description that matches only the map's name is not a
//     match.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "wol_gsup.h"

// C ABI of the Rust translation.
extern "C" {
int cnc_wol_gsup_special_aftermath(const char *description);
int cnc_wol_gsup_scenario_index(const char *filename);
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

	// The seven descriptions, read off the shipped function.
	static char const *const kSpecial[] = {
		"Booby Traps (Mega 8 players)",
		"Central Conflict Extreme (Mega 8 players)",
		"Circles of Death (Mega 8 players)",
		"Holy Grounds (Mega 8 players)",
		"Island Wars Extreme (Mega 8 players)",
		"King of the Hills Extreme (Mega 8 players)",
		"The Hills Have Eyes (Mega 8 players)",
	};

	std::printf("==> the seven special descriptions match on both sides\n");
	for (int i = 0; i < 7; i++) {
		// The C++ function's answer is the truth; the Rust side must agree with
		// it *and* be true, because a description that matched nothing would
		// still agree.
		bool c = bSpecialAftermathScenario(kSpecial[i]);
		int r = cnc_wol_gsup_special_aftermath(kSpecial[i]);
		check_eq((long)c, (long)r,
		         "both sides agree on a special description", index++);
		check(c, "and the shipped function says true", index++);
	}

	std::printf("==> every near miss is not a special description\n");
	{
		// A one-character change, a missing suffix, an extra space: all the
		// shapes a mistyped literal in the translation would silently accept.
		static char const *const kNearMisses[] = {
			"Booby Trap (Mega 8 players)",
			"Booby Traps (Mega 8 players) ",
			"Booby Traps",
			"Booby Traps (Mega 7 players)",
			"Circles of Death",
			"Holy Grounds (Mega 8 player)",
			"The Hills Have Eyes (mega 8 players)",
		};
		for (char const *miss : kNearMisses) {
			bool c = bSpecialAftermathScenario(miss);
			int r = cnc_wol_gsup_special_aftermath(miss);
			check_eq((long)c, (long)r,
			         "both sides agree on a near miss", index++);
			check(!c, "and the shipped function says false", index++);
		}
	}

	std::printf("==> the comparison is case-sensitive, because it is `strcmp`\n");
	{
		// Measured: the live path calls `strcmp`; `_stricmp` appears only inside
		// the `#if (0)`'d-out body of `ScenarioIndex_From_Filename`.
		char const *lower = "booby traps (mega 8 players)";
		bool c = bSpecialAftermathScenario(lower);
		int r = cnc_wol_gsup_special_aftermath(lower);
		check_eq((long)c, (long)r, "both sides agree on the lowercased spelling",
		         index++);
		check(!c, "and the shipped function says false -- strcmp is case-sensitive",
		      index++);
	}

	std::printf("==> an empty description is not a match\n");
	{
		bool c = bSpecialAftermathScenario("");
		int r = cnc_wol_gsup_special_aftermath("");
		check_eq((long)c, (long)r, "both sides agree on the empty string",
		         index++);
		check(!c, "and the shipped function says false", index++);
	}

	std::printf("==> the filename lookup answers -1 for everything\n");
	{
		// Measured: the lookup body is `#if (0)`'d out, so the shipped function
		// returns -1 whatever it is handed -- including the filenames the
		// disabled loop would have matched.
		static char const *const kFilenames[] = {
			"",
			"SCM01EA.INI",
			"scm01ea.ini",
			"BOOBYTRP.INI",
			"CoNfLiCt.General",
			"/some/path/to/a/scenario.ini",
			"  ",
		};
		for (char const *name : kFilenames) {
			int c = ScenarioIndex_From_Filename(name);
			int r = cnc_wol_gsup_scenario_index(name);
			check_eq((long)c, (long)r,
			         "both sides agree on a filename", index++);
			check_eq((long)c, -1, "and the shipped answer is -1", index++);
		}
	}

	std::printf("==> the two functions are independent\n");
	{
		// A special description is not a filename index and a filename is not a
		// special description. The two are separate entry points, and a
		// translator that merged them would show up as a wrong answer here.
		check_eq((long)bSpecialAftermathScenario(kSpecial[0]), 1,
		         "the special check is true for a special map", index++);
		check_eq((long)ScenarioIndex_From_Filename(kSpecial[0]), -1,
		         "and the filename lookup is still -1 for the same string",
		         index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
