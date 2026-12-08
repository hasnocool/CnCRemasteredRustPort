// Differential test: DiffTable / IndexTable from REDALERT/DTABLE.CPP and
// ITABLE.CPP vs their cpp2rust translations.
//
// Both files are pure lookup data: no includes, no classes, no code. The only
// pre-pass is pinning DTABLE's `long` to 32 bits, because Win32 `long` and
// x86_64 `long` differ and an unpinned table would double in stride.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <vector>

// The reference tables, declared as the game does. `DiffTable` is 32 bits wide
// on Win32, which is why the Rust side is `i32` and not `i64`.
extern int32_t DiffTable[];
extern uint16_t IndexTable[];

// The Rust translations, C ABI.
extern "C" {
int32_t cnc_dtable_get(size_t index);
size_t cnc_dtable_len(void);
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
	std::printf("Data-table differential test (original C++ vs translated Rust)\n");

	// The lengths agree, and both tables have exactly as many entries as the
	// source file has data lines.
	check(cnc_dtable_len() == 1424, "dtable length", 0);
	check(cnc_itable_len() == 1424, "itable length", 0);
	std::printf("  both tables 1424 entries  ok\n");

	// Every entry of both tables, compared element by element.
	int index = 0;
	for (size_t i = 0; i < 1424; i++) {
		check(cnc_dtable_get(i) == DiffTable[i], "dtable entry", index);
		check(cnc_itable_get(i) == IndexTable[i], "itable entry", index);
		index++;
	}
	std::printf("  %d entries compared per table  ok\n", 1424);

	// Out-of-range reads: the C++ side has no bounds check, so the C ABI's 0
	// is a documented divergence rather than a parity failure. Check it does
	// not crash and returns something defined.
	check(cnc_dtable_get(1424) == 0, "dtable out of range", 0);
	check(cnc_itable_get(1424) == 0, "itable out of range", 0);

	// A spot-check of values taken from the source's own comments, so a
	// systematic offset shows up as more than "they differ".
	check(DiffTable[0] == 0 && DiffTable[1] == 1 && DiffTable[2] == 3
		&& DiffTable[3] == 4 && DiffTable[7] == 11, "dtable source values", 0);
	check(cnc_dtable_get(0) == 0 && cnc_dtable_get(1) == 1
		&& cnc_dtable_get(2) == 3 && cnc_dtable_get(3) == 4
		&& cnc_dtable_get(7) == 11, "dtable rust values", 0);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}