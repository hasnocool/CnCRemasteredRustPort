// Differential test: IndexTable from REDALERT/ITABLE.CPP vs the cpp2rust
// translation (rust/cnc_itable).
//
// The sibling of DTABLE.CPP: pure lookup data (1,424 unsigned-short
// entries, no code). Every entry is compared element by element, plus
// the length and the C ABI's documented out-of-range 0 (the C++ side
// has no bounds check). The combined data_tables_diff.cpp covers both
// tables together; this per-crate harness is the gap-crate entry for
// cnc_itable.
//
// Build/run (mirrors cpp/harness/run.sh):
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
//     cpp/harness/itable_diff.cpp cpp/extracted/itable/itable.cpp \
//     rust/target/release/libcnc_itable.a -lpthread -ldl -lm \
//     -o /tmp/cnc_itable_diff
#include <cstdint>
#include <cstdio>
#include <cstddef>

extern uint16_t IndexTable[];

extern "C" {
uint16_t cnc_itable_get(size_t index);
size_t cnc_itable_len(void);
}

static int checks = 0;
static int failures = 0;

static void check_eq(long long actual, long long expected, char const *what, long long index)
{
	checks++;
	if (actual != expected) {
		failures++;
		std::printf("FAIL %s[%lld]: got %lld expected %lld\n", what, index, actual, expected);
	}
}

int main(void)
{
	std::printf("IndexTable differential test (original C++ vs translated Rust)\n");
	check_eq((long long)cnc_itable_len(), 1424, "itable length", 0);
	for (size_t i = 0; i < 1424; i++) {
		check_eq(cnc_itable_get(i), IndexTable[i], "itable entry", (long long)i);
	}
	check_eq(cnc_itable_get(1424), 0, "itable out of range", 1424);
	// Spot values from the source's own comments (systematic-offset guard).
	check_eq(IndexTable[0], 0, "itable source[0]", 0);
	check_eq(IndexTable[4], 32, "itable source[4]", 4);
	check_eq(IndexTable[7], 128, "itable source[7]", 7);
	check_eq(cnc_itable_get(0), 0, "itable rust[0]", 0);
	check_eq(cnc_itable_get(4), 32, "itable rust[4]", 4);
	check_eq(cnc_itable_get(7), 128, "itable rust[7]", 7);
	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
