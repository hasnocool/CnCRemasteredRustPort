// Differential test: PKStraw / PKey from REDALERT/PKSTRAW.CPP, PK.CPP and
// MP.CPP vs the cpp2rust translation.
//
// Three layers are compared:
//
//   1. `PKey` block sizes and the RSA block protocol itself -- encrypting a
//      plaintext block with the fast key must produce the same ciphertext on
//      both sides, and the slow key must decrypt it back.
//   2. The key exchange: a `PKStraw` in ENCRYPT mode emits the wrapped session
//      key as its first `Crypt_Block_Size` bytes, drawn from a `RandomStraw`
//      both sides seed identically.
//   3. The payload: everything after those bytes is blowfish-crypted, and a
//      `PKStraw` in DECRYPT mode with the slow key must recover the plaintext
//      byte for byte on both sides.
//
// `PKey::Generate` is compiled out in the shipped source (`#if (0)`), so the
// key pair is a fixed one, DER-encoded, exactly the shape a serialized key
// arrives in.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "pk.h"
#include <algorithm>
#include "pkstraw.h"
#include "rndstraw.h"


// C ABI of the Rust translation.
extern "C" {
void *cnc_pkstraw_create_encrypt(void *rnd);
void *cnc_pkstraw_create_decrypt(void *rnd);
void cnc_pkstraw_destroy(void *handle);
void cnc_pkstraw_key(void *handle, void *key);
int32_t cnc_pkstraw_get(void *handle, void *out, int32_t len);
void *cnc_pkstraw_source_create(void const *data, int32_t length);
int32_t cnc_pkstraw_source_remaining(void const *handle);
void cnc_pkstraw_attach_source(void *handle, void *source);
void cnc_pkstraw_attach_segment(void *handle, void *other);
void *cnc_pkstraw_rnd_create();
void cnc_pkstraw_rnd_destroy(void *handle);
void cnc_pkstraw_rnd_seed_byte(void *handle, uint8_t byte);
int32_t cnc_pkstraw_rnd_seed_bits_needed(void const *handle);
void *cnc_pkstraw_pkey_create(void const *exponent, int32_t exponent_len,
                              void const *modulus, int32_t modulus_len);
void cnc_pkstraw_pkey_destroy(void *handle);
int32_t cnc_pkstraw_pkey_plain_block_size(void const *handle);
int32_t cnc_pkstraw_pkey_crypt_block_size(void const *handle);
int32_t cnc_pkstraw_pkey_encrypt(void const *handle, void const *src, int32_t slen, void *dest);
int32_t cnc_pkstraw_pkey_decrypt(void const *handle, void const *src, int32_t slen, void *dest);
}

namespace {

int failures = 0;
int checks = 0;

/// A `Straw` that serves a fixed buffer, so a filter's own behaviour is
/// observable at all. `Straw::Get` returns 0 when `ChainTo` is null, and the
/// reference closure supplies no producing segment.
class SourceStraw : public Straw {
	public:
		SourceStraw(std::vector<uint8_t> const &data)
			: Data(data), Index(0) {}
		virtual int Get(void * source, int slen) override {
			if (slen < 1 || Index >= (int)Data.size()) return 0;
			int take = std::min(slen, (int)Data.size() - Index);
			std::memcpy(source, &Data[Index], take);
			Index += take;
			return take;
		}
	private:
		std::vector<uint8_t> const & Data;
		int Index;
};

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

// A 122-bit RSA key pair: e = 65537, d computed from two 61-bit primes.
// DER (`0x02 len bytes...`) is the encoding both sides decode.
// A 128-bit RSA key pair: e = 65537, d computed from two 64-bit primes. The
// modulus is a whole number of bytes on purpose: the shipped block sizes are
// `(BitPrecision-1)/8` and `+1`, so a modulus that is not a byte multiple has
// its ciphertext truncated by a byte and the pair cannot round-trip. DER
// (`0x02 len bytes...`) is the encoding both sides decode.
unsigned char const modulus_der[] = {2,17,0,167,181,247,119,100,99,11,240,161,71,57,244,129,119,89,175};
unsigned char const fast_exponent_der[] = {2,3,1,0,1};
unsigned char const slow_exponent_der[] = {2,16,56,119,170,52,198,214,26,132,133,30,53,85,127,14,216,33};

// The payload both sides push through the chain.
uint8_t const payload[] = {
	0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
	0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
	'T', 'h', 'e', ' ', 'q', 'u', 'i', 'c',
	'k', ' ', 'b', 'r', 'o', 'w', 'n', ' ',
	'f', 'o', 'x', ' ', 'j', 'u', 'm', 'p',
	's', ' ', 'o', 'v', 'e', 'r', '!',
};

// The session key's seed, 16 bytes, which is what the game feeds a random
// straw before it starts drawing entropy.
uint8_t const seed[] = {0x0c, 0x1f, 0x2a, 0x3b, 0x4c, 0x5d, 0x6e, 0x7f,
                        0x80, 0x91, 0xa2, 0xb3, 0xc4, 0xd5, 0xe6, 0xf7};

PKey make_cpp_fast() { return PKey(fast_exponent_der, modulus_der); }
PKey make_cpp_slow() { return PKey(slow_exponent_der, modulus_der); }

void *make_rust_fast() {
	return cnc_pkstraw_pkey_create(fast_exponent_der, sizeof(fast_exponent_der),
	                               modulus_der, sizeof(modulus_der));
}

void *make_rust_slow() {
	return cnc_pkstraw_pkey_create(slow_exponent_der, sizeof(slow_exponent_der),
	                               modulus_der, sizeof(modulus_der));
}

} // namespace

int main() {
	std::printf("PKStraw/PKey differential test (original C++ vs translated Rust)\n");

	PKey cpp_fast = make_cpp_fast();
	PKey cpp_slow = make_cpp_slow();
	void *rust_fast = make_rust_fast();
	void *rust_slow = make_rust_slow();

	int index = 0;

	// ---------------------------------------------------------------
	// Layer 1: the block protocol.
	// ---------------------------------------------------------------
	int cplain = cpp_fast.Plain_Block_Size();
	int ccrypt = cpp_fast.Crypt_Block_Size();
	int rplain = cnc_pkstraw_pkey_plain_block_size(rust_fast);
	int rcrypt = cnc_pkstraw_pkey_crypt_block_size(rust_fast);
	check(cplain == rplain && ccrypt == rcrypt && cplain == 15 && ccrypt == 16,
	      "block sizes agree with the key definition", index);
	check(cpp_slow.Plain_Block_Size() == cplain &&
	      cnc_pkstraw_pkey_plain_block_size(rust_slow) == cplain,
	      "the mate key reports the same sizes", index++);

	// One plaintext block, encrypted with both keys, must agree.
	for (int block = 0; block < 2; block++) {
		uint8_t plain[16];
		std::memset(plain, 0, sizeof(plain));
		for (int i = 0; i < cplain; i++) plain[i] = (uint8_t)(payload[i] ^ (block * 0x5a));

		uint8_t cout[64], rout[64];
		std::memset(cout, 0xEE, sizeof(cout));
		std::memset(rout, 0xEE, sizeof(rout));
		int cn = cpp_fast.Encrypt(plain, cplain, cout);
		int rn = cnc_pkstraw_pkey_encrypt(rust_fast, plain, cplain, rout);
		check(cn == rn && cn >= ccrypt, "encrypted length matches", index);
		check(std::memcmp(cout, rout, cn) == 0, "ciphertext identical", index);
		index++;

		// And the mate key must decrypt it back, on both sides.
		uint8_t cback[64], rback[64];
		std::memset(cback, 0xEE, sizeof(cback));
		std::memset(rback, 0xEE, sizeof(rback));
		cn = cpp_slow.Decrypt(cout, ccrypt, cback);
		rn = cnc_pkstraw_pkey_decrypt(rust_slow, cout, ccrypt, rback);
		check(cn == rn, "decrypted length matches", index);
		check(std::memcmp(cback, rback, cn) == 0, "plaintext recovered identically", index);
		check(std::memcmp(cback, plain, cplain) == 0, "plaintext recovered exactly", index);
		index++;
	}

	// ---------------------------------------------------------------
	// Layer 2 + 3: the whole chain, both directions.
	// ---------------------------------------------------------------
	// The wrapped session key is `Encrypted_Key_Length()` bytes -- four PK
	// blocks for this key, because the blowfish key is 56 bytes and
	// `Plain_Key_Length` rounds it up to whole blocks. A `Get` of exactly
	// that length is consumed entirely by the key exchange, which is the
	// shape the original drives it with; every later `Get` is payload.
	int keylen = cpp_fast.Block_Count(56) * cpp_fast.Crypt_Block_Size();
	check(cnc_pkstraw_pkey_plain_block_size(rust_fast) == cplain, "mate key block size", index);
	check(keylen == 4 * ccrypt, "wrapped key length from the key definition", index++);

	// C++ side: a source straw feeds the payload, a PKStraw in front of it in
	// ENCRYPT mode emits the wrapped session key then the crypted payload.
	std::vector<uint8_t> plain(payload, payload + sizeof(payload));

	SourceStraw cpp_source(plain);
	RandomStraw cpp_rnd;
	for (int i = 0; i < 16; i++) cpp_rnd.Seed_Byte((char)seed[i]);
	PKStraw cpp_enc(PKStraw::ENCRYPT, cpp_rnd);
	cpp_enc.Key(&cpp_fast);
	cpp_enc.Get_From(cpp_source);

	std::vector<uint8_t> cstream(keylen, 0);
	int cgot = cpp_enc.Get(cstream.data(), (int)cstream.size());
	check(cgot == keylen, "encrypted key stream is the wrapped key length", index);
	// Then the payload, through the blowfish engine the key exchange armed.
	std::vector<uint8_t> cbody(plain.size(), 0);
	int cbodyn = cpp_enc.Get(cbody.data(), (int)cbody.size());
	check(cbodyn == (int)plain.size(), "encrypted payload length", index);
	index++;

	// Rust side: the same shape, the same seed.
	void * rust_source = cnc_pkstraw_source_create(plain.data(), (int)plain.size());
	void * rust_rnd = cnc_pkstraw_rnd_create();
	check(cnc_pkstraw_rnd_seed_bits_needed(rust_rnd) == 2048, "seed bits needed", index);
	for (int i = 0; i < 16; i++) cnc_pkstraw_rnd_seed_byte(rust_rnd, seed[i]);
	void * rust_enc = cnc_pkstraw_create_encrypt(rust_rnd);
	cnc_pkstraw_key(rust_enc, rust_fast);
	cnc_pkstraw_attach_source(rust_enc, rust_source);

	std::vector<uint8_t> rstream(keylen, 0);
	int rgot = cnc_pkstraw_get(rust_enc, rstream.data(), (int)rstream.size());
	std::vector<uint8_t> rbody(plain.size(), 0);
	int rbodyn = cnc_pkstraw_get(rust_enc, rbody.data(), (int)rbody.size());
	check(cgot == rgot, "wrapped key stream length identical", index);
	check(cgot == rgot && cgot > 0 &&
	      std::memcmp(cstream.data(), rstream.data(), cgot) == 0,
	      "wrapped key stream identical", index);
	check(cbodyn == rbodyn, "encrypted payload length identical", index);
	check(cbodyn == rbodyn && cbodyn > 0 &&
	      std::memcmp(cbody.data(), rbody.data(), cbodyn) == 0,
	      "encrypted payload identical", index);
	check(cbodyn == rbodyn && cbodyn > 0 &&
	      std::memcmp(cbody.data(), plain.data(), cbodyn) != 0,
	      "the payload is actually encrypted", index);
	index++;

	// The wrapped key must not be the plaintext blowfish key either.
	RandomStraw cpp_rnd_ref;
	for (int i = 0; i < 16; i++) cpp_rnd_ref.Seed_Byte((char)seed[i]);
	uint8_t raw_key[56];
	cpp_rnd_ref.Get(raw_key, sizeof(raw_key));
	check(std::memcmp(cstream.data(), raw_key, 16) != 0,
	      "the wrapped key is not the raw session key", index++);

	// Decrypt the stream with the slow key on both sides: the first `Get`
	// consumes the wrapped key, everything after it is plaintext.
	std::vector<uint8_t> stream(cstream);
	stream.insert(stream.end(), cbody.begin(), cbody.end());

	SourceStraw cpp_src2(stream);
	PKStraw cpp_dec(PKStraw::DECRYPT, cpp_rnd);
	cpp_dec.Key(&cpp_slow);
	cpp_dec.Get_From(cpp_src2);
	std::vector<uint8_t> cback(plain.size(), 0);
	int cn = cpp_dec.Get(cback.data(), (int)cback.size());

	void * rust_src2 = cnc_pkstraw_source_create(stream.data(), (int)stream.size());
	void * rust_rnd2 = cnc_pkstraw_rnd_create();
	for (int i = 0; i < 16; i++) cnc_pkstraw_rnd_seed_byte(rust_rnd2, seed[i]);
	void * rust_dec = cnc_pkstraw_create_decrypt(rust_rnd2);
	cnc_pkstraw_key(rust_dec, rust_slow);
	cnc_pkstraw_attach_source(rust_dec, rust_src2);
	std::vector<uint8_t> rback(plain.size(), 0);
	int rn = cnc_pkstraw_get(rust_dec, rback.data(), (int)rback.size());
	check(cn == rn, "decrypted stream length identical", index);
	check(cn == (int)plain.size() && rn == (int)plain.size(),
	      "decrypted stream is the payload length", index);
	check(cn == rn && cn > 0 &&
	      std::memcmp(cback.data(), rback.data(), cn) == 0,
	      "decrypted stream identical", index);
	check(cn > 0 && std::memcmp(cback.data(), plain.data(), cn) == 0,
	      "decrypted stream is the original payload", index);
	index++;

	// ---------------------------------------------------------------
	// No key: the segment must be a pass-through.
	// ---------------------------------------------------------------
	SourceStraw cpp_src3(plain);
	PKStraw cpp_plain(PKStraw::ENCRYPT, cpp_rnd);
	cpp_plain.Get_From(cpp_src3);
	std::vector<uint8_t> cpass(plain.size() + 16, 0);
	int cpn = cpp_plain.Get(cpass.data(), (int)cpass.size());

	void * rust_src3 = cnc_pkstraw_source_create(plain.data(), (int)plain.size());
	void * rust_rnd3 = cnc_pkstraw_rnd_create();
	for (int i = 0; i < 16; i++) cnc_pkstraw_rnd_seed_byte(rust_rnd3, seed[i]);
	void * rust_plain = cnc_pkstraw_create_encrypt(rust_rnd3);
	cnc_pkstraw_attach_source(rust_plain, rust_src3);
	std::vector<uint8_t> rpass(plain.size() + 16, 0);
	int rpn = cnc_pkstraw_get(rust_plain, rpass.data(), (int)rpass.size());
	check(cpn == rpn && cpn == (int)plain.size(),
	      "keyless segment passes the whole stream through", index);
	check(cpn == rpn && cpn > 0 &&
	      std::memcmp(cpass.data(), rpass.data(), cpn) == 0,
	      "keyless segment passes the same bytes", index);
	check(cpn == rpn && cpn > 0 &&
	      std::memcmp(cpass.data(), plain.data(), cpn) == 0,
	      "keyless segment passes the payload unchanged", index);
	index++;

	// Release the Rust side.
	cnc_pkstraw_destroy(rust_enc);
	cnc_pkstraw_destroy(rust_dec);
	cnc_pkstraw_destroy(rust_plain);
	cnc_pkstraw_rnd_destroy(rust_rnd);
	cnc_pkstraw_rnd_destroy(rust_rnd2);
	cnc_pkstraw_rnd_destroy(rust_rnd3);
	cnc_pkstraw_pkey_destroy(rust_fast);
	cnc_pkstraw_pkey_destroy(rust_slow);

	std::printf("  %d check groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}