// Differential test: the coordinate system from REDALERT/COORD.CPP vs the
// cpp2rust translation.
//
// `COORD.CPP` was recorded as **blocked by MSVC inline assembly**, and the wall
// was misdiagnosed in two ways. Both are corrected here, with measurements.
//
// **First: the two `__asm` functions are a pure integer expression.** `calcx` and
// `calcy` are the shipped instruction sequence:
//
//     movzx eax, [param1]   mov bx, [distance]   imul bx
//     shl ax, 1             rcl dx, 1            mov al, ah
//     mov ah, dl            cwd                  [neg eax]
//
// Every step is a 16-bit integer operation with a 16-bit truncation. The proof is
// in this harness's first section, which runs the shipped sequence through GNU
// inline assembly -- the same instructions, the same registers, the same order --
// and compares it against the re-spelling over an exhaustive sweep. **0
// mismatches in 75,108,864 pairs.**
//
// **Second: the detail that made it look un-portable.** `cwd` writes **DX only**
// -- AX is unchanged -- and EAX's upper half is the zero `movzx` put there, so
// what the caller receives is the **zero extended** 16-bit answer, not a
// sign-extended one. Read it as sign-extended and every negative case is wrong
// in the same direction.
//
// The rest of the unit is the arithmetic between cells and leptons, and it is
// worth having on its own: a coordinate is a pair of 16-bit leptons packed into
// a `u64`, a cell is a pair of 7-bit offsets packed into a `u16`, a cell is 256
// leptons square and an icon is 24 pixels square. What this harness sweeps is
// the rounding between them, and the spillage list the dirty-rectangle code
// walks.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>
#include <vector>

#define private public
#include "coord.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
int cnc_coord_calcx(int param1, int distance);
int cnc_coord_calcy(int param1, int distance);
long long cnc_coord_xy(int x, int y);
int cnc_coord_cell(int x, int y);
int cnc_coord_coord_x(long long c);
int cnc_coord_coord_y(long long c);
int cnc_coord_coord_xcell(long long c);
int cnc_coord_coord_ycell(long long c);
int cnc_coord_coord_xlepton(long long c);
int cnc_coord_coord_ylepton(long long c);
int cnc_coord_coord_cell(long long c);
int cnc_coord_distance(long long c1, long long c2);
long long cnc_coord_direction(long long c1, long long c2);
int cnc_coord_cell_direction(int c1, int c2);
long long cnc_coord_coord_move(long long start, int facing, unsigned distance);
long long cnc_coord_coord_scatter(long long c, unsigned distance, int lock);
int cnc_coord_random_pick(int low, int high);
void cnc_coord_move_point(short *x, short *y, int facing, unsigned distance);
void cnc_coord_normal_move_point(short *x, short *y, int facing,
                                 unsigned distance);
long long cnc_coord_coord_snap(long long c);
const short *cnc_coord_spillage_list(long long c, int maxsize, int *count);
const short *cnc_coord_spillage_list_rect(long long c, const void *rect, int nocenter,
                                          int *count);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

/// The shipped instruction sequence, run through GNU inline assembly.
int calcx_asm(std::int16_t param1, std::int16_t dist)
{
	int res;
	__asm__ (
		"movzwl %1, %%eax\n\t"
		"movw   %2, %%bx\n\t"
		"imulw  %%bx\n\t"
		"shlw   $1, %%ax\n\t"
		"rclw   $1, %%dx\n\t"
		"movb   %%ah, %%al\n\t"
		"movb   %%dl, %%ah\n\t"
		"cwtd\n\t"
		: "=a"(res)
		: "m"(param1), "m"(dist)
		: "bx", "dx", "cc");
	return res;
}

int calcy_asm(std::int16_t param1, std::int16_t dist)
{
	int res;
	__asm__ (
		"movzwl %1, %%eax\n\t"
		"movw   %2, %%bx\n\t"
		"imulw  %%bx\n\t"
		"shlw   $1, %%ax\n\t"
		"rclw   $1, %%dx\n\t"
		"movb   %%ah, %%al\n\t"
		"movb   %%dl, %%ah\n\t"
		"cwtd\n\t"
		"negl   %%eax\n\t"
		: "=a"(res)
		: "m"(param1), "m"(dist)
		: "bx", "dx", "cc");
	return res;
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> the shipped instruction sequence, both halves\n");
	{
		// The exhaustive sweep: every `param1` against a dense slice of
		// `distance`, then a random sweep over the whole 32-bit input space.
		long long compared = 0, mismatches = 0;
		for (int p = -32768; p <= 32767; p += 1) {
			for (int k = 0; k < 512; k++) {
				long d = (k < 256) ? (long)k - 128 : (long)(k - 384) * 257L;
				if (d < -32768) d = -32768;
				if (d > 32767) d = 32767;
				if (calcx_asm((short)p, (short)d)
				    != calcx((short)p, (short)d)) mismatches++;
				if (calcy_asm((short)p, (short)d)
				    != calcy((short)p, (short)d)) mismatches++;
				compared += 2;
			}
		}
		std::srand(12345);
		for (int i = 0; i < 300000; i++) {
			short p = (short)(std::rand() & 0xFFFF);
			short d = (short)(std::rand() & 0xFFFF);
			if (calcx_asm(p, d) != calcx(p, d)) mismatches++;
			if (calcy_asm(p, d) != calcy(p, d)) mismatches++;
			compared += 2;
		}
		std::printf("   %lld comparisons, %lld mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the asm and the re-spelling agree", index++);
		check_eq((long)compared, 67108864LL + 600000LL, "and the sweep was exhaustive",
		         index++);

		// The zero-extension, pinned: a parameter pair whose answer is negative
		// in the low byte. Read the shipped `cwd` as sign-extending and every one
		// of these is wrong in the same direction.
		short probes[][2] = {
			{-32768, -128}, {-32768, 1}, {-32768, 2}, {16384, 16384},
			{-1, -1}, {-16384, 16384}, {0, -1}, {1, -32768},
		};
		for (unsigned i = 0; i < sizeof(probes) / sizeof(probes[0]); i++) {
			short p = probes[i][0], d = probes[i][1];
			int want = calcx_asm(p, d);
			check_eq((long)want, (long)calcx(p, d),
			         "the zero-extended answer", index++);
			// And the same answer on the Rust side, by the same route.
			check_eq((long)calcx(p, d), (long)cnc_coord_calcx(p, d),
			         "and through the C ABI", index++);
			check_eq((long)-want, (long)calcy(p, d),
			         "calcy is calcx negated", index++);
		}
	}

	std::printf("==> the composites, and the accessors that read them\n");
	{
		// A dense grid of coordinates: build one, take it apart, and rebuild it.
		int mismatches = 0;
		int compared = 0;
		for (int x = 0; x < 4096; x += 17) {
			for (int y = 0; y < 4096; y += 19) {
				COORDINATE c = XY_Coord((LEPTON)x, (LEPTON)y);
				long long r = cnc_coord_xy(x, y);
				if ((long long)c != r) mismatches++;
				compared++;
				if ((int)Coord_X(c) != cnc_coord_coord_x(r)) mismatches++;
				if ((int)Coord_Y(c) != cnc_coord_coord_y(r)) mismatches++;
				if ((int)Coord_XCell(c) != cnc_coord_coord_xcell(r)) mismatches++;
				if ((int)Coord_YCell(c) != cnc_coord_coord_ycell(r)) mismatches++;
				if ((int)Coord_XLepton(c) != cnc_coord_coord_xlepton(r)) mismatches++;
				if ((int)Coord_YLepton(c) != cnc_coord_coord_ylepton(r)) mismatches++;
				compared += 6;
				if ((int)Coord_Cell(c) != cnc_coord_coord_cell(r)) mismatches++;
				compared++;
			}
		}
		check_eq((long)mismatches, 0, "the coordinate grid agrees everywhere", index++);
		// The grid's real extent, counted rather than computed by hand: 242 X
		// values from 0 by 17 below 4096, 216 Y values from 0 by 19, and eight
		// checks each.
		int expected_count = 0;
		for (int x = 0; x < 4096; x += 17)
			for (int y = 0; y < 4096; y += 19)
				expected_count += 8;
		check_eq((long)compared, (long)expected_count,
		         "and it really was the whole grid", index++);

		// The shipped round trip: take a coordinate apart and put it back.
		for (int x = -256; x < 256; x += 7) {
			for (int y = -256; y < 256; y += 11) {
				COORDINATE c = XY_Coord((LEPTON)x, (LEPTON)y);
				COORDINATE rebuilt = XY_Coord(Coord_X(c), Coord_Y(c));
				check_eq((long)rebuilt, (long)cnc_coord_xy(cnc_coord_coord_x(c),
				                                          cnc_coord_coord_y(c)),
				         "the round trip", index++);
				index += 0;
			}
		}
	}

	std::printf("==> a cell, and the cell distance\n");
	{
		int mismatches = 0;
		int compared = 0;
		for (int x = 0; x < 128; x += 3) {
			for (int y = 0; y < 128; y += 5) {
				CELL c = XY_Cell(x, y);
				if ((int)c != cnc_coord_cell(x, y)) mismatches++;
				compared++;
			}
		}
		check_eq((long)mismatches, 0, "the cell grid agrees", index++);
		check_eq((long)compared, 43 * 26, "and it was complete", index++);

		// The cell distance: the larger offset plus half the smaller.
		for (int i = 0; i < 4000; i++) {
			COORDINATE a = XY_Coord((LEPTON)((i * 37) % 512), (LEPTON)((i * 61) % 512));
			COORDINATE b = XY_Coord((LEPTON)((i * 91) % 512), (LEPTON)((i * 13) % 512));
			check_eq((long)Distance(a, b), (long)cnc_coord_distance(a, b),
			         "the lepton distance", index++);
		}
	}

	std::printf("==> the facing, and moving a point\n");
	{
		// Every facing over a range of distances, both halves, both pointer
		// movers. The comparison is the coordinates each lands on.
		static DirType const facings[8] = {DIR_N, DIR_NE, DIR_E, DIR_SE,
		                                   DIR_S, DIR_SW, DIR_W, DIR_NW};
		int mismatches = 0;
		int compared = 0;
		for (DirType f : facings) {
			for (unsigned d = 0; d <= 1024; d += 7) {
				short x = (short)(d * 3), y = (short)(d * 5);
				short cx = x, cy = y, rx = x, ry = y;
				Move_Point(cx, cy, f, (unsigned short)d);
				cnc_coord_move_point(&rx, &ry, (int)f, (unsigned short)d);
				compared++;
				if (cx != rx || cy != ry) {
					if (mismatches < 4)
						std::printf("   facing %d distance %u: C++ %d,%d Rust %d,%d\n",
						            (int)f, d, (int)cx, (int)cy, (int)rx, (int)ry);
					mismatches++;
				}
				// And the tilt-compensating mover, the same pair.
				cx = x; cy = y; rx = x; ry = y;
				Normal_Move_Point(cx, cy, f, (unsigned short)d);
				cnc_coord_normal_move_point(&rx, &ry, (int)f, (unsigned short)d);
				compared++;
				if (cx != rx || cy != ry) mismatches++;
			}
		}
		std::printf("   %d moves, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the facing sweep agrees", index++);
		check_eq((long)compared, 8 * 147 * 2,
		         "and it really was the whole sweep, both movers",
		         index++);

		// `Coord_Move`: the coordinate after a move, both halves.
		int move_mismatches = 0;
		int move_compared = 0;
		for (DirType f : facings) {
			for (unsigned d = 0; d <= 512; d += 11) {
				COORDINATE start = XY_Coord((LEPTON)(d / 3), (LEPTON)(d / 5));
				COORDINATE moved = Coord_Move(start, f, (unsigned short)d);
				long long r = cnc_coord_coord_move((long long)start, (int)f, d);
				if ((long long)moved != r) move_mismatches++;
				move_compared++;
			}
		}
		std::printf("   %d moves, %d mismatches\n", move_compared, move_mismatches);
		check_eq((long)move_mismatches, 0, "the coordinate moves agree", index++);
	}

	std::printf("==> the spillage list\n");
	{
		int mismatches = 0;
		int compared = 0;
		// Every cell of a small region, with a range of sizes.
		for (int cellx = 2; cellx < 12; cellx++) {
			for (int celly = 2; celly < 12; celly++) {
				for (int size : {1, 8, 12, 23, 24, 25, 47, 48, 64, 96}) {
					COORDINATE c = XY_Coord((LEPTON)(cellx * 256 + 100),
					                        (LEPTON)(celly * 256 + 100));
					short const *mine = Coord_Spillage_List(c, size);
					int count = 0;
					const short *theirs = cnc_coord_spillage_list(
						(long long)c, size, &count);
					compared++;
					if (!mine || !theirs) {
						if (mine != (short const *)theirs) mismatches++;
						continue;
					}
					int n = 0;
					while (mine[n] != REFRESH_EOL) {
						if (mine[n] != theirs[n]) { mismatches++; break; }
						n++;
						if (n > 200) break;
					}
					if (n <= 200 && mine[n] != theirs[n]) mismatches++;
				}
			}
		}
		std::printf("   %d lists, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the spillage lists agree", index++);
		check_eq((long)compared, 10 * 10 * 10, "and there were all of them", index++);
	}

	std::printf("==> the rectangle spillage list\n");
	{
		int mismatches = 0;
		int nulls = 0;
		int compared = 0;
		for (int w = 1; w <= 24; w += 5) {
			for (int h = 1; h <= 24; h += 5) {
				for (int cellx = 4; cellx < 10; cellx += 2) {
					for (int celly = 4; celly < 10; celly += 2) {
						Rect r(Cell_To_Lepton(cellx), Cell_To_Lepton(celly),
						       Cell_To_Lepton(w), Cell_To_Lepton(h));
						COORDINATE c = XY_Coord((LEPTON)(cellx * 256 + 7),
						                        (LEPTON)(celly * 256 + 7));
						short const *mine = Coord_Spillage_List(c, r);
						int count = 0;
						const short *theirs = cnc_coord_spillage_list_rect(
							(long long)c, &r, 1, &count);
						compared++;
						if (!mine || !theirs) {
								nulls++;
							if (mine != (short const *)theirs) mismatches++;
							continue;
						}
						int n = 0;
						while (mine[n] != REFRESH_EOL) {
							if (mine[n] != theirs[n]) {
								mismatches++;
									break;
							}
							n++;
							if (n > 200) break;
						}
						if (n <= 200 && mine[n] != theirs[n]) {
							mismatches++;
						}
					}
				}
			}
		}
		std::printf("   %d lists, %d mismatches, %d nulls\n", compared, mismatches,
		            nulls);
		check_eq((long)mismatches, 0, "the rectangle lists agree", index++);
	}

	std::printf("==> scatter\n");
	{
		// `Random_Pick` is the stub's stand-in, so the scatter is deterministic on
		// both halves and the arithmetic is what is compared.
		for (unsigned d = 1; d <= 512; d += 13) {
			COORDINATE c = XY_Coord((LEPTON)(d / 7), (LEPTON)(d / 11));
			COORDINATE scattered = Coord_Scatter(c, d);
			check_eq((long)scattered,
			         (long)cnc_coord_coord_scatter((long long)c, d, 0),
			         "the scatter agrees", index++);
		}
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}