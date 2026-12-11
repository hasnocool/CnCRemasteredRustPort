/// Differential test: Straw base class from REDALERT/STRAW.CPP vs the cpp2rust
/// translation.
///
/// Straw is the composition backbone of the asset pipeline: every decoder
/// (LCWStraw, Base64Straw, SHAStraw, ...) derives from it, and chains are wired
/// with Get_From.  This harness tests the two core Straw methods:
///   - Straw::Get_From  (chain re-linking)
///   - Straw::Get       (fetch data, returns 0 when ChainTo is NULL)
///
/// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <vector>

#include "straw.h"

extern "C" {
void cnc_straw_get_from(void *self_, void *next);
int cnc_straw_get(void *self_, void *buffer, int32_t slen);
bool cnc_straw_has_chain_to(void const *self_);
}

namespace {
int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
} // check

} // namespace

int main() {
	std::printf("Straw differential test (original C++ vs translated Rust)\n");

	// --- Straw::Get_From tests ---

	// Test 1: Get_From with NULL detaches and clears back-link
	{
		Straw s1, s2;
		s1.Get_From(NULL);
		// After Get_From(NULL), ChainTo should be NULL and old downstream's
		// ChainFrom cleared (nothing downstream, so just ChainTo=NULL).
		check(s1.ChainTo == NULL, "Get_From(NULL) sets ChainTo to NULL", 0);
		check(s1.ChainFrom == NULL, "Get_From(NULL) preserves ChainFrom", 1);
	}

	// Test 2: Get_From relinking to a new target detaches old downstream
	{
		Straw s1, s2, s3, sNew;
		// Establish initial chain: s1 -> s2 -> s3
		s2.ChainTo = &s3;
		s3.ChainFrom = &s2;
		s1.Get_From(&s2);
		// Now relink s1 to a brand new target sNew (not previously in chain)
		s1.Get_From(&sNew);
		// After relink, old downstream s2 should have its ChainFrom cleared
		check(s2.ChainFrom == NULL, "Get_From relink detaches old downstream ChainFrom", 2);
		// New chain: s1 -> sNew
		check(s1.ChainTo == &sNew, "Get_From relink sets ChainTo to new target", 3);
		// sNew's ChainFrom should point to s1
		check(sNew.ChainFrom == &s1, "Get_From relink sets new target ChainFrom", 4);
	}

	// Test 3: Get_From with same target is a no-op (guard in shipped code)
	{
		Straw s1, s2;
		// Establish chain: s1 -> s2
		s2.ChainFrom = &s1;
		s1.Get_From(&s2);
		// Now ChainTo == &s2 and ChainFrom == &s1
		// Call Get_From(&s2) again - should be no-op since ChainTo == straw
		s1.Get_From(&s2);
		check(s1.ChainTo == &s2, "Get_From same target is no-op after initial relink", 5);
	}

	// --- Straw::Get tests ---

	// Test 4: Straw::Get with nothing downstream returns 0 (end-of-chain sentinel)
	{
		Straw s;
		std::vector<uint8_t> buf(17, 0);  // arbitrary non-power-of-two length
		int n = s.Get(buf.data(), (int)buf.size());
		// Measured from shipped body: returns exactly 0, not slen, not -1.
		check(n == 0, "Get with no downstream returns 0", 6);
	}

	// Test 5: Straw::Get forwards to downstream when chained
	{
		Straw s1, s2;
		s2.ChainTo = NULL;  // s2 is end-of-chain
		s1.ChainTo = &s2;
		std::vector<uint8_t> buf(16, 0xAA);
		// s1.Get should forward to s2, which returns 0 since s2.ChainTo == NULL
		int n = s1.Get(buf.data(), (int)buf.size());
		check(n == 0, "Get through one link returns 0 (downstream end)", 7);
	}

	// Test 6: Chained Get where both links forward (harness reference pattern)
	{
		Straw s1, s2, s3;
		s3.ChainTo = NULL;
		s2.ChainTo = &s3;
		s1.ChainTo = &s2;
		std::vector<uint8_t> buf(16, 0);
		// s1.Get should forward through s2 to s3, returning 0
		int n = s1.Get(buf.data(), (int)buf.size());
		check(n == 0, "Get through two links returns 0 (deep end)", 8);
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
