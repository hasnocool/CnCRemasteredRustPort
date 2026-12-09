// Differential test: PKey from REDALERT/PK.CPP vs the cpp2rust translation.
//
// PK.CPP is 65 own live lines: the key class and its two block loops. The
// closure is pk.cpp, int.cpp (the Int<64> template statics), mp.cpp (the
// long-precision engine) and straw.cpp (XMP_Randomize calls Straw::Get).
//
// Layers compared:
//
//   1. The key geometry: plain/cipher block sizes, Block_Count, Fast_Exponent.
//   2. The DER encode/decode pair, byte for byte, including the null-buffer
//      guard in Encode_Modulus / Encode_Exponent.
//   3. The RSA block protocol: encrypting a plaintext block with the fast key
//      must produce the same ciphertext on both sides, the slow key must
//      decrypt it back, and a partial trailing block must be left unprocessed
//      (the shipped loops only run while a whole block is available).
//   4. Decode_Modulus re-derives the block size; PKey::Generate is the no-op
//      the `#if (0)` body compiles to.
//
// The key pair is a fixed 128-bit RSA pair: `PKey::Generate` is compiled out
// of the shipped source (`PK.CPP:245-320`), so a serialized key is the only
// way in. The modulus is a whole number of bytes because the shipped block
// sizes are `(BitPrecision-1)/8` and `+1`: a modulus that is not a byte
// multiple has its ciphertext truncated by a byte on decryption, so the pair
// only round-trips when the modulus fills whole bytes.
//
// Build/run:
//
//   cargo build --release -p cnc_pk --manifest-path rust/Cargo.toml
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/pk \
//     cpp/harness/pk_diff.cpp \
//     cpp/extracted/pk/pk.cpp cpp/extracted/pk/int.cpp \
//     cpp/extracted/pk/mp.cpp cpp/extracted/pk/straw.cpp \
//     rust/target/release/libcnc_pk.a -lpthread -ldl -lm -o /tmp/cnc_pk_diff
//   /tmp/cnc_pk_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "pk.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_pk_pkey_new();
void *cnc_pk_pkey_create(void const *exponent, int32_t exponent_len,
                         void const *modulus, int32_t modulus_len);
void cnc_pk_pkey_destroy(void *handle);
uint32_t cnc_pk_pkey_fast_exponent();
int32_t cnc_pk_pkey_plain_block_size(void const *handle);
int32_t cnc_pk_pkey_crypt_block_size(void const *handle);
int32_t cnc_pk_pkey_block_count(void const *handle, int32_t length);
int32_t cnc_pk_pkey_encrypt(void const *handle, void const *src, int32_t slen, void *dest);
int32_t cnc_pk_pkey_decrypt(void const *handle, void const *src, int32_t slen, void *dest);
int32_t cnc_pk_pkey_encode_modulus(void const *handle, void *dest, int32_t capacity);
int32_t cnc_pk_pkey_encode_exponent(void const *handle, void *dest, int32_t capacity);
void cnc_pk_pkey_decode_modulus(void *handle, void const *der);
void cnc_pk_pkey_decode_exponent(void *handle, void const *der);
void cnc_pk_pkey_generate(int32_t bits, void *fast, void *slow);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

// A 128-bit RSA key pair: e = 65537, d computed from two 64-bit primes. The
// modulus is a whole number of bytes on purpose (see the header comment).
unsigned char const modulus_der[] = {2,17,0,167,181,247,119,100,99,11,240,161,71,57,244,129,119,89,175};
unsigned char const fast_exponent_der[] = {2,3,1,0,1};
unsigned char const slow_exponent_der[] = {2,16,56,119,170,52,198,214,26,132,133,30,53,85,127,14,216,33};

// 32 bytes: two whole 15-byte plaintext blocks and a two-byte remainder,
// which is exactly the case the block loops must leave alone.
uint8_t const payload[32] = {
	0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
	0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
	'T', 'h', 'e', ' ', 'q', 'u', 'i', 'c',
	'k', ' ', 'b', 'r', 'o', 'w', 'n', ' ',
};

void *rust_key(unsigned char const *exp, int explen,
               unsigned char const *mod, int modlen) {
	return cnc_pk_pkey_create(exp, explen, mod, modlen);
}

} // namespace

int main() {
	std::printf("PKey differential test (original C++ vs translated Rust)\n");

	PKey cpp_fast(fast_exponent_der, modulus_der);
	PKey cpp_slow(slow_exponent_der, modulus_der);
	void *rust_fast = rust_key(fast_exponent_der, sizeof(fast_exponent_der),
	                           modulus_der, sizeof(modulus_der));
	void *rust_slow = rust_key(slow_exponent_der, sizeof(slow_exponent_der),
	                           modulus_der, sizeof(modulus_der));

	int index = 0;

	// ---------------------------------------------------------------
	// 1. Key geometry.
	// ---------------------------------------------------------------
	int cplain = cpp_fast.Plain_Block_Size();
	int ccrypt = cpp_fast.Crypt_Block_Size();
	check(cplain == 15 && ccrypt == 16, "shipped block sizes", index);
	check(cplain == cnc_pk_pkey_plain_block_size(rust_fast),
	      "plain block size identical", index);
	check(ccrypt == cnc_pk_pkey_crypt_block_size(rust_fast),
	      "crypt block size identical", index);
	check(cnc_pk_pkey_plain_block_size(rust_slow) == cplain,
	      "mate key reports the same plain size", index);
	check(cnc_pk_pkey_crypt_block_size(rust_slow) == ccrypt,
	      "mate key reports the same crypt size", index);
	check(cpp_fast.Fast_Exponent() == cnc_pk_pkey_fast_exponent(),
	      "Fast_Exponent identical", index);
	check(cnc_pk_pkey_fast_exponent() == 65537u, "Fast_Exponent is 65537", index);
	check(cpp_fast.Block_Count(56) == 4, "Block_Count(56) is four blocks", index);
	check(cpp_fast.Block_Count(56) == cnc_pk_pkey_block_count(rust_fast, 56),
	      "Block_Count identical", index);
	check(cpp_fast.Block_Count(1) == cnc_pk_pkey_block_count(rust_fast, 1),
	      "Block_Count of a short buffer identical", index);
	index++;

	// ---------------------------------------------------------------
	// 2. DER encode / decode.
	// ---------------------------------------------------------------
	unsigned char cmod[64], cexp[64], rmod[64], rexp[64];
	std::memset(cmod, 0xEE, sizeof(cmod));
	std::memset(cexp, 0xEE, sizeof(cexp));
	std::memset(rmod, 0xEE, sizeof(rmod));
	std::memset(rexp, 0xEE, sizeof(rexp));
	int cmodn = cpp_fast.Encode_Modulus(cmod);
	int cexpn = cpp_fast.Encode_Exponent(cexp);
	int rmodn = cnc_pk_pkey_encode_modulus(rust_fast, rmod, sizeof(rmod));
	int rexpn = cnc_pk_pkey_encode_exponent(rust_fast, rexp, sizeof(rexp));
	check(cmodn == (int)sizeof(modulus_der), "modulus DER length", index);
	check(cexpn == (int)sizeof(fast_exponent_der), "fast exponent DER length", index);
	check(cmodn == rmodn && std::memcmp(cmod, rmod, cmodn) == 0,
	      "modulus DER identical", index);
	check(cexpn == rexpn && std::memcmp(cexp, rexp, cexpn) == 0,
	      "fast exponent DER identical", index);
	check(cmodn == rmodn && std::memcmp(cmod, modulus_der, cmodn) == 0,
	      "modulus DER is the input encoding", index);

	// The slow key's exponent is the private half.
	int cslowexpn = cpp_slow.Encode_Exponent(cexp);
	int rslowexpn = cnc_pk_pkey_encode_exponent(rust_slow, rexp, sizeof(rexp));
	check(cslowexpn == (int)sizeof(slow_exponent_der), "slow exponent DER length", index);
	check(cslowexpn == rslowexpn && std::memcmp(cexp, rexp, cslowexpn) == 0,
	      "slow exponent DER identical", index);

	// The null-buffer guard: both return 0 and write nothing.
	check(cpp_fast.Encode_Modulus(NULL) == 0, "null modulus buffer returns 0", index);
	check(cnc_pk_pkey_encode_modulus(rust_fast, NULL, 0) == 0,
	      "null modulus buffer returns 0 on the Rust side", index);
	check(cpp_fast.Encode_Exponent(NULL) == 0, "null exponent buffer returns 0", index);
	check(cnc_pk_pkey_encode_exponent(rust_fast, NULL, 0) == 0,
	      "null exponent buffer returns 0 on the Rust side", index);
	index++;

	// Decode the encodings back into fresh keys; the geometry must survive.
	PKey cpp_dec;
	void *rust_dec = rust_key(fast_exponent_der, sizeof(fast_exponent_der),
	                          modulus_der, sizeof(modulus_der));
	cpp_dec.Decode_Modulus(cmod);
	cpp_dec.Decode_Exponent(cexp);
	cnc_pk_pkey_decode_modulus(rust_dec, cmod);
	cnc_pk_pkey_decode_exponent(rust_dec, cexp);
	check(cpp_dec.Plain_Block_Size() == cplain, "decoded plain block size", index);
	check(cnc_pk_pkey_plain_block_size(rust_dec) == cplain,
	      "decoded plain block size identical", index);
	check(cpp_dec.Crypt_Block_Size() == cnc_pk_pkey_crypt_block_size(rust_dec),
	      "decoded crypt block size identical", index);
	index++;

	// A default key has no modulus until one is decoded into it.
	PKey cpp_zero;
	void *rust_zero = cnc_pk_pkey_new();
	check(cpp_zero.Plain_Block_Size() == 0, "default key has no block size", index);
	check(cpp_zero.Plain_Block_Size() == cnc_pk_pkey_plain_block_size(rust_zero),
	      "default key block size is zero on the Rust side", index);
	index++;

	// ---------------------------------------------------------------
	// 3. The block protocol.
	// ---------------------------------------------------------------
	for (int block = 0; block < 2; block++) {
		uint8_t plain[16];
		std::memset(plain, 0, sizeof(plain));
		for (int i = 0; i < cplain; i++) plain[i] = (uint8_t)(payload[i] ^ (block * 0x5a));

		uint8_t cout[64], rout[64];
		std::memset(cout, 0xEE, sizeof(cout));
		std::memset(rout, 0xEE, sizeof(rout));
		int cn = cpp_fast.Encrypt(plain, cplain, cout);
		int rn = cnc_pk_pkey_encrypt(rust_fast, plain, cplain, rout);
		check(cn == rn && cn == ccrypt, "encrypted length matches", index);
		check(std::memcmp(cout, rout, cn) == 0, "ciphertext identical", index);
		check(std::memcmp(cout, plain, cn) != 0, "ciphertext differs from plaintext", index);
		index++;

		uint8_t cback[64], rback[64];
		std::memset(cback, 0xEE, sizeof(cback));
		std::memset(rback, 0xEE, sizeof(rback));
		cn = cpp_slow.Decrypt(cout, ccrypt, cback);
		rn = cnc_pk_pkey_decrypt(rust_slow, cout, ccrypt, rback);
		check(cn == rn && cn == cplain, "decrypted length matches", index);
		check(std::memcmp(cback, rback, cn) == 0, "plaintext recovered identically", index);
		check(std::memcmp(cback, plain, cplain) == 0, "plaintext recovered exactly", index);
		index++;
	}

	// Two whole blocks and a one-byte remainder: the remainder is dropped.
	uint8_t cout[128], rout[128];
	std::memset(cout, 0xEE, sizeof(cout));
	std::memset(rout, 0xEE, sizeof(rout));
	int cn = cpp_fast.Encrypt(payload, sizeof(payload), cout);
	int rn = cnc_pk_pkey_encrypt(rust_fast, payload, sizeof(payload), rout);
	check(cn == rn && cn == 2 * ccrypt, "multi-block length drops the remainder", index);
	check(std::memcmp(cout, rout, cn) == 0, "multi-block ciphertext identical", index);
	index++;

	// Decrypt the two whole blocks back with the slow key.
	uint8_t cback[128], rback[128];
	std::memset(cback, 0xEE, sizeof(cback));
	std::memset(rback, 0xEE, sizeof(rback));
	cn = cpp_slow.Decrypt(cout, 2 * ccrypt, cback);
	rn = cnc_pk_pkey_decrypt(rust_slow, cout, 2 * ccrypt, rback);
	check(cn == rn && cn == 2 * cplain, "multi-block decrypt length", index);
	check(std::memcmp(cback, rback, cn) == 0, "multi-block plaintext identical", index);
	check(std::memcmp(cback, payload, cn) == 0, "multi-block plaintext is the payload", index);
	index++;

	// A buffer shorter than one block is not processed at all.
	uint8_t cpartial[64], rpartial[64];
	std::memset(cpartial, 0xEE, sizeof(cpartial));
	std::memset(rpartial, 0xEE, sizeof(rpartial));
	cn = cpp_fast.Encrypt(payload, cplain - 1, cpartial);
	rn = cnc_pk_pkey_encrypt(rust_fast, payload, cplain - 1, rpartial);
	check(cn == 0 && rn == 0, "partial block returns zero", index);
	check(cpartial[0] == 0xEE && rpartial[0] == 0xEE, "partial block writes nothing", index);
	index++;

	// ---------------------------------------------------------------
	// 4. Generate is the compiled-out no-op.
	// ---------------------------------------------------------------
	PKey cpp_a, cpp_b;
	Straw cpp_random;
	PKey::Generate(cpp_random, 128, cpp_a, cpp_b);
	check(cpp_a.Plain_Block_Size() == 0 && cpp_b.Plain_Block_Size() == 0,
	      "Generate leaves the C++ keys untouched", index);

	void *rust_a = cnc_pk_pkey_new();
	void *rust_b = cnc_pk_pkey_new();
	cnc_pk_pkey_generate(128, rust_a, rust_b);
	check(cnc_pk_pkey_plain_block_size(rust_a) == cpp_a.Plain_Block_Size() &&
	      cnc_pk_pkey_crypt_block_size(rust_b) == cpp_b.Crypt_Block_Size(),
	      "Generate leaves the Rust keys untouched", index);
	check(cpp_a.Plain_Block_Size() == cnc_pk_pkey_plain_block_size(rust_a) &&
	      cpp_b.Plain_Block_Size() == cnc_pk_pkey_plain_block_size(rust_b),
	      "Generate is a no-op on both sides", index);
	index++;

	// Release the Rust side.
	cnc_pk_pkey_destroy(rust_fast);
	cnc_pk_pkey_destroy(rust_slow);
	cnc_pk_pkey_destroy(rust_dec);
	cnc_pk_pkey_destroy(rust_zero);
	cnc_pk_pkey_destroy(rust_a);
	cnc_pk_pkey_destroy(rust_b);

	std::printf("  %d check groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
