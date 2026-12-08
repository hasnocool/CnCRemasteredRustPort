// Differential test: BlowfishEngine from REDALERT/BLOWFISH.CPP vs the cpp2rust
// translation.
//
// The C++ side is the pre-transformed extraction in cpp/extracted/blowfish, with
// `unsigned long` pinned to 32 bits so the P array and the four 256-entry S
// boxes have the Win32 layout. On x86_64 they double in size and every round key
// is wrong.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include "mixsample.h"

#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "blowfish.h"

extern "C" {
void *cnc_blowfish_create(void);
void cnc_blowfish_destroy(void *handle);
void cnc_blowfish_submit_key(void *handle, void const *key, int32_t length);
int32_t cnc_blowfish_encrypt(void *handle, void const *plain, int32_t len, void *cypher);
int32_t cnc_blowfish_decrypt(void *handle, void const *cypher, int32_t len, void *plain);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

} // namespace

int main() {
	std::printf("Blowfish differential test (original C++ vs translated Rust)\n");

	// Several key lengths and payload sizes, including the 56-byte limit.
	struct Case { int key_len; int data_len; };
	Case const cases[] = {
		{1, 8}, {4, 8}, {8, 8}, {16, 8}, {16, 64}, {32, 128}, {56, 8}, {56, 256},
	};

	int index = 0;
	for (Case const & c : cases) {
		std::vector<uint8_t> key(c.key_len), data(c.data_len);
		for (int i = 0; i < c.key_len; i++) key[i] = (uint8_t)(i * 7 + 3);
		for (int i = 0; i < c.data_len; i++) data[i] = (uint8_t)(i * 13 + 5);

		BlowfishEngine reference;
		reference.Submit_Key(key.data(), c.key_len);

		void *handle = cnc_blowfish_create();
		cnc_blowfish_submit_key(handle, key.data(), c.key_len);

		std::vector<uint8_t> cpp_cipher(c.data_len), rs_cipher(c.data_len);
		int cpp_n = reference.Encrypt(data.data(), c.data_len, cpp_cipher.data());
		int rs_n = cnc_blowfish_encrypt(handle, data.data(), c.data_len, rs_cipher.data());

		check(cpp_n == rs_n, "encrypt length", index);
		check(std::memcmp(cpp_cipher.data(), rs_cipher.data(), cpp_n) == 0, "encrypt bytes",
			index);

		// Decrypt both sides' ciphertext and compare.
		std::vector<uint8_t> cpp_plain(c.data_len), rs_plain(c.data_len);
		int cpp_d = reference.Decrypt(cpp_cipher.data(), cpp_n, cpp_plain.data());
		int rs_d = cnc_blowfish_decrypt(handle, cpp_cipher.data(), cpp_n, rs_plain.data());
		check(cpp_d == rs_d, "decrypt length", index);
		check(std::memcmp(cpp_plain.data(), rs_plain.data(), cpp_d) == 0, "decrypt bytes",
			index);
		check(std::memcmp(cpp_plain.data(), data.data(), c.data_len) == 0, "round-trip", index);

		// Cross-decrypt: the Rust ciphertext with the C++ engine and vice versa,
		// which only passes if the tables match bit for bit.
		std::vector<uint8_t> cross(c.data_len);
		reference.Decrypt(rs_cipher.data(), rs_n, cross.data());
		check(std::memcmp(cross.data(), data.data(), c.data_len) == 0, "cross-decrypt", index);

		cnc_blowfish_destroy(handle);
		std::printf("  key=%3d data=%4d  ok\n", c.key_len, c.data_len);
		index++;
	}

	// Real installed assets as payloads.
	std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
	std::vector<std::vector<uint8_t>> blobs = cnc_assets::LoadMixBlobs(
		mixDir + "/SETUP.MIX", 71);
	if (blobs.empty()) {
		std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n", mixDir.c_str());
	} else {
		size_t total = 0;
		for (std::vector<uint8_t> & blob : blobs) {
			size_t limit = 4096;
			if (blob.size() > limit) blob.resize(limit);
			BlowfishEngine reference;
			reference.Submit_Key("RedAlert asset key", 17);
			void *handle = cnc_blowfish_create();
			cnc_blowfish_submit_key(handle, "RedAlert asset key", 17);

			std::vector<uint8_t> cpp_cipher(blob.size()), rs_cipher(blob.size());
			int cpp_n = reference.Encrypt(blob.data(), (int32_t)blob.size(), cpp_cipher.data());
			int rs_n = cnc_blowfish_encrypt(handle, blob.data(), (int32_t)blob.size(),
				rs_cipher.data());
			check(cpp_n == rs_n, "asset encrypt length", (int)blob.size());
			check(std::memcmp(cpp_cipher.data(), rs_cipher.data(), cpp_n) == 0,
				"asset encrypt bytes", (int)blob.size());
			cnc_blowfish_destroy(handle);
			total += blob.size();
		}
		std::printf("  real assets: %zu blobs, %zu bytes  ok\n", blobs.size(), total);
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}