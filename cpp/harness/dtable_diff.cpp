// Differential test: DiffTable from REDALERT/DTABLE.CPP vs the cpp2rust
// translation (rust/cnc_dtable).
//
// The file is pure lookup data (1,424 entries, no code); the only
// pre-pass is pinning the shipped `long` to 32 bits (Win32 long), which
// the extraction does with int32_t. Every entry is compared element by
// element, plus the length and the C ABI's documented out-of-range 0
// (the C++ side has no bounds check). The combined data_tables_diff.cpp
// covers both tables together; this per-crate harness is the gap-crate
// entry for cnc_dtable.
//
// Build/run (mirrors cpp/harness/run.sh):
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
//     cpp/harness/dtable_diff.cpp cpp/extracted/dtable/dtable.cpp \
//     rust/target/release/libcnc_dtable.a -lpthread -ldl -lm \
//     -o /tmp/cnc_dtable_diff
#include <cstdint>
#include <cstdio>
#include <cstddef>

extern int32_t DiffTable[];

extern "C" {
int32_t cnc_dtable_get(size_t index);
size_t cnc_dtable_len(void);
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
	std::printf("DiffTable differential test (original C++ vs translated Rust)\n");
	check_eq((long long)cnc_dtable_len(), 1424, "dtable length", 0);
	for (size_t i = 0; i < 1424; i++) {
		check_eq(cnc_dtable_get(i), DiffTable[i], "dtable entry", (long long)i);
	}
	check_eq(cnc_dtable_get(1424), 0, "dtable out of range", 1424);
	// Spot values from the source's own comments (systematic-offset guard).
	check_eq(DiffTable[0], 0, "dtable source[0]", 0);
	check_eq(DiffTable[1], 1, "dtable source[1]", 1);
	check_eq(DiffTable[2], 3, "dtable source[2]", 2);
	check_eq(DiffTable[3], 4, "dtable source[3]", 3);
	check_eq(DiffTable[7], 11, "dtable source[7]", 7);
	check_eq(cnc_dtable_get(0), 0, "dtable rust[0]", 0);
	check_eq(cnc_dtable_get(1), 1, "dtable rust[1]", 1);
	check_eq(cnc_dtable_get(2), 3, "dtable rust[2]", 2);
	check_eq(cnc_dtable_get(3), 4, "dtable rust[3]", 3);
	check_eq(cnc_dtable_get(7), 11, "dtable rust[7]", 7);
	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
