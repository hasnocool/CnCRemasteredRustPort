// Differential test: `REDALERT/UDPADDR.CPP` vs the cnc_udpaddr translation.
//
// The shipped unit measured 4 own live lines and an empty class set. Its only
// compiled function is `bool Get_Broadcast_Addresses (void) { return false; }`;
// the address-list dialog after the unconditional return is inside
// `#if (0)//PG` and is not compiled. A first reading sees the dialog's final
// `return (true)` and misses that it is dead code -- the C++ side here is the
// shipped source, so the two sides can only agree on `false`.
//
// What is compared, and why: the function has no input, no state and no output
// besides its answer, so the comparison is the answer's stability across call
// counts and the absence of any hidden initialisation. Each case drives the
// shipped function and the Rust ABI the same number of times and compares the
// call count, the last answer and whether any call answered `true`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>

#define private public
#include "udpaddr.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
bool cnc_udpaddr_get_broadcast_addresses(void);
}

namespace {

int checks = 0;
int failures = 0;

void check_eq(long c, long r, const char *what) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n",
		            what, checks, c, r);
		failures++;
	}
}

// Structurally identical snapshots: same fields, same reads, only the entry
// point differs.
struct Snapshot {
	int calls;
	int last;
	int all_false;
};

Snapshot c_side(int repetitions) {
	Snapshot s = {0, 0, 1};
	for (int i = 0; i < repetitions; i++) {
		s.calls++;
		s.last = Get_Broadcast_Addresses() ? 1 : 0;
		if (s.last) s.all_false = 0;
	}
	return s;
}

Snapshot rust_side(int repetitions) {
	Snapshot s = {0, 0, 1};
	for (int i = 0; i < repetitions; i++) {
		s.calls++;
		s.last = cnc_udpaddr_get_broadcast_addresses() ? 1 : 0;
		if (s.last) s.all_false = 0;
	}
	return s;
}

void compare(int repetitions) {
	Snapshot c = c_side(repetitions);
	Snapshot r = rust_side(repetitions);
	check_eq(c.calls, r.calls, "call count agrees");
	check_eq(c.last, r.last, "last answer agrees");
	check_eq(c.all_false, r.all_false, "all-false flag agrees");
}

} // namespace

int main() {
	// The shipped live statement, read directly: the dialog's `true` is dead.
	checks++;
	if (Get_Broadcast_Addresses() != false) {
		std::printf("FAIL the shipped C++ answered true (case %d)\n", checks);
		failures++;
	}

	// The Rust side, read directly through the ABI.
	checks++;
	if (cnc_udpaddr_get_broadcast_addresses() != false) {
		std::printf("FAIL the Rust ABI answered true (case %d)\n", checks);
		failures++;
	}

	// Zero calls (both snapshots stay defaulted), one call, repeated calls.
	compare(0);
	compare(1);
	compare(2);
	compare(3);
	compare(8);
	compare(64);

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
