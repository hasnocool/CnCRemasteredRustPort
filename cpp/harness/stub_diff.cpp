// Differential test: STUB.CPP from REDALERT/STUB.CPP vs the cpp2rust
// translation.
//
// The unit is the shipped placeholder program: `void main(void)` whose body is
// one `printf("Run C&C.COM.\n")`. Measured: 4 own live lines, zero `*Class`
// names, no header closure.
//
// The C++ side is `cpp/extracted/stub/stub.cpp` compiled with
// `-Dmain=cnc_stub_cpp_main`, because a harness cannot link a second `main`.
// The rename is a compile-time spelling change: the body, its argument and its
// implicit `return 0` are untouched. The Rust side is `rust/cnc_stub`, whose
// `stub_main` is the translated body.
//
// Each side's standard output is captured through `dup2` onto a `tmpfile`, and
// the two byte strings are compared against each other and against the shipped
// literal -- so this harness checks the unit's whole observable behaviour, not
// a proxy.
//
// The compile line passes `-Dmain=cnc_stub_cpp_main` so that `stub.cpp`'s
// entry point can be linked beside this harness. That macro also reaches this
// translation unit, whose own `main` must keep its name, so it is dropped here
// before any declaration.
#undef main

// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <string>
#include <unistd.h>

// --- the two bodies -------------------------------------------------------

// `stub.cpp` compiled with `-Dmain=cnc_stub_cpp_main`.
extern int cnc_stub_cpp_main(void);

extern "C" {
int cnc_stub_main();
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, char const *what)
{
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

struct Run {
	int rc;
	std::string out;
};

Run capture(int (*fn)())
{
	std::fflush(stdout);
	int saved = dup(STDOUT_FILENO);
	FILE *tmp = tmpfile();
	dup2(fileno(tmp), STDOUT_FILENO);
	int rc = fn();
	std::fflush(stdout);
	dup2(saved, STDOUT_FILENO);
	close(saved);
	std::fflush(tmp);
	rewind(tmp);

	std::string out;
	char buffer[256];
	size_t got;
	while ((got = std::fread(buffer, 1, sizeof buffer, tmp)) > 0) {
		out.append(buffer, got);
	}
	std::fclose(tmp);
	return Run{rc, out};
}

char const *const SHIPPED = "Run C&C.COM.\n";

} // namespace

int main()
{
	// The shipped body prints exactly this line and returns zero.
	Run cpp = capture(cnc_stub_cpp_main);
	check(cpp.out == SHIPPED, "the shipped body prints the shipped line");
	check(cpp.rc == 0, "and its implicit return is zero");

	// The translation prints the same bytes and returns the same value.
	Run rust = capture(cnc_stub_main);
	check(rust.out == SHIPPED, "the translation prints the same line");
	check(rust.rc == 0, "and returns zero");
	check(rust.out == cpp.out, "both sides printed identical bytes");

	// Printing has no state: a second call prints again and returns zero again.
	Run again = capture(cnc_stub_main);
	check(again.out == SHIPPED, "a second call prints the line again");
	check(again.rc == 0, "and still returns zero");

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
