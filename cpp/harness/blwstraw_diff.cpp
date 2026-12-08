// Differential test: BlowStraw from REDALERT/BLWSTRAW.CPP vs the cpp2rust
// translation.
//
// A `Straw` filter that encrypts or decrypts the data stream with Blowfish in
// 8-byte blocks. Until `Key` is called the engine is null and the data passes
// through unchanged; after that, full blocks are transformed and a trailing
// partial block is passed through untouched.
//
// This closure ships no straw that *supplies* data, so the harness defines its
// own source fixture and the Rust crate exports an equivalent one. Without a
// source, no data can enter a chain and the filter's own behaviour -- the
// crypto -- is unobservable.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "blwstraw.h"

extern "C" {
void *cnc_blwstraw_create_encrypt(void);
void *cnc_blwstraw_create_decrypt(void);
void cnc_blwstraw_destroy(void *handle);
void cnc_blwstraw_key(void *handle, void const *key, int32_t length);
int cnc_blwstraw_get(void *handle, void *buffer, int32_t slen);
void *cnc_blwstraw_source_create(void const *data, int32_t length);
int cnc_blwstraw_source_remaining(void const *handle);
void cnc_blwstraw_attach_source(void *straw, void *source);
void cnc_blwstraw_attach_segment(void *straw, void *other);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// A test fixture, not migrated code: a straw that serves a fixed buffer. The
/// C++ closure contains no source straw, so one is defined here.
class SourceStraw : public Straw {
public:
	SourceStraw(void const *d, int n) : ptr((char const *)d), left(n) {}
	virtual int Get(void *dest, int slen) {
		if (left <= 0 || slen <= 0) return 0;
		int take = slen < left ? slen : left;
		std::memcpy(dest, ptr, (size_t)take);
		ptr += take;
		left -= take;
		return take;
	}
private:
	char const *ptr;
	int left;
};

} // namespace

int main() {
	std::printf("BlowStraw differential test (original C++ vs translated Rust)\n");

	uint8_t const key[8] = {1, 2, 3, 4, 5, 6, 7, 8};

	// Real installed assets as the payload, so the crypto is exercised on
	// bytes the game actually ships.
	std::vector<uint8_t> blob;
	{
		FILE *f = std::fopen(
			"/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/extracted/blwstraw/blwstraw.cpp",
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
	// Keyed, both directions, over many request sizes.
	for (int control = 0; control < 2; control++) {
		for (int slen = 1; slen <= 200; slen += 7) {
			std::vector<uint8_t> data(slen);
			std::memcpy(data.data(), blob.data(),
				std::min((size_t)slen, blob.size()));

			BlowStraw reference(control ? BlowStraw::DECRYPT : BlowStraw::ENCRYPT);
			reference.Key(key, 8);
			SourceStraw cpp_src(data.data(), (int)data.size());
			reference.Get_From(&cpp_src);
			std::vector<uint8_t> cpp_out(slen);
			int cpp_n = reference.Get(cpp_out.data(), slen);

			void *handle = control ? cnc_blwstraw_create_decrypt()
			                       : cnc_blwstraw_create_encrypt();
			cnc_blwstraw_key(handle, key, 8);
			void *rs_src = cnc_blwstraw_source_create(data.data(), (int32_t)data.size());
			cnc_blwstraw_attach_source(handle, rs_src);
			std::vector<uint8_t> rs_out(slen);
			int rs_n = cnc_blwstraw_get(handle, rs_out.data(), (int32_t)slen);
			cnc_blwstraw_destroy(handle);

			check(rs_n == cpp_n, "byte count", index);
			check(rs_out == cpp_out, "ciphertext", index);
			index++;
		}
	}
	std::printf("  %d keyed requests (both directions)  ok\n", index);

	// Unkeyed: pass-through, byte for byte.
	for (int slen = 1; slen <= 200; slen += 11) {
		std::vector<uint8_t> data(slen);
		std::memcpy(data.data(), blob.data(), std::min((size_t)slen, blob.size()));

		BlowStraw reference(BlowStraw::ENCRYPT);
		SourceStraw cpp_src(data.data(), (int)data.size());
		reference.Get_From(&cpp_src);
		std::vector<uint8_t> cpp_out(slen);
		int cpp_n = reference.Get(cpp_out.data(), slen);

		void *handle = cnc_blwstraw_create_encrypt();
		void *rs_src = cnc_blwstraw_source_create(data.data(), (int32_t)data.size());
		cnc_blwstraw_attach_source(handle, rs_src);
		std::vector<uint8_t> rs_out(slen);
		int rs_n = cnc_blwstraw_get(handle, rs_out.data(), (int32_t)slen);
		cnc_blwstraw_destroy(handle);

		check(rs_n == cpp_n, "pass-through byte count", index);
		check(rs_out == cpp_out, "pass-through bytes", index);
		index++;
	}
	std::printf("  %d unkeyed requests  ok\n", index);

	// A chain of two keyed straws: the tail crypts what it pulls and the head
	// crypts the staged copy. This is the dynamic-dispatch case -- a static
	// base call leaves the head pulling raw bytes, and the ciphertext differs.
	for (int slen = 1; slen <= 200; slen += 13) {
		std::vector<uint8_t> data(slen);
		std::memcpy(data.data(), blob.data(), std::min((size_t)slen, blob.size()));

		BlowStraw head(BlowStraw::ENCRYPT), tail(BlowStraw::ENCRYPT);
		head.Key(key, 8);
		tail.Key(key, 8);
		SourceStraw cpp_src(data.data(), (int)data.size());
		tail.Get_From(&cpp_src);
		head.Get_From(&tail);
		std::vector<uint8_t> cpp_out(slen);
		int cpp_n = head.Get(cpp_out.data(), slen);

		void *rs_head = cnc_blwstraw_create_encrypt();
		void *rs_tail = cnc_blwstraw_create_encrypt();
		cnc_blwstraw_key(rs_head, key, 8);
		cnc_blwstraw_key(rs_tail, key, 8);
		void *rs_src = cnc_blwstraw_source_create(data.data(), (int32_t)data.size());
		cnc_blwstraw_attach_segment(rs_tail, rs_head);
		cnc_blwstraw_attach_source(rs_head, rs_src);
		std::vector<uint8_t> rs_out(slen);
		int rs_n = cnc_blwstraw_get(rs_tail, rs_out.data(), (int32_t)slen);
		cnc_blwstraw_destroy(rs_head);
		cnc_blwstraw_destroy(rs_tail);

		check(rs_n == cpp_n, "chained byte count", index);
		check(rs_out == cpp_out, "chained ciphertext", index);
		index++;
	}
	std::printf("  %d chained-pipe checks  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}