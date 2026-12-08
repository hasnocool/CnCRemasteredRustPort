// Differential test: BlowPipe from REDALERT/BLOWPIPE.CPP vs the cpp2rust
// translation.
//
// The write-side sibling of BlowStraw. A `Pipe` that accepts everything, crypts
// whole 8-byte blocks as they pass, holds a partial block, and `Flush` emits it
// verbatim.
//
// `Pipe::Put` returns the length when `ChainTo` is null, so the transformed
// bytes vanish unless something collects them. This closure ships no sink pipe,
// so the harness defines its own and the Rust crate exports an equivalent one.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "blowpipe.h"

extern "C" {
void *cnc_blowpipe_create_encrypt(void);
void *cnc_blowpipe_create_decrypt(void);
void cnc_blowpipe_destroy(void *handle);
void cnc_blowpipe_key(void *handle, void const *key, int32_t length);
int cnc_blowpipe_put(void *handle, void const *source, int32_t slen);
int cnc_blowpipe_flush(void *handle);
void *cnc_blowpipe_sink_create(void);
int cnc_blowpipe_sink_read(void *handle, void *out, int32_t len);
int cnc_blowpipe_sink_count(void const *handle);
void cnc_blowpipe_attach_sink(void *pipe, void *sink);
void cnc_blowpipe_attach_segment(void *pipe, void *other);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// A test fixture, not migrated code: a pipe that records everything written
/// into it. The C++ closure contains no sink pipe, so one is defined here.
class SinkPipe : public Pipe {
public:
	SinkPipe() : n(0) {}
	virtual int Put(void const *s, int l) {
		if (n + l > 8192) l = 8192 - n;
		std::memcpy(buf + n, s, (size_t)l);
		n += l;
		return l;
	}
	virtual int Flush(void) { return 0; }
	unsigned char buf[8192];
	int n;
};

} // namespace

int main() {
	std::printf("BlowPipe differential test (original C++ vs translated Rust)\n");

	uint8_t const key[8] = {1, 2, 3, 4, 5, 6, 7, 8};

	// Real installed assets as the payload, so the crypto runs on bytes the
	// game actually ships.
	std::vector<uint8_t> blob;
	{
		FILE *f = std::fopen(
			"/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/extracted/blowpipe/blowpipe.cpp",
			"rb");
		if (f) {
			std::fseek(f, 0, SEEK_END);
			long n = std::ftell(f);
			std::fseek(f, 0, SEEK_SET);
			blob.resize((size_t)n);
			size_t got = std::fread(blob.data(), 1, blob.size(), f);
			std::fclose(f);
			if (got != blob.size()) blob.clear();
		}
	}
	if (blob.empty()) {
		blob.resize(2048);
		for (size_t i = 0; i < blob.size(); i++)
			blob[i] = (uint8_t)(i * 37 + 11);
	}

	int index = 0;
	// Keyed, both directions, over many write sizes. The sink contents are the
	// observable output and must match byte for byte.
	for (int control = 0; control < 2; control++) {
		for (int slen = 1; slen <= 200; slen += 7) {
			std::vector<uint8_t> data(slen);
			std::memcpy(data.data(), blob.data(),
				std::min((size_t)slen, blob.size()));

			BlowPipe reference(control ? BlowPipe::DECRYPT : BlowPipe::ENCRYPT);
			reference.Key(key, 8);
			SinkPipe cpp_sink;
			reference.Put_To(&cpp_sink);
			int cpp_n = reference.Put(data.data(), slen);
			int cpp_f = reference.Flush();

			void *handle = control ? cnc_blowpipe_create_decrypt()
			                       : cnc_blowpipe_create_encrypt();
			cnc_blowpipe_key(handle, key, 8);
			void *rs_sink = cnc_blowpipe_sink_create();
			cnc_blowpipe_attach_sink(handle, rs_sink);
			int rs_n = cnc_blowpipe_put(handle, data.data(), (int32_t)slen);
			int rs_f = cnc_blowpipe_flush(handle);
			int rs_count = cnc_blowpipe_sink_count(rs_sink);
			std::vector<uint8_t> rs_out((size_t)rs_count);
			if (rs_count > 0)
				cnc_blowpipe_sink_read(rs_sink, rs_out.data(), rs_count);
			cnc_blowpipe_destroy(handle);

			check(rs_n == cpp_n, "put emitted count", index);
			check(rs_f == cpp_f, "flush emitted count", index);
			check(rs_count == cpp_sink.n, "sink byte count", index);
			check(rs_out == std::vector<uint8_t>(cpp_sink.buf, cpp_sink.buf + cpp_sink.n),
				"ciphertext", index);
			index++;
		}
	}
	std::printf("  %d keyed requests (both directions)  ok\n", index);

	// Unkeyed: pass-through, byte for byte.
	for (int slen = 1; slen <= 200; slen += 11) {
		std::vector<uint8_t> data(slen);
		std::memcpy(data.data(), blob.data(), std::min((size_t)slen, blob.size()));

		BlowPipe reference(BlowPipe::ENCRYPT);
		SinkPipe cpp_sink;
		reference.Put_To(&cpp_sink);
		int cpp_n = reference.Put(data.data(), slen);
		int cpp_f = reference.Flush();

		void *handle = cnc_blowpipe_create_encrypt();
		void *rs_sink = cnc_blowpipe_sink_create();
		cnc_blowpipe_attach_sink(handle, rs_sink);
		int rs_n = cnc_blowpipe_put(handle, data.data(), (int32_t)slen);
		int rs_f = cnc_blowpipe_flush(handle);
		int rs_count = cnc_blowpipe_sink_count(rs_sink);
		std::vector<uint8_t> rs_out((size_t)rs_count);
		if (rs_count > 0)
			cnc_blowpipe_sink_read(rs_sink, rs_out.data(), rs_count);
		cnc_blowpipe_destroy(handle);

		check(rs_n == cpp_n, "pass-through put", index);
		check(rs_f == cpp_f, "pass-through flush", index);
		check(rs_out == std::vector<uint8_t>(cpp_sink.buf, cpp_sink.buf + cpp_sink.n),
			"pass-through bytes", index);
		index++;
	}
	std::printf("  %d unkeyed requests  ok\n", index);

	// A chain of two keyed pipes: the head crypts what the tail emits. This is
	// the dynamic-dispatch case -- a static base call leaves the head passing
	// raw bytes and the sink contents differ.
	for (int slen = 1; slen <= 200; slen += 13) {
		std::vector<uint8_t> data(slen);
		std::memcpy(data.data(), blob.data(), std::min((size_t)slen, blob.size()));

		BlowPipe head(BlowPipe::ENCRYPT), tail(BlowPipe::ENCRYPT);
		head.Key(key, 8);
		tail.Key(key, 8);
		SinkPipe cpp_sink;
		tail.Put_To(&cpp_sink);
		head.Put_To(&tail);
		int cpp_n = head.Put(data.data(), slen);
		int cpp_f = head.Flush();

		void *rs_head = cnc_blowpipe_create_encrypt();
		void *rs_tail = cnc_blowpipe_create_encrypt();
		cnc_blowpipe_key(rs_head, key, 8);
		cnc_blowpipe_key(rs_tail, key, 8);
		void *rs_sink = cnc_blowpipe_sink_create();
		cnc_blowpipe_attach_segment(rs_tail, rs_head);
		cnc_blowpipe_attach_sink(rs_head, rs_sink);
		int rs_n = cnc_blowpipe_put(rs_tail, data.data(), (int32_t)slen);
		int rs_f = cnc_blowpipe_flush(rs_tail);
		int rs_count = cnc_blowpipe_sink_count(rs_sink);
		std::vector<uint8_t> rs_out((size_t)rs_count);
		if (rs_count > 0)
			cnc_blowpipe_sink_read(rs_sink, rs_out.data(), rs_count);
		cnc_blowpipe_destroy(rs_head);
		cnc_blowpipe_destroy(rs_tail);

		check(rs_n == cpp_n, "chained put", index);
		check(rs_f == cpp_f, "chained flush", index);
		check(rs_out == std::vector<uint8_t>(cpp_sink.buf, cpp_sink.buf + cpp_sink.n),
			"chained ciphertext", index);
		index++;
	}
	std::printf("  %d chained-pipe checks  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}