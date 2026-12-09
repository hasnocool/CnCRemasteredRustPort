// Differential test: `FlyClass` from TIBERIANDAWN/FLY.CPP vs the cpp2rust
// translation.
//
// This is the **Tiberian Dawn twin**, and the two sources are not
// interchangeable. What this harness sweeps, and where the interesting
// behaviour is:
//
//   * **The throttle is `Fixed_To_Cardinal((int)maximum, speed)`**, the shipped
//     `(maximum * speed + 0x80) >> 8` with the `0xFF000000` clamp. It is
//     proportional: setting 128 on a ceiling of 18 is 9. The Red Alert copy's
//     `fixed(speed, 256)` rounds a half up to the whole ceiling -- the opposite
//     reading -- so a translation that carried RA's throttle over is caught
//     here, not by inspection.
//   * **The edge mask is the literal `0xC000C000L`**: the top two bits of each
//     16-bit component. Bit 14 of X is an edge; bit 13 of X is not. Red Alert
//     reaches `HIGH_COORD_MASK`, a different bit set.
//   * **The accumulator is the whole point.** At `SpeedAdd = 18` the frames are
//     one pixel and a carry that shrinks by two, and frame 5 wraps the carry
//     back past the pixel -- the case that catches an accumulator that is
//     assigned instead of advanced.
//   * **The edge puts the coordinate back**, and the caller learns about it by
//     finding the object unmoved. A slow fly on an edge coordinate has not moved
//     a pixel, so it reports NONE: the mask is only tested after a move.
//   * **`PIXEL_LEPTON_W` is `256 / 24`**, truncated to 10 -- not 256.
//
// `Coord_Move` is the Tiberian Dawn closure's route onto `cnc_coord` (the
// `Move_Point` bodies are identical modulo comments), and `Fixed_To_Cardinal` is
// spelled in `flystub.cpp` from the shipped MiscAsm.cpp assembly; both halves
// share those helpers, so what is proven here is `FlyClass`'s own logic.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <new>

#define private public
#include "../extracted/fly_td/fly.h"
#include "../extracted/fly_td/flystub.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_fly_td_make_fly(void);
void cnc_fly_td_free_fly(void *f);
int cnc_fly_td_get_speed(const void *f);
int cnc_fly_td_speed_accum(const void *f);
void cnc_fly_td_fly_speed(void *f, int speed, int maximum);
int cnc_fly_td_physics(void *f, unsigned *coord, int facing);
int cnc_fly_td_div(int numer, int denom, int *quot, int *rem);
unsigned cnc_fly_td_fixed_to_cardinal(unsigned base, unsigned fixed);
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

// The shipped facings, whose values are the same in both games.
const DirType FACE_N = 0;
const DirType FACE_NE = 32;
const DirType FACE_E = 64;
const DirType FACE_SE = 96;
const DirType FACE_S = 128;
const DirType FACE_SW = 160;
const DirType FACE_W = 192;
const DirType FACE_NW = 224;

// `XY_Coord`: the X lepton in the low half, the Y lepton in the high half, which
// is the shipped composite `COORDINATE`.
COORDINATE xy(unsigned x, unsigned y) {
	return (COORDINATE)(((y & 0xFFFFu) << 16) | (x & 0xFFFFu));
}

/// Both halves' view of one fly after one frame of movement.
struct Snapshot {
	/// The X lepton component, which is where eastward movement shows up.
	unsigned x_lepton;
	/// The Y lepton component.
	unsigned y_lepton;
	/// The accumulator's carry, which is what makes the motion sub-pixel.
	unsigned accum;
	/// The outcome: none, normal, or the edge.
	int impact;
	/// Whether the coordinate changed at all -- which is how the edge case is
	/// told apart from a move.
	int moved;
};

Snapshot c_side(FlyClass &f, COORDINATE &c, DirType facing) {
	COORDINATE before = c;
	int impact = (int)f.Physics(c, facing);
	Snapshot s;
	s.x_lepton = (unsigned)(c & 0xFFFFu);
	s.y_lepton = (unsigned)((c >> 16) & 0xFFFFu);
	s.accum = f.SpeedAccum;
	s.impact = impact;
	s.moved = (c != before);
	return s;
}

Snapshot rust_side(void *f, COORDINATE &c, DirType facing) {
	COORDINATE before = c;
	unsigned coord = (unsigned)c;
	int impact = cnc_fly_td_physics(f, &coord, (int)facing);
	c = (COORDINATE)coord;
	Snapshot s;
	s.x_lepton = (unsigned)(c & 0xFFFFu);
	s.y_lepton = (unsigned)((c >> 16) & 0xFFFFu);
	s.accum = (unsigned)cnc_fly_td_speed_accum(f);
	s.impact = impact;
	s.moved = (c != before);
	return s;
}

} // namespace

int main() {
	int index = 0;
	void *buf = std::malloc(sizeof(FlyClass));

	std::printf("==> `div`, every numerator over the shipped pixel and others\n");
	{
		int mismatches = 0;
		int compared = 0;
		const int denoms[4] = {PIXEL_LEPTON_W, 1, 3, 255};
		for (int di = 0; di < 4; di++) {
			for (int numer = -400; numer <= 400; numer++) {
				int q[2] = {0, 0};
				cnc_fly_td_div(numer, denoms[di], &q[0], &q[1]);
				div_t d = div(numer, denoms[di]);
				compared++;
				if (q[0] != d.quot || q[1] != d.rem) {
					if (mismatches < 4)
						std::printf("   div(%d, %d): C++ %d/%d Rust %d/%d\n",
						            numer, denoms[di], d.quot, d.rem, q[0], q[1]);
					mismatches++;
				}
			}
		}
		std::printf("   %d divisions, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the division agrees", index++);
		check_eq((long)compared, 4 * 801, "and it was every numerator", index++);
	}

	std::printf("==> `Fixed_To_Cardinal`, the shipped TD throttle\n");
	{
		int mismatches = 0;
		int compared = 0;
		for (unsigned base = 0; base <= 255; base++) {
			for (unsigned fixed = 0; fixed <= 256; fixed++) {
				unsigned c = Fixed_To_Cardinal(base, fixed);
				unsigned r = cnc_fly_td_fixed_to_cardinal(base, fixed);
				compared++;
				if (c != r) {
					if (mismatches < 4)
						std::printf("   base %u fixed %u: C++ %u Rust %u\n",
						            base, fixed, c, r);
					mismatches++;
				}
			}
		}
		std::printf("   %d throttles, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the throttle helper agrees", index++);
		check_eq((long)compared, 256 * 257, "and it was every pair", index++);
	}

	std::printf("==> the throttle through Fly_Speed, every setting and ceiling\n");
	{
		int mismatches = 0;
		int compared = 0;
		for (int speed = 0; speed <= 256; speed++) {
			for (int maximum = 0; maximum <= 255; maximum++) {
				new (buf) FlyClass();
				FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
				void *r = cnc_fly_td_make_fly();
				c.Fly_Speed(speed, (MPHType)maximum);
				cnc_fly_td_fly_speed(r, speed, maximum);
				compared++;
				if ((long)c.Get_Speed() != (long)cnc_fly_td_get_speed(r)) {
					if (mismatches < 4)
						std::printf("   speed %d max %d: C++ %d Rust %d\n",
						            speed, maximum, (int)c.Get_Speed(),
						            cnc_fly_td_get_speed(r));
					mismatches++;
				}
				cnc_fly_td_free_fly(r);
			}
		}
		std::printf("   %d settings, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the throttle agrees everywhere", index++);
		check_eq((long)compared, 257 * 256, "and it was every setting", index++);
	}

	std::printf("==> the accumulator over forty frames at every ceiling\n");
	{
		int mismatches = 0;
		int compared = 0;
		for (int maximum = 0; maximum <= 255; maximum++) {
			new (buf) FlyClass();
			FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
			void *r = cnc_fly_td_make_fly();
			c.Fly_Speed(255, (MPHType)maximum);
			cnc_fly_td_fly_speed(r, 255, maximum);
			COORDINATE cc = xy(0x800, 0x800);
			COORDINATE rc = xy(0x800, 0x800);
			for (int frame = 0; frame < 40; frame++) {
				Snapshot cs = c_side(c, cc, FACE_E);
				Snapshot rs = rust_side(r, rc, FACE_E);
				compared++;
				if (cs.x_lepton != rs.x_lepton || cs.y_lepton != rs.y_lepton
				    || cs.accum != rs.accum || cs.impact != rs.impact
				    || cs.moved != rs.moved) {
					if (mismatches < 4)
						std::printf("   max %d frame %d: C++ x=%u y=%u accum=%u "
						            "impact=%d moved=%d Rust x=%u y=%u accum=%u "
						            "impact=%d moved=%d\n",
						            maximum, frame, cs.x_lepton, cs.y_lepton,
						            cs.accum, cs.impact, cs.moved, rs.x_lepton,
						            rs.y_lepton, rs.accum, rs.impact, rs.moved);
					mismatches++;
				}
			}
			cnc_fly_td_free_fly(r);
		}
		std::printf("   %d frames, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the accumulator agrees everywhere", index++);
		check_eq((long)compared, 256 * 40, "and it was every frame", index++);
	}

	std::printf("==> the edge, three speed/ceiling combinations and both components\n");
	{
		int mismatches = 0;
		int compared = 0;
		// The three named combinations: the shipped maximum, a half-throttle
		// ceiling, and a slow one that has not moved a pixel on frame 0.
		const struct { int speed; int maximum; } combos[3] = {
			{255, 255}, {128, 255}, {128, 18},
		};
		const unsigned xs[4] = {0x100, 0x4000, 0x8000, 0x2000};
		const unsigned ys[5] = {0xC100, 0xE000, 0x1000, 0x2000, 0x100};
		for (int ci = 0; ci < 3; ci++) {
			for (int yi = 0; yi < 5; yi++) {
				for (int xi = 0; xi < 4; xi++) {
					new (buf) FlyClass();
					FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
					void *r = cnc_fly_td_make_fly();
					c.Fly_Speed(combos[ci].speed, (MPHType)combos[ci].maximum);
					cnc_fly_td_fly_speed(r, combos[ci].speed, combos[ci].maximum);
					COORDINATE cc = xy(xs[xi], ys[yi]);
					COORDINATE rc = cc;
					COORDINATE start = cc;
					for (int frame = 0; frame < 6; frame++) {
						Snapshot cs = c_side(c, cc, FACE_E);
						Snapshot rs = rust_side(r, rc, FACE_E);
						compared++;
						if (cs.impact != rs.impact || cc != rc) {
							if (mismatches < 4)
								std::printf("   speed %d max %d x=%u y=%u "
								            "frame %d: C++ impact=%d coord=%08x "
								            "Rust impact=%d coord=%08x\n",
								            combos[ci].speed, combos[ci].maximum,
								            xs[xi], ys[yi], frame, cs.impact,
								            (unsigned)cc, rs.impact,
								            (unsigned)rc);
							mismatches++;
						}
					}
					// And when the shipped side says EDGE, the coordinate is
					// back where it started.
					if (c.Physics(cc = start, FACE_E) == IMPACT_EDGE) {
						check_eq((long)cc, (long)start,
						         "the coordinate is put back, not moved", index++);
					}
					cnc_fly_td_free_fly(r);
				}
			}
		}
		std::printf("   %d frames, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the edge agrees everywhere", index++);
		check_eq((long)compared, 3 * 5 * 4 * 6, "and it was every combination",
		         index++);
	}

	std::printf("==> every facing over a range of ceilings\n");
	{
		static const DirType facings[8] = {FACE_N, FACE_NE, FACE_E, FACE_SE,
		                                   FACE_S, FACE_SW, FACE_W, FACE_NW};
		int mismatches = 0;
		int compared = 0;
		for (int fi = 0; fi < 8; fi++) {
			for (int maximum = 5; maximum <= 255; maximum += 50) {
				new (buf) FlyClass();
				FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
				void *r = cnc_fly_td_make_fly();
				c.Fly_Speed(255, (MPHType)maximum);
				cnc_fly_td_fly_speed(r, 255, maximum);
				COORDINATE cc = xy(0x800, 0x800);
				COORDINATE rc = xy(0x800, 0x800);
				for (int frame = 0; frame < 10; frame++) {
					Snapshot cs = c_side(c, cc, facings[fi]);
					Snapshot rs = rust_side(r, rc, facings[fi]);
					compared++;
					if (cs.x_lepton != rs.x_lepton || cs.y_lepton != rs.y_lepton
					    || cs.accum != rs.accum || cs.impact != rs.impact) {
						if (mismatches < 4)
							std::printf("   facing %d max %d frame %d: C++ "
							            "x=%u y=%u accum=%u impact=%d Rust x=%u "
							            "y=%u accum=%u impact=%d\n",
							            (int)facings[fi], maximum, frame,
							            cs.x_lepton, cs.y_lepton, cs.accum,
							            cs.impact, rs.x_lepton, rs.y_lepton,
							            rs.accum, rs.impact);
						mismatches++;
					}
				}
				check_eq((long)cc, (long)rc, "the coordinate agrees", index++);
				cnc_fly_td_free_fly(r);
			}
		}
		std::printf("   %d frames, %d mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "every facing agrees", index++);
		check_eq((long)compared, 8 * 6 * 10, "and it was the whole sweep", index++);
	}

	std::printf("==> the shipped quirks, pinned\n");
	{
		// The accumulator carrying over six frames, read off the shipped
		// function at SpeedAdd 18.
		new (buf) FlyClass();
		FlyClass &c = *reinterpret_cast<FlyClass *>(buf);
		void *r = cnc_fly_td_make_fly();
		c.Fly_Speed(255, (MPHType)18);
		cnc_fly_td_fly_speed(r, 255, 18);
		COORDINATE cc = xy(100, 100);
		COORDINATE rc = xy(100, 100);
		const long measured[6][2] = {
			{109, 8}, {128, 6}, {147, 4}, {166, 2}, {185, 0}, {194, 8},
		};
		for (int frame = 0; frame < 6; frame++) {
			Snapshot cs = c_side(c, cc, FACE_E);
			Snapshot rs = rust_side(r, rc, FACE_E);
			check_eq((long)cs.x_lepton, measured[frame][0],
			         "the X lepton component", index++);
			check_eq((long)cs.accum, measured[frame][1], "and the carry", index++);
			check_eq((long)rs.x_lepton, (long)cs.x_lepton,
			         "and both halves agree", index++);
			check_eq((long)rs.accum, (long)cs.accum, "on the carry too", index++);
		}
		// Frame 5 is the one that catches an accumulator that is assigned rather
		// than advanced: the carry wraps back past the pixel.
		check_eq(measured[5][1], 8, "and frame 5 wraps the carry", index++);
		cnc_fly_td_free_fly(r);

		// The Tiberian Dawn throttle: setting 128 on a ceiling of 18 is 9, and
		// that is NOT the Red Alert whole-ceiling reading.
		new (buf) FlyClass();
		FlyClass &g = *reinterpret_cast<FlyClass *>(buf);
		void *q = cnc_fly_td_make_fly();
		g.Fly_Speed(128, (MPHType)18);
		cnc_fly_td_fly_speed(q, 128, 18);
		check_eq((long)g.Get_Speed(), 9, "half a TD ceiling of 18 is 9", index++);
		check_eq((long)cnc_fly_td_get_speed(q), 9, "and both halves agree", index++);
		check(g.Get_Speed() != 18,
		      "the Red Alert half-rounds-up-to-the-ceiling quirk is absent",
		      index++);
		cnc_fly_td_free_fly(q);

		new (buf) FlyClass();
		FlyClass &h = *reinterpret_cast<FlyClass *>(buf);
		void *p = cnc_fly_td_make_fly();
		h.Fly_Speed(255, (MPHType)255);
		cnc_fly_td_fly_speed(p, 255, 255);
		check_eq((long)h.Get_Speed(), 254, "255/255 is 254, not 255", index++);
		check_eq((long)cnc_fly_td_get_speed(p), 254, "and both halves agree",
		         index++);
		cnc_fly_td_free_fly(p);

		// The TD mask: bit 14 of X is an edge, bit 13 is not.
		new (buf) FlyClass();
		FlyClass &e1 = *reinterpret_cast<FlyClass *>(buf);
		e1.Fly_Speed(255, (MPHType)255);
		COORDINATE edge = xy(0x4000, 0x100);
		COORDINATE edge_start = edge;
		int edge_impact = (int)e1.Physics(edge, FACE_E);
		check_eq(edge_impact, IMPACT_EDGE, "X bit 14 is an edge", index++);
		check_eq((long)edge, (long)edge_start, "and it is put back", index++);

		new (buf) FlyClass();
		FlyClass &e2 = *reinterpret_cast<FlyClass *>(buf);
		e2.Fly_Speed(255, (MPHType)255);
		COORDINATE normal = xy(0x2000, 0x100);
		int normal_impact = (int)e2.Physics(normal, FACE_E);
		check_eq(normal_impact, IMPACT_NORMAL, "X bit 13 is not an edge", index++);
		check_eq((long)normal, (long)xy(0x20F8, 0x100),
		         "and it moved east by 248", index++);

		// A slow fly on an edge coordinate reports NONE: no pixel, no edge test.
		new (buf) FlyClass();
		FlyClass &s = *reinterpret_cast<FlyClass *>(buf);
		s.Fly_Speed(128, (MPHType)18);
		COORDINATE slow = xy(0x4000, 0x100);
		int slow_impact = (int)s.Physics(slow, FACE_E);
		check_eq(slow_impact, IMPACT_NONE, "no pixel, no edge, no move", index++);
		check_eq((long)slow, (long)xy(0x4000, 0x100), "and it did not move",
		         index++);

		// Every facing's shipped direction, one frame at the full ceiling.
		const DirType facings[8] = {FACE_N, FACE_NE, FACE_E, FACE_SE,
		                            FACE_S, FACE_SW, FACE_W, FACE_NW};
		const unsigned long want[8] = {
			0x07080800u, 0x075308ADu, 0x080008F8u, 0x08AE08ADu,
			0x08F70800u, 0x08AE0752u, 0x08000709u, 0x07530752u,
		};
		for (int fi = 0; fi < 8; fi++) {
			new (buf) FlyClass();
			FlyClass &f = *reinterpret_cast<FlyClass *>(buf);
			void *rr = cnc_fly_td_make_fly();
			f.Fly_Speed(255, (MPHType)255);
			cnc_fly_td_fly_speed(rr, 255, 255);
			COORDINATE a = xy(0x800, 0x800);
			COORDINATE b = a;
			int ca = (int)f.Physics(a, facings[fi]);
			int rb = cnc_fly_td_physics(rr, (unsigned *)&b, (int)facings[fi]);
			check_eq((long)a, (long)want[fi], "the shipped facing direction",
			         index++);
			check_eq((long)ca, (long)rb, "both halves' impact", index++);
			check_eq((long)b, (long)want[fi], "both halves' coordinate", index++);
			cnc_fly_td_free_fly(rr);
		}
	}

	std::free(buf);
	if (failures) {
		std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
