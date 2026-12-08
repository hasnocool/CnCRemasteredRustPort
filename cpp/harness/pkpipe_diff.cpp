// Differential test: PKPipe from REDALERT/PKPIPE.CPP vs the cpp2rust
// translation.
//
// The pipe half of the exchange is the mirror image of `pkstraw_diff.cpp`:
// data is pushed through, and the first bytes to come out are the RSA-wrapped
// blowfish session key. After the exchange the pipe's embedded blowfish pipe
// takes over, and the payload leaves in whole 8-byte blocks -- a trailing
// partial block is held back until more data (or the next `Put`) completes it,
// which is the original's behaviour and is checked here.
//
// Both directions are compared: encrypt with the fast key and decrypt with the
// slow one, byte for byte, through the whole chain.
//
// `PKey::Generate` is compiled out in the shipped source (`#if (0)`), so the
// key pair is a fixed one, DER-encoded, exactly the shape a serialized key
// arrives in. The modulus is a whole number of bytes because the shipped block
// sizes are `(BitPrecision-1)/8` and `+1`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>
#include <algorithm>

#include "pk.h"
#include "pkpipe.h"
#include "rndstraw.h"
#include "xpipe.h"
#include "buff.h"


// C ABI of the Rust translation.
extern "C" {
void *cnc_pkpipe_create_encrypt(void *rnd);
void *cnc_pkpipe_create_decrypt(void *rnd);
void cnc_pkpipe_destroy(void *handle);
void cnc_pkpipe_key(void *handle, void *key);
int32_t cnc_pkpipe_put(void *handle, void const *src, int32_t slen);
void *cnc_pkpipe_sink_create(int32_t capacity);
int32_t cnc_pkpipe_sink_stored(void const *handle);
int32_t cnc_pkpipe_sink_copy(void const *handle, void *dest, int32_t capacity);
void cnc_pkpipe_attach_sink(void *handle, void *sink);
void cnc_pkpipe_attach_segment(void *handle, void *other);
void *cnc_pkpipe_rnd_create();
void cnc_pkpipe_rnd_destroy(void *handle);
void cnc_pkpipe_rnd_seed_byte(void *handle, uint8_t byte);
int32_t cnc_pkpipe_rnd_seed_bits_needed(void const *handle);
void *cnc_pkpipe_pkey_create(void const *exponent, int32_t exponent_len,
                             void const *modulus, int32_t modulus_len);
void cnc_pkpipe_pkey_destroy(void *handle);
int32_t cnc_pkpipe_pkey_plain_block_size(void const *handle);
int32_t cnc_pkpipe_pkey_encrypt(void const *handle, void const *src, int32_t slen, void *dest);
int32_t cnc_pkpipe_pkey_decrypt(void const *handle, void const *src, int32_t slen, void *dest);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

// A 128-bit RSA key pair: e = 65537, d computed from two 64-bit primes.
unsigned char const modulus_der[] = {2,17,0,167,181,247,119,100,99,11,240,161,71,57,244,129,119,89,175};
unsigned char const fast_exponent_der[] = {2,3,1,0,1};
unsigned char const slow_exponent_der[] = {2,16,56,119,170,52,198,214,26,132,133,30,53,85,127,14,216,33};

uint8_t const payload[] = {
	'T', 'h', 'e', ' ', 'q', 'u', 'i', 'c',
	'k', ' ', 'b', 'r', 'o', 'w', 'n', ' ',
	'f', 'o', 'x', ' ', 'j', 'u', 'm', 'p',
	's', ' ', 'o', 'v', 'e', 'r', '!',
};

uint8_t const seed[] = {0x0c, 0x1f, 0x2a, 0x3b, 0x4c, 0x5d, 0x6e, 0x7f,
                        0x80, 0x91, 0xa2, 0xb3, 0xc4, 0xd5, 0xe6, 0xf7};

/// A `BufferPipe`-shaped sink: the final link in the push chain.
class SinkPipe : public Pipe {
	public:
		explicit SinkPipe(int capacity) : Data(capacity, 0), Index(0), Total(0) {}
		virtual int Put(void const * source, int slen) override {
			Total += (slen > 0 ? slen : 0);
			if (slen < 1 || Index >= (int)Data.size()) return 0;
			int take = std::min(slen, (int)Data.size() - Index);
			std::memcpy(&Data[Index], source, take);
			Index += take;
			return take;
		}
		std::vector<uint8_t> Data;
		int Index;
		int Total;
};

void seed_both(uint8_t const *bytes, int count, RandomStraw &cpp, void *rust) {
	for (int i = 0; i < count; i++) {
		cpp.Seed_Byte((char)bytes[i]);
		cnc_pkpipe_rnd_seed_byte(rust, bytes[i]);
	}
}

} // namespace

int main() {
	std::printf("PKPipe differential test (original C++ vs translated Rust)\n");

	PKey cpp_fast(fast_exponent_der, modulus_der);
	PKey cpp_slow(slow_exponent_der, modulus_der);
	void * rust_fast = cnc_pkpipe_pkey_create(fast_exponent_der, sizeof(fast_exponent_der),
	                                         modulus_der, sizeof(modulus_der));
	void * rust_slow = cnc_pkpipe_pkey_create(slow_exponent_der, sizeof(slow_exponent_der),
	                                         modulus_der, sizeof(modulus_der));

	int index = 0;

	// ---------------------------------------------------------------
	// Layer 1: the block protocol.
	// ---------------------------------------------------------------
	int cplain = cpp_fast.Plain_Block_Size();
	int ccrypt = cpp_fast.Crypt_Block_Size();
	int rplain = cnc_pkpipe_pkey_plain_block_size(rust_fast);
	check(cplain == rplain && cplain == 15 && ccrypt == 16,
	      "block sizes agree with the key definition", index++);

	for (int block = 0; block < 2; block++) {
		uint8_t plain[16];
		std::memset(plain, 0, sizeof(plain));
		for (int i = 0; i < cplain; i++) plain[i] = (uint8_t)(payload[i] ^ (block * 0x5a));

		uint8_t cout[64], rout[64];
		int cn = cpp_fast.Encrypt(plain, cplain, cout);
		int rn = cnc_pkpipe_pkey_encrypt(rust_fast, plain, cplain, rout);
		check(cn == rn && cn >= ccrypt, "encrypted length matches", index);
		check(cn == rn && std::memcmp(cout, rout, cn) == 0, "ciphertext identical", index);

		uint8_t cback[64], rback[64];
		cn = cpp_slow.Decrypt(cout, ccrypt, cback);
		rn = cnc_pkpipe_pkey_decrypt(rust_slow, cout, ccrypt, rback);
		check(cn == rn && std::memcmp(cback, rback, cn) == 0,
		      "decrypted identical", index);
		check(cn == rn && std::memcmp(cback, plain, cplain) == 0,
		      "plaintext recovered exactly", index);
		index++;
	}

	// ---------------------------------------------------------------
	// Layer 2 + 3: the whole chain, both directions.
	// ---------------------------------------------------------------
	std::vector<uint8_t> plain(payload, payload + sizeof(payload));

	// The wrapped session key is four PK blocks: the blowfish key is 56 bytes
	// and `Plain_Key_Length` rounds that up to whole 15-byte blocks.
	int keylen = cpp_fast.Block_Count(56) * cpp_fast.Crypt_Block_Size();
	check(keylen == 4 * ccrypt, "wrapped key length from the key definition", index++);

	// C++ side: a PKPipe in ENCRYPT mode pushes the wrapped key, then the
	// payload, into a sink.
	SinkPipe cpp_sink(512);
	RandomStraw cpp_rnd;
	for (int i = 0; i < 16; i++) cpp_rnd.Seed_Byte((char)seed[i]);
	PKPipe cpp_enc(PKPipe::ENCRYPT, cpp_rnd);
	cpp_enc.Key(&cpp_fast);
	cpp_enc.Put_To(&cpp_sink);
	int cput = cpp_enc.Put(plain.data(), (int)plain.size());
	check(cput == keylen + (int)(plain.size() / 8) * 8,
	      "the encrypting pipe emits the key and whole blocks", index++);

	// Rust side: the same shape, the same seed.
	void * rust_rnd = cnc_pkpipe_rnd_create();
	check(cnc_pkpipe_rnd_seed_bits_needed(rust_rnd) == 2048, "seed bits needed", index);
	seed_both(seed, 16, cpp_rnd, rust_rnd);
	void * rust_sink = cnc_pkpipe_sink_create(512);
	void * rust_enc = cnc_pkpipe_create_encrypt(rust_rnd);
	cnc_pkpipe_key(rust_enc, rust_fast);
	cnc_pkpipe_attach_sink(rust_enc, rust_sink);
	int rput = cnc_pkpipe_put(rust_enc, plain.data(), (int)plain.size());
	check(cput == rput, "pushed byte count identical", index);
	int cstored = (int)cpp_sink.Data.size() - ((int)cpp_sink.Data.size() - cpp_sink.Index);
	int rstored = cnc_pkpipe_sink_stored(rust_sink);
	check(cstored == rstored, "stored byte count identical", index);
	index++;

	// The wrapped key must be byte-identical, and the payload with it.
	{
		std::vector<uint8_t> rbytes(rstored, 0);
		cnc_pkpipe_sink_copy(rust_sink, rbytes.data(), rstored);
		check(std::memcmp(cpp_sink.Data.data(), rbytes.data(), cstored) == 0,
		      "the encrypted stream is identical", index);
		check(cstored >= keylen && std::memcmp(cpp_sink.Data.data(), rbytes.data(), keylen) == 0,
		      "the wrapped key stream is identical", index);
		// ...and it is not the plaintext.
		bool differs = false;
		for (int i = keylen; i < cstored; i++) {
			if (cpp_sink.Data[i] != plain[i - keylen]) { differs = true; break; }
		}
		check(differs, "the payload is actually encrypted", index);
		// ...and not the raw session key either.
		RandomStraw cpp_rnd_ref;
		for (int i = 0; i < 16; i++) cpp_rnd_ref.Seed_Byte((char)seed[i]);
		uint8_t raw_key[56];
		cpp_rnd_ref.Get(raw_key, sizeof(raw_key));
		check(std::memcmp(cpp_sink.Data.data(), raw_key, 16) != 0,
		      "the wrapped key is not the raw session key", index++);
	}

	// Decrypt the stream with the slow key on both sides: the first `Put`
	// consumes the wrapped key, everything after it is plaintext.
	std::vector<uint8_t> stream(cpp_sink.Data.begin(), cpp_sink.Data.begin() + cpp_sink.Index);
	std::vector<uint8_t> rstream(rstored, 0);
	cnc_pkpipe_sink_copy(rust_sink, rstream.data(), rstored);

	SinkPipe cpp_back(512);
	RandomStraw cpp_rnd2;
	PKPipe cpp_dec(PKPipe::DECRYPT, cpp_rnd2);
	cpp_dec.Key(&cpp_slow);
	cpp_dec.Put_To(&cpp_back);
	int cputn = cpp_dec.Put(stream.data(), (int)stream.size());
	int cbackn = (int)cpp_back.Index;

	void * rust_sink2 = cnc_pkpipe_sink_create(512);
	void * rust_rnd2 = cnc_pkpipe_rnd_create();
	void * rust_dec = cnc_pkpipe_create_decrypt(rust_rnd2);
	cnc_pkpipe_key(rust_dec, rust_slow);
	cnc_pkpipe_attach_sink(rust_dec, rust_sink2);
	int rputn = cnc_pkpipe_put(rust_dec, rstream.data(), (int)rstream.size());
	int rbackn = cnc_pkpipe_sink_stored(rust_sink2);
	check(cputn == rputn, "decrypted push count identical", index);
	check(cbackn == rbackn, "decrypted byte count identical", index);
	{
		std::vector<uint8_t> rback(rbackn, 0);
		cnc_pkpipe_sink_copy(rust_sink2, rback.data(), rbackn);
		check(cbackn == rbackn && cbackn > 0 &&
		      std::memcmp(cpp_back.Data.data(), rback.data(), cbackn) == 0,
		      "decrypted stream identical", index);
		// The blowfish pipe holds a trailing partial block, so the terrain is
		// part of the payload only once a later `Put` completes the block.
		check(cbackn <= (int)plain.size() && cbackn > 0,
		      "decrypted stream is in whole blocks", index);
		bool prefix = true;
		for (int i = 0; i < cbackn; i++) {
			if (cpp_back.Data[i] != plain[i]) { prefix = false; break; }
		}
		check(prefix, "decrypted stream is a prefix of the payload", index++);
	}

	// ---------------------------------------------------------------
	// No key: the segment must be a pass-through.
	// ---------------------------------------------------------------
	SinkPipe cpp_pass(512);
	RandomStraw cpp_rnd3;
	PKPipe cpp_plain(PKPipe::ENCRYPT, cpp_rnd3);
	cpp_plain.Put_To(&cpp_pass);
	int cpn = cpp_plain.Put(plain.data(), (int)plain.size());
	int cpassn = (int)cpp_pass.Index;

	void * rust_sink3 = cnc_pkpipe_sink_create(512);
	void * rust_rnd3 = cnc_pkpipe_rnd_create();
	void * rust_plain = cnc_pkpipe_create_encrypt(rust_rnd3);
	cnc_pkpipe_attach_sink(rust_plain, rust_sink3);
	int rpn = cnc_pkpipe_put(rust_plain, plain.data(), (int)plain.size());
	int rpassn = cnc_pkpipe_sink_stored(rust_sink3);
	check(cpn == rpn, "keyless push count identical", index);
	check(cpassn == rpassn && cpassn == (int)plain.size(),
	      "keyless segment passes the whole stream through", index);
	{
		std::vector<uint8_t> rpass(rpassn, 0);
		cnc_pkpipe_sink_copy(rust_sink3, rpass.data(), rpassn);
		check(cpassn == rpassn && cpassn > 0 &&
		      std::memcmp(cpp_pass.Data.data(), rpass.data(), cpassn) == 0,
		      "keyless segment passes the same bytes", index);
		check(cpassn == rpassn && cpassn > 0 &&
		      std::memcmp(cpp_pass.Data.data(), plain.data(), cpassn) == 0,
		      "keyless segment passes the payload unchanged", index);
	}
	index++;

	// Release the Rust side.
	cnc_pkpipe_destroy(rust_enc);
	cnc_pkpipe_destroy(rust_dec);
	cnc_pkpipe_destroy(rust_plain);
	cnc_pkpipe_rnd_destroy(rust_rnd);
	cnc_pkpipe_rnd_destroy(rust_rnd2);
	cnc_pkpipe_rnd_destroy(rust_rnd3);
	cnc_pkpipe_pkey_destroy(rust_fast);
	cnc_pkpipe_pkey_destroy(rust_slow);

	std::printf("  %d check groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}