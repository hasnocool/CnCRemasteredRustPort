// Differential test: the MP routines from REDALERT/MP.CPP vs the cpp2rust
// translation.
//
// `MP.CPP` is the big-number library the public-key pipe uses. The reference is
// the prepared extraction in cpp/extracted/mp; the closure includes straw.cpp
// because `Straw::Get_From` is defined there and only declared in straw.h.
//
// Every `XMP_*` function is reachable through the generated C ABI
// (`cnc_mp_xmp_*`, written by tools/gen_mp_abi.py), so the harness drives both
// sides with the same inputs and compares the outputs directly.
//
// Two documented exclusions, both properties of the ORIGINAL code on a
// 64-bit-digit build, not of the translation:
//
// * `XMP_Is_Small_Prime` passes `&candidate` to `bsearch` but its comparator
//   dereferences the key as `unsigned short *`, so it compares bits of the
//   pointer, not the value. The outcome depends on stack addresses that differ
//   between the C++ and Rust processes, so it is not differentially testable.
//   The translation faithfully reproduces the comparator; the unit tests pin
//   the consequences.
// * The modular family (`XMP_Prepare_Modulus` and everything that calls it)
//   reads `_scratch_modulus[sub_precision - 2]`, which is one digit *before*
//   the array when the modulus has significance 1 (value < 2^64). Defined
//   garbage in C++, a bounds-checked panic in Rust. Cases below use moduli of
//   significance >= 2, where both sides run the real algorithm -- which, with
//   64-bit digits, walks only the low 32 bits of each digit. The two sides
//   therefore agree with each other and disagree with schoolbook arithmetic;
//   that agreement is what the translation must reproduce.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "mp.h"
#include "straw.h"

// C ABI of the Rust translation (tools/gen_mp_abi.py).
extern "C" {
int32_t cnc_mp_xmp_digits_to_bits_1(int32_t digits);
int32_t cnc_mp_xmp_bits_to_digits_2(int32_t bits);
uint64_t cnc_mp_xmp_bits_to_mask_3(int32_t bits);
bool cnc_mp_xmp_is_negative_4(uint64_t const *r, int32_t precision);
bool cnc_mp_xmp_test_eq_int_5(uint64_t const *r, int32_t i, int32_t p);
void cnc_mp_xmp_set_bit_7(uint64_t *r, uint32_t bit);
bool cnc_mp_xmp_test_bit_8(uint64_t const *r, uint32_t bit);
int32_t cnc_mp_xmp_der_length_encode_10(uint64_t length, uint8_t *output);
int32_t cnc_mp_xmp_der_encode_11(uint64_t const *from, uint8_t *output, int32_t precision);
void cnc_mp_xmp_der_decode_13(uint64_t *result, uint8_t const *input, int32_t precision);
uint32_t cnc_mp_xmp_encode_15(uint8_t *to, uint32_t tobytes, uint64_t const *from, int32_t precision);
uint32_t cnc_mp_xmp_encode_12(uint8_t *to, uint64_t const *from, int32_t precision);
void cnc_mp_xmp_signed_decode_14(uint64_t *result, uint8_t const *from, int32_t frombytes, int32_t precision);
void cnc_mp_xmp_unsigned_decode_16(uint64_t *result, uint8_t const *from, int32_t frombytes, int32_t precision);
int32_t cnc_mp_xmp_significance_6(uint64_t const *number, int32_t precision);
void cnc_mp_xmp_inc_17(uint64_t *number, int32_t precision);
void cnc_mp_xmp_dec_18(uint64_t *number, int32_t precision);
void cnc_mp_xmp_neg_19(uint64_t *number, int32_t precision);
void cnc_mp_xmp_abs_21(uint64_t *number, int32_t precision);
void cnc_mp_xmp_shift_right_bits_22(uint64_t *number, int32_t bits, int32_t precision);
void cnc_mp_xmp_shift_left_bits_23(uint64_t *number, int32_t bits, int32_t precision);
bool cnc_mp_xmp_rotate_left_24(uint64_t *number, bool carry, int32_t precision);
void cnc_mp_xmp_not_20(uint64_t *number, int32_t precision);
void cnc_mp_xmp_init_25(uint64_t *number, uint64_t value, int32_t precision);
uint32_t cnc_mp_xmp_count_bits_26(uint64_t const *number, int32_t precision);
int32_t cnc_mp_xmp_count_bytes_27(uint64_t const *number, int32_t precision);
void cnc_mp_xmp_move_28(uint64_t *dest, uint64_t const *source, int32_t precision);
int32_t cnc_mp_xmp_compare_29(uint64_t const *l, uint64_t const *r, int32_t precision);
bool cnc_mp_xmp_add_30(uint64_t *result, uint64_t const *l, uint64_t const *r, bool carry, int32_t precision);
bool cnc_mp_xmp_add_int_31(uint64_t *result, uint64_t const *l, uint64_t r, bool carry, int32_t precision);
bool cnc_mp_xmp_sub_32(uint64_t *result, uint64_t const *l, uint64_t const *r, bool borrow, int32_t precision);
bool cnc_mp_xmp_sub_int_33(uint64_t *result, uint64_t const *l, uint16_t r, bool borrow, int32_t precision);
int32_t cnc_mp_xmp_unsigned_mult_34(uint64_t *prod, uint64_t const *a, uint64_t const *b, int32_t precision);
int32_t cnc_mp_xmp_unsigned_mult_int_35(uint64_t *prod, uint64_t const *a, int16_t b, int32_t precision);
int32_t cnc_mp_xmp_signed_mult_int_36(uint64_t *prod, uint64_t const *a, int16_t b, int32_t precision);
int32_t cnc_mp_xmp_signed_mult_37(uint64_t *prod, uint64_t const *a, uint64_t const *b, int32_t precision);
int32_t cnc_mp_xmp_unsigned_div_int_38(uint64_t *quotient, uint64_t const *dividend, uint16_t divisor, int32_t precision);
int32_t cnc_mp_xmp_unsigned_div_39(uint64_t *remainder, uint64_t *quotient, uint64_t const *dividend, uint64_t const *divisor, int32_t precision);
void cnc_mp_xmp_signed_div_40(uint64_t *remainder, uint64_t *quotient, uint64_t const *dividend, uint64_t const *divisor, int32_t precision);
void cnc_mp_xmp_inverse_a_mod_b_41(uint64_t *result, uint64_t const *number, uint64_t const *modulus, int32_t precision);
int32_t cnc_mp_xmp_reciprocal_42(uint64_t *quotient, uint64_t const *divisor, int32_t precision);
void cnc_mp_xmp_decode_ascii_43(char const *str, uint64_t *mpn, int32_t precision);
int32_t cnc_mp_xmp_prepare_modulus_57(uint64_t const *n_modulus, int32_t precision);
int32_t cnc_mp_xmp_mod_mult_58(uint64_t *prod, uint64_t const *a, uint64_t const *b, int32_t precision);
void cnc_mp_xmp_mod_mult_clear_60(int32_t precision);
int32_t cnc_mp_xmp_exponent_mod_61(uint64_t *expout, uint64_t const *expin, uint64_t const *exponent, uint64_t const *modulus, int32_t precision);
bool cnc_mp_xmp_is_small_prime_64(uint64_t const *candidate, int32_t precision);
bool cnc_mp_xmp_small_divisors_test_65(uint64_t const *candidate, int32_t precision);
bool cnc_mp_xmp_fermat_test_66(uint64_t const *candidate, uint32_t rounds, int32_t precision);
bool cnc_mp_xmp_rabin_miller_test_67(void *rng, uint64_t const *w, int32_t rounds, int32_t precision);
void cnc_mp_xmp_randomize_69(uint64_t *result, void *rng, int32_t total_bits, int32_t precision);
bool cnc_mp_xmp_is_prime_70(uint64_t const *prime, int32_t precision);
void *cnc_mp_straw_create();
void cnc_mp_straw_destroy(void *handle);
void cnc_mp_straw_get_from(void *this_straw, void *pipe);
}

namespace {

int failures = 0;
int checks = 0;

// The C++ `digit` type is `unsigned long`, 64-bit on this host, which
// matches the Rust ABI's `u64`. mp.h spells the name as a macro, so
// this harness uses a distinct alias.
typedef uint64_t mp_digit;

} // namespace

// `XMP_Prepare_Modulus` is defined in mp.cpp but not declared in mp.h.
int XMP_Prepare_Modulus(mp_digit const *n_modulus, int precision);

namespace {

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

int const kPrecisions[] = {1, 2, 4, 8};

// A deterministic LCG so both sides see identical operands.
uint32_t lcg_state = 0x12345678u;
uint32_t lcg() {
	lcg_state = lcg_state * 1103515245u + 12345u;
	return lcg_state;
}
mp_digit lcg_digit() {
	return ((mp_digit)lcg() << 32) | (mp_digit)lcg();
}

// Fill `v` with `nd` pseudo-random digits (zero above, so significance and
// the chunk-walking paths see well-defined memory).
void fill(std::vector<mp_digit> &v, int nd) {
	std::fill(v.begin(), v.end(), (mp_digit)0);
	for (int i = 0; i < nd && i < (int)v.size(); i++) v[i] = lcg_digit();
}

// Compare `cpp` against `rust` over the full MAX_UNIT_PRECISION range, so
// scratch beyond `precision` is checked too (the original scribbles there).
void check_digits(mp_digit const *cpp, mp_digit const *rust, int digits,
	char const *what, int index) {
	check(std::memcmp(cpp, rust, digits * sizeof(mp_digit)) == 0, what, index);
}

} // namespace

int main() {
	std::printf("MP differential test (original C++ vs translated Rust)\n");

	// ---- The bit/digit conversions and DER helpers (exact on both sides). ----
	int index = 0;
	for (int d = 0; d <= 80; d++) {
		check(cnc_mp_xmp_digits_to_bits_1(d) == XMP_Digits_To_Bits(d), "digits to bits", index);
		check(cnc_mp_xmp_bits_to_digits_2(d) == XMP_Bits_To_Digits(d), "bits to digits", index);
		check(cnc_mp_xmp_bits_to_mask_3(d) == (uint64_t)XMP_Bits_To_Mask(d), "bits to mask", index);
		index++;
	}
	for (unsigned long len : {0ul, 1ul, 127ul, 128ul, 255ul, 256ul, 65535ul, 1000000ul}) {
		uint8_t a[16] = {0}, b[16] = {0};
		int na = XMP_DER_Length_Encode(len, a);
		int nb = cnc_mp_xmp_der_length_encode_10(len, b);
		// Only the header bytes are written; compare those.
		check(na == nb && (na <= 0 || std::memcmp(a, b, (size_t)na) == 0),
			"der length encode", index);
		index++;
	}
	std::printf("  %d conversion cases  ok\n", index); std::fflush(stdout);

	// ---- Encode/decode round trips through both sides. ----
	index = 0;
	for (int precision : kPrecisions) {
		for (int t = 0; t < 8; t++) {
			std::vector<mp_digit> v(MAX_UNIT_PRECISION, 0);
			fill(v, precision);
			if (t % 3 == 0) v[precision - 1] |= 0x8000000000000000ull; // force negative

			// DER encode -> decode.
			std::vector<uint8_t> der_c(1024, 0), der_r(1024, 0);
			int nc = XMP_DER_Encode(v.data(), der_c.data(), precision);
			int nr = cnc_mp_xmp_der_encode_11(v.data(), der_r.data(), precision);
			check(nc == nr && std::memcmp(der_c.data(), der_r.data(), nc) == 0,
				"der encode", index);
			std::vector<mp_digit> back_c(MAX_UNIT_PRECISION, 0xEE), back_r(MAX_UNIT_PRECISION, 0xEE);
			XMP_DER_Decode(back_c.data(), der_c.data(), precision);
			cnc_mp_xmp_der_decode_13(back_r.data(), der_r.data(), precision);
			check(back_c == back_r, "der decode", index);
			index++;

			// Byte encode at fixed widths -> unsigned decode. The decode
			// width must fit within precision digits: XMP_Unsigned_Decode
			// fills downward from result[precision] and writes below result[0]
			// when frombytes > precision * 8, on both sides.
			unsigned const widths[] = {4u, 8u, 16u, 32u};
			for (unsigned tobytes : widths) {
				if (tobytes > (unsigned)precision * sizeof(mp_digit)) continue;
				std::vector<uint8_t> enc_c(tobytes + 8, 0), enc_r(tobytes + 8, 0);
				unsigned wc = XMP_Encode(enc_c.data(), tobytes, v.data(), precision);
				unsigned wr = cnc_mp_xmp_encode_15(enc_r.data(), tobytes, v.data(), precision);
				check(wc == wr && std::memcmp(enc_c.data(), enc_r.data(), tobytes) == 0,
					"encode fixed width", index);
				std::vector<mp_digit> dec_c(MAX_UNIT_PRECISION, 0xEE), dec_r(MAX_UNIT_PRECISION, 0xEE);
				XMP_Unsigned_Decode(dec_c.data(), enc_c.data(), (int)tobytes, precision);
				cnc_mp_xmp_unsigned_decode_16(dec_r.data(), enc_r.data(), (int)tobytes, precision);
				check(dec_c == dec_r, "unsigned decode", index);
				index++;
			}
		}
	}
	std::printf("  %d encode/decode cases  ok\n", index); std::fflush(stdout);

	// ---- The register of unary/binary arithmetic, per precision. ----
	index = 0;
	for (int precision : kPrecisions) {
		for (int t = 0; t < 6; t++) {
			std::vector<mp_digit> a(MAX_UNIT_PRECISION, 0), b(MAX_UNIT_PRECISION, 0);
			fill(a, precision);
			fill(b, precision);
			if (t % 2 == 1 && precision >= 2) a[precision - 1] |= 0x8000000000000000ull;
			if (t == 5) std::fill(a.begin(), a.end(), (mp_digit)0), a[0] = t;

			std::vector<mp_digit> rc(MAX_UNIT_PRECISION, 0xEE), rr(MAX_UNIT_PRECISION, 0xEE);

			// Inc / Dec / Neg / Not / Abs.
			for (int op = 0; op < 5; op++) {
				std::copy(a.begin(), a.end(), rc.begin());
				std::copy(a.begin(), a.end(), rr.begin());
				switch (op) {
				case 0: XMP_Inc(rc.data(), precision); cnc_mp_xmp_inc_17(rr.data(), precision); break;
				case 1: XMP_Dec(rc.data(), precision); cnc_mp_xmp_dec_18(rr.data(), precision); break;
				case 2: XMP_Neg(rc.data(), precision); cnc_mp_xmp_neg_19(rr.data(), precision); break;
				case 3: XMP_Not(rc.data(), precision); cnc_mp_xmp_not_20(rr.data(), precision); break;
				case 4: XMP_Abs(rc.data(), precision); cnc_mp_xmp_abs_21(rr.data(), precision); break;
				}
				check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION,
					op == 0 ? "inc" : op == 1 ? "dec" : op == 2 ? "neg"
					: op == 3 ? "not" : "abs", index);
				index++;
			}

			// Shifts and rotates.
			int bits = (int)(lcg() % 100);
			std::copy(a.begin(), a.end(), rc.begin());
			std::copy(a.begin(), a.end(), rr.begin());
			XMP_Shift_Right_Bits(rc.data(), bits, precision);
			cnc_mp_xmp_shift_right_bits_22(rr.data(), bits, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "shift right", index);
			index++;
			std::copy(a.begin(), a.end(), rc.begin());
			std::copy(a.begin(), a.end(), rr.begin());
			XMP_Shift_Left_Bits(rc.data(), bits, precision);
			cnc_mp_xmp_shift_left_bits_23(rr.data(), bits, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "shift left", index);
			index++;
			std::copy(a.begin(), a.end(), rc.begin());
			std::copy(a.begin(), a.end(), rr.begin());
			bool cc = XMP_Rotate_Left(rc.data(), false, precision);
			bool cr = cnc_mp_xmp_rotate_left_24(rr.data(), false, precision);
			check(cc == cr, "rotate carry", index);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "rotate", index);
			index++;

			// Add / Add_Int / Sub / Sub_Int.
			XMP_Add(rc.data(), a.data(), b.data(), false, precision);
			cnc_mp_xmp_add_30(rr.data(), a.data(), b.data(), false, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "add", index);
			index++;
			XMP_Add_Int(rc.data(), a.data(), b[0], false, precision);
			cnc_mp_xmp_add_int_31(rr.data(), a.data(), b[0], false, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "add int", index);
			index++;
			XMP_Sub(rc.data(), a.data(), b.data(), false, precision);
			cnc_mp_xmp_sub_32(rr.data(), a.data(), b.data(), false, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "sub", index);
			index++;
			XMP_Sub_Int(rc.data(), a.data(), (unsigned short)b[0], false, precision);
			cnc_mp_xmp_sub_int_33(rr.data(), a.data(), (uint16_t)b[0], false, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "sub int", index);
			index++;

			// Multiplication, all three shapes.
			XMP_Unsigned_Mult(rc.data(), a.data(), b.data(), precision);
			cnc_mp_xmp_unsigned_mult_34(rr.data(), a.data(), b.data(), precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "unsigned mult", index);
			index++;
			XMP_Signed_Mult(rc.data(), a.data(), b.data(), precision);
			cnc_mp_xmp_signed_mult_37(rr.data(), a.data(), b.data(), precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "signed mult", index);
			index++;
			int16_t small = (int16_t)lcg();
			XMP_Unsigned_Mult_Int(rc.data(), a.data(), small, precision);
			cnc_mp_xmp_unsigned_mult_int_35(rr.data(), a.data(), small, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "unsigned mult int", index);
			index++;
			XMP_Signed_Mult_Int(rc.data(), a.data(), small, precision);
			cnc_mp_xmp_signed_mult_int_36(rr.data(), a.data(), small, precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "signed mult int", index);
			index++;

			// Division, all three shapes.
			XMP_Unsigned_Div_Int(rc.data(), a.data(), (unsigned short)b[0], precision);
			cnc_mp_xmp_unsigned_div_int_38(rr.data(), a.data(), (uint16_t)b[0], precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "unsigned div int", index);
			index++;
			XMP_Unsigned_Div(rc.data(), rc.data() + MAX_UNIT_PRECISION / 2, a.data(), b.data(), precision);
			cnc_mp_xmp_unsigned_div_39(rr.data(), rr.data() + MAX_UNIT_PRECISION / 2, a.data(), b.data(), precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "unsigned div rem", index);
			index++;
			XMP_Signed_Div(rc.data(), rc.data() + MAX_UNIT_PRECISION / 2, a.data(), b.data(), precision);
			cnc_mp_xmp_signed_div_40(rr.data(), rr.data() + MAX_UNIT_PRECISION / 2, a.data(), b.data(), precision);
			check_digits(rc.data(), rr.data(), MAX_UNIT_PRECISION, "signed div", index);
			index++;

			// Reciprocal of a significance-2 divisor.
			if (precision >= 2 && b[1] != 0) {
				XMP_Reciprocal(rc.data(), b.data(), 2);
				cnc_mp_xmp_reciprocal_42(rr.data(), b.data(), 2);
				check_digits(rc.data(), rr.data(), 4, "reciprocal", index);
				index++;
			}
		}
	}
	std::printf("  %d arithmetic cases  ok\n", index); std::fflush(stdout);

	// ---- Count/compare/significance over the same operands. ----
	index = 0;
	for (int precision : kPrecisions) {
		for (int t = 0; t < 6; t++) {
			std::vector<mp_digit> a(MAX_UNIT_PRECISION, 0), b(MAX_UNIT_PRECISION, 0);
			fill(a, precision);
			fill(b, precision);
			check(cnc_mp_xmp_count_bits_26(a.data(), precision)
				== XMP_Count_Bits(a.data(), precision), "count bits", index);
			check(cnc_mp_xmp_count_bytes_27(a.data(), precision)
				== XMP_Count_Bytes(a.data(), precision), "count bytes", index);
			check(cnc_mp_xmp_significance_6(a.data(), precision)
				== XMP_Significance(a.data(), precision), "significance", index);
			check(cnc_mp_xmp_compare_29(a.data(), b.data(), precision)
				== XMP_Compare(a.data(), b.data(), precision), "compare", index);
			check(cnc_mp_xmp_test_eq_int_5(a.data(), (int)a[0], precision)
				== (XMP_Test_Eq_Int(a.data(), (int)a[0], precision) != 0), "test eq int", index);
			index++;
		}
	}
	std::printf("  %d count/compare cases  ok\n", index); std::fflush(stdout);

	// ---- The modular family, at significance >= 2 moduli only. ----
	//
	// Two reference-driven restrictions, both properties of the original on a
	// 64-bit-digit build: the operands stay at most 32 bits wide (the modular
	// family walks them in 16-bit sub-units, so wider values make the division
	// behind XMP_Inverse_A_Mod_B's Euclid loop diverge -- on the C++ side
	// too), and exponents stay small. Moduli keep a non-zero second digit so
	// XMP_Prepare_Modulus stays inside its scratch array.
	index = 0;
	{
		struct ModCase { uint32_t a, e, m_lo, m_hi; };
		ModCase const cases[] = {
			{5, 2, 3, 1},      // inv(5) and exmod bases against 2^64+3
			{3, 5, 13, 1},     // 2^64+13
			{7, 20, 15, 1},
			{0xFFFFFFFBu, 3, 0x101, 1},
		};
		for (ModCase const &c : cases) {
			std::vector<mp_digit> a(MAX_UNIT_PRECISION, 0), m(MAX_UNIT_PRECISION, 0);
			std::vector<mp_digit> e(MAX_UNIT_PRECISION, 0);
			a[0] = c.a; e[0] = c.e; m[0] = c.m_lo; m[1] = c.m_hi;
			int const precision = 2;

			std::vector<mp_digit> rc(MAX_UNIT_PRECISION, 0xEE), rr(MAX_UNIT_PRECISION, 0xEE);

			// exponent_mod.
			xmp_exponent_mod(rc.data(), a.data(), e.data(), m.data(), precision);
			cnc_mp_xmp_exponent_mod_61(rr.data(), a.data(), e.data(), m.data(), precision);
			check_digits(rc.data(), rr.data(), precision, "exponent mod", index);
			index++;

			// Inverse.
			XMP_Inverse_A_Mod_B(rc.data(), a.data(), m.data(), precision);
			cnc_mp_xmp_inverse_a_mod_b_41(rr.data(), a.data(), m.data(), precision);
			check_digits(rc.data(), rr.data(), precision, "inverse a mod b", index);
			index++;

			// Prepare_Modulus + Mod_Mult.
			check(cnc_mp_xmp_prepare_modulus_57(m.data(), precision)
				== XMP_Prepare_Modulus(m.data(), precision), "prepare modulus", index);
			index++;
			XMP_Mod_Mult(rc.data(), a.data(), m.data(), precision);
			cnc_mp_xmp_mod_mult_58(rr.data(), a.data(), m.data(), precision);
			check_digits(rc.data(), rr.data(), precision, "mod mult", index);
			index++;
			XMP_Mod_Mult_Clear(precision);
			cnc_mp_xmp_mod_mult_clear_60(precision);
		}
	}
	std::printf("  %d modular cases  ok\n", index); std::fflush(stdout);

	// ---- Primality. Is_Small_Prime is excluded -- see the header note. ----
	index = 0;
	for (int precision : kPrecisions) {
		if (precision < 2) continue;
		// 2^65 + 13: significance 2, composite (small divisor 3).
		std::vector<mp_digit> w(MAX_UNIT_PRECISION, 0);
		w[0] = 13; w[1] = 2;
		check(cnc_mp_xmp_small_divisors_test_65(w.data(), precision)
			== (XMP_Small_Divisors_Test(w.data(), precision) != 0), "small divisors", index);
		check(cnc_mp_xmp_fermat_test_66(w.data(), 1, precision)
			== (XMP_Fermat_Test(w.data(), 1, precision) != 0), "fermat", index);
		check(cnc_mp_xmp_is_prime_70(w.data(), precision)
			== (XMP_Is_Prime(w.data(), precision) != 0), "is prime composite", index);
		index++;

		// A significance-2 candidate with no small divisors.
		w[0] = 0x83; w[1] = 2;
		check(cnc_mp_xmp_small_divisors_test_65(w.data(), precision)
			== (XMP_Small_Divisors_Test(w.data(), precision) != 0), "small divisors prime", index);
		check(cnc_mp_xmp_fermat_test_66(w.data(), 2, precision)
			== (XMP_Fermat_Test(w.data(), 2, precision) != 0), "fermat prime", index);
		check(cnc_mp_xmp_is_prime_70(w.data(), precision)
			== (XMP_Is_Prime(w.data(), precision) != 0), "is prime", index);
		index++;

		// Small values: 2 dies on the even check, 9 and 101 on the small
		// divisors -- both before any out-of-bounds read.
		for (mp_digit v : {(mp_digit)2, (mp_digit)9, (mp_digit)101}) {
			std::vector<mp_digit> small(MAX_UNIT_PRECISION, 0);
			small[0] = v;
			check(cnc_mp_xmp_is_prime_70(small.data(), precision)
				== (XMP_Is_Prime(small.data(), precision) != 0), "is prime small", index);
			index++;
		}
	}
	std::printf("  %d primality cases  ok\n", index); std::fflush(stdout);

	// ---- The Straw-taking entry points with a bare straw: Get returns 0 at
	// the end of an empty chain, so Randomize fills zeros and Rabin-Miller
	// computes over them -- identical on both sides. ----
	index = 0;
	{
		Straw rng;
		void *rust_rng = cnc_mp_straw_create();

		std::vector<mp_digit> w(MAX_UNIT_PRECISION, 0);
		w[0] = 13; w[1] = 2; // significance 2, so no out-of-bounds read

		std::vector<mp_digit> rc(MAX_UNIT_PRECISION, 0xEE), rr(MAX_UNIT_PRECISION, 0xEE);
		XMP_Randomize(rc.data(), rng, 64, 2);
		cnc_mp_xmp_randomize_69(rr.data(), rust_rng, 64, 2);
		check_digits(rc.data(), rr.data(), 2, "randomize bare straw", index);
		index++;

		check(cnc_mp_xmp_rabin_miller_test_67(rust_rng, w.data(), 2, 2)
			== (XMP_Rabin_Miller_Test(rng, w.data(), 2, 2) != 0), "rabin miller bare straw", index);
		index++;

		// Chained bare straws behave the same: Get walks and returns 0.
		Straw rng2;
		void *rust_rng2 = cnc_mp_straw_create();
		rng.Get_From(&rng2);
		cnc_mp_straw_get_from(rust_rng, rust_rng2);
		std::fill(rc.begin(), rc.end(), (mp_digit)0xEE);
		std::fill(rr.begin(), rr.end(), (mp_digit)0xEE);
		XMP_Randomize(rc.data(), rng, 64, 2);
		cnc_mp_xmp_randomize_69(rr.data(), rust_rng, 64, 2);
		check_digits(rc.data(), rr.data(), 2, "randomize chained straw", index);
		index++;
		check(cnc_mp_xmp_rabin_miller_test_67(rust_rng, w.data(), 2, 2)
			== (XMP_Rabin_Miller_Test(rng, w.data(), 2, 2) != 0), "rabin miller chained straw", index);
		index++;

		cnc_mp_straw_destroy(rust_rng);
		cnc_mp_straw_destroy(rust_rng2);
	}
	std::printf("  %d straw cases  ok\n", index); std::fflush(stdout);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
