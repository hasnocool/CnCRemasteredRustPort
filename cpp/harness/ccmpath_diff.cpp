// Differential harness for `REDALERT/CCMPATH.CPP` -- the MPATH
// connection-control unit, compiled out.
//
// The shipped build pins `MPATH` to 0 (`REDALERT/DEFINES.H:179`), so the
// whole `#if(MPATH)` unit compiles out and both sides are the four `#else`
// fallbacks: `Init_MPATH` answers 1 (`CCMPATH.CPP:89-91`), `Shutdown_MPATH`
// is empty (`:111-138`, body ends at `:137`), `Connect_MPATH` returns
// immediately (`:156-326`, `#else` at `:322-324`) and
// `Destroy_MPATH_Connection` self-assigns its two by-value parameters
// (`:345-415`, `#else` at `:410-414`). The Rust side is `rust/cnc_ccmpath`.
//
// `-Wno-self-assign` silences the shipped fallback's deliberate
// `id = id; error = error;` pair; the calls themselves are unchanged.

#include "ccmpath.h"

#include <cstdio>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
int cnc_ccmpath_init(void);
void cnc_ccmpath_shutdown(void);
void cnc_ccmpath_connect(void);
void cnc_ccmpath_destroy_connection(int id, int error);
int cnc_ccmpath_mpath_macro(void);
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

} // namespace

int main()
{
	// ==> the shipped macro
	std::printf("==> the shipped macro\n");
	check_eq(0, (int)MPATH, "the C++ side compiles under the shipped MPATH 0");
	check_eq(0, cnc_ccmpath_mpath_macro(), "the Rust side pins MPATH 0 too");

	// ==> Init_MPATH
	//
	// `CCMPATH.CPP:53-93`: the whole live body is the `#else` branch
	// `return (1);` (`:89-91`); the shipped header promises "1 = OK, 0 =
	// error" (`:38`). 32 repetitions per side, and the two answers agree.
	std::printf("==> Init_MPATH\n");
	for (int i = 0; i < 32; i++) {
		int cpp_answer = Init_MPATH();
		int rust_answer = cnc_ccmpath_init();
		check_eq(1, cpp_answer, "Init_MPATH answers 1");
		check_eq(1, rust_answer, "Init_MPATH (rust) answers 1");
		check_eq(cpp_answer, rust_answer, "Init_MPATH agrees");
	}

	// ==> the fallbacks
	//
	// `Shutdown_MPATH` (`CCMPATH.CPP:111-138`, body ends at `:137`) and
	// `Connect_MPATH` (`:156-326`, `#else` at `:322-324`) have no observable
	// effect: the unit carries no state, so `Init_MPATH` still answers 1
	// afterwards. `Destroy_MPATH_Connection` (`:345-415`, `#else` at
	// `:410-414`) is `id = id; error = error;` over by-value parameters, so
	// the caller's copies cannot change -- nine ids (including INT32_MIN and
	// INT32_MAX) crossed with three error codes, on both sides.
	std::printf("==> the fallbacks\n");
	for (int i = 0; i < 16; i++) {
		Shutdown_MPATH();
		cnc_ccmpath_shutdown();
		Connect_MPATH();
		cnc_ccmpath_connect();
	}
	check_eq(1, Init_MPATH(), "the fallbacks leave Init_MPATH at 1");
	check_eq(1, cnc_ccmpath_init(), "the fallbacks leave Init_MPATH (rust) at 1");

	static const int ids[] = {
		(int)0x80000000, -2, -1, 0, 1, 2, 42, 0x7FFFFFFE, (int)0x7FFFFFFF
	};
	static const int errors[] = {0, 1, 0x7FFF};
	for (int id : ids) {
		for (int error : errors) {
			int cpp_id = id, cpp_error = error;
			Destroy_MPATH_Connection(cpp_id, cpp_error);
			check_eq(id, cpp_id, "Destroy_MPATH_Connection leaves the caller's id");
			check_eq(error, cpp_error, "Destroy_MPATH_Connection leaves the caller's error");

			int rust_id = id, rust_error = error;
			cnc_ccmpath_destroy_connection(rust_id, rust_error);
			check_eq(id, rust_id, "Destroy_MPATH_Connection (rust) leaves the caller's id");
			check_eq(error, rust_error, "Destroy_MPATH_Connection (rust) leaves the caller's error");
		}
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
