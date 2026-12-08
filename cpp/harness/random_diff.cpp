// Differential test: RandomClass from REDALERT/RANDOM.CPP vs the cpp2rust
// translation.
//
// The C++ side is the pre-transformed extraction in cpp/extracted/random:
// `unsigned long` pinned to uint32_t so the LCG steps at 32 bits exactly as it
// does on Win32. On x86_64 Linux an unpinned `unsigned long` is 64 bits wide
// and produces a different sequence, which is precisely what is being checked.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "random.h"

extern "C" {
void *cnc_random_create(uint32_t seed);
void cnc_random_destroy(void *handle);
int cnc_random_draw(void *handle);
int cnc_random_range(void *handle, int minval, int maxval);
uint32_t cnc_random_seed_of(void const *handle);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long actual, long expected, char const *what, int step) {
	checks++;
	if (actual != expected) {
		std::printf("FAIL %s at step %d: cpp=%ld rust=%ld\n", what, step, expected, actual);
		failures++;
	}
}

struct Case {
	uint32_t seed;
	uint32_t draws;
	uint32_t ranged;
	int minval, maxval;
};

} // namespace

int main() {
	std::printf("Random differential test (original C++ vs translated Rust)\n");

	Case const cases[] = {
		{0u, 64u, 32u, 0, 1},
		{1u, 64u, 32u, 1, 6},
		{42u, 128u, 32u, 1, 100},
		{0x12345678u, 128u, 32u, -100, 100},
		{0xffffffffu, 64u, 32u, 0, 32767},
		{0xdeadbeefu, 256u, 32u, 7, 7},
	};

	for (Case const & c : cases) {
		RandomClass reference((unsigned)c.seed);
		void *handle = cnc_random_create(c.seed);

		for (uint32_t i = 0; i < c.draws; i++) {
			int cpp_value = reference();
			int rs_value = cnc_random_draw(handle);
			check_eq(rs_value, cpp_value, "draw", (int)i);
		}
		// The seed field is what a saved game persists; it must match too.
		check_eq((long)cnc_random_seed_of(handle), (long)reference.Seed, "seed", 0);

		for (uint32_t i = 0; i < c.ranged; i++) {
			int cpp_value = reference(c.minval, c.maxval);
			int rs_value = cnc_random_range(handle, c.minval, c.maxval);
			check_eq(rs_value, cpp_value, "range", (int)i);
		}

		cnc_random_destroy(handle);
		std::printf("  seed=%#010x %4u draws %3u ranged (%d..%d)  ok\n",
			c.seed, c.draws, c.ranged, c.minval, c.maxval);
	}

	// Every starting byte value as a seed, one draw each: cheap coverage of the
	// multiply/add constants across the whole low byte.
	for (uint32_t seed = 0; seed < 256; seed++) {
		RandomClass reference((unsigned)seed);
		void *handle = cnc_random_create(seed);
		int cpp_value = reference();
		check_eq(cnc_random_draw(handle), cpp_value, "draw-low-byte", (int)seed);
		check_eq((long)cnc_random_seed_of(handle), (long)reference.Seed, "seed-low-byte",
			(int)seed);
		cnc_random_destroy(handle);
	}
	std::printf("  256 low-byte seeds  ok\n");

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}