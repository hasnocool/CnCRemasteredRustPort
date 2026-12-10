// Differential test: TIBERIANDAWN/MiscAsm.cpp (extracted, asm blocks re-spelled
// as C by tools/prepare_miscasm_td.py — see that file for the GNU-assembly
// verification of every spelling) vs the cnc_miscasm_td_td Rust translation.
//
// Both sides compile the same C spellings of the shipped MSVC inline
// assembly (the coord/fly precedent: the shipped assembly is not
// compilable on this target, and each spelling was verified against the
// real instructions separately). What this harness proves is that the
// Rust translation reproduces the C semantics value for value over grids
// of inputs, including the palette recorder seam and Fat_Put_Pixel's
// viewport writes.
//
// Build/run via the proposed cpp/harness/run.sh entry (see
// .omo/evidence/lane-h1-mixedcase.md); standalone:
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/miscasm_td cpp/harness/miscasm_diff.cpp \
//     cpp/extracted/miscasm_td/miscasm_td.cpp cpp/extracted/miscasm_td/miscasmtdstub.cpp \
//     rust/target/release/libcnc_miscasm_td_td.a -lpthread -ldl -lm \
//     -o $BIN_DIR/cnc_miscasm_td_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <tuple>
#include <vector>
#include <sys/mman.h>

#include "miscasm_td.h"

// Rust C ABI (cnc_miscasm_td_* in rust/cnc_miscasm/src/lib.rs).
extern "C" {
void cnc_miscasm_td_mem_copy(void const *source, void *dest, unsigned int bytes_to_copy);
int cnc_miscasm_td_distance_coord(unsigned int coord1, unsigned int coord2);
int cnc_miscasm_td_desired_facing16(int x1, int y1, int x2, int y2);
int cnc_miscasm_td_desired_facing256(int srcx, int srcy, int dstx, int dsty);
int cnc_miscasm_td_desired_facing8(int x1, int y1, int x2, int y2);
unsigned int cnc_miscasm_td_cardinal_to_fixed(unsigned int base, unsigned int cardinal);
unsigned int cnc_miscasm_td_fixed_to_cardinal(unsigned int base, unsigned int fixed);
void cnc_miscasm_td_set_bit(void *array, int bit, int value);
int cnc_miscasm_td_get_bit(void const *array, int bit);
int cnc_miscasm_td_first_true_bit(void const *array);
int cnc_miscasm_td_first_false_bit(void const *array);
int cnc_miscasm_td_bound(int original, int min, int max);
int cnc_miscasm_td_coord_cell(unsigned int coord);
int cnc_miscasm_td_calculate_crc(void *buffer, int length);
void cnc_miscasm_td_shake_screen(int shakes);
void *cnc_miscasm_td_conquer_build_fading_table(void const *palette, void *dest, int color, int frac);
int cnc_miscasm_td_reverse_long(int number);
short cnc_miscasm_td_reverse_short(short number);
int cnc_miscasm_td_swap_long(int number);
void cnc_miscasm_td_strtrim(char *buffer);
void cnc_miscasm_td_fat_put_pixel(int x, int y, int color, int siz, GraphicViewPortClass *gpage);
void cnc_miscasm_td_set_palette_range(void *palette);
int cnc_miscasm_td_current_palette_byte(int index);
void cnc_miscasm_td_reset_palette_state();
unsigned long cnc_miscasm_td_set_dd_palette_calls();
unsigned long cnc_miscasm_td_set_dd_palette_last();
}

namespace {

int failures = 0;
long checks = 0;

void check(bool ok, char const *what, long index) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s (case %ld)\n", what, index);
		failures++;
	}
}

uint32_t rng_state = 0x2545F491u;
uint32_t rnd() {
	rng_state ^= rng_state << 13;
	rng_state ^= rng_state >> 17;
	rng_state ^= rng_state << 5;
	return rng_state;
}

int rnd_range(int lo, int hi) {
	return lo + (int)(rnd() % (uint32_t)(hi - lo + 1));
}

unsigned char *page32(size_t bytes) {
	void *p = mmap(NULL, bytes, PROT_READ | PROT_WRITE,
		MAP_PRIVATE | MAP_ANONYMOUS | MAP_32BIT, -1, 0);
	if (p == MAP_FAILED) {
		std::printf("mmap MAP_32BIT failed\n");
		std::exit(2);
	}
	return (unsigned char *)p;
}

} // namespace

int main() {
	std::printf("miscasm differential test (extracted C++ vs translated Rust)\n");
	long idx = 0;

	// Mem_Copy.
	for (int size : {0, 1, 7, 64, 255, 1024}) {
		std::vector<unsigned char> src(size > 0 ? size : 1), a(size > 0 ? size : 1), b(size > 0 ? size : 1);
		for (int i = 0; i < size; i++) src[i] = (unsigned char)rnd();
		Mem_Copy(src.data(), a.data(), (unsigned int)size);
		cnc_miscasm_td_mem_copy(src.data(), b.data(), (unsigned int)size);
		check(std::memcmp(a.data(), src.data(), size) == 0, "Mem_Copy c++", idx);
		check(std::memcmp(b.data(), src.data(), size) == 0, "Mem_Copy rust", idx);
		idx++;
	}

	// Distance_Coord: full-range randoms plus small-value grids (the
	// overflow/flag cases live at 16-bit boundaries).
	for (int i = 0; i < 20000; i++) {
		unsigned int c1 = rnd(), c2 = rnd();
		check(Distance_Coord(c1, c2) == cnc_miscasm_td_distance_coord(c1, c2), "Distance_Coord", idx);
		idx++;
	}
	for (unsigned int c1 : {0u, 1u, 0x101u, 0x8000u, 0xFFFFu, 0x10000u, 0x8080u, 0x7FFF7FFFu, 0xFFFFFFFFu}) {
		for (unsigned int c2 : {0u, 1u, 0x101u, 0x8000u, 0xFFFFu, 0x10000u, 0x8080u, 0x7FFF7FFFu, 0xFFFFFFFFu}) {
			check(Distance_Coord(c1, c2) == cnc_miscasm_td_distance_coord(c1, c2), "Distance_Coord edge", idx);
			idx++;
		}
	}

	// Desired facings.
	int const grid[] = {-1000, -17, -1, 0, 1, 7, 100, 1000};
	for (int x1 : grid) for (int y1 : grid) for (int x2 : grid) for (int y2 : grid) {
		check(Desired_Facing16(x1, y1, x2, y2) == cnc_miscasm_td_desired_facing16(x1, y1, x2, y2), "Desired_Facing16", idx);
		check(Desired_Facing8(x1, y1, x2, y2) == cnc_miscasm_td_desired_facing8(x1, y1, x2, y2), "Desired_Facing8", idx);
		idx++;
	}
	for (int i = 0; i < 20000; i++) {
		int x1 = rnd_range(-100000, 100000), y1 = rnd_range(-100000, 100000);
		int x2 = rnd_range(-100000, 100000), y2 = rnd_range(-100000, 100000);
		check(Desired_Facing16(x1, y1, x2, y2) == cnc_miscasm_td_desired_facing16(x1, y1, x2, y2), "Desired_Facing16 rnd", idx);
		check(Desired_Facing8(x1, y1, x2, y2) == cnc_miscasm_td_desired_facing8(x1, y1, x2, y2), "Desired_Facing8 rnd", idx);
		check(Desired_Facing256(x1, y1, x2, y2) == cnc_miscasm_td_desired_facing256(x1, y1, x2, y2), "Desired_Facing256 rnd", idx);
		idx++;
	}
	// Facing256 same-point and axis cases.
	for (auto &c : {std::tuple<int,int,int,int>{0,0,0,0}, {0,0,10,0}, {0,0,0,-10}, {0,0,0,10}, {0,0,-10,0}}) {
		int a, b, cc, d;
		std::tie(a, b, cc, d) = c;
		check(Desired_Facing256(a, b, cc, d) == cnc_miscasm_td_desired_facing256(a, b, cc, d), "Desired_Facing256 axis", idx);
		idx++;
	}

	// Cardinal/Fixed (TD 8.8).
	for (unsigned int base : {0u, 1u, 2u, 3u, 7u, 255u, 256u, 65535u, 65536u, 100000u, 0xFFFFFFFFu}) {
		for (unsigned int v : {0u, 1u, 2u, 3u, 255u, 256u, 65535u, 65536u, 100000u, 0xFFFFFFFFu}) {
			check(Cardinal_To_Fixed(base, v) == cnc_miscasm_td_cardinal_to_fixed(base, v), "Cardinal_To_Fixed", idx);
			check(Fixed_To_Cardinal(base, v) == cnc_miscasm_td_fixed_to_cardinal(base, v), "Fixed_To_Cardinal", idx);
			idx++;
		}
	}
	for (int i = 0; i < 10000; i++) {
		unsigned int base = rnd() % 1000000, v = rnd();
		check(Cardinal_To_Fixed(base, v) == cnc_miscasm_td_cardinal_to_fixed(base, v), "Cardinal_To_Fixed rnd", idx);
		check(Fixed_To_Cardinal(base, v) == cnc_miscasm_td_fixed_to_cardinal(base, v), "Fixed_To_Cardinal rnd", idx);
		idx++;
	}

	// Bit arrays.
	for (int trial = 0; trial < 2000; trial++) {
		uint32_t wa[64], wb[64];
		for (int k = 0; k < 64; k++) wa[k] = rnd();
		wa[rnd() % 64] |= 1u << (rnd() % 32);
		wa[rnd() % 64] &= ~(1u << (rnd() % 32));
		std::memcpy(wb, wa, sizeof wa);
		int bit = rnd_range(0, 2000), val = (int)(rnd() % 2);
		Set_Bit(wa, bit, val);
		cnc_miscasm_td_set_bit(wb, bit, val);
		check(std::memcmp(wa, wb, sizeof wa) == 0, "Set_Bit", idx);
		check(Get_Bit(wa, bit) == cnc_miscasm_td_get_bit(wb, bit), "Get_Bit", idx);
		// First-bit scans need a set/clear bit somewhere; force one.
		wa[63] |= 0x80000000u;
		wb[63] |= 0x80000000u;
		wa[63] &= ~1u;
		wb[63] &= ~1u;
		check(First_True_Bit(wa) == cnc_miscasm_td_first_true_bit(wb), "First_True_Bit", idx);
		check(First_False_Bit(wa) == cnc_miscasm_td_first_false_bit(wb), "First_False_Bit", idx);
		idx++;
	}

	// Bound.
	for (int i = 0; i < 20000; i++) {
		int o = (int)rnd(), lo = (int)rnd(), hi = (int)rnd();
		check(Bound(o, lo, hi) == cnc_miscasm_td_bound(o, lo, hi), "Bound", idx);
		idx++;
	}
	for (auto &c : {std::tuple<int,int,int>{0,0,0}, {5,10,0}, {-1,0,10}, {11,0,10}, {7,7,7}}) {
		int o, lo, hi;
		std::tie(o, lo, hi) = c;
		check(Bound(o, lo, hi) == cnc_miscasm_td_bound(o, lo, hi), "Bound edge", idx);
		idx++;
	}

	// Coord_Cell (TD-live).
	for (int i = 0; i < 20000; i++) {
		unsigned int c = rnd();
		check(Coord_Cell(c) == cnc_miscasm_td_coord_cell(c), "Coord_Cell", idx);
		idx++;
	}
	for (unsigned int c : {0u, 0x100u, 0x01000000u, 0x01000100u, 0x12345678u, 0xFFFFFFFFu}) {
		check(Coord_Cell(c) == cnc_miscasm_td_coord_cell(c), "Coord_Cell edge", idx);
		idx++;
	}

	// Calculate_CRC (TD-live; sane remainder on both sides).
	{
		std::vector<unsigned char> buf(1024);
		for (int i = 0; i < 1024; i++) buf[i] = (unsigned char)rnd();
		for (int len = 0; len <= 600; len++) {
			check(Calculate_CRC(buf.data(), len) == cnc_miscasm_td_calculate_crc(buf.data(), len), "Calculate_CRC", idx);
			idx++;
		}
		for (char const *s : {"", "A", "AB", "ABC", "ABCD", "FILE000.BIN", "ONLY.TXT"}) {
			int len = (int)std::strlen(s);
			check(Calculate_CRC((void *)s, len) == cnc_miscasm_td_calculate_crc((void *)s, len), "Calculate_CRC str", idx);
			idx++;
		}
	}

	// Shake_Screen is a no-op on both sides (exercise only).
	Shake_Screen(5);
	cnc_miscasm_td_shake_screen(5);
	Shake_Screen(-3);
	cnc_miscasm_td_shake_screen(-3);
	idx++;

	// Reversals.
	for (int i = 0; i < 10000; i++) {
		int v = (int)rnd();
		check(Reverse_Long(v) == cnc_miscasm_td_reverse_long(v), "Reverse_Long", idx);
		check(Swap_Long(v) == cnc_miscasm_td_swap_long(v), "Swap_Long", idx);
		short s = (short)rnd();
		check(Reverse_Short(s) == cnc_miscasm_td_reverse_short(s), "Reverse_Short", idx);
		idx++;
	}

	// strtrim (nonempty-after-strip inputs only; shipped asm reads past
	// the NUL on empty/all-space strings — see prepare_miscasm_td.py).
	for (char const *input : {"hello", "  hello", "hello  ", "\t hello \t", "a b", "  a b  ", "x", " x "}) {
		char a[64], b[64];
		std::strcpy(a, input);
		std::strcpy(b, input);
		strtrim(a);
		cnc_miscasm_td_strtrim(b);
		check(std::strcmp(a, b) == 0, "strtrim", idx);
		idx++;
	}

	// Conquer_Build_Fading_Table.
	{
		std::vector<unsigned char> pal(768), pat(768);
		for (int i = 0; i < 768; i++) pat[i] = (unsigned char)(i * 37 + 11);
		for (int i = 0; i < 768; i++) pal[i] = (unsigned char)rnd();
		struct Case { unsigned char const *p; int color; int frac; };
		Case cases[] = {{pat.data(), 5, 128}, {pat.data(), 0, 255}, {pat.data(), 255, 64},
				{pat.data(), 3, 0}, {pat.data(), 3, 1000}, {pal.data(), 17, 200}, {pal.data(), 9, -5}};
		for (auto &c : cases) {
			unsigned char da[256], db[256];
			std::memset(da, 0xEE, sizeof da);
			std::memset(db, 0xEE, sizeof db);
			void *ra = Conquer_Build_Fading_Table(c.p, da, c.color, c.frac);
			void *rb = cnc_miscasm_td_conquer_build_fading_table(c.p, db, c.color, c.frac);
			check(ra == da, "FadingTable c++ returns dest", idx);
			check(rb == db, "FadingTable rust returns dest", idx);
			check(std::memcmp(da, db, 256) == 0, "FadingTable contents", idx);
			idx++;
		}
		// Null palette: dest unchanged, returns dest.
		unsigned char d[256];
		std::memset(d, 0xAB, sizeof d);
		check(Conquer_Build_Fading_Table(NULL, d, 0, 128) == d, "FadingTable null c++", idx);
		check(std::memcmp(d, "\xAB\xAB\xAB\xAB", 4) == 0, "FadingTable null untouched", idx);
		idx++;
	}

	// Fat_Put_Pixel. Offset is a 32-bit long in the shipped layout, so
	// both pages live below 4 GiB (MAP_32BIT).
	{
		struct Case { int x, y, color, siz, w, h, xadd, pitch; };
		Case cases[] = {{2, 3, 0x1AB, 2, 8, 8, 0, 0}, {0, 0, 7, 4, 16, 16, 0, 0},
				{5, 5, 9, 3, 16, 16, 2, 4}, {0, 0, 9, 0, 16, 16, 0, 0},
				{0, 16, 9, 2, 16, 16, 0, 0}, {16, 0, 9, 2, 16, 16, 0, 0},
				{15, 15, 0xFF, 1, 16, 16, 0, 0}, {-1, 0, 9, 2, 16, 16, 0, 0},
				{0, -1, 9, 2, 16, 16, 0, 0}};
		for (auto &c : cases) {
			size_t bytes = 8192;
			unsigned char *pa = page32(bytes), *pb = page32(bytes);
			std::memset(pa, 0x5A, bytes);
			std::memset(pb, 0x5A, bytes);
			GraphicViewPortClass ga, gb;
			ga.Offset = (long)(uint32_t)(uintptr_t)pa;
			ga.Width = c.w; ga.Height = c.h; ga.XAdd = c.xadd; ga.Pitch = c.pitch;
			gb.Offset = (long)(uint32_t)(uintptr_t)pb;
			gb.Width = c.w; gb.Height = c.h; gb.XAdd = c.xadd; gb.Pitch = c.pitch;
			Fat_Put_Pixel(c.x, c.y, c.color, c.siz, ga);
			cnc_miscasm_td_fat_put_pixel(c.x, c.y, c.color, c.siz, &gb);
			check(std::memcmp(pa, pb, bytes) == 0, "Fat_Put_Pixel", idx);
			munmap(pa, bytes);
			munmap(pb, bytes);
			idx++;
		}
	}

	// Set_Palette_Range + recorder seam.
	{
		std::vector<unsigned char> pal(768);
		for (int i = 0; i < 768; i++) pal[i] = (unsigned char)(i * 13 + 5);

		std::memset(CurrentPalette, 0, 768);
		CNC_MiscAsm_SetDDPaletteCalls = 0;
		CNC_MiscAsm_LastPalette = NULL;
		Set_Palette_Range(pal.data());
		check(std::memcmp(CurrentPalette, pal.data(), 768) == 0, "Set_Palette_Range c++ palette", idx);
		check(CNC_MiscAsm_SetDDPaletteCalls == 1, "Set_Palette_Range c++ calls", idx);
		check(CNC_MiscAsm_LastPalette == pal.data(), "Set_Palette_Range c++ last", idx);
		idx++;

		cnc_miscasm_td_reset_palette_state();
		cnc_miscasm_td_set_palette_range(pal.data());
		bool same = true;
		for (int i = 0; i < 768; i++) {
			if (cnc_miscasm_td_current_palette_byte(i) != pal[i]) same = false;
		}
		check(same, "Set_Palette_Range rust palette", idx);
		check(cnc_miscasm_td_set_dd_palette_calls() == 1, "Set_Palette_Range rust calls", idx);
		check(cnc_miscasm_td_set_dd_palette_last() == (unsigned long)(uintptr_t)pal.data(), "Set_Palette_Range rust last", idx);
		idx++;

		// Null palette: no copy, no install, either side.
		Set_Palette_Range(NULL);
		cnc_miscasm_td_set_palette_range(NULL);
		check(CNC_MiscAsm_SetDDPaletteCalls == 1, "Set_Palette_Range null c++ calls", idx);
		check(cnc_miscasm_td_set_dd_palette_calls() == 1, "Set_Palette_Range null rust calls", idx);
		idx++;
	}

	std::printf("  %ld case groups\n", idx);
	std::printf("%s: %ld checks, %d failures\n", failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
