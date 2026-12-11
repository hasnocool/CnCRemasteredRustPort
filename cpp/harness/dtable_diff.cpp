// Differential test: DiffTable from REDALERT/DTABLE.CPP vs its
// cpp2rust translation (cnc_dtable).
//
// Split out of data_tables_diff.cpp (which covers DiffTable + IndexTable
// together) so each table has its own harness. Pure lookup data: no
// includes, no classes, no code. The only pre-pass is pinning DTABLE's
// `long` to 32 bits, because Win32 `long` and x86_64 `long` differ and
// an unpinned table would double in stride.
//
// Build/run (from repository root, after cargo build --release -p cnc_dtable):
//   clang++ -std=c++14 -O2 -Wall -Wextra \
//     cpp/harness/dtable_diff.cpp cpp/extracted/dtable/dtable.cpp \
//     rust/target/release/libcnc_dtable.a \
//     -lpthread -ldl -lm -o /tmp/cnc_dtable_diff && /tmp/cnc_dtable_diff
#include <cstdio>
#include <cstdint>
#include <cstddef>
#include <limits>

// The reference table, declared as the game does. DiffTable is 32 bits wide
// on Win32, which is why the Rust side is i32 and not i64.
extern int32_t DiffTable[];

// The Rust translation, C ABI.
extern "C" {
int32_t cnc_dtable_get(size_t index);
size_t cnc_dtable_len(void);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

} // namespace

int main() {
	std::printf("DTable differential test (original C++ vs translated Rust)\n");

	// Length agrees, and matches the source file's data-line count:
	// 89 rows (Index 0..88) x 16 tokens = 1424 entries.
	check(cnc_dtable_len() == 1424, "dtable length", 0);
	std::printf("  dtable 1424 entries  ok\n");

	// Every entry, compared element by element.
	for (size_t i = 0; i < 1424; i++) {
		check(cnc_dtable_get(i) == DiffTable[i], "dtable entry", (int)i);
	}
	std::printf("  %d entries compared  ok\n", 1424);

	// Out-of-range reads: the C++ side has no bounds check, so the C ABI's 0
	// is a documented divergence rather than a parity failure. Check it does
	// not crash and returns something defined.
	check(cnc_dtable_get(1424) == 0, "dtable out of range (len)", 0);
	check(cnc_dtable_get(1425) == 0, "dtable out of range (len+1)", 0);
	check(cnc_dtable_get(std::numeric_limits<size_t>::max()) == 0,
		"dtable out of range (SIZE_MAX)", 0);

	// Spot-checks of values taken from the source's own comments, so a
	// systematic offset shows up as more than "they differ".
	// First row (Index 0): tokens 0..15 = 0,1,3,4,7,8,10,11,0,-1,-3,-4,-7,-8,-10,-11
	check(DiffTable[0] == 0 && DiffTable[1] == 1 && DiffTable[2] == 3
		&& DiffTable[3] == 4 && DiffTable[4] == 7 && DiffTable[7] == 11
		&& DiffTable[8] == 0 && DiffTable[9] == -1 && DiffTable[15] == -11,
		"dtable source first-row values", 0);
	check(cnc_dtable_get(0) == 0 && cnc_dtable_get(1) == 1
		&& cnc_dtable_get(2) == 3 && cnc_dtable_get(3) == 4
		&& cnc_dtable_get(4) == 7 && cnc_dtable_get(7) == 11
		&& cnc_dtable_get(8) == 0 && cnc_dtable_get(9) == -1
		&& cnc_dtable_get(15) == -11, "dtable rust first-row values", 0);

	// Last row (Index 88): tokens 0..15 = 4095,12286,20478,28669,36862,45053,
	// 53245,61436,-4095,-12286,-20478,-28669,-36862,-45053,-53245,-61436.
	// Indices 1408..1423.
	check(DiffTable[1408] == 4095 && DiffTable[1415] == 61436
		&& DiffTable[1416] == -4095 && DiffTable[1423] == -61436,
		"dtable source last-row values", 0);
	check(cnc_dtable_get(1408) == 4095 && cnc_dtable_get(1415) == 61436
		&& cnc_dtable_get(1416) == -4095 && cnc_dtable_get(1423) == -61436,
		"dtable rust last-row values", 0);

	// Repeated reads are stable (no state, no reset needed for a pure table).
	check(cnc_dtable_get(7) == cnc_dtable_get(7)
		&& cnc_dtable_get(1423) == cnc_dtable_get(1423),
		"dtable repeated reads stable", 0);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
