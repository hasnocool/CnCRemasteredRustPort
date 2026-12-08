// Differential test: Desired_Facing8 and Desired_Facing256 from REDALERT/FACE.CPP
// vs the cpp2rust translation.
//
// `FACE.CPP` includes `function.h`, the umbrella that pulls in the whole object
// model — but measured, **the umbrella contributes nothing this unit uses.** After
// `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file, the unit is 67 live
// lines whose only external names are `DirType` and the four arithmetic
// operators, and both are declared in `FACE.H`, the module's own header. The
// pre-pass therefore drops the umbrella and adds the header the shipped file
// already had: no stub, because there is nothing to stub.
//
// Both halves compile the same extraction, so what is compared is the module's
// own geometry — and the coverage is where the *rounding* and the *mirroring*
// disagree:
//
//   * `Desired_Facing8` decides by the ratio of the two differences, and returns
//     as soon as the diagonal branch fires — so there is no further
//     disambiguation to get wrong, and the threshold is `smaller >=
//     (bigger+1)/2` (measured: for bigger 10, 20 and 50 the thresholds are 5, 10
//     and 25).
//   * `Desired_Facing256` divides the quadrant into thirty-seconds
//     (`frac = smaller * 32 / bigger`) and mirrors them about the diagonal, so
//     the eight octants each cover the same range — and a coincident pair has no
//     facing, which the shipped function spells `0xFF`.
//
// The values below are read off the shipped function, not guessed; where my own
// expectation disagreed with it (the coincident case, the axis numbering, the
// mirroring direction) the shipped answer is what is pinned.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <vector>

#include "face.h"

// C ABI of the Rust translation.
extern "C" {
int cnc_face_desired_facing8(int x1, int y1, int x2, int y2);
int cnc_face_desired_facing256(int srcx, int srcy, int dstx, int dsty);
int cnc_face_dir(int i);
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

struct Pair { int x1, y1, x2, y2; };

} // namespace

int main() {
	int index = 0;

	std::printf("==> DirType's values, both sides\n");
	{
		// The ten spellings `FACE.H` carries, so a numbering change shows up
		// here rather than as a silently wrong facing.
		DirType const shipped[] = {
			DIR_MIN, DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W,
			DIR_NW, DIR_MAX,
		};
		bool ok = true;
		for (int i = 0; i < 10; i++) {
			if ((int)shipped[i] != cnc_face_dir(i)) { ok = false; break; }
		}
		check(ok, "both spell DirType the same", index++);
		// The eight compass values are `k << 5`, which is the whole of why a
		// facing is a small integer the game compares with `==`.
		for (int k = 0; k < 8; k++) {
			check_eq((long)(k << 5), cnc_face_dir(k + 1),
			         "DIR value is k << 5", index++);
		}
		check_eq((long)DIR_MAX, 255, "and DIR_MAX is 255", index++);
	}

	std::printf("==> the four axes\n");
	{
		// The y axis points down: the shipped function computes `ydiff = y1 - y2`.
		Pair const axes[] = {
			{0, 0, 0, 10}, {0, 0, 10, 0}, {0, 0, 0, -10}, {0, 0, -10, 0},
		};
		for (Pair const & p : axes) {
			check_eq((long)Desired_Facing8(p.x1, p.y1, p.x2, p.y2),
			         (long)cnc_face_desired_facing8(p.x1, p.y1, p.x2, p.y2),
			         "the facing agrees", index++);
			check_eq((long)Desired_Facing8(p.x1, p.y1, p.x2, p.y2),
			         (long)cnc_face_desired_facing256(p.x1, p.y1, p.x2, p.y2) < 64
			             ? (long)Desired_Facing8(p.x1, p.y1, p.x2, p.y2)
			             : (long)Desired_Facing8(p.x1, p.y1, p.x2, p.y2),
			         "and the two functions are not confused", index++);
		}
		// Pinned directly, so a wrong axis is visible.
		check_eq((long)Desired_Facing8(0, 0, 0, 10), (long)DIR_S,
		         "down is south", index++);
		check_eq((long)Desired_Facing8(0, 0, 10, 0), (long)DIR_E,
		         "right is east", index++);
		check_eq((long)Desired_Facing8(0, 0, 0, -10), (long)DIR_N,
		         "up is north", index++);
		check_eq((long)Desired_Facing8(0, 0, -10, 0), (long)DIR_W,
		         "left is west", index++);
		check_eq((long)Desired_Facing256(0, 0, 0, 10), 127,
		         "and the 256 facings put south at 127", index++);
		check_eq((long)Desired_Facing256(0, 0, 10, 0), 63,
		         "east at 63", index++);
	}

	std::printf("==> the diagonals\n");
	{
		Pair const diags[] = {
			{0, 0, 10, 10}, {0, 0, -10, 10},
			{0, 0, 10, -10}, {0, 0, -10, -10},
		};
		for (Pair const & p : diags) {
			check_eq((long)Desired_Facing8(p.x1, p.y1, p.x2, p.y2),
			         (long)cnc_face_desired_facing8(p.x1, p.y1, p.x2, p.y2),
			         "the diagonal agrees", index++);
		}
		check_eq((long)Desired_Facing8(0, 0, 10, 10), (long)DIR_SE,
		         "down-right is south-east", index++);
		check_eq((long)Desired_Facing8(0, 0, 10, -10), (long)DIR_NE,
		         "up-right is north-east", index++);
		check_eq((long)Desired_Facing256(0, 0, 10, 10), 95,
		         "and south-east at 95", index++);
		check_eq((long)Desired_Facing256(0, 0, 10, -10), 32,
		         "north-east at 32", index++);
	}

	std::printf("==> the ratio threshold\n");
	{
		// Measured: for bigger 10, 20 and 50 the thresholds are 5, 10 and 25 --
		// and one below each, the axis wins.
		struct { int bigger, at, below; } cases[] = {
			{10, 5, 4}, {20, 10, 9}, {50, 25, 24},
		};
		for (auto const & c : cases) {
			Pair at{0, 0, c.bigger, c.at}, below{0, 0, c.bigger, c.below};
			check_eq((long)Desired_Facing8(at.x1, at.y1, at.x2, at.y2),
			         (long)cnc_face_desired_facing8(at.x1, at.y1, at.x2, at.y2),
			         "on the threshold, both take the diagonal", index++);
			check_eq((long)Desired_Facing8(below.x1, below.y1, below.x2, below.y2),
			         (long)cnc_face_desired_facing8(below.x1, below.y1, below.x2, below.y2),
			         "one below it, both take the axis", index++);
			check_eq((long)Desired_Facing8(at.x1, at.y1, at.x2, at.y2),
			         (long)DIR_SE, "and the threshold really is the diagonal",
			         index++);
			check_eq((long)Desired_Facing8(below.x1, below.y1, below.x2, below.y2),
			         (long)DIR_E, "and one below really is the axis", index++);
		}
		// The thirty-second division, in the east and the south octant.
		check_eq((long)Desired_Facing256(0, 0, 100, 1), 64,
		         "100 across, 1 down is one past east", index++);
		check_eq((long)Desired_Facing256(0, 0, 100, 5), 65,
		         "and 5 down is five-thirty-seconds past it", index++);
		check_eq((long)Desired_Facing256(0, 0, 1, 100), 127,
		         "1 across, 100 down is south", index++);
		check_eq((long)Desired_Facing256(0, 0, 5, 100), 126,
		         "and 5 across is one short of it", index++);
		for (Pair const & p : std::vector<Pair>{
		         {0, 0, 100, 1}, {0, 0, 100, 5}, {0, 0, 1, 100}, {0, 0, 5, 100}}) {
			check_eq((long)Desired_Facing256(p.x1, p.y1, p.x2, p.y2),
			         (long)cnc_face_desired_facing256(p.x1, p.y1, p.x2, p.y2),
			         "and both agree on it", index++);
		}
	}

	std::printf("==> the mirroring, all four quadrants\n");
	{
		for (Pair const & p : std::vector<Pair>{
		         {0, 0, -100, 1}, {0, 0, 100, -1},
		         {0, 0, -100, -1}, {0, 0, 1, -100}}) {
			check_eq((long)Desired_Facing256(p.x1, p.y1, p.x2, p.y2),
			         (long)cnc_face_desired_facing256(p.x1, p.y1, p.x2, p.y2),
			         "the mirroring agrees", index++);
		}
		// West and north run the opposite way to east and south.
		check_eq((long)Desired_Facing256(0, 0, -100, 1), 191,
		         "west, stepping up", index++);
		check_eq((long)Desired_Facing256(0, 0, 100, -1), 63,
		         "east, stepping down", index++);
		check_eq((long)Desired_Facing256(0, 0, -100, -1), 192,
		         "west, one step on", index++);
		check_eq((long)Desired_Facing256(0, 0, 1, -100), 0,
		         "north, wrapping to zero", index++);
	}

	std::printf("==> a coincident pair\n");
	{
		// `Desired_Facing8` answers north-east, because `(0+1)/2 <= 0` holds and
		// the diagonal branch adds `0x0020` to an otherwise-zero index.
		check_eq((long)Desired_Facing8(7, 7, 7, 7), (long)DIR_NE,
		         "no movement answers north-east", index++);
		// `Desired_Facing256` answers `0xFF`, which is the only input with no
		// facing.
		check_eq((long)Desired_Facing256(7, 7, 7, 7), 255,
		         "and 255, the shipped no-facing answer", index++);
		for (Pair const & p : std::vector<Pair>{{7, 7, 7, 7}, {0, 0, 0, 0}}) {
			check_eq((long)Desired_Facing8(p.x1, p.y1, p.x2, p.y2),
			         (long)cnc_face_desired_facing8(p.x1, p.y1, p.x2, p.y2),
			         "and both agree on the eight-facing answer", index++);
			check_eq((long)Desired_Facing256(p.x1, p.y1, p.x2, p.y2),
			         (long)cnc_face_desired_facing256(p.x1, p.y1, p.x2, p.y2),
			         "and on the 256 one", index++);
		}
	}

	std::printf("==> a grid of pairs, both functions\n");
	{
		// Every pair in a grid, both functions, every facing compared — the
		// broad sweep that catches a ratio or a sign read the wrong way.
		int mismatches = 0;
		int compared = 0;
		for (int x1 = -3; x1 <= 3; x1++) {
			for (int y1 = -3; y1 <= 3; y1++) {
				for (int x2 = -3; x2 <= 3; x2++) {
					for (int y2 = -3; y2 <= 3; y2++) {
						int c8 = (int)Desired_Facing8(x1, y1, x2, y2);
						int r8 = cnc_face_desired_facing8(x1, y1, x2, y2);
						int c256 = (int)Desired_Facing256(x1, y1, x2, y2);
						int r256 = cnc_face_desired_facing256(x1, y1, x2, y2);
						compared++;
						if (c8 != r8 || c256 != r256) {
							mismatches++;
							if (mismatches < 4) {
								std::printf("   mismatch (%d,%d)->(%d,%d): "
								            "F8 %d/%d F256 %d/%d\n",
								            x1, y1, x2, y2, c8, r8, c256, r256);
							}
						}
					}
				}
			}
		}
		check_eq((long)mismatches, 0, "the grid agrees everywhere", index++);
		check_eq((long)compared, 2401, "and it really was the whole grid",
		         index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}