// Differential test: FacingClass from REDALERT/FACING.CPP vs the cpp2rust
// translation.
//
// `FACING.CPP` includes `function.h`, the umbrella behind 168 unmigrated Red
// Alert files -- but measured, the umbrella was supplying far less than the
// survey recorded: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file
// the unit is 40 live lines whose only external names are `DirType`, `Facing32`,
// `min`, `ABS` and `NoInitClass`. Four of those are spelled from headers that
// *are* in the tree; `ABS` is defined nowhere in the tree and reaches this unit
// only through the missing vendor `<wwlib32.h>`, so it is spelled as the macro
// its one use site has to mean and the deviation is disclosed. Both halves compile
// the same extraction, so what is compared is `FacingClass`'s own logic -- the
// turn arithmetic, the clamp, and the redraw report -- against a shared helper.
//
// The interesting coverage is where the *arithmetic* and the *32-value mapping*
// disagree, because that is where a translation of one and not the other shows up:
// the turn is a `signed char` difference over a `DirType` that wraps at 256, and
// `Rotation_Adjust` reports a *redraw* rather than a rotation, so a step that
// stays inside one 32-valued facing reports false.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <vector>

#include "facing.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_facing_create();
void *cnc_facing_create_facing(unsigned char dir);
void cnc_facing_destroy(void *handle);
unsigned char cnc_facing_as_dir(void const *handle);
int cnc_facing_is_rotating(void const *handle);
int cnc_facing_difference(void const *handle);
int cnc_facing_difference_to(void const *handle, unsigned char facing);
int cnc_facing_set_desired(void *handle, unsigned char facing);
int cnc_facing_set_current(void *handle, unsigned char facing);
int cnc_facing_rotation_adjust(void *handle, int rate);
unsigned char cnc_facing_current(void const *handle);
unsigned char cnc_facing_desired(void const *handle);
int cnc_facing_dir_to_32(unsigned char facing);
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

/// Every state the module exposes, compared on both sides.
void compare_state(FacingClass const & cpp, void const * rust, char const *what,
                   int &index) {
	check_eq((long)(DirType)cpp, (long)cnc_facing_as_dir(rust), what, index++);
	check_eq((long)cpp.Is_Rotating(), (long)(cnc_facing_is_rotating(rust) ? 1 : 0),
	         "and their Is_Rotating agree", index++);
	check_eq((long)cpp.Difference(), (long)cnc_facing_difference(rust),
	         "and their Difference agree", index++);
	check_eq((long)cpp.Current(), (long)cnc_facing_current(rust),
	         "and their Current agree", index++);
	check_eq((long)cpp.Desired(), (long)cnc_facing_desired(rust),
	         "and their Desired agree", index++);
}

/// Both sides through one sequence of operations.
///
/// Each step is 0=set_current, 1=set_desired or 2=rotation_adjust, and both
/// sides take the same steps in the same order. Where the operation is a turn,
/// the two states are compared after it, because the turn is where the interesting
/// divergence lives.
struct Op { int kind; int value; };

void compare_sequence(std::vector<Op> const & steps, int start_facing,
                      char const *label, int &index) {
	FacingClass cpp((DirType)start_facing);
	void * rust = cnc_facing_create_facing((unsigned char)start_facing);

	for (Op const & s : steps) {
		int c = 0, r = 0;
		switch (s.kind) {
			case 0:
				c = cpp.Set_Current((DirType)s.value);
				r = cnc_facing_set_current(rust, (unsigned char)s.value);
				break;
			case 1:
				c = cpp.Set_Desired((DirType)s.value);
				r = cnc_facing_set_desired(rust, (unsigned char)s.value);
				break;
			case 2:
				c = cpp.Rotation_Adjust(s.value);
				r = cnc_facing_rotation_adjust(rust, s.value);
				break;
			default: break;
		}
		check_eq(c, r, label, index++);
		compare_state(cpp, rust, "and their states agree", index);
	}
	cnc_facing_destroy(rust);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> a fresh facing\n");
	{
		FacingClass cpp;
		void * rust = cnc_facing_create();
		compare_state(cpp, rust, "both start at north", index);
		check_eq((DirType)cpp == 0, 1, "and north is zero", index++);
		cnc_facing_destroy(rust);
	}

	std::printf("==> the setters\n");
	compare_sequence({{0, 224}, {0, 224}, {1, 192}, {1, 192}}, 0,
	                  "a setter's report", index);

	std::printf("==> a turn, one step at a time\n");
	compare_sequence({{1, 160}, {2, 32}, {2, 32}, {2, 32}}, 32,
	                  "a turn step's report", index);

	std::printf("==> the snap\n");
	compare_sequence({{1, 96}, {2, 200}, {2, 32}}, 64,
	                  "the snap's report", index);

	std::printf("==> a step that stays inside one 32-value\n");
	compare_sequence({{1, 5}, {2, 3}, {2, 3}}, 0,
	                  "a small step's report", index);

	std::printf("==> the difference arithmetic\n");
	{
		// Every pair of the eight compass facings, on both sides: the wrap at 256
		// and the signed-char read are what make this interesting, and a
		// translation that kept either as a wider type would diverge here.
		int const dirs[] = {0, 32, 64, 96, 128, 160, 192, 224};
		bool ok = true;
		for (int cur : dirs) {
			for (int des : dirs) {
				FacingClass cpp((DirType)cur);
				cpp.Set_Desired((DirType)des);
				void * rust = cnc_facing_create_facing((unsigned char)cur);
				cnc_facing_set_desired(rust, (unsigned char)des);
				if (cpp.Difference() != cnc_facing_difference(rust)) { ok = false; }
				// And the same against a facing given rather than the desired one.
				for (int given : dirs) {
					if (cpp.Difference((DirType)given) !=
					    cnc_facing_difference_to(rust, (unsigned char)given)) {
						ok = false;
					}
				}
				cnc_facing_destroy(rust);
			}
		}
		check(ok, "every compass pair's Difference agrees, both forms", index++);
		// And the shipped rule, pinned directly: half a turn wraps to -128.
		FacingClass cpp((DirType)0);
		cpp.Set_Desired((DirType)128);
		check(cpp.Difference() == -128, "half a turn is a signed-char -128", index++);
	}

	std::printf("==> Dir_To_32, the shipped table\n");
	{
		bool ok = true;
		for (int f = 0; f < 256; f++) {
			if (Dir_To_32((DirType)f) != cnc_facing_dir_to_32((unsigned char)f)) {
				ok = false;
				break;
			}
		}
		check(ok, "all 256 facings map the same way", index++);
		// The table's own boundary values, which are what makes the redraw report
		// interesting: the runs of facings that share one 32-value.
		check(Dir_To_32((DirType)4) == 0 && Dir_To_32((DirType)5) == 1,
		      "and the first run ends at facing 4", index++);
		check(Dir_To_32((DirType)241) == 31 && Dir_To_32((DirType)250) == 0,
		      "and the last run wraps back to zero", index++);
	}

	std::printf("==> a long turn to exhaustion\n");
	{
		// A whole turn from north-west to east, one rate-32 step at a time, with
		// both sides' state compared at every step. The turn passes through the
		// north boundary, which is where the wrap bites.
		FacingClass cpp((DirType)224);
		void * rust = cnc_facing_create_facing(224);
		cnc_facing_set_desired(rust, 64);
		cpp.Set_Desired((DirType)64);
		bool ok = true;
		for (int step = 0; step < 16 && cpp.Is_Rotating(); step++) {
			int c = cpp.Rotation_Adjust(32);
			int r = cnc_facing_rotation_adjust(rust, 32);
			if (c != r || cpp.Current() != cnc_facing_current(rust) ||
			    cpp.Difference() != cnc_facing_difference(rust)) {
				ok = false;
				break;
			}
		}
		check(ok, "a whole turn agrees at every step", index++);
		check(!cpp.Is_Rotating(), "and it ends stopped", index++);
		check(cpp.Current() == 64, "at the desired facing", index++);
		cnc_facing_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}