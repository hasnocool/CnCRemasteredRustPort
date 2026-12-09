// Differential test: FlasherClass from TIBERIANDAWN/FLASHER.CPP vs the cpp2rust
// translation (the Tiberian Dawn twin).
//
// `FLASHER.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the
// shipped file, the unit is 31 live lines whose only external name is
// `HOUSE_COUNT`. `MonoClass`, which `Debug_Dump` needs, sits behind
// `#ifdef CHEAT_KEYS`, which nothing defines -- so it never reaches the
// translation unit. The RA twin's closure also carries `NoInitClass` because its
// header declares a `FlasherClass(NoInitClass const &)` constructor; the TD
// header does not, so the closures are not interchangeable.
//
// What is compared is the module's own logic -- the two counts, the parity rule,
// and the flags word. And the constants, which are the whole risk here:
//
//   * `HOUSE_COUNT` is **10** in Tiberian Dawn (`HousesType` runs `HOUSE_GOOD=0`
//     through `HOUSE_MULTI6=9`), not Red Alert's 20. It is the array bound and
//     both loop bounds. `flasherstub.h` spells it 10 and the Rust side exports
//     it through `cnc_flasher_td_house_count`.
//   * `FlashCount` is a **7-bit** bitfield: an assignment keeps the low seven
//     bits, so 128 becomes 0 and 127 is the largest count. The arm sweep below
//     assigns every value 0..255 on both sides and checks the truncation, which
//     is the value a first reading that treats it as a plain `unsigned` gets
//     wrong.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <vector>

#define private public
#include "../extracted/flasher_td/flasher.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_flasher_td_create();
void cnc_flasher_td_destroy(void *handle);
unsigned int cnc_flasher_td_flash_count(void const *handle);
void cnc_flasher_td_set_flash_count(void *handle, unsigned int count);
int cnc_flasher_td_is_blushing(void const *handle);
unsigned int cnc_flasher_td_count_for(void const *handle, int index);
void cnc_flasher_td_set_count_for(void *handle, int index, unsigned int count);
int cnc_flasher_td_process(void *handle);
unsigned int cnc_flasher_td_flashing_flags(void const *handle);
unsigned int cnc_flasher_td_house_count();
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

/// Both halves' view after operations.
struct Snapshot {
	/// The total count, after the 7-bit truncation.
	unsigned flash_count;
	/// Whether the object is blushing.
	int is_blushing;
	/// The one-bit-per-house flags word.
	unsigned flags;
};

Snapshot c_side(FlasherClass &f) {
	Snapshot s;
	s.flash_count = f.FlashCount;
	s.is_blushing = f.IsBlushing;
	s.flags = f.Get_Flashing_Flags();
	return s;
}

Snapshot rust_side(void *f) {
	Snapshot s;
	s.flash_count = cnc_flasher_td_flash_count(f);
	s.is_blushing = cnc_flasher_td_is_blushing(f);
	s.flags = cnc_flasher_td_flashing_flags(f);
	return s;
}

void compare_snapshots(Snapshot c, Snapshot r, char const *what, int index) {
	check_eq((unsigned long)c.flash_count, (unsigned long)r.flash_count,
	         what, index++);
	check_eq((unsigned long)c.is_blushing, (unsigned long)r.is_blushing,
	         what, index++);
	check_eq((unsigned long)c.flags, (unsigned long)r.flags, what, index++);
}

/// The same sequence of ticks on both sides, comparing every reported value.
void compare_ticks(unsigned int total, std::vector<int> const & players,
                   int ticks, char const *label, int &index) {
	FlasherClass cpp;
	void *rust = cnc_flasher_td_create();

	cpp.FlashCount = total;
	cnc_flasher_td_set_flash_count(rust, total);
	for (int p : players) {
		cpp.FlashCountPerPlayer[p] = 3;
		cnc_flasher_td_set_count_for(rust, p, 3);
	}
	check_eq(cpp.FlashCount, cnc_flasher_td_flash_count(rust),
	         "both start with the same count", index++);

	for (int t = 0; t < ticks; t++) {
		bool c = cpp.Process();
		int r = cnc_flasher_td_process(rust);
		check_eq(c ? 1 : 0, (unsigned long)(r ? 1 : 0), label, index++);
		compare_snapshots(c_side(cpp), rust_side(rust),
		                  "and their state agrees", index);
		for (int p : players) {
			check_eq(cpp.FlashCountPerPlayer[p],
			         cnc_flasher_td_count_for(rust, p),
			         "and a player's count agrees", index++);
		}
	}
	cnc_flasher_td_destroy(rust);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> HOUSE_COUNT on both sides, and which value it is\n");
	check_eq(HOUSE_COUNT, cnc_flasher_td_house_count(),
	         "both spell HOUSE_COUNT the same", index++);
	check_eq(HOUSE_COUNT, 10, "and it is the shipped Tiberian Dawn 10", index++);
	check(HOUSE_COUNT != 20, "not Red Alert's carried-over 20", index++);

	std::printf("==> a count walking down\n");
	compare_ticks(8, {}, 10, "a plain count's tick", index);

	std::printf("==> per-player counts with no total\n");
	compare_ticks(0, {0, 3, 7, 9}, 6, "a per-player tick", index);

	std::printf("==> both halves running\n");
	compare_ticks(5, {1, 4, 9}, 9, "both halves' tick", index);

	std::printf("==> every house above zero\n");
	{
		std::vector<int> all;
		for (int p = 0; p < HOUSE_COUNT; p++) all.push_back(p);
		compare_ticks(3, all, 6, "the whole board's tick", index);
	}

	std::printf("==> the flags word: one bit per house, every house\n");
	{
		FlasherClass cpp;
		void *rust = cnc_flasher_td_create();
		bool ok = true;
		for (int p = 0; p < HOUSE_COUNT; p++) {
			cpp.FlashCountPerPlayer[p] = 1;
			cnc_flasher_td_set_count_for(rust, p, 1);
			unsigned int c = cpp.Get_Flashing_Flags();
			unsigned int r = cnc_flasher_td_flashing_flags(rust);
			check_eq(c, r, "both sides agree on the flags word", index++);
			check_eq(c, (unsigned long)(1u << p),
			         "and the house produces exactly its own bit", index++);
			if (c != r || c != (unsigned int)(1u << p)) ok = false;
			cpp.FlashCountPerPlayer[p] = 0;
			cnc_flasher_td_set_count_for(rust, p, 0);
		}
		check(ok, "every one of the ten houses was swept", index++);
		check_eq(cpp.Get_Flashing_Flags(), 0, "and the C++ word is empty at the end",
		         index++);
		check_eq(cnc_flasher_td_flashing_flags(rust), 0,
		         "and so is the Rust word", index++);
		cnc_flasher_td_destroy(rust);
	}

	std::printf("==> all ten bits at once\n");
	{
		FlasherClass cpp;
		void *rust = cnc_flasher_td_create();
		for (int p = 0; p < HOUSE_COUNT; p++) {
			cpp.FlashCountPerPlayer[p] = 1;
			cnc_flasher_td_set_count_for(rust, p, 1);
		}
		check_eq(cpp.Get_Flashing_Flags(), cnc_flasher_td_flashing_flags(rust),
		         "the full word agrees on both sides", index++);
		check_eq(cpp.Get_Flashing_Flags(), 0x3FF,
		         "and it is ten bits, 0x3ff (not 0xfffff)", index++);
		check_eq(cnc_flasher_td_flashing_flags(rust), 0x3FF,
		         "and the Rust word is the same ten bits", index++);
		cnc_flasher_td_destroy(rust);
	}

	std::printf("==> the parity rule, tick by tick\n");
	{
		FlasherClass cpp;
		void *rust = cnc_flasher_td_create();
		cpp.FlashCount = 4;
		cnc_flasher_td_set_flash_count(rust, 4);
		bool ok = true;
		bool second = false;
		while (cpp.Process()) {
			int r = cnc_flasher_td_process(rust);
			if (r != 1 || cpp.IsBlushing != (cnc_flasher_td_is_blushing(rust) ? 1 : 0)) {
				ok = false;
				break;
			}
			second = true;
		}
		check(ok, "both sides agree on the flag after every tick", index++);
		check(second, "and the run was not empty", index++);
		check(cpp.IsBlushing == 0, "the last tick clears it -- zero is even",
		      index++);
		cnc_flasher_td_destroy(rust);
	}

	std::printf("==> the arming clamp: a 7-bit FlashCount, every value 0..255\n");
	{
		// `unsigned FlashCount:7` keeps the low seven bits on assignment. This is
		// the measured value a plain-`unsigned` reading gets wrong: 128 is not
		// 128, it is 0. Both sides are driven through every byte.
		FlasherClass cpp;
		void *rust = cnc_flasher_td_create();
		bool ok = true;
		for (unsigned v = 0; v <= 255; v++) {
			cpp.FlashCount = v;
			cnc_flasher_td_set_flash_count(rust, v);
			unsigned int c = cpp.FlashCount;
			unsigned int r = cnc_flasher_td_flash_count(rust);
			if (c != r || c != (v & 0x7Fu)) {
				std::printf("   value %u: C++ %u Rust %u expected %u\n",
				            v, c, r, v & 0x7Fu);
				ok = false;
				break;
			}
		}
		check(ok, "every 0..255 truncates to its low seven bits on both sides",
		      index++);

		cpp.FlashCount = 128;
		cnc_flasher_td_set_flash_count(rust, 128);
		check_eq(cpp.FlashCount, 0, "128 becomes 0 in the C++ bitfield", index++);
		check_eq(cnc_flasher_td_flash_count(rust), 0,
		         "and 0 on the Rust side", index++);
		check_eq(cpp.Process() ? 1 : 0, (unsigned long)(cnc_flasher_td_process(rust) ? 1 : 0),
		         "so both report nothing to tick", index++);

		cpp.FlashCount = 127;
		cnc_flasher_td_set_flash_count(rust, 127);
		check_eq(cpp.FlashCount, 127, "127 is the largest count the field holds",
		         index++);
		check_eq(cnc_flasher_td_flash_count(rust), 127, "on both sides", index++);
		check_eq(cpp.Process() ? 1 : 0, (unsigned long)(cnc_flasher_td_process(rust) ? 1 : 0),
		         "and both tick it down", index++);
		check_eq(cpp.FlashCount, cnc_flasher_td_flash_count(rust),
		         "to the same value", index++);
		cnc_flasher_td_destroy(rust);
	}

	std::printf("==> an out-of-range player\n");
	{
		FlasherClass cpp;
		void *rust = cnc_flasher_td_create();
		// The C++ array is exactly HOUSE_COUNT long, so an index past it is not
		// the module's business. The Rust wrapper refuses it, and neither side
		// reports a bit for it -- which is the comparison that matters.
		cpp.FlashCountPerPlayer[HOUSE_COUNT - 1] = 1;
		cnc_flasher_td_set_count_for(rust, HOUSE_COUNT - 1, 1);
		check_eq(cpp.Get_Flashing_Flags(), cnc_flasher_td_flashing_flags(rust),
		         "the last legal house agrees on both sides", index++);
		check_eq(cpp.Get_Flashing_Flags(), 1u << (HOUSE_COUNT - 1),
		         "and it is bit 9", index++);
		cnc_flasher_td_set_count_for(rust, HOUSE_COUNT + 5, 3);
		check_eq(cnc_flasher_td_flashing_flags(rust), 1u << (HOUSE_COUNT - 1),
		         "and an index past HOUSE_COUNT writes nothing", index++);
		cnc_flasher_td_destroy(rust);
	}

	std::printf("\n");
	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
