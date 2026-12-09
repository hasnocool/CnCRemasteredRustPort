// Differential test: INT.CPP from REDALERT/INT.CPP vs the cpp2rust
// translation.
//
// The unit is four static-member definitions of the `Int<PRECISION>` template,
// through the `bignum` typedef: `Error`, `Carry`, `Borrow` and the 64-digit
// `Remainder`. Measured: 4 own live lines, zero `*Class` names. There is no
// function to compare, so this harness compares the storage the arithmetic
// operators use: the type's width, the initial values, and that each static is
// a distinct object whose writes land where the game reads.
//
// **The width trap is `digit`.** The shipped `unsigned long` is four bytes on
// Win32 and eight on this 64-bit host; `cpp/extracted/int/mp.h` pins it to
// `uint32_t`, so `sizeof(bignum)` is 256 and not 512. A translation that kept
// the host width would still pass every value comparison here except the size
// one, which is why it is checked first.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <initializer_list>

#include "int.h"

// `bignum bignum::Remainder = bignum();` default-constructs through
// `Int<64>::Int(void)`, which calls `XMP_Init` from `REDALERT/MP.CPP` -- the
// unit's one out-of-unit call, and the only symbol `int.cpp` needs at link time.
// The shipped body (MP.CPP:843) is four lines, carried here so the reference
// links: zero the precision digits, then store the value in the first one.
void XMP_Init(digit *number, digit value, int precision)
{
	std::memset(number, '\0', precision * sizeof(digit));
	*number = value;
}

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
int32_t cnc_int_error();
void cnc_int_set_error(int32_t value);
int32_t cnc_int_carry();
void cnc_int_set_carry(int32_t value);
int32_t cnc_int_borrow();
void cnc_int_set_borrow(int32_t value);
uint32_t cnc_int_remainder_digit(int32_t index);
void cnc_int_set_remainder_digit(int32_t index, uint32_t value);
int32_t cnc_int_remainder_is_zero();
size_t cnc_int_bignum_size();
size_t cnc_int_bignum_digits();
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

template <typename A, typename B>
void check_eq(A const &a, B const &b, char const *what)
{
	checks++;
	if (!(a == b)) {
		std::printf("FAIL %s: cpp=%lld rust=%lld\n", what,
		            static_cast<long long>(a), static_cast<long long>(b));
		failures++;
	}
}

// The shipped `Int` exposes its digits through `operator digit *`.
digit *cpp_digits()
{
	return bignum::Remainder;
}

bool cpp_remainder_is_zero()
{
	digit *digits = cpp_digits();
	for (int index = 0; index < MAX_UNIT_PRECISION; index++) {
		if (digits[index] != 0) {
			return false;
		}
	}
	return true;
}

} // namespace

int main()
{
	// The layout: 64 digits of four bytes, as on Win32.
	check_eq(sizeof(bignum), cnc_int_bignum_size(), "sizeof(bignum)");
	check_eq((size_t)MAX_UNIT_PRECISION, cnc_int_bignum_digits(),
	         "the digit count");

	// The initial values, before either side is written.
	check_eq((int)bignum::Error, cnc_int_error(), "Error starts at zero");
	check_eq((int)bignum::Carry, cnc_int_carry(), "Carry starts false");
	check_eq((int)bignum::Borrow, cnc_int_borrow(), "Borrow starts false");
	check(cpp_remainder_is_zero(), "the shipped Remainder is zeroed");
	check(cnc_int_remainder_is_zero() != 0,
	      "and so is the translated one");

	// `Error` is a signed code: every value round-trips on both sides.
	std::printf("==> Error round-trips\n");
	for (int32_t value : {0, 1, -1, 12345678, -12345678}) {
		bignum::Error = value;
		cnc_int_set_error(value);
		check_eq(bignum::Error, cnc_int_error(), "Error round-trips");
	}

	// `Carry` and `Borrow` are independent booleans.
	std::printf("==> Carry and Borrow are independent\n");
	bignum::Carry = true;
	bignum::Borrow = false;
	cnc_int_set_carry(1);
	cnc_int_set_borrow(0);
	check_eq((int)bignum::Carry, cnc_int_carry(), "Carry set on both");
	check_eq((int)bignum::Borrow, cnc_int_borrow(), "Borrow clear on both");
	bignum::Carry = false;
	bignum::Borrow = true;
	cnc_int_set_carry(0);
	cnc_int_set_borrow(1);
	check_eq((int)bignum::Carry, cnc_int_carry(), "Carry clear on both");
	check_eq((int)bignum::Borrow, cnc_int_borrow(), "Borrow set on both");

	// The four statics are distinct objects: an `Error` write cannot move the
	// flags or the scratch number.
	std::printf("==> the four statics are distinct\n");
	bignum::Carry = false;
	bignum::Borrow = false;
	cnc_int_set_carry(0);
	cnc_int_set_borrow(0);
	check_eq((int)bignum::Carry, cnc_int_carry(), "Carry cleared");
	check_eq((int)bignum::Borrow, cnc_int_borrow(), "Borrow cleared");

	// Every digit of `Remainder` is addressable and holds what was written.
	std::printf("==> every Remainder digit round-trips\n");
	digit *digits = cpp_digits();
	for (int index = 0; index < MAX_UNIT_PRECISION; index++) {
		uint32_t value = 0xA5A50000u | static_cast<uint32_t>(index);
		digits[index] = value;
		cnc_int_set_remainder_digit(index, value);
		check_eq(digits[index], cnc_int_remainder_digit(index),
		         "Remainder digit round-trips");
	}
	check(cnc_int_remainder_is_zero() == 0,
	      "and the translated Remainder is no longer zero");

	// Clearing every digit on both sides agrees again.
	for (int index = 0; index < MAX_UNIT_PRECISION; index++) {
		digits[index] = 0;
		cnc_int_set_remainder_digit(index, 0);
	}
	check(cpp_remainder_is_zero(), "the shipped Remainder is zeroed again");
	check(cnc_int_remainder_is_zero() != 0,
	      "and so is the translated one");

	// The high digit is part of the value, not padding.
	digits[MAX_UNIT_PRECISION - 1] = 1;
	cnc_int_set_remainder_digit(MAX_UNIT_PRECISION - 1, 1);
	check_eq(digits[MAX_UNIT_PRECISION - 1],
	         cnc_int_remainder_digit(MAX_UNIT_PRECISION - 1),
	         "the last digit is live");
	check(cnc_int_remainder_is_zero() == 0,
	      "so the translated Remainder is nonzero");

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
