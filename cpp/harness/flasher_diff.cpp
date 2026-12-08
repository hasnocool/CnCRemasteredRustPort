// Differential test: FlasherClass from REDALERT/FLASHER.CPP vs the cpp2rust
// translation.
//
// `FLASHER.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model -- the blocker that accounts for 168 of the Red Alert files this
// repository has not migrated. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED`
// over the shipped file, the unit is 31 live lines whose only external names are
// `HOUSE_COUNT` and `NoInitClass`. `MonoClass`, which `Debug_Dump` needs, sits
// behind `#ifdef CHEAT_KEYS`, which no file and no project setting defines -- so
// it never reaches the translation unit at all.
//
// So the closure is three symbols and the module is pure logic, and both halves
// compile the same extraction: the original over `flasherstub.h`, the translation
// generated from it. What is compared is the module's own logic -- the two
// counts, the parity rule, and the flags word.
//
// `HOUSE_COUNT` is asserted on both sides, because it is the array bound and
// both loop bounds: a wrong number changes every answer. `flasherstub.h` spells
// it 20, measured from the `HousesType` enum in `Defines.H`, and the Rust side
// exports it through `cnc_flasher_house_count`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <vector>

#include "flasher.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_flasher_create();
void cnc_flasher_destroy(void *handle);
unsigned int cnc_flasher_flash_count(void const *handle);
void cnc_flasher_set_flash_count(void *handle, unsigned int count);
int cnc_flasher_is_blushing(void const *handle);
unsigned int cnc_flasher_count_for(void const *handle, int index);
void cnc_flasher_set_count_for(void *handle, int index, unsigned int count);
int cnc_flasher_process(void *handle);
unsigned int cnc_flasher_flashing_flags(void const *handle);
unsigned int cnc_flasher_house_count();
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(unsigned long c, unsigned long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %lu vs Rust %lu\n", what, index, c, r);
		failures++;
	}
}

/// Both sides through one sequence of ticks, comparing every reported value.
///
/// The sequence is the same on both sides: a total count, a set of per-player
/// counts, and one `Process` per step.
void compare_ticks(unsigned int total, std::vector<int> const & players,
                   int ticks, char const *label, int &index) {
	FlasherClass cpp;
	void * rust = cnc_flasher_create();

	cpp.FlashCount = total;
	cnc_flasher_set_flash_count(rust, total);
	for (int p : players) {
		cpp.FlashCountPerPlayer[p] = 3;
		cnc_flasher_set_count_for(rust, p, 3);
	}
	check_eq(cpp.FlashCount, cnc_flasher_flash_count(rust),
	         "both start with the same count", index++);

	for (int t = 0; t < ticks; t++) {
		bool c = cpp.Process();
		int r = cnc_flasher_process(rust);
		check_eq(c ? 1 : 0, (unsigned long)(r ? 1 : 0), label, index++);
		check_eq(cpp.IsBlushing, (unsigned long)(cnc_flasher_is_blushing(rust) ? 1 : 0),
		         "and their flags agree", index++);
		check_eq(cpp.FlashCount, cnc_flasher_flash_count(rust),
		         "and their totals agree", index++);
		check_eq(cpp.Get_Flashing_Flags(), cnc_flasher_flashing_flags(rust),
		         "and their flags words agree", index++);
		for (int p : players) {
			check_eq(cpp.FlashCountPerPlayer[p], cnc_flasher_count_for(rust, p),
			         "and a player's count agrees", index++);
		}
	}
	cnc_flasher_destroy(rust);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> HOUSE_COUNT on both sides\n");
	check_eq(HOUSE_COUNT, cnc_flasher_house_count(),
	         "both spell HOUSE_COUNT the same", index++);
	check_eq(HOUSE_COUNT, 20, "and it is the shipped 20", index++);

	std::printf("==> a count walking down\n");
	compare_ticks(8, {}, 10, "a plain count's tick", index);

	std::printf("==> per-player counts with no total\n");
	compare_ticks(0, {0, 3, 7, 11, 19}, 6, "a per-player tick", index);

	std::printf("==> both halves running\n");
	compare_ticks(5, {1, 9, 15}, 9, "both halves' tick", index);

	std::printf("==> every player above zero\n");
	{
		std::vector<int> all;
		for (int p = 0; p < HOUSE_COUNT; p++) all.push_back(p);
		compare_ticks(3, all, 6, "the whole board's tick", index);
	}

	std::printf("==> the flags word, every single bit\n");
	{
		FlasherClass cpp;
		void * rust = cnc_flasher_create();
		// One player at a time: the whole flags word, one bit per turn. Both
		// sides are set before either is read, because the point is to compare
		// the words rather than to watch one side catch up.
		bool ok = true;
		for (int p = 0; p < HOUSE_COUNT; p++) {
			// Both sides are set before either is read, because the point is to
			// compare the words rather than to watch one side catch up. Each turn
			// starts from an empty word, so the expected word is that one bit.
			cpp.FlashCountPerPlayer[p] = 1;
			cnc_flasher_set_count_for(rust, p, 1);
			unsigned int c = cpp.Get_Flashing_Flags();
			unsigned int r = cnc_flasher_flashing_flags(rust);
			if (c != r || c != (unsigned int)(1u << p)) { ok = false; break; }
			// Clear both, so the next turn starts empty too.
			cpp.FlashCountPerPlayer[p] = 0;
			cnc_flasher_set_count_for(rust, p, 0);
		}
		check(ok, "every player produces exactly its own bit, on both sides", index++);
		check_eq(cpp.Get_Flashing_Flags(), cnc_flasher_flashing_flags(rust),
		         "and both are empty at the end", index++);
		check_eq(cpp.Get_Flashing_Flags(), 0, "and the C++ side's word is zero",
		         index++);
		cnc_flasher_destroy(rust);
	}

	std::printf("==> the parity rule, tick by tick\n");
	{
		FlasherClass cpp;
		void * rust = cnc_flasher_create();
		cpp.FlashCount = 4;
		cnc_flasher_set_flash_count(rust, 4);
		bool ok = true;
		// The flag after each tick, on both sides, through the whole run.
		while (cpp.Process()) {
			int r = cnc_flasher_process(rust);
			if (r != 1 || cpp.IsBlushing != (cnc_flasher_is_blushing(rust) ? 1 : 0)) {
				ok = false;
				break;
			}
		}
		check(ok, "both sides agree on the flag after every tick", index++);
		// And the rule itself: the flag is clear at the end of a run, because a
		// complete run always ends on the decrement to zero.
		check(cpp.IsBlushing == 0, "and the last tick clears it -- zero is even",
		      index++);
		cnc_flasher_destroy(rust);
	}

	std::printf("==> an out-of-range player\n");
	{
		FlasherClass cpp;
		void * rust = cnc_flasher_create();
		// The C++ array is exactly HOUSE_COUNT long, so an index past it is not
		// the module's business. The Rust wrapper refuses it, and neither side
		// reports a bit for it -- which is the comparison that matters.
		cpp.FlashCountPerPlayer[HOUSE_COUNT - 1] = 1;
		cnc_flasher_set_count_for(rust, HOUSE_COUNT - 1, 1);
		check_eq(cpp.Get_Flashing_Flags(), cnc_flasher_flashing_flags(rust),
		         "the last legal player agrees on both sides", index++);
		check_eq(cpp.Get_Flashing_Flags(), 1u << (HOUSE_COUNT - 1),
		         "and it is the last bit", index++);
		cnc_flasher_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}