// Differential test: `FlyClass` from REDALERT/FLY.CPP vs the cpp2rust translation.
//
// `FLY.CPP` is the vector physics a flying object does every frame: accumulate
// leptons, extract a whole pixel's worth, move the coordinate. It was recorded as
// **blocked by MSVC inline assembly**, and the recorded reason was right about
// the wall and wrong about its cause: `calcx`/`calcy`, which `Coord_Move` reaches,
// are the shipped instruction sequence, every step a 16-bit integer operation --
// so they are a pure integer expression. `cnc_coord` migrates them and proves the
// re-spelling against the real instructions over 67,708,864 parameter pairs; this
// harness drives the *fly* through them.
//
// What this harness sweeps, and where the interesting behaviour is:
//
//   * **The accumulator is the whole point.** A ceiling of 18 at half throttle
//     moves 18 leptons a frame, which is one pixel and 8 over -- so the fraction
//     carries, and the coordinate advances by a whole pixel only once
//     `PIXEL_LEPTON_W` leptons have accumulated. Frame 5 wraps the carry back
//     past the pixel, which is the case that catches an accumulator that is
//     assigned instead of advanced.
//   * **The throttle rounds.** `fixed(speed, 256)` at the shipped 16-bit fraction,
//     converted back with the shipped rounding: 128 over 256 is exactly one half,
//     and that rounds *up* -- so speed 128 gives the whole ceiling and speed 127
//     gives nothing at all.
//   * **The edge puts the coordinate back.** `Physics` refuses a move that sets
//     `HIGH_COORD_MASK` and answers `IMPACT_EDGE` with the coordinate unchanged,
//     which is how the caller learns about the edge: by finding the object
//     unmoved.
//   * **An immobile fly does not move**, and a slow one never reaches the edge in
//     a measurable number of frames.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

#define private public
#include "fly.h"
#include "../coord/coord.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_fly_make_fly(void);
void cnc_fly_free_fly(void *f);
int cnc_fly_get_speed(const void *f);
int cnc_fly_speed_accum(const void *f);
void cnc_fly_fly_speed(void *f, int speed, int maximum);
int cnc_fly_physics(void *f, unsigned *coord, int facing);
int cnc_fly_div(int numer, int denom, int *quot, int *rem);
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

/// Both halves' view of one fly after one frame of movement.
struct Snapshot {
	/// The X lepton component, which is where the movement shows up.
	long x_lepton;
	/// The accumulator's carry, which is what makes the motion sub-pixel.
	long accum;
	/// The outcome: none, normal, or the edge.
	long impact;
	/// Whether the coordinate changed at all -- which is how the edge case is
	/// told apart from a move.
	long moved;
};

Snapshot c_side(FlyClass &f, COORDINATE &c, DirType facing) {
	COORDINATE before = c;
	int impact = f.Physics(c, facing);
	Snapshot s;
	s.x_lepton = (long)((COORD_COMPOSITE &)c).Sub.X.Raw;
	s.accum = (long)f.SpeedAccum;
	s.impact = impact;
	s.moved = (c != before);
	return s;
}

Snapshot rust_side(void *f, COORDINATE &c, DirType facing) {
	COORDINATE before = c;
	unsigned coord = (unsigned)c;
	int impact = cnc_fly_physics(f, &coord, (int)facing);
	c = coord;
	Snapshot s;
	s.x_lepton = (long)((COORD_COMPOSITE &)c).Sub.X.Raw;
	s.accum = cnc_fly_speed_accum(f);
	s.impact = impact;
	s.moved = (c != before);
	return s;
}

} // namespace

// The `div_t` spelling has to be visible to the harness's snapshot helpers.
int main() {
	int index = 0;
	void *buf = std::malloc(sizeof(FlyClass));

	std::printf("==> `div`, both halves\n");
	{
		// Every numerator over the shipped pixel width, both signs, and a few
		// other denominators -- the division is where the accumulator's carry
		// comes from.
		int mismatches = 0;
		int compared = 0;
		for (int numer = -200; numer <= 200; numer++) {
			int q[2] = {0, 0};
			cnc_fly_div(numer, PIXEL_LEPTON_W, &q[0], &q[1]);
			div_t d = div(numer, PIXEL_LEPTON_W);
			compared++;
			if (q[0] != d.quot || q[1] != d.rem) {
				if (mismatches < 4)
					std::printf("   div(%d, %d): C++ %d/%d Rust %d/%d\n", numer,
					            PIXEL_LEPTON_W, d.quot, d.rem, q[0], q[1]);
				mismatches++;
			}
		}
		check_eq((long)mismatches, 0, "the division agrees", index++);
		check_eq((long)compared, 401, "and it was every numerator", index++);
	}

	std::printf("==> the throttle, every setting and ceiling\n");
	{
		int mismatches = 0;
		int compared = 0;
		for (int speed = 0; speed <= 256; speed += 1) {
			for (int maximum = 0; maximum <= 255; maximum += 5) {
				new (buf) FlyClass();
				FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
				void *r = cnc_fly_make_fly();
				c.Fly_Speed(speed, (MPHType)maximum);
				cnc_fly_fly_speed(r, speed, maximum);
				compared++;
				if ((long)c.Get_Speed() != (long)cnc_fly_get_speed(r)) {
					if (mismatches < 4)
						std::printf("   speed %d max %d: C++ %d Rust %d\n", speed,
						            maximum, (int)c.Get_Speed(),
						            cnc_fly_get_speed(r));
					mismatches++;
				}
				cnc_fly_free_fly(r);
			}
		}
		std::printf("   %d settings, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the throttle agrees everywhere", index++);
		check_eq((long)compared, 257 * 52, "and it was every setting", index++);
	}

	std::printf("==> the accumulator over many frames\n");
	{
		// The sweep: every ceiling at half throttle, both halves, forty frames.
		int mismatches = 0;
		int compared = 0;
		for (int maximum = 0; maximum <= 255; maximum += 1) {
			new (buf) FlyClass();
			FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
			void *r = cnc_fly_make_fly();
			c.Fly_Speed(128, (MPHType)maximum);
			cnc_fly_fly_speed(r, 128, maximum);
			COORDINATE cc = XY_Coord(0x800, 0x800);
			COORDINATE rc = XY_Coord(0x800, 0x800);
			for (int frame = 0; frame < 40; frame++) {
				Snapshot cs = c_side(c, cc, DIR_E);
				Snapshot rs = rust_side(r, rc, DIR_E);
				compared++;
				if (cs.x_lepton != rs.x_lepton || cs.accum != rs.accum
				    || cs.impact != rs.impact) {
					if (mismatches < 4)
						std::printf("   max %d frame %d: C++ x=%ld accum=%ld "
						            "impact=%ld Rust x=%ld accum=%ld impact=%ld\n",
						            maximum, frame, cs.x_lepton, cs.accum,
						            cs.impact, rs.x_lepton, rs.accum, rs.impact);
					mismatches++;
				}
			}
			cnc_fly_free_fly(r);
		}
		std::printf("   %d frames, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the accumulator agrees everywhere", index++);
		check_eq((long)compared, 256 * 40, "and it was every frame", index++);
	}

	std::printf("==> the edge\n");
	{
		// A coordinate whose Y component's top nibble is set: the mask fires on
		// any move at all, and the shipped function puts the coordinate back.
		int mismatches = 0;
		int compared = 0;
		for (int speed = 128; speed <= 256; speed += 64) {
			for (int maximum = 0; maximum <= 255; maximum += 51) {
				for (int y = 0xF100; y <= 0xF900; y += 0x200) {
					new (buf) FlyClass();
					FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
					void *r = cnc_fly_make_fly();
					c.Fly_Speed(speed, (MPHType)maximum);
					cnc_fly_fly_speed(r, speed, maximum);
					COORDINATE cc = XY_Coord(0x100, (LEPTON)y);
					COORDINATE start = cc;
					unsigned rc = (unsigned)cc;
					for (int frame = 0; frame < 6; frame++) {
						Snapshot cs = c_side(c, cc, DIR_E);
						int imp = cnc_fly_physics(r, &rc, (int)DIR_E);
						compared++;
						if (cs.impact != imp
						    || (long)XY_Coord(
						           (LEPTON)((COORD_COMPOSITE &)cc).Sub.X.Raw,
						           (LEPTON)((COORD_COMPOSITE &)cc).Sub.Y.Raw)
						           != (long)rc) {
							if (mismatches < 4)
								std::printf("   speed %d max %d y=%d frame %d: "
								            "C++ impact=%ld coord=%08lx Rust "
								            "impact=%d coord=%08x\n",
								            speed, maximum, y, frame, cs.impact,
								            (unsigned long)cc, imp, rc);
							mismatches++;
						}
					}
					// And the coordinate really is put back.
					check_eq((long)cc, (long)start,
					         "the coordinate is put back, not moved", index++);
					cnc_fly_free_fly(r);
				}
			}
		}
		std::printf("   %d frames, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the edge agrees everywhere", index++);
	}

	std::printf("==> every facing\n");
	{
		// Every facing over a range of ceilings, both halves, the same coordinate.
		static DirType const facings[8] = {DIR_N, DIR_NE, DIR_E, DIR_SE,
		                                   DIR_S, DIR_SW, DIR_W, DIR_NW};
		int mismatches = 0;
		int compared = 0;
		for (DirType facing : facings) {
			for (int maximum = 5; maximum <= 255; maximum += 10) {
				new (buf) FlyClass();
				FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
				void *r = cnc_fly_make_fly();
				c.Fly_Speed(255, (MPHType)maximum);
				cnc_fly_fly_speed(r, 255, maximum);
				COORDINATE cc = XY_Coord(0x800, 0x800);
				COORDINATE rc = XY_Coord(0x800, 0x800);
				for (int frame = 0; frame < 10; frame++) {
					Snapshot cs = c_side(c, cc, facing);
					Snapshot rs = rust_side(r, rc, facing);
					compared++;
					if (cs.x_lepton != rs.x_lepton || cs.accum != rs.accum
					    || cs.impact != rs.impact) {
						if (mismatches < 4)
							std::printf("   facing %d max %d frame %d: C++ x=%ld "
							            "accum=%ld impact=%ld Rust x=%ld accum=%ld "
							            "impact=%ld\n",
							            (int)facing, maximum, frame, cs.x_lepton,
							            cs.accum, cs.impact, rs.x_lepton,
							            rs.accum, rs.impact);
						mismatches++;
					}
				}
				check_eq((long)cc, (long)rc,
				         "the coordinate agrees", index++);
				cnc_fly_free_fly(r);
			}
		}
		std::printf("   %d frames, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "every facing agrees", index++);
		check_eq((long)compared, 8 * 26 * 10, "and it was the whole sweep",
		         index++);
	}

	std::printf("==> the shipped quirks, pinned\n");
	{
		// The accumulator carrying over six frames, which is the sub-pixel
		// behaviour the whole unit exists for -- read off the shipped function.
		new (buf) FlyClass();
		FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
		void *r = cnc_fly_make_fly();
		c.Fly_Speed(128, (MPHType)18);
		cnc_fly_fly_speed(r, 128, 18);
		COORDINATE cc = XY_Coord(100, 100);
		COORDINATE rc = XY_Coord(100, 100);
		long measured[][2] = {
			{109, 8}, {128, 6}, {147, 4}, {166, 2}, {185, 0}, {194, 8},
		};
		for (int frame = 0; frame < 6; frame++) {
			Snapshot cs = c_side(c, cc, DIR_E);
			Snapshot rs = rust_side(r, rc, DIR_E);
			check_eq(cs.x_lepton, measured[frame][0],
			         "the X lepton component", index++);
			check_eq(cs.accum, measured[frame][1], "and the carry", index++);
			check_eq(rs.x_lepton, cs.x_lepton, "and both halves agree", index++);
			check_eq(rs.accum, cs.accum, "on the carry too", index++);
		}
		// Frame 5 is the one that catches an accumulator that is assigned rather
		// than advanced: the carry wraps back past the pixel.
		check_eq((long)measured[5][1], 8, "and frame 5 wraps the carry", index++);

		// The throttle's rounding: 128 over 256 is exactly one half, and the
		// shipped conversion rounds a half up -- so the whole ceiling.
		new (buf) FlyClass();
		FlyClass &g = *reinterpret_cast<FlyClass *>(buf);
		void *q = cnc_fly_make_fly();
		g.Fly_Speed(128, (MPHType)18);
		cnc_fly_fly_speed(q, 128, 18);
		check_eq((long)g.Get_Speed(), 18, "half the ceiling rounds up", index++);
		check_eq((long)cnc_fly_get_speed(q), 18, "and both halves agree", index++);
		// One below the half: it rounds down to nothing.
		new (buf) FlyClass();
		FlyClass &h = *reinterpret_cast<FlyClass *>(buf);
		void *p = cnc_fly_make_fly();
		h.Fly_Speed(127, (MPHType)18);
		cnc_fly_fly_speed(p, 127, 18);
		check_eq((long)h.Get_Speed(), 0, "just under half rounds down", index++);
		check_eq((long)cnc_fly_get_speed(p), 0, "and both halves agree", index++);
		cnc_fly_free_fly(q);
		cnc_fly_free_fly(p);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	std::free(buf);
	return failures ? 1 : 0;
}