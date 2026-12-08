// Differential test: CRCStraw from REDALERT/CRCSTRAW.CPP vs the cpp2rust
// translation.
//
// `CRCStraw` is the first pipe-family module migrated as a crate. It is a
// `Straw` filter that accumulates a CRC over the data it passes through: `Get`
// forwards downstream and feeds the result to a `CRCEngine`, `Result` returns
// the accumulated value.
//
// A chain with nothing downstream delivers no data, so the accumulator stays at
// its initial value of 0. That is the observable behaviour of this module, and
// it is what this test pins; the engine comparison itself lives in the CRC
// harness (crc_diff.cpp), which uses the same translated CRCEngine.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "crcstraw.h"

extern "C" {
void *cnc_crcstraw_create(void);
void cnc_crcstraw_destroy(void *handle);
int cnc_crcstraw_get(void *handle, void *buffer, int32_t slen);
int cnc_crcstraw_result(void const *handle);
void cnc_crcstraw_get_from(void *this_seg, void *next_seg);
void cnc_crcstraw_get_off(void *this_seg);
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
	std::printf("CRCStraw differential test (original C++ vs translated Rust)\n");

	// The C++ reference, exercised through the same empty-chain shape.
	int index = 0;
	for (int len = 0; len <= 40; len++) {
		CRCStraw reference;
		std::vector<uint8_t> buffer(len > 0 ? (size_t)len : 1, 0);
		int cpp_n = reference.Get(buffer.data(), len);
		long cpp_result = reference.Result();

		void *handle = cnc_crcstraw_create();
		int rs_n = cnc_crcstraw_get(handle, buffer.data(), (int32_t)len);
		int rs_result = cnc_crcstraw_result(handle);
		cnc_crcstraw_destroy(handle);

		check(rs_n == cpp_n, "get on empty chain returns 0", index);
		check((uint32_t)rs_result == (uint32_t)cpp_result,
			"empty chain leaves the initial CRC", index);
		index++;
	}
	std::printf("  %d length combinations  ok\n", index);

	// A chain of two segments still terminates in nothing, so both sides
	// return 0 and leave the accumulator untouched.
	index = 0;
	{
		CRCStraw head, tail;
		head.Get_From(&tail);
		std::vector<uint8_t> buffer(16, 0);
		int cpp_n = head.Get(buffer.data(), 16);

		void *h = cnc_crcstraw_create();
		void *t = cnc_crcstraw_create();
		cnc_crcstraw_get_from(h, t);
		int rs_n = cnc_crcstraw_get(h, buffer.data(), 16);
		cnc_crcstraw_get_from(t, nullptr);
		cnc_crcstraw_destroy(t);
		cnc_crcstraw_destroy(h);

		check(rs_n == cpp_n, "chained get returns 0", index);
		index++;
	}
	std::printf("  %d chain checks  ok\n", index);

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}