// Differential test: PaletteClass (+ RGBClass::Set) from REDALERT/PALETTEC.CPP
// vs the cpp2rust translation in `cnc_palette`.
//
// The reference side is the real C++ (palettec.cpp + rgb.cpp), with the
// `::CurrentPalette` byte array the harness defines -- in the game it comes
// from pal.asm. `PaletteClass::Set(time, callback)` is not part of either
// side: it needs the timer and DirectDraw from the function.h core.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>

#include "palettec.h"
#include "rgb.h"

// The palette storage pal.asm provides in the game. The definition lives here;
// palettec.cpp and rgb.cpp only declare it.
extern "C" unsigned char CurrentPalette[768] = {0};

// C ABI of the Rust translation.
extern "C" {
void *cnc_palette_create();
void *cnc_palette_create_from(uint8_t red, uint8_t green, uint8_t blue);
void cnc_palette_destroy(void *handle);
void cnc_palette_get_data(void const *handle, void *out);
void cnc_palette_adjust(void *handle, int32_t ratio);
void cnc_palette_adjust_toward(void *handle, void const *other, int32_t ratio);
void cnc_palette_partial_adjust(void *handle, int32_t ratio, char const *lut);
int32_t cnc_palette_closest_color(void const *handle, uint8_t r, uint8_t g, uint8_t b);
void cnc_palette_write_entry(void *handle, int32_t index, uint8_t r, uint8_t g, uint8_t b);
void cnc_palette_rgb_set(int32_t index, uint8_t red, uint8_t green, uint8_t blue);
void cnc_palette_get_current(int32_t index, void *out);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

// Compare the full 768-byte palette against the Rust handle's.
void compare_palette(PaletteClass const &reference, void const *handle, char const *what, int index) {
	unsigned char rust[768];
	cnc_palette_get_data(handle, rust);
	check(std::memcmp(rust, reference.Get_Data(), sizeof(rust)) == 0, what, index);
}

} // namespace

int main() {
	std::printf("Palette differential test (original C++ vs translated Rust)\n");

	// Construction fills all 256 entries with the given colour.
	int index = 0;
	struct Fill { uint8_t r, g, b; };
	Fill const fills[] = {
		{0, 0, 0}, {10, 20, 30}, {63, 31, 15}, {1, 2, 3},
	};
	for (Fill const &fill : fills) {
		// The gun values are what the Rust ABI takes; the C++ constructor
		// takes 8-bit channels and stores them >>2, so shift back up.
		PaletteClass reference(RGBClass(fill.r << 2, fill.g << 2, fill.b << 2));
		void *handle = cnc_palette_create_from(fill.r, fill.g, fill.b);
		compare_palette(reference, handle, "construct fills all entries", index);
		cnc_palette_destroy(handle);
		index++;
	}
	std::printf("  %d construction cases  ok\n", index);

	// Adjust(ratio) fades toward BlackColor; sweep the ratios, including the
	// truncation-sensitive ones.
	index = 0;
	int const ratios[] = {0, 1, 7, 100, 128, 200, 255};
	for (int ratio : ratios) {
		PaletteClass reference(RGBClass(20 << 2, 40 << 2, 60 << 2));
		void *handle = cnc_palette_create_from(20, 40, 60);
		reference.Adjust(ratio);
		cnc_palette_adjust(handle, ratio);
		compare_palette(reference, handle, "Adjust(ratio) toward black", index);
		cnc_palette_destroy(handle);
		index++;
	}
	std::printf("  %d adjust cases  ok\n", index);

	// Adjust(ratio, palette) fades toward another palette, entry by entry.
	index = 0;
	for (int ratio : ratios) {
		PaletteClass reference(RGBClass(20 << 2, 40 << 2, 60 << 2));
		PaletteClass toward(RGBClass(60 << 2, 40 << 2, 20 << 2));
		void *handle = cnc_palette_create_from(20, 40, 60);
		void *toward_handle = cnc_palette_create_from(60, 40, 20);
		reference.Adjust(ratio, toward);
		cnc_palette_adjust_toward(handle, toward_handle, ratio);
		compare_palette(reference, handle, "Adjust(ratio, palette)", index);
		cnc_palette_destroy(handle);
		cnc_palette_destroy(toward_handle);
		index++;
	}
	std::printf("  %d adjust-toward cases  ok\n", index);

	// Partial_Adjust(ratio, lut) only touches selected entries. The LUT holds
	// char in the original; anything non-zero selects.
	index = 0;
	char luts[4][256];
	std::memset(luts, 0, sizeof(luts));
	luts[0][5] = 1;
	luts[1][7] = 0xFF;
	luts[1][200] = 1;
	luts[2][0] = 1;
	luts[2][255] = 1;
	luts[3][128] = 64;
	for (int i = 0; i < 4; i++) {
		PaletteClass reference(RGBClass(20 << 2, 40 << 2, 60 << 2));
		void *handle = cnc_palette_create_from(20, 40, 60);
		reference.Partial_Adjust(ratios[i + 1], luts[i]);
		cnc_palette_partial_adjust(handle, ratios[i + 1], luts[i]);
		compare_palette(reference, handle, "Partial_Adjust(ratio, lut)", index);
		cnc_palette_destroy(handle);
		index++;
	}
	std::printf("  %d partial-adjust cases  ok\n", index);

	// Closest_Color scans from index 0 and keeps the first strict minimum,
	// so ties resolve to the lowest index. Seed a few entries identically on
	// both sides first.
	{
		PaletteClass reference(RGBClass(0, 0, 0));
		reference[0] = RGBClass(63, 0, 0);
		reference[1] = RGBClass(0, 63, 0);
		reference[200] = RGBClass(10, 10, 10);
		void *handle = cnc_palette_create_from(0, 0, 0);
		cnc_palette_write_entry(handle, 0, 63, 0, 0);
		cnc_palette_write_entry(handle, 1, 0, 63, 0);
		cnc_palette_write_entry(handle, 200, 10, 10, 10);

		struct Query { uint8_t r, g, b; };
		Query const queries[] = {
			{1, 1, 1},    // black entries win from index 2 on
			{60, 5, 5},   // entry 0: 59 beats entry 200's 3650
			{5, 60, 5},   // entry 1
			{5, 5, 60},   // black: 3 beats everything seeded
			{10, 10, 10}, // exact hit at 200; blacks tie at 300 but lose
			{63, 63, 63},
			{0, 63, 63},
			{17, 34, 51},
		};
		index = 0;
		for (Query const &q : queries) {
			check(cnc_palette_closest_color(handle, q.r, q.g, q.b)
					== reference.Closest_Color(RGBClass(q.r, q.g, q.b)),
				"Closest_Color", index);
			index++;
		}
		cnc_palette_destroy(handle);
		std::printf("  %d closest-color cases  ok\n", index);
	}

	// RGBClass::Set writes into the current palette (the pal.asm array), with
	// the index wrapped modulo 256, including the negative-index wrap (the
	// original converts to unsigned before the modulo). Both sides write their
	// own storage; the reads must agree.
	index = 0;
	std::memset(CurrentPalette, 0, sizeof(CurrentPalette));
	struct SetCase { int32_t color; uint8_t r, g, b; };
	SetCase const sets[] = {
		{0, 63, 0, 0}, {7, 10, 20, 30}, {255, 1, 2, 3},
		{256, 9, 9, 9},   // 256 % 256 == 0
		{257, 4, 5, 6},   // 257 % 256 == 1
		{-1, 63, 62, 61}, // unsigned wrap lands on 255
		{512, 8, 8, 8},   // 512 % 256 == 0
		{1000, 12, 34, 56},
	};
	for (SetCase const &s : sets) {
		RGBClass(s.r << 2, s.g << 2, s.b << 2).Set(s.color);
		cnc_palette_rgb_set(s.color, s.r, s.g, s.b);
		// `RGBClass` is three packed bytes, so the entries compare as memory.
		RGBClass const &cpp_entry = PaletteClass::CurrentPalette[s.color];
		unsigned char rust[3];
		cnc_palette_get_current(s.color, rust);
		check(std::memcmp(&cpp_entry, rust, 3) == 0,
			"RGBClass::Set writes the current palette", index);
		index++;
	}
	std::printf("  %d set cases  ok\n", index);

	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
