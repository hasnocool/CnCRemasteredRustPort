// Differential test: the coordinate system from TIBERIANDAWN/COORD.CPP vs the
// cpp2rust translation.
//
// This is the Tiberian Dawn twin, and the twin's hazard is its **constants**:
// the Red Alert crate (`cnc_coord`) is the same algebra over a 128x128 map,
// while this source's map is 64x64 cells. A carried-over `MAP_CELL_W` compiles
// and returns a plausible-looking spillage list; it is half the shipped offsets.
// `DIR_MAX` is likewise 254 here, not 255. Every spillage value this harness
// records is therefore checked against the shipped one, on both sides.
//
// The second hazard is the two `__asm` functions. `calcx`/`calcy` are a pure
// 16-bit integer expression (`movzx`/`imul`/`shl`/`rcl`/`mov al,ah`/`mov ah,dl`/
// `cwd`), and the answer is **zero extended** because `cwd` writes DX only.
// `calcx(-126, 1)` is 65535, not -1. The first section runs the shipped
// instruction sequence through GNU inline assembly -- the same instructions, the
// same registers, the same order -- and compares it against both the C++
// extraction and the Rust translation.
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
int cnc_coord_td_calcx(int param1, int distance);
int cnc_coord_td_calcy(int param1, int distance);
long long cnc_coord_td_xy(int x, int y);
int cnc_coord_td_coord_x(long long c);
int cnc_coord_td_coord_y(long long c);
int cnc_coord_td_coord_xlepton(long long c);
int cnc_coord_td_coord_ylepton(long long c);
long long cnc_coord_td_coord_snap(long long c);
unsigned cnc_coord_td_fixed_to_cardinal(unsigned base, unsigned fixed);
long long cnc_coord_td_coord_move(long long start, int facing, unsigned distance);
long long cnc_coord_td_coord_scatter(long long c, unsigned distance, int lock);
void cnc_coord_td_move_point(short *x, short *y, int facing, unsigned distance);
const short *cnc_coord_td_spillage_list(long long c, int maxsize, int *count);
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
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, checks, c, r);
		failures++;
	}
}

/// The shipped instruction sequence, run through GNU inline assembly. This is
/// the reference the re-spelling is measured against -- not a second copy of the
/// C++ function.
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

/// One case's inputs, shared by both sides.
struct Inputs {
	int x, y;                 // a coordinate to pack
	int param1, distance;     // calcx/calcy arguments
	unsigned base, fixed;     // Fixed_To_Cardinal arguments
	short px, py;             // Move_Point's point
	int move_dir;             // Move_Point / Coord_Move facing
	unsigned move_dist;
	unsigned start_x, start_y; // Coord_Move / Coord_Scatter start
	unsigned scatter_dist;
	bool lock;
	unsigned spill_x, spill_y;
	int spill_size;
};

/// Every value a case records. `c_side` and `rust_side` build this
/// structurally identically; only the entry points differ.
struct Snapshot {
	unsigned coord_bits;
	int coord_x, coord_y, coord_xlepton, coord_ylepton;
	unsigned snap_bits;
	int calcx_value, calcy_value;
	unsigned f2c_value;
	short px, py;
	unsigned move_bits;
	unsigned scatter_bits;
	std::vector<short> spill;
};

Snapshot c_side(Inputs const &in)
{
	Snapshot s;
	COORDINATE c = XY_Coord(in.x, in.y);
	s.coord_bits = (unsigned)c;
	s.coord_x = Coord_X(c);
	s.coord_y = Coord_Y(c);
	s.coord_xlepton = (int)Coord_XLepton(c);
	s.coord_ylepton = (int)Coord_YLepton(c);
	s.snap_bits = (unsigned)Coord_Snap(XY_Coord(in.x, in.y));
	s.calcx_value = calcx((short)in.param1, (short)in.distance);
	s.calcy_value = calcy((short)in.param1, (short)in.distance);
	s.f2c_value = Fixed_To_Cardinal(in.base, in.fixed);
	s.px = in.px;
	s.py = in.py;
	Move_Point(s.px, s.py, (DirType)in.move_dir, (unsigned short)in.move_dist);
	COORDINATE start = XY_Coord((int)in.start_x, (int)in.start_y);
	s.move_bits = (unsigned)Coord_Move(start, (DirType)in.move_dir,
	                                   (unsigned short)in.move_dist);
	s.scatter_bits = (unsigned)Coord_Scatter(start, in.scatter_dist, in.lock);
	short const *mine = Coord_Spillage_List(XY_Coord((int)in.spill_x, (int)in.spill_y),
	                                       in.spill_size);
	if (mine == nullptr) {
		s.spill.push_back(REFRESH_EOL);
	} else {
		for (int i = 0; i < 64 && mine[i] != REFRESH_EOL; i++) {
			s.spill.push_back(mine[i]);
		}
		s.spill.push_back(REFRESH_EOL);
	}
	return s;
}

Snapshot rust_side(Inputs const &in)
{
	Snapshot s;
	long long c = cnc_coord_td_xy(in.x, in.y);
	s.coord_bits = (unsigned)c;
	s.coord_x = cnc_coord_td_coord_x(c);
	s.coord_y = cnc_coord_td_coord_y(c);
	s.coord_xlepton = cnc_coord_td_coord_xlepton(c);
	s.coord_ylepton = cnc_coord_td_coord_ylepton(c);
	s.snap_bits = (unsigned)cnc_coord_td_coord_snap(cnc_coord_td_xy(in.x, in.y));
	s.calcx_value = cnc_coord_td_calcx(in.param1, in.distance);
	s.calcy_value = cnc_coord_td_calcy(in.param1, in.distance);
	s.f2c_value = cnc_coord_td_fixed_to_cardinal(in.base, in.fixed);
	s.px = in.px;
	s.py = in.py;
	cnc_coord_td_move_point(&s.px, &s.py, in.move_dir, in.move_dist);
	long long start = cnc_coord_td_xy((int)in.start_x, (int)in.start_y);
	s.move_bits = (unsigned)cnc_coord_td_coord_move(start, in.move_dir,
	                                                in.move_dist);
	s.scatter_bits = (unsigned)cnc_coord_td_coord_scatter(start, in.scatter_dist,
	                                                      in.lock ? 1 : 0);
	int count = 0;
	short const *theirs = cnc_coord_td_spillage_list(
		cnc_coord_td_xy((int)in.spill_x, (int)in.spill_y), in.spill_size, &count);
	if (theirs == nullptr || count <= 0) {
		s.spill.push_back(REFRESH_EOL);
	} else {
		for (int i = 0; i < count; i++) {
			s.spill.push_back(theirs[i]);
		}
		if (s.spill.empty() || s.spill.back() != REFRESH_EOL) {
			s.spill.push_back(REFRESH_EOL);
		}
	}
	return s;
}

/// Compare a Snapshot pair field by field, on both sides, under a label.
void compare_snapshots(Snapshot const &c, Snapshot const &r, char const *what)
{
	check_eq((long)c.coord_bits, (long)r.coord_bits, what);
	check_eq((long)c.coord_x, (long)r.coord_x, what);
	check_eq((long)c.coord_y, (long)r.coord_y, what);
	check_eq((long)c.coord_xlepton, (long)r.coord_xlepton, what);
	check_eq((long)c.coord_ylepton, (long)r.coord_ylepton, what);
	check_eq((long)c.snap_bits, (long)r.snap_bits, what);
	check_eq((long)c.calcx_value, (long)r.calcx_value, what);
	check_eq((long)c.calcy_value, (long)r.calcy_value, what);
	check_eq((long)c.f2c_value, (long)r.f2c_value, what);
	check_eq((long)c.px, (long)r.px, what);
	check_eq((long)c.py, (long)r.py, what);
	check_eq((long)c.move_bits, (long)r.move_bits, what);
	check_eq((long)c.scatter_bits, (long)r.scatter_bits, what);
	bool same = c.spill.size() == r.spill.size();
	if (same) {
		for (size_t i = 0; i < c.spill.size(); i++) {
			if (c.spill[i] != r.spill[i]) { same = false; break; }
		}
	}
	check(same, what);
}

/// Check a recorded spillage list against the shipped one, on one side.
void check_list(std::vector<short> const &got, std::vector<short> want,
                char const *what)
{
	bool same = got.size() == want.size();
	if (same) {
		for (size_t i = 0; i < got.size(); i++) {
			if (got[i] != want[i]) { same = false; break; }
		}
	}
	if (!same) {
		std::printf("   %s:", what);
		for (short v : got) std::printf(" %d", (int)v);
		std::printf(" (want");
		for (short v : want) std::printf(" %d", (int)v);
		std::printf(")\n");
	}
	check(same, what);
}

std::vector<short> spill_of(Inputs in)
{
	Snapshot s = c_side(in);
	return s.spill;
}

} // namespace

int main()
{
	// ------------------------------------------------------------------
	std::printf("==> the shipped instruction sequence, C++, Rust and the real asm\n");
	{
		static short const distances[] = {
			0, 1, 2, 3, 127, 128, 255, 256, 257, 300, 511, 512, 1000,
			4096, 16384, 32767, -1, -128, -32768,
		};
		long long compared = 0, mismatches = 0;
		for (int p = -32768; p <= 32767; p++) {
			for (unsigned k = 0; k < sizeof(distances) / sizeof(distances[0]); k++) {
				short d = distances[k];
				int ax = calcx_asm((short)p, d);
				if (ax != calcx((short)p, d)) mismatches++;
				if (ax != cnc_coord_td_calcx(p, d)) mismatches++;
				int ay = calcy_asm((short)p, d);
				if (ay != calcy((short)p, d)) mismatches++;
				if (ay != cnc_coord_td_calcy(p, d)) mismatches++;
				compared += 4;
			}
		}
		std::srand(12345);
		for (int i = 0; i < 200000; i++) {
			short p = (short)(std::rand() & 0xFFFF);
			short d = (short)(std::rand() & 0xFFFF);
			if (calcx_asm(p, d) != calcx(p, d)) mismatches++;
			if (calcx_asm(p, d) != cnc_coord_td_calcx(p, d)) mismatches++;
			if (calcy_asm(p, d) != calcy(p, d)) mismatches++;
			if (calcy_asm(p, d) != cnc_coord_td_calcy(p, d)) mismatches++;
			compared += 4;
		}
		std::printf("   %lld comparisons, %lld mismatches\n", compared, mismatches);
		check_eq((long)mismatches, 0, "the asm, the C++ and the Rust agree");

		// The zero-extension, pinned. Read `cwd` as sign-extending and every
		// negative case here is wrong in the same direction.
		static short const probes[][2] = {
			{-126, 1}, {-32768, -128}, {127, 256}, {127, 1}, {0, 0},
			{1, 256}, {-1, -1}, {-16384, 16384}, {16384, 16384},
		};
		for (unsigned i = 0; i < sizeof(probes) / sizeof(probes[0]); i++) {
			short p = probes[i][0], d = probes[i][1];
			int want = calcx_asm(p, d);
			check_eq((long)want, (long)calcx(p, d),
			         "the zero-extended answer (C++)");
			check_eq((long)want, (long)cnc_coord_td_calcx(p, d),
			         "the zero-extended answer (Rust)");
			check_eq((long)-want, (long)calcy(p, d),
			         "calcy is calcx negated (C++)");
			check_eq((long)-want, (long)cnc_coord_td_calcy(p, d),
			         "calcy is calcx negated (Rust)");
		}
		// The recorded pin the tests carry.
		check_eq(65535L, (long)calcx(-126, 1), "calcx(-126,1) is 65535 (C++)");
		check_eq(65535L, (long)cnc_coord_td_calcx(-126, 1),
		         "calcx(-126,1) is 65535 (Rust)");
		check_eq(-65535L, (long)calcy(-126, 1), "calcy(-126,1) is -65535 (C++)");
		check_eq(-65535L, (long)cnc_coord_td_calcy(-126, 1),
		         "calcy(-126,1) is -65535 (Rust)");
	}

	// ------------------------------------------------------------------
	std::printf("==> the coordinate grid, both sides\n");
	{
		// A dense grid over the 64-cell map (0x40 cells = 0x4000 leptons).
		int compared = 0;
		for (int x = -256; x <= 0x4000; x += 293) {
			for (int y = -256; y <= 0x4000; y += 307) {
				Inputs in = {};
				in.x = x; in.y = y;
				in.param1 = x & 0x7F; in.distance = (short)(y & 0xFF);
				in.base = 24; in.fixed = (unsigned)((x + 256) & 0x7F);
				in.px = (short)x; in.py = (short)y;
				in.move_dir = (x + 256) & 0xE0;
				in.move_dist = (unsigned)((y + 256) & 0x1FF);
				in.start_x = (unsigned)(x + 256);
				in.start_y = (unsigned)(y + 256);
				in.scatter_dist = (unsigned)((x + 256) & 0x1FF);
				in.lock = ((x + y) & 1) != 0;
				in.spill_x = (unsigned)(x + 256);
				in.spill_y = (unsigned)(y + 256);
				in.spill_size = (int)(((x + 256) / 3 + (y + 256) / 5) % 60);
				compare_snapshots(c_side(in), rust_side(in), "the grid case");
				compared++;
			}
		}
		check(compared > 1000, "the coordinate grid had cases");
		std::printf("   %d cases, both sides\n", compared);
	}

	// ------------------------------------------------------------------
	std::printf("==> the packed coordinates and the recorded pins\n");
	{
		Inputs in = {};
		in.x = 0x100; in.y = 0x200;
		Snapshot c = c_side(in), r = rust_side(in);
		compare_snapshots(c, r, "coord(0x100,0x200)");
		check_eq(0x02000100L, (long)c.coord_bits, "coord bits (C++)");
		check_eq(0x02000100L, (long)r.coord_bits, "coord bits (Rust)");
		check_eq(256, (long)c.coord_x, "coord x (C++)");
		check_eq(512, (long)c.coord_y, "coord y (C++)");
		check_eq(0, (long)c.coord_xlepton, "coord x lepton (C++)");
		check_eq(0, (long)c.coord_ylepton, "coord y lepton (C++)");

		in.x = -1; in.y = -2;
		c = c_side(in); r = rust_side(in);
		compare_snapshots(c, r, "coord(-1,-2)");
		check_eq(0xFFFEFFFFL, (long)c.coord_bits, "coord(-1,-2) bits (C++)");
		check_eq(0xFFFEFFFFL, (long)r.coord_bits, "coord(-1,-2) bits (Rust)");
		check_eq(-1, (long)c.coord_x, "coord(-1,-2) x (C++)");
		check_eq(-2, (long)c.coord_y, "coord(-1,-2) y (C++)");

		// The lepton bytes are the low byte of each 16-bit half.
		in.x = 0x1234; in.y = 0x5678;
		c = c_side(in); r = rust_side(in);
		compare_snapshots(c, r, "lepton bytes");
		check_eq(0x34, (long)c.coord_xlepton, "x lepton byte (C++)");
		check_eq(0x78, (long)c.coord_ylepton, "y lepton byte (C++)");
		check_eq(0x34, (long)r.coord_xlepton, "x lepton byte (Rust)");
		check_eq(0x78, (long)r.coord_ylepton, "y lepton byte (Rust)");

		// Snap: the cell centre, not the cell origin.
		in.x = 0x1234; in.y = 0x5678;
		c = c_side(in); r = rust_side(in);
		check_eq(0x56801280L, (long)c.snap_bits, "snap (C++)");
		check_eq(0x56801280L, (long)r.snap_bits, "snap (Rust)");
	}

	// ------------------------------------------------------------------
	std::printf("==> Fixed_To_Cardinal is COORDA.ASM's routine\n");
	{
		struct { unsigned base, fixed, want; } const cases[] = {
			{24, 128, 12}, {0, 0, 0}, {0xFFFFFFFFu, 0xFFFFFFFFu, 0},
			{0x01000000u, 2, 65535}, {1000, 7, 27}, {1, 0x80, 1},
		};
		for (unsigned i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
			Inputs in = {};
			in.base = cases[i].base; in.fixed = cases[i].fixed;
			Snapshot c = c_side(in), r = rust_side(in);
			check_eq((long)cases[i].want, (long)c.f2c_value,
			         "Fixed_To_Cardinal (C++)");
			check_eq((long)cases[i].want, (long)r.f2c_value,
			         "Fixed_To_Cardinal (Rust)");
		}
		// A sweep over both arguments, both sides.
		long mismatches = 0, compared = 0;
		for (unsigned base = 0; base < 0x10000; base += 61) {
			for (unsigned fixed = 0; fixed < 0x10000; fixed += 67) {
				if (Fixed_To_Cardinal(base, fixed)
				    != cnc_coord_td_fixed_to_cardinal(base, fixed)) mismatches++;
				compared++;
			}
		}
		check_eq(mismatches, 0, "Fixed_To_Cardinal sweep agrees");
		check_eq(compared, 1075L * 979L, "the sweep was whole");
	}

	// ------------------------------------------------------------------
	std::printf("==> the spillage lists, all three branches\n");
	{
		// The eight facings at size 1, read off the shipped function. These are
		// the values that pin MAP_CELL_W = 64: Red Alert's 128 would double every
		// cell offset here.
		Inputs in = {};
		in.spill_size = 1;
		std::vector<std::vector<short>> want = {
			{0, -64, REFRESH_EOL},
			{0, -64, 1, -63, REFRESH_EOL},
			{0, 1, REFRESH_EOL},
			{0, 1, 64, 65, REFRESH_EOL},
			{0, 64, REFRESH_EOL},
			{0, -1, 64, 63, REFRESH_EOL},
			{0, -1, REFRESH_EOL},
			{0, -1, -64, -65, REFRESH_EOL},
		};
		static unsigned const coords[][2] = {
			{0x80, 0x00}, {0xFD, 0x00}, {0xFD, 0x80}, {0xFD, 0xFD},
			{0x80, 0xFD}, {0x00, 0xFD}, {0x00, 0x80}, {0x00, 0x00},
		};
		for (unsigned i = 0; i < 8; i++) {
			in.spill_x = coords[i][0];
			in.spill_y = coords[i][1];
			check_list(c_side(in).spill, want[i], "the facing spillage (C++)");
			check_list(rust_side(in).spill, want[i], "the facing spillage (Rust)");
		}

		// The centre and the two size edges.
		in.spill_x = 0x80; in.spill_y = 0x80;
		in.spill_size = 1;
		check_list(spill_of(in), {0, REFRESH_EOL}, "centre, size 1 (C++)");
		check_list(rust_side(in).spill, {0, REFRESH_EOL}, "centre, size 1 (Rust)");
		in.spill_size = 24;
		check_list(spill_of(in), {0, REFRESH_EOL}, "size 24 (C++)");
		check_list(rust_side(in).spill, {0, REFRESH_EOL}, "size 24 (Rust)");

		// The manual branch (one icon < size <= two icons).
		in.spill_x = 0; in.spill_y = 0; in.spill_size = 32;
		check_list(spill_of(in), {0, -1, -64, -65, REFRESH_EOL},
		           "manual, size 32 (C++)");
		check_list(rust_side(in).spill, {0, -1, -64, -65, REFRESH_EOL},
		           "manual, size 32 (Rust)");
		in.spill_x = 0x80; in.spill_y = 0x80;
		in.spill_size = 25;
		check_list(spill_of(in), {0, 1, 64, 65, REFRESH_EOL},
		           "manual, size 25 (C++)");
		check_list(rust_side(in).spill, {0, 1, 64, 65, REFRESH_EOL},
		           "manual, size 25 (Rust)");
		in.spill_size = 48;
		check_list(spill_of(in),
		           {0, -1, 1, -64, 64, -65, 65, 63, -63, REFRESH_EOL},
		           "manual, size 48 (C++)");
		check_list(rust_side(in).spill,
		           {0, -1, 1, -64, 64, -65, 65, 63, -63, REFRESH_EOL},
		           "manual, size 48 (Rust)");

		// The gigundo branch (size > 48): the prebuilt 5x5 square.
		in.spill_size = 49;
		std::vector<short> gigundo = {
			-126, -127, -128, -129, -130,
			-62, -63, -64, -65, -66,
			2, 1, 0, -1, -2,
			62, 63, 64, 65, 66,
			126, 127, 128, 129, 130,
			REFRESH_EOL,
		};
		check_list(spill_of(in), gigundo, "gigundo, size 49 (C++)");
		check_list(rust_side(in).spill, gigundo, "gigundo, size 49 (Rust)");

		// A sweep over the three branches and a region of the map: the two sides
		// must answer the same list, whatever it is.
		long mismatches = 0, compared = 0;
		for (int cx = 0; cx < 0x40; cx += 3) {
			for (int cy = 0; cy < 0x40; cy += 5) {
				for (int size = 0; size <= 96; size += 7) {
					Inputs s = {};
					s.spill_x = (unsigned)(cx * 256 + 100);
					s.spill_y = (unsigned)(cy * 256 + 100);
					s.spill_size = size;
					Snapshot c = c_side(s), r = rust_side(s);
					bool same = c.spill.size() == r.spill.size();
					if (same) {
						for (size_t i = 0; i < c.spill.size(); i++) {
							if (c.spill[i] != r.spill[i]) { same = false; break; }
						}
					}
					if (!same) mismatches++;
					compared++;
				}
			}
		}
		check_eq(mismatches, 0, "the spillage sweep agrees");
		std::printf("   %ld spillage lists compared\n", compared);
	}

	// ------------------------------------------------------------------
	std::printf("==> moving points and coordinates, both sides\n");
	{
		// Recorded pins, both sides. The -3,7 -> -3,303 case is the short wrap:
		// -65240 added into a short lands on 303.
		struct { int x, y, dir; unsigned dist; int want_x, want_y; } const pins[] = {
			{-3, 7, DIR_S, 300, -3, 303},
			{0x80, 0x80, DIR_E, 256, 382, 128},
			{0, 0, DIR_N, 256, 0, -254},
		};
		for (unsigned i = 0; i < sizeof(pins) / sizeof(pins[0]); i++) {
			Inputs in = {};
			in.px = (short)pins[i].x;
			in.py = (short)pins[i].y;
			in.move_dir = pins[i].dir;
			in.move_dist = pins[i].dist;
			Snapshot c = c_side(in), r = rust_side(in);
			check_eq((long)pins[i].want_x, (long)c.px, "Move_Point x (C++)");
			check_eq((long)pins[i].want_y, (long)c.py, "Move_Point y (C++)");
			check_eq((long)pins[i].want_x, (long)r.px, "Move_Point x (Rust)");
			check_eq((long)pins[i].want_y, (long)r.py, "Move_Point y (Rust)");
		}

		// Every facing over a range of distances, both sides.
		long mismatches = 0, compared = 0;
		static int const facings[8] = {DIR_N, DIR_NE, DIR_E, DIR_SE,
		                               DIR_S, DIR_SW, DIR_W, DIR_NW};
		for (unsigned f = 0; f < 8; f++) {
			for (unsigned d = 0; d <= 1024; d += 7) {
				Inputs in = {};
				in.px = (short)(d * 3);
				in.py = (short)(d * 5);
				in.move_dir = facings[f];
				in.move_dist = d;
				in.start_x = d / 3;
				in.start_y = d / 5;
				Snapshot c = c_side(in), r = rust_side(in);
				if (c.px != r.px || c.py != r.py) mismatches++;
				if (c.move_bits != r.move_bits) mismatches++;
				compared += 2;
			}
		}
		check_eq(mismatches, 0, "the facing sweep agrees");

		// Coord_Move pins, both sides.
		Inputs in = {};
		in.start_x = 0x80; in.start_y = 0x80;
		in.move_dir = DIR_E; in.move_dist = 256;
		Snapshot c = c_side(in), r = rust_side(in);
		check_eq(0x0080017EL, (long)c.move_bits, "Coord_Move(E,256) (C++)");
		check_eq(0x0080017EL, (long)r.move_bits, "Coord_Move(E,256) (Rust)");
		in.start_x = 0x1234; in.start_y = 0x5678;
		in.move_dir = DIR_NW; in.move_dist = 100;
		c = c_side(in); r = rust_side(in);
		check_eq(0x563311EEL, (long)c.move_bits, "Coord_Move(NW,100) (C++)");
		check_eq(0x563311EEL, (long)r.move_bits, "Coord_Move(NW,100) (Rust)");
		check_eq(4590, (long)Coord_X((COORDINATE)c.move_bits),
		         "Coord_Move(NW,100) x (C++)");
		check_eq(22067, (long)Coord_Y((COORDINATE)c.move_bits),
		         "Coord_Move(NW,100) y (C++)");

		// Coord_Scatter, deterministic through the stub's Random_Pick (DIR_N).
		in.start_x = 0x100; in.start_y = 0x100;
		in.scatter_dist = 256;
		in.lock = false;
		c = c_side(in); r = rust_side(in);
		check_eq(0x00020100L, (long)c.scatter_bits, "scatter (C++)");
		check_eq(0x00020100L, (long)r.scatter_bits, "scatter (Rust)");
		in.lock = true;
		c = c_side(in); r = rust_side(in);
		check_eq(0x00800180L, (long)c.scatter_bits, "scatter lock (C++)");
		check_eq(0x00800180L, (long)r.scatter_bits, "scatter lock (Rust)");
		std::printf("   %ld moves compared\n", compared);
	}

	if (failures != 0) {
		std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
