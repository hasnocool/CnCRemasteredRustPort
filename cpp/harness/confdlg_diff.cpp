// Differential harness for `ConfirmationClass` (`REDALERT/CONFDLG.CPP`).
//
// The C++ side is the shipped `ConfirmationClass::Process(int)` over the
// extraction header in `cpp/extracted/confdlg`; the Rust side is
// `rust/cnc_confdlg`. The shipped build's whole live body is
//
//     text;
//     return true;
//
// (`CONFDLG.CPP:41-45`); the real dialog is inside `#if (0)` and the string
// overload has no live body. The harness therefore compares the two answers
// over a broad integer corpus -- exhaustive over both ends of the 16-bit
// range, every power-of-two neighbourhood and a deterministic LCG sweep --
// then pins the only shipped state the class has: the private enum
// `BUTTON_YES = 1` / `BUTTON_NO = 2` (`CONFDLG.H:42-45`) and the empty class.
// The C++ empty class is one byte; cpp2rust emits no storage, so the Rust
// struct is zero-sized (the `cnc_cominit` shape). Nothing is passed by value.
//
// `Process` is a member, so the C++ side constructs the empty class exactly as
// the Rust ABI wrapper does; a true answer is the shipped confirmation.

#include "confdlg.h"

#include <cstdint>
#include <cstdio>

// --- the Rust ABI (`rust/cnc_confdlg/src/lib.rs`) -------------------------

extern "C" {
bool cnc_confdlg_process(int32_t text);
int cnc_confdlg_button_yes(void);
int cnc_confdlg_button_no(void);
size_t cnc_confdlg_sizeof_class(void);
}

namespace {

int checks = 0;
int failures = 0;

void expect_int(char const *what, long index, long long actual,
                long long expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		if (failures <= 20) {
			std::printf("FAIL %s[%ld]: got %lld, expected %lld\n", what,
				index, actual, expected);
		}
	}
}

// One shipped-vs-translated answer. The C++ side is the shipped member; the
// Rust side is the ABI wrapper over the translated member.
void compare_answer(int32_t text)
{
	ConfirmationClass dialog;
#ifdef __clang__
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wunused-value"
#endif
	bool const cpp = dialog.Process(text);
#ifdef __clang__
#pragma clang diagnostic pop
#endif
	bool const rust = cnc_confdlg_process(text);
	expect_int("Process", (long)(int32_t)text, rust ? 1 : 0, cpp ? 1 : 0);
	// The shipped answer is `true`; pin it on the C++ side too, so a future
	// extraction change that silently returns `false` fails here.
	expect_int("Process is the shipped confirmation", (long)(int32_t)text,
		cpp ? 1 : 0, 1);
}

} // namespace

int main(void)
{
	// The shipped constants, from both sides and against the header.
	expect_int("BUTTON_YES", 0, cnc_confdlg_button_yes(), 1);
	expect_int("BUTTON_NO", 0, cnc_confdlg_button_no(), 2);
	expect_int("BUTTON_NO is the next enumerator", 0,
		cnc_confdlg_button_no() - cnc_confdlg_button_yes(), 1);

	// `ConfirmationClass` has no base and no fields: `CONFDLG.H:39-51`.
	// The C++ empty class is one byte; the translated struct stores nothing.
	expect_int("C++ sizeof(ConfirmationClass)", 0,
		(long long)sizeof(ConfirmationClass), 1);
	expect_int("Rust sizeof(ConfirmationClass) is zero", 0,
		(long long)cnc_confdlg_sizeof_class(), 0);

	// Both ends of the 16-bit range, exhaustively. This is the region the
	// dialog's button IDs live in (BUTTON_YES = 1), and the place an argument
	// accidentally used as a switch would diverge.
	for (int value = 0; value <= 0xFFFF; ++value) {
		compare_answer((int32_t)value);
	}

	// The signed edges and the boundaries around them.
	int32_t const edges[] = {
		INT32_MIN, INT32_MIN + 1, INT32_MIN + 2,
		-65537, -65536, -65535, -1,
		0x7FFF, 0x8000, 0xFFFF, 0x10000, 0x10001,
		0x7FFFFFFE, INT32_MAX - 1, INT32_MAX,
	};
	for (int32_t value : edges) {
		compare_answer(value);
	}

	// A deterministic LCG sweep, so the comparison covers bit patterns the
	// ranges above do not (high bits set, mixed signs, arbitrary values).
	uint32_t state = 0x12345678u;
	for (int index = 0; index < 4096; ++index) {
		state = state * 1664525u + 1013904223u;
		compare_answer((int32_t)state);
	}

	// Purity: the shipped body stores nothing, so two calls with the same
	// argument must agree, and two different arguments must agree too.
	{
		ConfirmationClass dialog;
		bool const first = dialog.Process(0);
		bool const second = dialog.Process(0);
		bool const other = dialog.Process(-12345);
		expect_int("the same argument answers the same twice", 0,
			second ? 1 : 0, first ? 1 : 0);
		expect_int("a different argument answers the same", 0,
			other ? 1 : 0, first ? 1 : 0);
		expect_int("the shipped answer is true", 0, first ? 1 : 0, 1);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
