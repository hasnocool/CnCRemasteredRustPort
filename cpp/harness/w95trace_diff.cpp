// Differential test: `OutputDebugStringW95` from REDALERT/W95TRACE.CPP
// vs the cpp2rust translation.
//
// The C++ side is the shipped `W95TRACE.CPP` over the closure stub in
// `cpp/extracted/w95trace` (`LPCTSTR`; `<process.h>` from
// `cpp/measure_stubs/`); the Rust side is `rust/cnc_w95trace`. The
// shipped implementation is `#if 0` (`W95TRACE.CPP:29-125`), so the
// only live behaviour is the empty variadic function itself: both
// sides must accept any format string (including null) and any
// variadic tail, return nothing, and touch nothing observable. The
// harness pins that on the C++ side with a canary the calls must not
// disturb, and runs the identical call shapes on the Rust side.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/w95trace -Icpp/measure_stubs \
//     -isystem cpp/win32shim \
//     cpp/harness/w95trace_diff.cpp cpp/extracted/w95trace/w95trace.cpp \
//     cpp/extracted/w95trace/w95tracestub.cpp \
//     rust/target/release/libcnc_w95trace.a -lpthread -ldl -lm \
//     -o /tmp/cnc_w95trace_diff && /tmp/cnc_w95trace_diff
#include <cstdio>
#include <cstring>

#include "w95tracestub.h"

/* The shipped entry point, defined in W95TRACE.CPP. */
void OutputDebugStringW95(LPCTSTR lpOutputString, ...);

extern "C" {
/* Declared variadic to mirror the shipped call shape; the Rust
** definition takes the format pointer only (extra arguments are
** passed and ignored, as the shipped empty body ignores them). */
void cnc_w95trace_output_debug_string_w95(LPCTSTR fmt, ...);
}

static int Failures;
static int Checks;

#define CHECK(cond, ...) \
	do { \
		Checks++; \
		if (!(cond)) { \
			Failures++; \
			std::printf("FAIL %s:%d: ", __FILE__, __LINE__); \
			std::printf(__VA_ARGS__); \
			std::printf("\n"); \
		} \
	} while (0)

int main()
{
	/* Canary the no-op calls must never disturb. */
	static char canary[64];
	std::strcpy(canary, "untouched");

	/* C++ side: null, empty, plain and formatted calls, with and
	** without variadic tails -- all complete and touch nothing. */
	OutputDebugStringW95(NULL);
	CHECK(std::strcmp(canary, "untouched") == 0, "cpp null call disturbed canary");
	OutputDebugStringW95("");
	CHECK(std::strcmp(canary, "untouched") == 0, "cpp empty call disturbed canary");
	OutputDebugStringW95("plain trace\n");
	CHECK(std::strcmp(canary, "untouched") == 0, "cpp plain call disturbed canary");
	OutputDebugStringW95("value=%d name=%s f=%f c=%c\n", 42, "x", 2.5, 'z');
	CHECK(std::strcmp(canary, "untouched") == 0, "cpp formatted call disturbed canary");
	OutputDebugStringW95("%s %d %d %d %d %d %d %d\n", "a", 1, 2, 3, 4, 5, 6, 7);
	CHECK(std::strcmp(canary, "untouched") == 0, "cpp many-args call disturbed canary");

	/* Rust side: identical call shapes through the C ABI. */
	cnc_w95trace_output_debug_string_w95(NULL);
	CHECK(std::strcmp(canary, "untouched") == 0, "rs null call disturbed canary");
	cnc_w95trace_output_debug_string_w95("");
	CHECK(std::strcmp(canary, "untouched") == 0, "rs empty call disturbed canary");
	cnc_w95trace_output_debug_string_w95("plain trace\n");
	CHECK(std::strcmp(canary, "untouched") == 0, "rs plain call disturbed canary");
	cnc_w95trace_output_debug_string_w95("value=%d name=%s f=%f c=%c\n", 42, "x", 2.5, 'z');
	CHECK(std::strcmp(canary, "untouched") == 0, "rs formatted call disturbed canary");
	cnc_w95trace_output_debug_string_w95("%s %d %d %d %d %d %d %d\n", "a", 1, 2, 3, 4, 5, 6, 7);
	CHECK(std::strcmp(canary, "untouched") == 0, "rs many-args call disturbed canary");

	std::printf("%s: %d checks, %d failures\n", Failures ? "FAIL" : "PASS", Checks, Failures);
	return Failures ? 1 : 0;
}
