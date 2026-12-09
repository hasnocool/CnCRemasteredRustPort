// Differential test: the random-number tables from TIBERIANDAWN/RAND.CPP vs the
// cpp2rust translation.
//
// This is the Tiberian Dawn copy -- the Red Alert twin is `cnc_rand`. The
// unit is two functions and one 256-byte table. It was recorded as blocked
// by the six MASM instructions behind `Fixed_To_Cardinal`; they are a pure
// 32-bit unsigned expression, and this harness proves the re-spelling against
// the *real* instructions by running them through GNU inline assembly:
//
//     mul     edx              EDX:EAX = EAX * EDX, unsigned
//     add     eax,080h         round up by half a fixed unit
//     test    eax,0FF000000h   any bit above the low 24 set?
//     jz      ok
//     mov     eax,000FFFFFFh   overflow: clamp to 0xFFFF after the shift
//     ok:
//     shr     eax,8            fixed -> cardinal
//
// The two details a first reading gets wrong, and which the first section
// pins: `mul edx` keeps only the **low 32 bits** of the 64-bit product (so a
// product that overflows is truncated, not clamped), and the overflow test runs
// **after** the `+0x80`. `Fixed_To_Cardinal(0x10000, 0x10000)` is 0, not
// 0xFFFF.
//
// The second hazard is the shipped `((unsigned char&)SimRandIndex)++`, which
// increments the **low byte** of the index. It wraps 255 -> 0, so the 256th draw
// returns table[0], not an out-of-bounds read. The second section pins the
// permutation, the first/last draws, and the wrap.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>

#include "rand.h"

// C ABI of the Rust translation.
extern "C" {
unsigned cnc_rand_td_fixed_to_cardinal(unsigned base, unsigned fixed);
int cnc_rand_td_sim_random();
int cnc_rand_td_sim_irandom(int minval, int maxval);
void cnc_rand_td_reset();
int cnc_rand_td_index();
}

namespace {

int checks = 0;
int failures = 0;

// The case index is the check counter: monotonic across the whole run.
void check(bool ok, char const *what) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, checks); failures++; }
}

void check_eq(long c, long r, char const *what) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n",
		            what, checks, c, r);
		failures++;
	}
}

/// The shipped instruction sequence, run through GNU inline assembly. This is
/// the reference the re-spelling is measured against -- not a second copy of
/// the C++ function.
unsigned fixed_to_cardinal_asm(unsigned base, unsigned fixed)
{
	unsigned res;
	__asm__ (
		"mull   %[f]\n\t"
		"addl   $0x80, %%eax\n\t"
		"testl  $0xFF000000, %%eax\n\t"
		"jz     1f\n\t"
		"movl   $0x00FFFFFF, %%eax\n\t"
		"1:\n\t"
		"shrl   $8, %%eax\n\t"
		: "=a"(res)
		: "0"(base), [f] "r"(fixed)
		: "edx", "cc");
	return res;
}

/// Structurally identical snapshots: same inputs, same reads, only the entry
/// point differs.
struct Snapshot {
	unsigned f2c;
	int draw;
	int index;
	int irandom;
};

Snapshot c_side(unsigned base, unsigned fixed, int lo, int hi)
{
	Snapshot s;
	s.f2c = Fixed_To_Cardinal(base, fixed);
	SimRandIndex = 0;
	s.draw = Sim_Random();
	s.index = SimRandIndex;
	SimRandIndex = 0;
	s.irandom = Sim_IRandom(lo, hi);
	SimRandIndex = 0;
	return s;
}

Snapshot rust_side(unsigned base, unsigned fixed, int lo, int hi)
{
	Snapshot s;
	s.f2c = cnc_rand_td_fixed_to_cardinal(base, fixed);
	cnc_rand_td_reset();
	s.draw = cnc_rand_td_sim_random();
	s.index = cnc_rand_td_index();
	cnc_rand_td_reset();
	s.irandom = cnc_rand_td_sim_irandom(lo, hi);
	cnc_rand_td_reset();
	return s;
}

void compare_snapshot(unsigned base, unsigned fixed, int lo, int hi,
                      char const *what)
{
	Snapshot c = c_side(base, fixed, lo, hi);
	Snapshot r = rust_side(base, fixed, lo, hi);
	check_eq(c.f2c, r.f2c, what);
	check_eq(c.draw, r.draw, what);
	check_eq(c.index, r.index, what);
	check_eq(c.irandom, r.irandom, what);
}

} // namespace

int main()
{
	// ------------------------------------------------------------------
	// `Fixed_To_Cardinal`: the shipped routine, instruction for instruction
	// ------------------------------------------------------------------
	std::printf("==> Fixed_To_Cardinal is COORDA.ASM's routine\n");

	struct Case { unsigned base, fixed; } edges[] = {
		{0u, 0u}, {0u, 0xFFFFFFFFu}, {1u, 1u}, {2u, 0x80u},
		{0x80u, 0x80u}, {0xFFu, 0xFFu}, {0x100u, 0x100u},
		{0xFFFFu, 0x100u}, {0xFFFFFFu, 0x100u}, {0xFFFFFFu, 1u},
		{0x1000000u, 1u}, {0x10000u, 0x10000u},
		{0x8000u, 0x10000u}, {0xFFFFu, 0xFFFFu},
		{0xFFFFFFFFu, 0xFFFFFFFFu}, {0xFFFFFFFFu, 0x2u},
	};
	for (unsigned i = 0; i < sizeof(edges) / sizeof(edges[0]); i++) {
		unsigned asm_ans = fixed_to_cardinal_asm(edges[i].base,
		                                         edges[i].fixed);
		unsigned cpp_ans = Fixed_To_Cardinal(edges[i].base, edges[i].fixed);
		unsigned rust_ans = cnc_rand_td_fixed_to_cardinal(edges[i].base,
		                                               edges[i].fixed);
		check_eq(asm_ans, cpp_ans, "Fixed_To_Cardinal edge: asm vs C++");
		check_eq(cpp_ans, rust_ans, "Fixed_To_Cardinal edge: C++ vs Rust");
	}

	// The four pinned consequences of getting the assembly wrong.
	check_eq(Fixed_To_Cardinal(0x10000u, 0x10000u), 0u,
	         "mul edx truncates the low 32 bits, it does not clamp");
	check_eq(Fixed_To_Cardinal(0xFFFFFFu, 0x100u), 0xFFFFu,
	         "the clamp fires after the +0x80");
	check_eq(Fixed_To_Cardinal(0xFFFFu, 0x100u), 0xFFFFu,
	         "a product just under the clamp still rounds to 0xFFFF");
	check_eq(Fixed_To_Cardinal(0u, 0xFFFFFFFFu), 0u,
	         "a zero base is zero whatever the multiplier");

	// A broad pseudo-random sweep of the three implementations.
	{
		unsigned mismatches = 0;
		std::uint32_t state = 0x12345678u;
		for (int i = 0; i < 200000; i++) {
			state = state * 1664525u + 1013904223u;
			unsigned base = state;
			state = state * 1664525u + 1013904223u;
			unsigned fixed = state;
			unsigned asm_ans = fixed_to_cardinal_asm(base, fixed);
			unsigned cpp_ans = Fixed_To_Cardinal(base, fixed);
			unsigned rust_ans = cnc_rand_td_fixed_to_cardinal(base, fixed);
			if (asm_ans != cpp_ans || cpp_ans != rust_ans) {
				mismatches++;
			}
		}
		check_eq(mismatches, 0, "Fixed_To_Cardinal 200000-pair sweep agrees");
	}

	// ------------------------------------------------------------------
	// `Sim_Random`: the shipped table walk and its byte wrap
	// ------------------------------------------------------------------
	std::printf("==> Sim_Random is the shipped permutation\n");

	{
		SimRandIndex = 0;
		cnc_rand_td_reset();
		unsigned mismatches = 0;
		for (int i = 0; i < 600; i++) {
			int c = Sim_Random();
			int r = cnc_rand_td_sim_random();
			if (c != r) { mismatches++; }
		}
		check_eq(mismatches, 0, "Sim_Random 600-draw sequence agrees");
	}

	// After a reset the first draw is table[1] (the increment happens before the
	// read), and the 256th is table[0] -- the byte wrap, not an out-of-bounds
	// index.
	{
		SimRandIndex = 0;
		int first = Sim_Random();
		int draws[256];
		SimRandIndex = 0;
		for (int i = 0; i < 256; i++) { draws[i] = Sim_Random(); }
		check_eq(first, 0xCE, "the first draw after a reset is table[1]");
		check_eq(draws[0], 0xCE, "draw 1 is table[1]");
		check_eq(draws[254], 0x6A, "draw 255 is table[255]");
		check_eq(draws[255], 0x47, "draw 256 is table[0] -- the byte wrap");

		int seen[256] = {0};
		int duplicates = 0;
		for (int i = 0; i < 256; i++) {
			if (draws[i] < 0 || draws[i] > 255) { duplicates++; continue; }
			if (seen[draws[i]]++) { duplicates++; }
		}
		check(duplicates == 0, "256 draws are a permutation of 0..255");
	}

	// The index is always the low byte, so it never grows past 255.
	{
		SimRandIndex = 0;
		int over = 0;
		for (int i = 0; i < 600; i++) {
			Sim_Random();
			if (SimRandIndex < 0 || SimRandIndex > 255) { over++; }
		}
		check(over == 0, "the index wraps at 256, it does not run away");
	}

	// ------------------------------------------------------------------
	// `Sim_IRandom`: the fixed-point range pick
	// ------------------------------------------------------------------
	std::printf("==> Sim_IRandom is the fixed-point range pick\n");

	for (int lo = -5; lo <= 5; lo++) {
		for (int hi = lo; hi <= lo + 10; hi++) {
			compare_snapshot(0u, 0u, lo, hi,
			                 "Sim_IRandom agrees over a small range grid");
		}
	}
	compare_snapshot(0u, 0u, 10, 20, "Sim_IRandom(10, 20) agrees");
	compare_snapshot(0u, 0u, 0, 255, "Sim_IRandom(0, 255) agrees");
	compare_snapshot(0u, 0u, 100, 100, "Sim_IRandom(100, 100) agrees");

	// Pinned values read off the shipped function after a reset: the first draw
	// is 206, and `Fixed_To_Cardinal(20-10, 206) + 10` is 18.
	{
		SimRandIndex = 0;
		check_eq(Sim_IRandom(10, 20), 18, "Sim_IRandom(10, 20) is 18");
		SimRandIndex = 0;
		check_eq(Sim_IRandom(0, 255), 205, "Sim_IRandom(0, 255) is 205");
		SimRandIndex = 0;
		check_eq(Sim_IRandom(100, 100), 100, "Sim_IRandom(100, 100) is 100");
	}

	// ------------------------------------------------------------------
	// Trailer
	// ------------------------------------------------------------------
	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return EXIT_SUCCESS;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return EXIT_FAILURE;
}
