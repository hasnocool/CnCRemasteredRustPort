// Differential test: original REDALERT/BASE64.CPP vs the cpp2rust translation.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include "mixsample.h"

#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

// Original C++ implementation (C++ linkage, from REDALERT/BASE64.CPP).
int Base64_Encode(void const * source, int slen, void * dest, int dlen);
int Base64_Decode(void const * source, int slen, void * dest, int dlen);

// Rust translation, C ABI.
extern "C" {
int cnc_base64_encode(void const * source, int slen, void * dest, int dlen);
int cnc_base64_decode(void const * source, int slen, void * dest, int dlen);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const * what, int index) {
	if (!ok) {
		std::printf("FAIL %s (case %d)\n", what, index);
		failures++;
	}
	checks++;
}

void compare(char const * label, std::vector<uint8_t> const & input) {
	// Encode with both implementations.
	std::vector<uint8_t> cpp_out(input.size() * 2 + 16, 0xAA);
	std::vector<uint8_t> rs_out(input.size() * 2 + 16, 0xAA);
	int cpp_n = Base64_Encode(input.data(), (int)input.size(), cpp_out.data(), (int)cpp_out.size());
	int rs_n = cnc_base64_encode(input.data(), (int)input.size(), rs_out.data(), (int)rs_out.size());

	check(cpp_n == rs_n, "encode length", (int)input.size());
	check(std::memcmp(cpp_out.data(), rs_out.data(), cpp_n) == 0, "encode bytes", (int)input.size());

	// Decode the C++ output with both implementations.
	std::vector<uint8_t> cpp_dec(input.size() + 16, 0x55);
	std::vector<uint8_t> rs_dec(input.size() + 16, 0x55);
	int cpp_dn = Base64_Decode(cpp_out.data(), cpp_n, cpp_dec.data(), (int)cpp_dec.size());
	int rs_dn = cnc_base64_decode(cpp_out.data(), cpp_n, rs_dec.data(), (int)rs_dec.size());

	check(cpp_dn == rs_dn, "decode length", (int)input.size());
	check(std::memcmp(cpp_dec.data(), rs_dec.data(), cpp_dn) == 0, "decode bytes", (int)input.size());
	check(cpp_dn == (int)input.size(), "round-trip length", (int)input.size());
	check(std::memcmp(cpp_dec.data(), input.data(), input.size()) == 0, "round-trip bytes", (int)input.size());

	std::printf("  %-8s len=%-3zu  encoded=%-3d  ok\n", label, input.size(), rs_n);
}

} // namespace

int main() {
	std::printf("Base64 differential test (original C++ vs translated Rust)\n");

	char const * texts[] = {"f", "fo", "foo", "foob", "fooba", "foobar", "Hello, world!"};
	for (char const * t : texts) {
		std::vector<uint8_t> v(t, t + std::strlen(t));
		compare("text", v);
	}

	for (int len = 1; len <= 64; len++) {
		std::vector<uint8_t> v(len);
		for (int i = 0; i < len; i++) v[i] = (uint8_t)(i * 37 + 11);
		compare("pattern", v);
	}

	// Real installed assets: bytes the game actually ships.
	{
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
				compare("mix-asset", blob);
				total += blob.size();
			}
			for (std::vector<uint8_t> & ini : cnc_assets::LoadIniFiles()) {
				compare("ini-asset", ini);
				total += ini.size();
			}
			std::printf("  real assets: %zu blobs, %zu bytes\n", blobs.size(), total);
		}
	}

	// Full byte range.
	std::vector<uint8_t> all(256);
	for (int i = 0; i < 256; i++) all[i] = (uint8_t)i;
	compare("all", all);

	// Decoder must skip unrecognised characters (newlines/spaces) like the original.
	{
		char const * mangled = "SGVs\nbG8g d29y bGQh";
		std::vector<uint8_t> in(mangled, mangled + std::strlen(mangled));
		std::vector<uint8_t> cpp_dec(64, 0x55), rs_dec(64, 0x55);
		int cpp_dn = Base64_Decode(in.data(), (int)in.size(), cpp_dec.data(), (int)cpp_dec.size());
		int rs_dn = cnc_base64_decode(in.data(), (int)in.size(), rs_dec.data(), (int)rs_dec.size());
		check(cpp_dn == rs_dn, "mangled decode length", 0);
		check(std::memcmp(cpp_dec.data(), rs_dec.data(), cpp_dn) == 0, "mangled decode bytes", 0);
		std::printf("  %-8s len=%-3zu  decoded=%-3d  ok\n", "mangled", in.size(), rs_dn);
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
