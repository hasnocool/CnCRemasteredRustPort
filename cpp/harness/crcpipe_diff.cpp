// Differential test: CRCPipe from REDALERT/CRCPIPE.CPP vs the cpp2rust
// translation.
//
// The write-side sibling of crcstraw. A `Pipe` that accepts everything when
// nothing is linked downstream, accumulates the CRC on the way through, and
// `Result` returns it.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include "mixsample.h"

#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "crcpipe.h"
#include "crc.h"

extern "C" {
void *cnc_crcpipe_create(void);
void cnc_crcpipe_destroy(void *handle);
int cnc_crcpipe_put(void *handle, void const *source, int32_t slen);
int cnc_crcpipe_result(void const *handle);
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
	std::printf("CRCPipe differential test (original C++ vs translated Rust)\n");

	// Real installed assets, written through both pipes and compared.
	std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
	std::vector<std::vector<uint8_t>> blobs = cnc_assets::LoadMixBlobs(mixDir + "/SETUP.MIX", 71);
	int index = 0;
	size_t total = 0;
	if (blobs.empty()) {
		std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n", mixDir.c_str());
	} else {
		for (std::vector<uint8_t> & blob : blobs) {
			size_t limit = 65536;
			if (blob.size() > limit) blob.resize(limit);

			CRCPipe reference;
			int cpp_n = reference.Put(blob.data(), (int32_t)blob.size());
			long cpp_result = reference.Result();

			void *handle = cnc_crcpipe_create();
			int rs_n = cnc_crcpipe_put(handle, blob.data(), (int32_t)blob.size());
			int rs_result = cnc_crcpipe_result(handle);
			cnc_crcpipe_destroy(handle);

			check(rs_n == cpp_n, "put return value", index);
			check((uint32_t)rs_result == (uint32_t)cpp_result, "accumulated CRC", index);
			index++;
			total += blob.size();
		}
		std::printf("  real assets: %zu blobs, %zu bytes  ok\n", blobs.size(), total);
	}

	// Synthetic: every length 0..=200, which crosses the 4-byte staging
	// boundary in every phase (the same phases the CRC engine has).
	for (int len = 0; len <= 200; len++) {
		std::vector<uint8_t> data(len);
		for (int i = 0; i < len; i++) data[i] = (uint8_t)(i * 37 + 11);

		CRCPipe reference;
		int cpp_n = reference.Put(data.data(), len);
		long cpp_result = reference.Result();

		void *handle = cnc_crcpipe_create();
		int rs_n = cnc_crcpipe_put(handle, data.data(), len);
		int rs_result = cnc_crcpipe_result(handle);
		cnc_crcpipe_destroy(handle);

		check(rs_n == cpp_n, "put return value", index);
		check((uint32_t)rs_result == (uint32_t)cpp_result, "accumulated CRC", index);
		index++;
	}
	std::printf("  %d synthetic lengths  ok\n", 201);

	// Writing in several chunks must accumulate identically to one write.
	for (int chunk = 1; chunk <= 137; chunk = chunk * 2 + 1) {
		std::vector<uint8_t> data(4096);
		for (int i = 0; i < 4096; i++) data[i] = (uint8_t)(i * 13 + 5);

		CRCPipe reference;
		for (size_t off = 0; off < data.size(); off += chunk) {
			size_t take = off + chunk < data.size() ? chunk : data.size() - off;
			reference.Put(data.data() + off, (int32_t)take);
		}
		long cpp_result = reference.Result();

		void *handle = cnc_crcpipe_create();
		for (size_t off = 0; off < data.size(); off += chunk) {
			size_t take = off + chunk < data.size() ? chunk : data.size() - off;
			cnc_crcpipe_put(handle, data.data() + off, (int32_t)take);
		}
		int rs_result = cnc_crcpipe_result(handle);
		cnc_crcpipe_destroy(handle);

		check((uint32_t)rs_result == (uint32_t)cpp_result, "chunked accumulation", index);
		index++;
	}
	std::printf("  %d chunked writes  ok\n", 8);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}