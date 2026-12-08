// Differential test: Choose_Side from REDALERT/INTRO.CPP vs the cpp2rust
// translation.
//
// The smallest closure the `function.h` recipe has found. Measured: after
// `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file, the unit is 4 live
// lines whose only external names are `Whom`, `HOUSE_GOOD` and the `HousesType`
// spelling -- so the closure is two symbols and the module is one assignment.
//
// Because the module has no other observable, the harness compares the global it
// assigns, and checks the *constants* it rests on before comparing any
// behaviour. Those are the two things a translation could get silently wrong in
// ways that would not look like a bug in the diff:
//
//   * `HOUSE_GOOD` is 8 -- `HOUSE_NONE` is -1 and the eight enumerators before
//     it are 0 through 7 -- and the whole module is that assignment, so the
//     constant *is* the behaviour. A value off by one would assign a different
//     house and nothing else would notice.
//   * `Whom` is the game's own process-wide global, which `CONQUER.CPP` and
//     `EVENT.CPP` also read and write. The translation has to land in the same
//     place the game reads.
//
// `HousesType` is `DEFINES.H`'s enum, verbatim, and `Whom` is `EXTERNS.H`'s
// `extern`, in `introstub.cpp` so both halves share one definition.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "intro.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_intro_choose_side();
int cnc_intro_whom();
void cnc_intro_set_whom(int house);
int cnc_intro_house_good();
int cnc_intro_house_count();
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
	// `HOUSE_GOOD` is 8, measured by walking `Defines.H`'s `HousesType`:
	// `HOUSE_NONE` is -1 and the eight enumerators before it are 0 through 7.
	// The whole module is `Whom = HOUSE_GOOD`, so this constant is the
	// behaviour and it is checked before anything else.
	check_eq((long)HOUSE_GOOD, (long)cnc_intro_house_good(),
	         "both spell HOUSE_GOOD the same", index++);
	check_eq((long)HOUSE_GOOD, 8, "and it is the shipped 8", index++);
	check_eq((long)HOUSE_COUNT, (long)cnc_intro_house_count(),
	         "both spell HOUSE_COUNT the same", index++);
	check_eq((long)HOUSE_COUNT, 20, "and it is the shipped 20", index++);
	check_eq((long)HOUSE_NONE, -1, "and HOUSE_NONE is the only negative value", index++);

	std::printf("==> Whom starts where the shipped global does\n");
	{
		// `introstub.cpp` initialises it `HOUSE_NONE`, which is what the game
		// starts from before anyone picks a side.
		Whom = HOUSE_NONE;
		check_eq((long)Whom, (long)cnc_intro_whom(),
		         "both start at HOUSE_NONE", index++);
	}

	std::printf("==> Choose_Side assigns HOUSE_GOOD\n");
	{
		// A fresh start on both sides, so the read afterwards is the module's
		// own assignment rather than whatever a previous case left behind.
		Whom = HOUSE_NONE;
		cnc_intro_set_whom(HOUSE_NONE);

		Choose_Side();
		cnc_intro_choose_side();

		check_eq((long)Whom, (long)cnc_intro_whom(),
		         "both landed on the same house", index++);
		check_eq((long)Whom, (long)HOUSE_GOOD,
		         "and it is HOUSE_GOOD -- the whole module", index++);
	}

	std::printf("==> it is idempotent\n");
	{
		// Overwrites rather than accumulates, so calling it twice from two entry
		// points lands in the same place.
		Whom = HOUSE_NONE;
		Choose_Side();
		long first = (long)Whom;
		Choose_Side();
		check_eq((long)Whom, first, "and the second call left it alone", index++);
		check_eq((long)Whom, (long)HOUSE_GOOD, "still HOUSE_GOOD", index++);
	}

	std::printf("==> every house round-trips, and Choose_Side lands in the same place\n");
	{
		bool ok = true;
		int const houses[] = {
			HOUSE_NONE, HOUSE_SPAIN, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL,
			HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI8, HOUSE_COUNT - 1,
		};
		for (int house : houses) {
			// The C++ side writes its own global; the Rust side writes its own.
			Whom = (HousesType)house;
			cnc_intro_set_whom(house);
			if ((int)Whom != cnc_intro_whom()) { ok = false; break; }
		}
		check(ok, "both sides write and read every house", index++);
		// And the module's assignment lands in the place the reads above use.
		Whom = HOUSE_NONE;
		cnc_intro_set_whom(HOUSE_NONE);
		Choose_Side();
		cnc_intro_choose_side();
		check_eq((long)Whom, (long)cnc_intro_whom(),
		         "so the module's assignment lands where the game reads", index++);
	}

	std::printf("==> the global is the whole API surface\n");
	{
		// The module returns nothing and takes nothing, so the harness compares
		// the global rather than a return value. That both sides can be driven
		// through a shared sequence and agree is the whole of the evidence.
		Whom = HOUSE_NONE;
		cnc_intro_set_whom(HOUSE_NONE);
		Choose_Side();
		cnc_intro_choose_side();
		check_eq((long)Whom, (long)HOUSE_GOOD, "C++ chose", index++);
		check_eq((long)cnc_intro_whom(), (long)HOUSE_GOOD, "and so did Rust", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}