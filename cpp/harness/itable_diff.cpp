// Differential test: IndexTable from REDALERT/ITABLE.CPP vs its
// cpp2rust translation (cnc_itable).
//
// Split out of data_tables_diff.cpp, which covers DiffTable and IndexTable
// together; this harness covers IndexTable only.
//
// Pure lookup data: no includes beyond <stdint.h>, no classes, no code, no
// mutable globals to reset. `unsigned short` is 16 bits on every target, so
// no width pre-pass is needed (unlike DTABLE's `long`).
//
// Build/run (from repository root, after `cargo build --release -p cnc_itable`
// in rust/):
//   clang++ -std=c++14 -O2 -Wall -Wextra \
//     cpp/harness/itable_diff.cpp \
//     cpp/extracted/itable/itable.cpp \
//     rust/target/release/libcnc_itable.a \
//     -lpthread -ldl -lm -o /tmp/cnc_itable_diff
#include <cstdio>
#include <cstdint>
#include <cstddef>
#include <vector>

// The reference table, declared as the game does.
extern uint16_t IndexTable[];

// The Rust translation, C ABI.
extern "C" {
uint16_t cnc_itable_get(size_t index);
size_t cnc_itable_len(void);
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
	std::printf("IndexTable differential test (original C++ vs translated Rust)\n");

	// Length agrees, and matches the source file's data-line count:
	// 1443 lines = 17 prologue + 1424 entries + closing brace line.
	check(cnc_itable_len() == 1424, "itable length", 0);
	std::printf("  itable 1424 entries  ok\n");

	// Every entry, compared element by element.
	for (size_t i = 0; i < 1424; i++) {
		check(cnc_itable_get(i) == IndexTable[i], "itable entry", (int)i);
	}
	std::printf("  %d entries compared  ok\n", 1424);

	// Out-of-range reads: the C++ side has no bounds check, so the C ABI's 0
	// is a documented divergence rather than a parity failure. Check it does
	// not crash and returns something defined.
	check(cnc_itable_get(1424) == 0, "itable out of range", 1424);
	check(cnc_itable_get(1425) == 0, "itable out of range+1", 1425);
	check(cnc_itable_get((size_t)-1) == 0, "itable out of range max", -1);

	// Spot-checks from the source's own comments, so a systematic offset
	// shows up as more than "they differ".
	// Index = 0: tokens 0..3 = 0, 4 = 32, 5 = 64, 6 = 96, 7 = 128,
	//            8..11 = 0, 12 = 32, 13 = 64, 14 = 96, 15 = 128.
	check(IndexTable[0] == 0 && IndexTable[3] == 0 && IndexTable[4] == 32
		&& IndexTable[5] == 64 && IndexTable[6] == 96 && IndexTable[7] == 128
		&& IndexTable[8] == 0 && IndexTable[12] == 32 && IndexTable[15] == 128,
		"itable source values index0", 0);
	// Index = 1 starts at entry 16: token 4 = 48, token 5 = 80.
	check(IndexTable[16 + 4] == 48 && IndexTable[16 + 5] == 80,
		"itable source values index1", 16);
	// Last block, Index = 88: tokens 0..3 = 1392, 4..7 = 1408, 15 = 1408
	// (entry 1423, the final entry).
	check(IndexTable[1408] == 1392 && IndexTable[1412] == 1408
		&& IndexTable[1423] == 1408,
		"itable source values last", 1408);
	check(cnc_itable_get(0) == 0 && cnc_itable_get(4) == 32
		&& cnc_itable_get(7) == 128 && cnc_itable_get(16 + 4) == 48
		&& cnc_itable_get(1408) == 1392 && cnc_itable_get(1423) == 1408,
		"itable rust values", 0);

	// Idempotence: repeated reads return the same value (table is
	// initialised exactly once via OnceLock on the Rust side).
	check(cnc_itable_get(100) == cnc_itable_get(100)
		&& cnc_itable_get(100) == IndexTable[100],
		"itable repeated read", 100);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
