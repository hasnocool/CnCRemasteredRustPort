// Differential test: SHAPipe from REDALERT/SHAPIPE.CPP vs the cpp2rust
// translation.
//
// Each side hashes the same payload through an SHAPipe into a collecting sink,
// and the two digests must be identical, as must the bytes that crossed the
// chain. This exercises the `Pipe::Put`/`Flush` dispatch (the sink sits behind
// a base-class pointer), the SHA engine underneath and the digest of the
// classic vector.
//
// The C++ reference is the extraction's SHAPipe with the trimmed xpipe
// (BufferPipe only -- its FilePipe needs FileClass, the original E0038
// blocker).
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "shapipe.h"

// The closure ships no sink pipe; the harness provides one.
class TestSink : public Pipe {
public:
	std::vector<uint8_t> Data;
	int Put(void const *source, int slen) override {
		if (source == nullptr || slen < 1) return 0;
		uint8_t const *bytes = (uint8_t const *)source;
		Data.insert(Data.end(), bytes, bytes + slen);
		return slen;
	}
};

// C ABI of the Rust translation.
extern "C" {
void *cnc_shapipe_create();
void cnc_shapipe_destroy(void *handle);
int32_t cnc_shapipe_put(void *handle, const void *source, int32_t slen);
int32_t cnc_shapipe_flush(void *handle);
int32_t cnc_shapipe_result(void *handle, void *out);
void *cnc_shapipe_sink_create();
void cnc_shapipe_sink_destroy(void *handle);
int32_t cnc_shapipe_sink_count(void const *handle);
int32_t cnc_shapipe_sink_read(void *handle, void *out, int32_t len);
int32_t cnc_shapipe_attach_sink(void *handle, void *sink);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void fill_random(std::vector<uint8_t> &data, uint32_t seed, int iterations) {
	for (int i = 0; i < iterations; i++) {
		seed = seed * 1103515245u + 12345u;
		data.push_back((uint8_t)(seed >> 16));
	}
}

} // namespace

int main() {
	std::printf("SHAPipe differential test (original C++ vs translated Rust)\n");

	int index = 0;
	for (uint32_t seed : {1u, 7u, 4242u}) {
		std::vector<uint8_t> data;
		fill_random(data, seed, 64);

		// C++ side.
		TestSink csink;
		SHAPipe cpipe;
		cpipe.Put_To(&csink);
		cpipe.Put(data.data(), (int)data.size());
		cpipe.Flush();
		uint8_t cdigest[20];
		std::memset(cdigest, 0, sizeof(cdigest));
		cpipe.Result(cdigest);

		// Rust side.
		void *pipe = cnc_shapipe_create();
		void *sink = cnc_shapipe_sink_create();
		cnc_shapipe_attach_sink(pipe, sink);
		cnc_shapipe_put(pipe, data.data(), (int32_t)data.size());
		cnc_shapipe_flush(pipe);
		uint8_t rdigest[20];
		std::memset(rdigest, 0, sizeof(rdigest));
		int rn = cnc_shapipe_result(pipe, rdigest);
		int32_t rcount = cnc_shapipe_sink_count(sink);
		std::vector<uint8_t> rbytes((size_t)rcount);
		cnc_shapipe_sink_read(sink, rbytes.data(), rcount);

		check(rn == 20 && std::memcmp(cdigest, rdigest, 20) == 0,
			"digest identical", index);
		check(csink.Data == rbytes, "forwarded bytes identical", index);
		index++;

		cnc_shapipe_destroy(pipe);
		cnc_shapipe_sink_destroy(sink);
	}
	std::printf("  %d chain cases  ok\n", index);

	// The classic vector on both sides.
	{
		std::vector<uint8_t> abc(3, 'a');
		abc[0] = 'a'; abc[1] = 'b'; abc[2] = 'c';

		TestSink csink;
		SHAPipe cpipe;
		cpipe.Put_To(&csink);
		cpipe.Put(abc.data(), 3);
		cpipe.Flush();
		uint8_t cdigest[20];
		std::memset(cdigest, 0, sizeof(cdigest));
		cpipe.Result(cdigest);

		void *pipe = cnc_shapipe_create();
		void *sink = cnc_shapipe_sink_create();
		cnc_shapipe_attach_sink(pipe, sink);
		cnc_shapipe_put(pipe, abc.data(), 3);
		cnc_shapipe_flush(pipe);
		uint8_t rdigest[20];
		std::memset(rdigest, 0, sizeof(rdigest));
		cnc_shapipe_result(pipe, rdigest);

		static uint8_t const sha1_abc[20] = {
			0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a,
			0xba, 0x3e, 0x25, 0x71, 0x78, 0x50, 0xc2, 0x6c, 0x9c, 0xd0, 0xd8, 0x9d };
		check(std::memcmp(cdigest, rdigest, 20) == 0, "digests agree on abc", index);
		check(std::memcmp(cdigest, sha1_abc, 20) == 0, "sha1 of abc (original value)", index);
		check(std::memcmp(rdigest, sha1_abc, 20) == 0, "sha1 of abc (rust)", index);
		index++;

		cnc_shapipe_destroy(pipe);
		cnc_shapipe_sink_destroy(sink);
	}

	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}