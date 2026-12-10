// Differential test: Select_Serial_Dialog from REDALERT/NULLDLG.CPP vs
// the cpp2rust translation.
//
// Measured with `tools/measure_units.py --defines shipped` (and with the
// protocol defines): the unit is 1 own live line --
//
//     GameType Select_Serial_Dialog(void) { return GAME_NORMAL; }
//
// Everything else in the shipped file sits inside `#if (0)//PG` and is
// compiled out of every build; `tools/prepare_nulldlg.py` asserts no dead
// entry point reaches the translation. Because the module's whole
// behaviour is one constant return, the harness checks the *constants*
// it rests on before comparing behaviour: `GAME_NORMAL` is the first
// enumerator of `SESSION.H`'s `GameEnum`, hence 0, and a value off by
// one would report the wrong game type with nothing else to notice.
//
// `GameType` is `SESSION.H`'s enum, verbatim, in `nulldlgstub.h`.
//
// Build/run (mirrors `cpp/harness/rules_diff.cpp` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/nulldlg \
//     -isystem cpp/win32shim cpp/harness/nulldlg_diff.cpp \
//     cpp/extracted/nulldlg/nulldlg.cpp \
//     rust/target/release/libcnc_nulldlg.a -lpthread -ldl -lm \
//     -o /tmp/cnc_nulldlg_diff
#include <cstdio>

#include "nulldlgstub.h"

// C ABI of the Rust translation.
extern "C" {
int cnc_nulldlg_select_serial_dialog();
int cnc_nulldlg_game_type(int i);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> the constants both sides rest on\n");
	// `GAME_NORMAL` is the first enumerator of `GameEnum`, hence 0.
	// The whole module is that return, so this constant is the
	// behaviour and it is checked before anything else.
	check_eq((long)GAME_NORMAL, (long)cnc_nulldlg_game_type(0),
	         "both spell GAME_NORMAL the same", index++);
	check_eq((long)GAME_NORMAL, 0, "and it is the shipped 0", index++);

	std::printf("==> the whole GameType enum\n");
	{
		long const expected[] = {
			GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX,
			GAME_INTERNET, GAME_SKIRMISH, GAME_TEN, GAME_MPATH,
			GAME_GLYPHX_MULTIPLAYER,
		};
		bool ok = true;
		for (int i = 0; i < 9; i++) {
			if (cnc_nulldlg_game_type(i) != expected[i]) { ok = false; break; }
			if (expected[i] != i) { ok = false; break; }
		}
		check(ok, "all nine values are the shipped 0..8 in order", index++);
		check_eq((long)cnc_nulldlg_game_type(-1), -1,
		         "out-of-range below returns -1", index++);
		check_eq((long)cnc_nulldlg_game_type(9), -1,
		         "out-of-range above returns -1", index++);
	}

	std::printf("==> Select_Serial_Dialog returns GAME_NORMAL\n");
	{
		check_eq((long)Select_Serial_Dialog(),
		         (long)cnc_nulldlg_select_serial_dialog(),
		         "both return the same game type", index++);
		check_eq((long)Select_Serial_Dialog(), (long)GAME_NORMAL,
		         "and it is GAME_NORMAL -- the whole module", index++);
		check_eq((long)cnc_nulldlg_select_serial_dialog(), 0,
		         "and Rust returns the shipped 0", index++);
	}

	std::printf("==> it is idempotent and stateless\n");
	{
		long first = (long)Select_Serial_Dialog();
		bool ok = true;
		for (int i = 0; i < 100; i++) {
			if ((long)Select_Serial_Dialog() != first) { ok = false; break; }
			if (cnc_nulldlg_select_serial_dialog() != (int)first) { ok = false; break; }
		}
		check(ok, "100 repeated calls on both sides agree", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
