// Differential test: Base64Straw from REDALERT/B64STRAW.CPP vs the cpp2rust
// translation.
//
// A chain that ends in nothing delivers no data, so the observable behaviour is
// the request handling: Get returns 0 and produces nothing. The codec itself is
// covered by the Base64 harness, which uses the same translated functions.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "b64straw.h"

extern "C" {
void *cnc_b64straw_create_encode(void);
void *cnc_b64straw_create_decode(void);
void cnc_b64straw_destroy(void *handle);
int cnc_b64straw_get(void *handle, void *buffer, int32_t slen);
void cnc_b64straw_get_from(void *this_seg, void *next_seg);
void cnc_b64straw_get_off(void *this_seg);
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
	std::printf("Base64Straw differential test (original C++ vs translated Rust)\n");

	int index = 0;
	for (int len = 0; len <= 40; len++) {
		Base64Straw encode(Base64Straw::ENCODE);
		Base64Straw decode(Base64Straw::DECODE);
		std::vector<uint8_t> buffer(len > 0 ? (size_t)len : 1, 0);
		int cpp_enc = encode.Get(buffer.data(), len);
		int cpp_dec = decode.Get(buffer.data(), len);

		void *he = cnc_b64straw_create_encode();
		void *hd = cnc_b64straw_create_decode();
		int rs_enc = cnc_b64straw_get(he, buffer.data(), (int32_t)len);
		int rs_dec = cnc_b64straw_get(hd, buffer.data(), (int32_t)len);
		cnc_b64straw_destroy(he);
		cnc_b64straw_destroy(hd);

		check(rs_enc == cpp_enc, "encode get on empty chain", index);
		check(rs_dec == cpp_dec, "decode get on empty chain", index);
		index++;
	}
	std::printf("  %d length combinations  ok\n", index);

	// A chain of two segments in each direction still ends in nothing.
	index = 0;
	{
		Base64Straw head(Base64Straw::ENCODE);
		Base64Straw tail(Base64Straw::ENCODE);
		head.Get_From(&tail);
		std::vector<uint8_t> buffer(16, 0);
		int cpp_n = head.Get(buffer.data(), 16);

		void *h = cnc_b64straw_create_encode();
		void *t = cnc_b64straw_create_encode();
		cnc_b64straw_get_from(h, t);
		int rs_n = cnc_b64straw_get(h, buffer.data(), 16);
		cnc_b64straw_get_from(t, nullptr);
		cnc_b64straw_destroy(t);
		cnc_b64straw_destroy(h);

		check(rs_n == cpp_n, "chained encode get", index);
		index++;
	}
	std::printf("  %d chain checks  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
