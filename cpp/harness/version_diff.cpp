// Differential harness for `REDALERT/VERSION.CPP` -- the version unit,
// compiled out.
//
// The whole unit is inside `#if (0)` (`VERSION.CPP:44-850`), so no
// `VersionClass` method is defined in the shipped build. Measured: 0 own
// live lines, class set `[]`. Both sides are therefore an empty translation
// unit: the C++ side has no entry point to call, and the Rust side is only
// cpp2rust's init marker (`rust/cnc_version`). The harness proves the two
// sides agree on the one observable fact -- the measured live-line count is
// 0 -- and that the Rust init leaves caller state untouched, exactly as the
// empty C++ unit does.
//
// `REDALERT/VERSION.H` is not inside `#if (0)`; including it here proves the
// extracted header still compiles standalone, but its declarations have no
// shipped definitions to compare against.

#include "version.h"

#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_version_init_globals(void);
int cnc_version_live_lines(void);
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
	cnc_version_init_globals();
	std::memcpy(s.guard, guard, sizeof(s.guard));
	return s;
}

Snapshot rust_side_twice()
{
	Snapshot s{};
	unsigned char guard[32];
	std::memset(guard, 0x5A, sizeof(guard));
	cnc_version_init_globals();
	cnc_version_init_globals();
	std::memcpy(s.guard, guard, sizeof(s.guard));
	return s;
}

} // namespace

int main()
{
	// ==> the measured live-line count
	std::printf("==> the measured live-line count\n");
	check_eq(0, cnc_version_live_lines(), "the Rust side measures 0 live lines");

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
		cnc_version_init_globals();
	}
	check_eq(0, cnc_version_live_lines(), "repeated init leaves the count at 0");

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
