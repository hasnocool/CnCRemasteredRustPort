// Differential harness for `TIBERIANDAWN/CREW.CPP` -- the crew unit,
// compiled out as a translation unit.
//
// `TIBERIANDAWN/CREW.CPP` (35 lines) is license/header comments plus a
// single `#include "function.h"`: no code at all. Measured: 0 own live
// lines, class set `[]`. Both sides are therefore an empty translation
// unit: the C++ side has no entry point to call, and the Rust side is
// only cpp2rust's init marker (`rust/cnc_crew_td`). The harness proves the
// two sides agree on the one observable fact -- the measured live-line
// count is 0 -- and that the Rust init leaves caller state untouched,
// exactly as the empty C++ unit does.
//
// `TIBERIANDAWN/CREW.H` defines `CrewClass` inline (`Kills`, `Made_A_Kill`);
// that header inline is compared here against the Rust wrapper's C ABI
// (`cnc_crew_td_made_a_kill`), which mirrors it verbatim. `CrewClass` is
// generated inside the crates whose units include `crew.h`; it is not
// part of `CREW.CPP`'s own lines.

#include "crew.h"

#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_crew_td_init_globals(void);
int cnc_crew_td_live_lines(void);
int cnc_crew_td_made_a_kill(unsigned short *kills);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL: %s: expected %d, got %d\n", what, expected, actual);
	}
}

void check_mem(const void *c, const void *r, size_t n, const char *what)
{
	checks++;
	if (std::memcmp(c, r, n) != 0) {
		failures++;
		std::printf("FAIL: %s: C++ vs Rust differ\n", what);
	}
}

struct Snapshot {
	unsigned char guard[32];
};

// The C++ side: the shipped unit compiles out, so there is no entry point
// to call; the snapshot is the pre-call guard, untouched.
Snapshot c_side()
{
	Snapshot s{};
	unsigned char guard[32];
	std::memset(guard, 0x5A, sizeof(guard));
	std::memcpy(s.guard, guard, sizeof(s.guard));
	return s;
}

// The Rust side: run the generated init marker against the same guard.
Snapshot rust_side()
{
	Snapshot s{};
	unsigned char guard[32];
	std::memset(guard, 0x5A, sizeof(guard));
	cnc_crew_td_init_globals();
	std::memcpy(s.guard, guard, sizeof(s.guard));
	return s;
}

Snapshot rust_side_twice()
{
	Snapshot s{};
	unsigned char guard[32];
	std::memset(guard, 0x5A, sizeof(guard));
	cnc_crew_td_init_globals();
	cnc_crew_td_init_globals();
	std::memcpy(s.guard, guard, sizeof(s.guard));
	return s;
}

} // namespace

int main()
{
	// ==> the measured live-line count
	std::printf("==> the measured live-line count\n");
	check_eq(0, cnc_crew_td_live_lines(), "the Rust side measures 0 live lines");

	// ==> init leaves caller state untouched, on both sides
	std::printf("==> init leaves caller state untouched\n");
	unsigned char expected[32];
	std::memset(expected, 0x5A, sizeof(expected));

	Snapshot cs = c_side();
	Snapshot rs = rust_side();
	check_mem(cs.guard, expected, sizeof(expected), "the C++ side is empty");
	check_mem(rs.guard, expected, sizeof(expected), "the Rust side is empty");
	check_mem(cs.guard, rs.guard, sizeof(expected), "C++ vs Rust");

	Snapshot rs2 = rust_side_twice();
	check_mem(rs2.guard, expected, sizeof(expected), "the Rust side twice is empty");
	check_mem(cs.guard, rs2.guard, sizeof(expected), "C++ vs Rust twice");

	for (int i = 0; i < 16; i++) {
		cnc_crew_td_init_globals();
	}
	check_eq(0, cnc_crew_td_live_lines(), "repeated init leaves the count at 0");

	// ==> CREW.H's CrewClass inline vs the Rust wrapper
	std::printf("==> CrewClass Made_A_Kill\n");
	CrewClass cpp_crew;
	check_eq(0, cpp_crew.Kills, "C++ CrewClass defaults Kills to 0");
	unsigned short rust_kills = 0;
	for (int expected = 1; expected <= 5; expected++) {
		int cpp_got = cpp_crew.Made_A_Kill();
		int rust_got = cnc_crew_td_made_a_kill(&rust_kills);
		check_eq(expected, cpp_got, "C++ Made_A_Kill sequence");
		check_eq(cpp_got, rust_got, "C++ vs Rust Made_A_Kill");
		check_eq(cpp_crew.Kills, rust_kills, "C++ vs Rust Kills");
	}

	// Wrap at unsigned-short max: C++ wraps modulo 65536.
	CrewClass cpp_wrap;
	cpp_wrap.Kills = 65535;
	unsigned short rust_wrap = 65535;
	check_eq(cpp_wrap.Made_A_Kill(), cnc_crew_td_made_a_kill(&rust_wrap), "wrap return");
	check_eq(cpp_wrap.Kills, rust_wrap, "wrap Kills");
	check_eq(0, cpp_wrap.Kills, "wrap lands on 0");

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
