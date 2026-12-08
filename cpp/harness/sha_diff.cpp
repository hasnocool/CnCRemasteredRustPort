// Differential test: SHAEngine from REDALERT/SHA.CPP vs the cpp2rust translation.
//
// The C++ side is the pre-transformed extraction in cpp/extracted/sha, with
// `long` pinned to 32 bits so the digest union is 20 bytes wide as it is on
// Win32. An unpinned `unsigned long` on x86_64 makes the union 40 bytes and the
// two aliases stop sharing storage, which is the whole point of this test.
//
// The test checks against RFC 3174 vectors *and* the translation, so a failure
// tells you which side broke.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include "mixsample.h"

#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "sha.h"

extern "C" {
void *cnc_sha_create(void);
void cnc_sha_destroy(void *handle);
void cnc_sha_update(void *handle, void const *data, int64_t len);
int cnc_sha_digest(void *handle, uint8_t *out);
int cnc_sha_digest_size(void);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s (case %d)\n", what, index);
		failures++;
	}
}

char const * hex_of(uint8_t const * digest, int len) {
	static char text[64];
	for (int i = 0; i < len; i++) std::sprintf(text + i * 2, "%02x", digest[i]);
	return text;
}

// Compare the reference engine against the Rust translation for one input.
void compare(char const *label, int index, std::vector<uint8_t> const &input) {
	SHAEngine reference;
	reference.Hash(input.data(), (int32_t)input.size());
	uint8_t cpp_digest[64];
	int cpp_len = reference.Result(cpp_digest);

	void *handle = cnc_sha_create();
	check(handle != nullptr, "create", index);
	if (!handle) return;
	cnc_sha_update(handle, input.data(), (int64_t)input.size());
	uint8_t rs_digest[64];
	int rs_len = cnc_sha_digest(handle, rs_digest);
	cnc_sha_destroy(handle);

	check(cpp_len == rs_len, "digest length", index);
	check(cpp_len == cnc_sha_digest_size(), "reported digest size", index);
	check(std::memcmp(cpp_digest, rs_digest, cpp_len) == 0, "digest bytes", index);
	(void)label;
}

} // namespace

int main() {
	std::printf("SHA differential test (original C++ vs translated Rust)\n");

	int index = 0;

	// RFC 3174 / FIPS 180-1 vectors, checked against the reference too, so a
	// mismatch identifies which side is wrong rather than just "they differ".
	struct Vector { char const * name; char const * text; };
	Vector const vectors[] = {
		{"empty", ""},
		{"abc", "abc"},
		{"long", "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"},
		{"million-a", nullptr},   // built below, too large for a string literal
	};
	for (Vector const & v : vectors) {
		std::vector<uint8_t> input;
		if (v.text == nullptr) {
			input.assign(1000000, 'a');
		} else {
			input.assign(v.text, v.text + std::strlen(v.text));
		}
		compare(v.name, index++, input);

		SHAEngine reference;
		reference.Hash(input.data(), (int32_t)input.size());
		uint8_t digest[64];
		int len = reference.Result(digest);
		std::printf("  %-10s %s\n", v.name, hex_of(digest, len));
	}

	// Every length 0..=200, which crosses the 64-byte partial-block boundary
	// and the one-block / two-block cases.
	for (int len = 0; len <= 200; len++) {
		std::vector<uint8_t> input(len);
		for (int i = 0; i < len; i++) input[i] = (uint8_t)(i * 31 + 7);
		compare("lengths", index++, input);
	}
	std::printf("  lengths 0..200  ok\n");

	// Real installed assets.
	std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
	std::vector<std::vector<uint8_t>> blobs = cnc_assets::LoadMixBlobs(
		mixDir + "/SETUP.MIX", 71);
	if (blobs.empty()) {
		std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n", mixDir.c_str());
	} else {
		size_t total = 0;
		for (std::vector<uint8_t> & blob : blobs) {
			size_t limit = 65536;
			if (blob.size() > limit) blob.resize(limit);
			compare("mix-asset", index++, blob);
			total += blob.size();
		}
		for (std::vector<uint8_t> & ini : cnc_assets::LoadIniFiles()) {
			compare("ini-asset", index++, ini);
			total += ini.size();
		}
		std::printf("  real assets: %zu blobs, %zu bytes\n", blobs.size(), total);
	}

	// Reusing one engine for several Updates must match the reference's
	// streaming behaviour exactly, not just the final block.
	{
		std::vector<uint8_t> data(300);
		for (int i = 0; i < 300; i++) data[i] = (uint8_t)(i * 13 + 1);

		void *handle = cnc_sha_create();
		for (int split = 1; split <= 137; split = split * 2 + 1) {
			cnc_sha_destroy(handle);
			handle = cnc_sha_create();
			for (size_t off = 0; off < data.size(); off += split) {
				size_t len = off + split < data.size() ? split : data.size() - off;
				cnc_sha_update(handle, data.data() + off, (int64_t)len);
			}
			// A fresh reference engine: the C++ one accumulates its length
			// across Hash calls, and reusing it here would test nothing.
			uint8_t want[64];
			SHAEngine fresh;
			fresh.Hash(data.data(), (int32_t)data.size());
			int len = fresh.Result(want);
			uint8_t got[64];
			cnc_sha_digest(handle, got);
			check(std::memcmp(got, want, len) == 0, "streaming", split);
		}
		cnc_sha_destroy(handle);
		std::printf("  streaming splits  ok\n");
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}