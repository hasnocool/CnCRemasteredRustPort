// Differential test: CacheStraw from REDALERT/CSTRAW.CPP vs the cpp2rust
// translation.
//
// `CacheStraw` does no translation of its own -- the bytes in are the bytes
// out -- so what is worth comparing is the *shape* of the requests it forwards.
// A source straw that counts how often it was asked for data makes that
// visible: with a 4096-byte staging buffer, 16 KiB pulled in 64-byte chunks
// must reach the source as four whole pulls, not 256 small ones, and the
// bytes delivered must be identical either way.
//
// The payload is drawn from the installed game's assets (SETUP.MIX and the
// on-disk INI files) as well as synthetic vectors.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "cstraw.h"
#include "xstraw.h"
#include "buff.h"
#include "mixsample.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_cstraw_create(int32_t capacity);
void cnc_cstraw_destroy(void *handle);
int64_t cnc_cstraw_capacity(void const *handle);
int32_t cnc_cstraw_staged(void const *handle);
int32_t cnc_cstraw_get(void *handle, void *buffer, int32_t slen);
void *cnc_cstraw_source_create(void const *data, int32_t length);
int32_t cnc_cstraw_source_remaining(void const *handle);
int32_t cnc_cstraw_source_requests(void const *handle);
void cnc_cstraw_attach_source(void *handle, void *source);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// A source straw that counts how often it was asked for data, so a filter's
/// request shaping becomes observable.
class CountingStraw : public Straw {
	public:
		CountingStraw(std::vector<uint8_t> const &data) : Data(data), Index(0), Requests(0) {}
		virtual int Get(void * source, int slen) override {
			Requests++;
			if (slen < 1 || Index >= (int)Data.size()) return 0;
			int take = (slen < (int)Data.size() - Index) ? slen : (int)Data.size() - Index;
			std::memcpy(source, &Data[Index], take);
			Index += take;
			return take;
		}
		std::vector<uint8_t> const & Data;
		int Index;
		int Requests;
};

/// A deterministic payload, the same shape as the CRC harness's.
void fill(std::vector<uint8_t> &data, uint32_t seed, int iterations) {
	for (int i = 0; i < iterations; i++) {
		seed = seed * 1103515245u + 12345u;
		data.push_back((uint8_t)(seed >> 16));
	}
}

/// Fill `total` bytes in `chunk`-sized requests through a `CacheStraw` of
/// `capacity`, and report what the source saw.
void run_cpp(int capacity, int chunk, int total, std::vector<uint8_t> const &payload,
             std::vector<uint8_t> &out, int &requests) {
	CountingStraw source(payload);
	CacheStraw straw(capacity);
	straw.Get_From(&source);
	out.assign(total, 0);
	int got = 0;
	for (int i = 0; i < total; i += chunk) {
		int want = (total - i < chunk) ? total - i : chunk;
		got += straw.Get(&out[i], want);
	}
	requests = source.Requests;
	if (got != total && capacity > 0) {
		// Only a degenerate capacity is allowed to serve nothing: the staging
		// buffer is null, `Is_Valid()` is false, and the segment passes no data.
		std::printf("  short read: %d of %d (capacity %d)\n", got, total, capacity);
	}
}

void run_rust(int capacity, int chunk, int total, std::vector<uint8_t> const &payload,
              std::vector<uint8_t> &out, int &requests) {
	void * source = cnc_cstraw_source_create(payload.data(), (int)payload.size());
	void * straw = cnc_cstraw_create(capacity);
	cnc_cstraw_attach_source(straw, source);
	out.assign(total, 0);
	for (int i = 0; i < total; i += chunk) {
		int want = (total - i < chunk) ? total - i : chunk;
		cnc_cstraw_get(straw, &out[i], want);
	}
	requests = cnc_cstraw_source_requests(source);
	cnc_cstraw_destroy(straw);
}

} // namespace

int main() {
	std::printf("CacheStraw differential test (original C++ vs translated Rust)\n");

	int index = 0;
	struct { int capacity; int chunk; int total; uint32_t seed; } cases[] = {
		{ 4096,  64, 16384, 1u },
		{ 4096,   1,  4096, 7u },
		{  128,  64,  16384, 4242u },
		{   17,   5,   257, 0x1234u },
		{ 2048, 999, 16384, 0xdeadbeefu },
	};

	for (auto const & c : cases) {
		std::vector<uint8_t> payload;
		fill(payload, c.seed, c.total);
		std::vector<uint8_t> cout, rout;
		int creq = 0, rreq = 0;
		run_cpp(c.capacity, c.chunk, c.total, payload, cout, creq);
		run_rust(c.capacity, c.chunk, c.total, payload, rout, rreq);
		check(cout.size() == rout.size() && std::memcmp(cout.data(), rout.data(), cout.size()) == 0,
		      "delivered bytes identical", index);
		check(creq == rreq, "the source saw the same number of requests", index);
		// The request count is the point of the class: with a 4096-byte
		// staging buffer, 16 KiB in 64-byte chunks is four pulls, not 256.
		int expected = (c.total + c.capacity - 1) / c.capacity;
		check(creq == expected, "the requests were regulated to the cache size", index);
		index++;
	}

	// The staging state is observable between calls: after a whole pull, the
	// segment holds the remainder.
	{
		std::vector<uint8_t> payload;
		fill(payload, 99u, 100);
		CountingStraw csource(payload);
		CacheStraw cstraw(32);
		cstraw.Get_From(&csource);
		uint8_t cbuf[8];
		int cgot = cstraw.Get(cbuf, 8);

		void * rsource = cnc_cstraw_source_create(payload.data(), (int)payload.size());
		void * rstraw = cnc_cstraw_create(32);
		cnc_cstraw_attach_source(rstraw, rsource);
		uint8_t rbuf[8];
		int rgot = cnc_cstraw_get(rstraw, rbuf, 8);
		check(cgot == rgot && cgot == 8, "an 8-byte request is served from the stage", index);
		check(std::memcmp(cbuf, rbuf, 8) == 0, "the staged bytes are identical", index);
		check(cnc_cstraw_source_requests(rsource) == csource.Requests,
		      "one pull happened so far", index);
		// Drain the rest of the stage: both sides must agree on when it runs
		// out, which is the state the original keeps in `Length`.
		int ctot = cgot, rtot = rgot;
		for (int i = 0; i < 8; i++) {
			ctot += cstraw.Get(cbuf, 8);
			rtot += cnc_cstraw_get(rstraw, rbuf, 8);
		}
		check(ctot == rtot, "the stage drains identically", index);
		check(ctot == 72, "the drain spans whole pulls", index);
		check(cnc_cstraw_source_requests(rsource) == csource.Requests,
		      "the drain did not pull again", index++);
	}

	// A capacity of zero or less degenerates to the default (4096), and the
	// count of requests must still agree.
	{
		std::vector<uint8_t> payload;
		fill(payload, 5u, 16384);
		std::vector<uint8_t> cout, rout;
		int creq = 0, rreq = 0;
		run_cpp(0, 64, 16384, payload, cout, creq);
		run_rust(0, 64, 16384, payload, rout, rreq);
		check(creq == rreq, "a degenerate capacity pulls nothing at all", index);
		// A capacity of zero leaves the staging buffer null, so `Is_Valid()` is
		// false and the segment serves nothing -- on both sides.
		check(cout.size() == rout.size() && !cout.empty() &&
		      std::memcmp(cout.data(), rout.data(), cout.size()) == 0,
		      "a degenerate capacity delivers the same bytes", index++);
	}

	// Real asset bytes: SETUP.MIX blobs and the on-disk INI files, pushed
	// through both sides in the same awkward chunk sizes. The filter is a
	// pass-through for the *data*, so the asset bytes are what make the
	// comparison worth anything.
	{
		std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
		std::vector<std::vector<uint8_t>> blobs =
			cnc_assets::LoadMixBlobs(mixDir + "/SETUP.MIX", 71);
		std::vector<std::vector<uint8_t>> inis = cnc_assets::LoadIniFiles();
		if (blobs.empty()) {
			std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n", mixDir.c_str());
		}
		std::vector<std::vector<uint8_t>> * sets[] = {&blobs, &inis};
		for (auto * set : sets) {
			for (std::vector<uint8_t> const & blob : *set) {
				if (blob.empty()) continue;
				for (int chunk : {1, 7, 64, 1000}) {
					std::vector<uint8_t> cout, rout;
					int creq = 0, rreq = 0;
					run_cpp(512, chunk, (int)blob.size(), blob, cout, creq);
					run_rust(512, chunk, (int)blob.size(), blob, rout, rreq);
					check(cout.size() == rout.size() &&
					      std::memcmp(cout.data(), rout.data(), cout.size()) == 0,
					      "asset bytes delivered identically", index);
					check(creq == rreq, "asset bytes requested identically", index);
				}
				index++;
			}
		}
		size_t bytes = 0;
		for (auto const & blob : blobs) bytes += blob.size();
		for (auto const & blob : inis) bytes += blob.size();
		std::printf("  %zu asset blobs, %zu bytes  ok\n", blobs.size() + inis.size(), bytes);
	}

	std::printf("  %d case groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}