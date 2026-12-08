// Differential test: Base64Pipe from REDALERT/B64PIPE.CPP vs the cpp2rust
// translation.
//
// The write-side sibling of b64straw. A `Pipe` that accepts everything when
// nothing is linked downstream, converts what it can emit in whole blocks, and
// `Flush` drains the staging buffer.
//
// Crucially this harness exercises a *chain of two* segments, which only passes
// if the chain dispatches virtually: the head's output must reach the tail's
// own `Put`. A static base call makes that test fail with the data never
// arriving, which is exactly how the gap was found.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "b64pipe.h"

extern "C" {
void *cnc_b64pipe_create_encode(void);
void *cnc_b64pipe_create_decode(void);
void cnc_b64pipe_destroy(void *handle);
int cnc_b64pipe_put(void *handle, void const *source, int32_t slen);
int cnc_b64pipe_flush(void *handle);
void cnc_b64pipe_put_to(void *this_seg, void *next_seg);
void cnc_b64pipe_put_off(void *this_seg);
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
	std::printf("Base64Pipe differential test (original C++ vs translated Rust)\n");

	// Real source text pushed through the pipe in whole and in chunks.
	std::vector<uint8_t> blob;
	{
		FILE *f = std::fopen(
			"/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/extracted/b64pipe/base64.cpp",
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
		blob.resize(4096);
		for (size_t i = 0; i < blob.size(); i++)
			blob[i] = (uint8_t)(i * 37 + 11);
	}

	int index = 0;
	for (int control = 0; control < 2; control++) {
		Base64Pipe reference(control ? Base64Pipe::DECODE : Base64Pipe::ENCODE);
		int cpp_n = reference.Put(blob.data(), (int32_t)blob.size());
		int cpp_f = reference.Flush();
		void *handle = control ? cnc_b64pipe_create_decode()
		                       : cnc_b64pipe_create_encode();
		int rs_n = cnc_b64pipe_put(handle, blob.data(), (int32_t)blob.size());
		int rs_f = cnc_b64pipe_flush(handle);
		cnc_b64pipe_destroy(handle);
		check(rs_n == cpp_n, "put emitted count", index);
		check(rs_f == cpp_f, "flush emitted count", index);
		index++;
	}
	std::printf("  %d real-asset writes (encode+decode)  ok\n", index);

	// Synthetic: every length 0..=200, which crosses the 3-byte staging
	// boundary in every phase.
	for (int len = 0; len <= 200; len++) {
		std::vector<uint8_t> data(len);
		for (int i = 0; i < len; i++) data[i] = (uint8_t)(i * 37 + 11);
		for (int control = 0; control < 2; control++) {
			Base64Pipe reference(control ? Base64Pipe::DECODE : Base64Pipe::ENCODE);
			int cpp_n = reference.Put(data.data(), len);
			int cpp_f = reference.Flush();
			void *handle = control ? cnc_b64pipe_create_decode()
			                       : cnc_b64pipe_create_encode();
			int rs_n = cnc_b64pipe_put(handle, data.data(), len);
			int rs_f = cnc_b64pipe_flush(handle);
			cnc_b64pipe_destroy(handle);
			check(rs_n == cpp_n, "synthetic put", index);
			check(rs_f == cpp_f, "synthetic flush", index);
			index++;
		}
	}
	std::printf("  %d synthetic lengths x 2 directions  ok\n", index);

	// Chunked writes must accumulate identically to one write.
	for (int chunk = 1; chunk <= 137; chunk = chunk * 2 + 1) {
		std::vector<uint8_t> data(2048);
		for (int i = 0; i < 2048; i++) data[i] = (uint8_t)(i * 13 + 5);

		Base64Pipe reference(Base64Pipe::ENCODE);
		void *handle = cnc_b64pipe_create_encode();
		for (size_t off = 0; off < data.size(); off += chunk) {
			size_t take = off + chunk < data.size() ? chunk : data.size() - off;
			reference.Put(data.data() + off, (int32_t)take);
			cnc_b64pipe_put(handle, data.data() + off, (int32_t)take);
		}
		int cpp_f = reference.Flush();
		int rs_f = cnc_b64pipe_flush(handle);
		cnc_b64pipe_destroy(handle);
		check(rs_f == cpp_f, "chunked flush", index);
		index++;
	}
	std::printf("  %d chunked writes  ok\n", 8);

	// A chain of two segments: the head emits into the tail's own Put, which
	// re-stages and re-emits. This is the dynamic-dispatch case, and it is the
	// one that fails if the chain forwards with a static base call.
	for (int len = 0; len <= 40; len++) {
		std::vector<uint8_t> data(len > 0 ? (size_t)len : 1, 0);
		for (int i = 0; i < len; i++) data[i] = (uint8_t)(i * 29 + 7);

		Base64Pipe head(Base64Pipe::ENCODE), tail(Base64Pipe::ENCODE);
		head.Put_To(&tail);
		int cpp_n = head.Put(data.data(), len);
		int cpp_tail_flush = tail.Flush();
		head.Put_To(nullptr);
		int cpp_head_flush = head.Flush();

		void *h = cnc_b64pipe_create_encode();
		void *t = cnc_b64pipe_create_encode();
		cnc_b64pipe_put_to(h, t);
		int rs_n = cnc_b64pipe_put(h, data.data(), len);
		int rs_tail_flush = cnc_b64pipe_flush(t);
		cnc_b64pipe_put_to(h, nullptr);
		int rs_head_flush = cnc_b64pipe_flush(h);
		cnc_b64pipe_destroy(h);
		cnc_b64pipe_destroy(t);

		check(rs_n == cpp_n, "chained head put", index);
		check(rs_tail_flush == cpp_tail_flush, "chained tail flush", index);
		check(rs_head_flush == cpp_head_flush, "chained head flush", index);
		index++;
	}
	std::printf("  %d chained-pipe checks  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}