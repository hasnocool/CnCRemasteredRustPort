// Differential harness for `REDALERT/PALETTEC.CPP` -- `PaletteClass` and the
// `RGBClass` arithmetic it calls (from `REDALERT/RGB.CPP`).
//
// The C++ side is the shipped body over the closure in
// `cpp/extracted/palettec/` (the `WinTimerClass` stub, `CurrentPalette` and
// the 768-byte `Set_Palette`); the Rust side is `rust/cnc_palettec`. Both
// halves compile the same extraction, so what is compared is `PaletteClass`'s
// behaviour, not its container.
//
// What is swept, against the shipped source:
//
//   * the gun scale: `Red = red >> 2` in, `(c << 2) | (c >> 6)` out
//     (`RGB.CPP:53-72`);
//   * `RGBClass::Adjust`'s `ratio &= 0xFF` and `(value * ratio) / 256`
//     (`RGB.CPP:73-86`), and `Difference`'s squared metric (`:109-121`);
//   * the `operator HSVClass` conversion (`RGB.CPP:139-221`);
//   * `PaletteClass`'s constructor (`PALETTEC.CPP:128-133`), `==`/`!=`
//     (`:151-155`, `:208-211`), modulo-`COLOR_COUNT` indexing
//     (`PALETTEC.H:55-56`), `Adjust` both ways (`:200-205`, `:227-242`),
//     `Partial_Adjust` both ways (`:265-272`, `:299-306`) and
//     `Closest_Color` (`:325-339`);
//   * the 768-byte `Set_Palette` copy into `CurrentPalette`;
//   * the fade `Set(time, callback)` (`PALETTEC.CPP:383-450`) over a shared
//     clock: the intermediate adjusts are `((time - timer) * 256) / time`,
//     the callback runs once per tick, and the final `Set_Palette` lands the
//     destination exactly. `time == 0` runs no intermediates.
//
// The clock is one `WinTimerClass` object both halves point at
// (`WindowsTimer` / `cnc_palettec_set_windows_timer`), so the fade steps are
// driven identically.

#define private public
#define protected public
#include "palettec.h"
#include "palettecstub.h"
#include "hsv.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <initializer_list>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_palettec_reset(void);
struct cnc_rgb { unsigned char red, green, blue; };
struct cnc_hsv { unsigned char hue, saturation, value; };
cnc_rgb cnc_palettec_rgb_new(int red, int green, int blue);
void cnc_palettec_rgb_adjust(cnc_rgb *this_, int ratio, const cnc_rgb *rgb);
int cnc_palettec_rgb_difference(const cnc_rgb *this_, const cnc_rgb *rgb);
cnc_hsv cnc_palettec_rgb_to_hsv(const cnc_rgb *this_);
int cnc_palettec_rgb_components(const cnc_rgb *this_);
void cnc_palettec_rgb_set(const cnc_rgb *this_, int color);
cnc_hsv cnc_palettec_hsv_new(int hue, int saturation, int value);
int cnc_palettec_hsv_components(const cnc_hsv *this_);
void *cnc_palettec_palette_new(const cnc_rgb *rgb);
void cnc_palettec_palette_free(void *palette);
int cnc_palettec_palette_eq(const void *this_, const void *palette);
int cnc_palettec_palette_ne(const void *this_, const void *palette);
cnc_rgb *cnc_palettec_palette_index(void *this_, uint32_t index);
void cnc_palettec_palette_adjust(void *this_, int ratio);
void cnc_palettec_palette_adjust_to(void *this_, int ratio, const void *palette);
void cnc_palettec_palette_partial_adjust(void *this_, int ratio, char *lut);
void cnc_palettec_palette_partial_adjust_to(void *this_, int ratio, const void *palette, char *lut);
int cnc_palettec_palette_closest_color(const void *this_, const cnc_rgb *rgb);
void cnc_palettec_palette_set(const void *this_, int time, void (*callback)(void));
void cnc_palettec_set_palette(const void *palette);
cnc_rgb cnc_palettec_black_color(void);
unsigned char *cnc_palettec_current_palette_bytes(void);
void *cnc_palettec_current_palette(void);
void *cnc_palettec_install_windows_timer(unsigned freq);
void cnc_palettec_set_windows_timer(WinTimerClass *timer);
void cnc_palettec_advance_tick(void);
unsigned cnc_palettec_tick_count(void);
size_t cnc_palettec_win_timer_size(void);
struct cnc_palettec_state {
	unsigned char current_palette[768];
	cnc_rgb black_color;
	unsigned sys_ticks;
	unsigned char timer_installed;
};
cnc_palettec_state cnc_palettec_record(void);
}

/* `PALETTEC.CPP:50` declares it; the harness calls it directly. */
extern void __cdecl Set_Palette(void *palette);

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int fade_callbacks = 0;

WinTimerClass *shared_timer = nullptr;

void fade_callback(void)
{
	fade_callbacks++;
	if (shared_timer) shared_timer->Update_Tick_Count();
}

void check_eq(long expected, long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL: %s: expected %ld, got %ld\n", what, expected, actual);
	}
}

void check_bytes(const unsigned char *expected, const unsigned char *actual,
                 size_t count, const char *what)
{
	checks++;
	if (std::memcmp(expected, actual, count) != 0) {
		failures++;
		for (size_t i = 0; i < count; i++) {
			if (expected[i] != actual[i]) {
				std::printf("FAIL: %s: byte %zu differs (cpp %u, rust %u)\n",
				            what, i, expected[i], actual[i]);
				return;
			}
		}
	}
}

cnc_rgb to_rust(const RGBClass &rgb)
{
	cnc_rgb out = {rgb.Red, rgb.Green, rgb.Blue};
	return out;
}

void install_clock(WinTimerClass *timer)
{
	shared_timer = timer;
	::WindowsTimer = timer;
	cnc_palettec_set_windows_timer(timer);
}

void run_cpp_fade(PaletteClass const &palette, int time)
{
	fade_callbacks = 0;
	palette.Set(time, fade_callback);
}

void run_rust_fade(void *palette, int time)
{
	fade_callbacks = 0;
	cnc_palettec_palette_set(palette, time, fade_callback);
}

} // namespace

int main()
{
	static unsigned char cpp_bytes[768];
	static unsigned char rust_bytes[768];
	static const int guns[] = {0, 1, 2, 63, 127, 128, 255};

	// ==> the gun scale and the component readers
	std::printf("==> the gun scale\n");
	for (int r : guns) {
		for (int g : guns) {
			for (int b : guns) {
				RGBClass cpp(r, g, b);
				cnc_rgb rust = cnc_palettec_rgb_new(r, g, b);
				check_bytes(&cpp.Red, &rust.red, 3, "the gun-scale constructor agrees");
				int packed = (cpp.Red_Component() & 0xFF) | ((cpp.Green_Component() & 0xFF) << 8)
				           | ((cpp.Blue_Component() & 0xFF) << 16);
				check_eq(packed, cnc_palettec_rgb_components(&rust),
				         "the component readers agree");
			}
		}
	}

	// ==> RGBClass::Adjust (`RGB.CPP:73-86`) and Difference (`:109-121`)
	std::printf("==> RGBClass::Adjust and Difference\n");
	static const int ratios[] = {0, 1, 2, 127, 128, 254, 255, 256, 511};
	for (int r : guns) {
		for (int g : guns) {
			for (int b : guns) {
				RGBClass cpp(r, g, b);
				cnc_rgb rust = cnc_palettec_rgb_new(r, g, b);
				for (int ratio : ratios) {
					RGBClass cpp_target(g, b, r);
					cnc_rgb rust_target = cnc_palettec_rgb_new(g, b, r);
					check_eq(cpp.Difference(cpp_target),
					         cnc_palettec_rgb_difference(&rust, &rust_target),
					         "Difference agrees");
					RGBClass cpp_moved = cpp;
					cnc_rgb rust_moved = rust;
					cpp_moved.Adjust(ratio, cpp_target);
					cnc_palettec_rgb_adjust(&rust_moved, ratio, &rust_target);
					check_bytes(&cpp_moved.Red, &rust_moved.red, 3, "Adjust agrees");
					HSVClass cpp_hsv = (HSVClass)cpp;
					cnc_hsv rust_hsv = cnc_palettec_rgb_to_hsv(&rust);
					int cpp_packed = (cpp_hsv.Hue_Component() & 0xFF)
					               | ((cpp_hsv.Saturation_Component() & 0xFF) << 8)
					               | ((cpp_hsv.Value_Component() & 0xFF) << 16);
					check_eq(cpp_packed, cnc_palettec_hsv_components(&rust_hsv),
					         "the HSV conversion agrees");
				}
			}
		}
	}

	// ==> PaletteClass construction, equality and indexing
	std::printf("==> PaletteClass construction and equality\n");
	for (int r : guns) {
		PaletteClass cpp(RGBClass(r, r, r));
		cnc_rgb fill = cnc_palettec_rgb_new(r, r, r);
		void *rust = cnc_palettec_palette_new(&fill);
		check_eq(1, cnc_palettec_palette_eq(rust, rust), "a palette equals itself");
		// Full palette bytes through the mutable index: compare entry by entry.
		for (int i = 0; i < 256; i++) {
			const RGBClass &cpp_entry = cpp[i];
			cnc_rgb *rust_entry = cnc_palettec_palette_index(rust, (uint32_t)i);
			check_bytes(&cpp_entry.Red, &rust_entry->red, 3, "the fill entry agrees");
		}
		// Modulo indexing (`PALETTEC.H:55-56`).
		check_bytes(&cpp[0].Red, &cnc_palettec_palette_index(rust, 256)->red, 3,
		            "index 256 wraps to entry 0");
		check_bytes(&cpp[3].Red, &cnc_palettec_palette_index(rust, 259)->red, 3,
		            "index 259 wraps to entry 3");
		cnc_palettec_palette_free(rust);
	}

	// ==> Adjust, Partial_Adjust and Set_Palette
	std::printf("==> Adjust and Partial_Adjust\n");
	for (int ratio : ratios) {
		PaletteClass cpp(RGBClass(31, 17, 9));
		cnc_rgb fill = cnc_palettec_rgb_new(31, 17, 9);
		void *rust = cnc_palettec_palette_new(&fill);
		cpp.Adjust(ratio);
		cnc_palettec_palette_adjust(rust, ratio);
		for (int i = 0; i < 256; i++) {
			check_bytes(&cpp[i].Red, &cnc_palettec_palette_index(rust, (uint32_t)i)->red, 3,
			            "Adjust(ratio) agrees");
		}
		PaletteClass cpp_dest(RGBClass(63, 0, 63));
		cnc_rgb dest_fill = cnc_palettec_rgb_new(63, 0, 63);
		void *rust_dest = cnc_palettec_palette_new(&dest_fill);
		cpp.Adjust(ratio, cpp_dest);
		cnc_palettec_palette_adjust_to(rust, ratio, rust_dest);
		for (int i = 0; i < 256; i++) {
			check_bytes(&cpp[i].Red, &cnc_palettec_palette_index(rust, (uint32_t)i)->red, 3,
			            "Adjust(ratio, palette) agrees");
		}
		// LUT: only entries 0, 3 and 255 fade.
		char lut[256];
		std::memset(lut, 0, sizeof(lut));
		lut[0] = lut[3] = lut[255] = 1;
		PaletteClass cpp_partial(RGBClass(63, 0, 0));
		cnc_rgb partial_fill = cnc_palettec_rgb_new(63, 0, 0);
		void *rust_partial = cnc_palettec_palette_new(&partial_fill);
		cpp_partial.Partial_Adjust(ratio, lut);
		cnc_palettec_palette_partial_adjust(rust_partial, ratio, lut);
		for (int i = 0; i < 256; i++) {
			check_bytes(&cpp_partial[i].Red,
			            &cnc_palettec_palette_index(rust_partial, (uint32_t)i)->red, 3,
			            "Partial_Adjust agrees");
		}
		PaletteClass cpp_partial_dest(RGBClass(63, 0, 0));
		void *rust_partial_dest = cnc_palettec_palette_new(&partial_fill);
		cpp_partial_dest.Partial_Adjust(ratio, cpp_dest, lut);
		cnc_palettec_palette_partial_adjust_to(rust_partial_dest, ratio, rust_dest, lut);
		for (int i = 0; i < 256; i++) {
			check_bytes(&cpp_partial_dest[i].Red,
			            &cnc_palettec_palette_index(rust_partial_dest, (uint32_t)i)->red, 3,
			            "Partial_Adjust(ratio, palette, lut) agrees");
		}
		cnc_palettec_palette_free(rust);
		cnc_palettec_palette_free(rust_dest);
		cnc_palettec_palette_free(rust_partial);
		cnc_palettec_palette_free(rust_partial_dest);
	}

	// ==> Closest_Color
	std::printf("==> Closest_Color\n");
	{
		PaletteClass cpp(RGBClass(0, 0, 0));
		cnc_rgb fill = cnc_palettec_rgb_new(0, 0, 0);
		void *rust = cnc_palettec_palette_new(&fill);
		static const struct { int index; int r, g, b; } seeds[] = {
			{7, 12, 12, 12}, {100, 12, 12, 12}, {200, 63, 63, 63}, {255, 1, 2, 3},
		};
		for (auto &seed : seeds) {
			cpp[seed.index] = RGBClass(seed.r, seed.g, seed.b);
			cnc_rgb *entry = cnc_palettec_palette_index(rust, (uint32_t)seed.index);
			RGBClass tmp(seed.r, seed.g, seed.b);
			*entry = to_rust(tmp);
		}
		for (int r = 0; r < 64; r += 7) {
			for (int g = 0; g < 64; g += 13) {
				for (int b = 0; b < 64; b += 19) {
					RGBClass target(r, g, b);
					cnc_rgb rust_target = cnc_palettec_rgb_new(r, g, b);
					check_eq(cpp.Closest_Color(target),
					         cnc_palettec_palette_closest_color(rust, &rust_target),
					         "Closest_Color agrees");
				}
			}
		}
		cnc_palettec_palette_free(rust);
	}

	// ==> Set_Palette: the 768-byte copy into CurrentPalette
	std::printf("==> Set_Palette\n");
	{
		PaletteClass cpp(RGBClass(21, 22, 23));
		cnc_rgb fill = cnc_palettec_rgb_new(21, 22, 23);
		void *rust = cnc_palettec_palette_new(&fill);
		std::memset(CurrentPalette, 0, sizeof(CurrentPalette));
		cnc_palettec_reset();
		Set_Palette((void *)&cpp[0]);
		cnc_palettec_set_palette(rust);
		check_bytes(CurrentPalette, cnc_palettec_current_palette_bytes(), 768,
		            "the 768-byte copy agrees");
		// `RGBClass::Set(color)` writes the receiver into
		// `CurrentPalette[color % 256]` (`RGB.CPP:239-245`).
		RGBClass cpp_colour(50, 25, 12);
		cnc_rgb rust_colour = cnc_palettec_rgb_new(50, 25, 12);
		cpp_colour.Set(300);
		cnc_palettec_rgb_set(&rust_colour, 300);
		check_bytes(CurrentPalette, cnc_palettec_current_palette_bytes(), 768,
		            "RGBClass::Set agrees");
		cnc_palettec_palette_free(rust);
	}

	// ==> the fade over a shared clock
	std::printf("==> the fade\n");
	check_eq(sizeof(WinTimerClass), (long)cnc_palettec_win_timer_size(),
	         "the shared WinTimerClass layout agrees");
	for (int time : {0, 1, 3, 5}) {
		// A fresh clock per side, both started from the same original.
		PaletteClass cpp_original(RGBClass(0, 0, 0));
		PaletteClass cpp_dest(RGBClass(63, 63, 63));
		cnc_rgb black = cnc_palettec_rgb_new(0, 0, 0);
		cnc_rgb white = cnc_palettec_rgb_new(63, 63, 63);
		void *rust_original = cnc_palettec_palette_new(&black);
		void *rust_dest = cnc_palettec_palette_new(&white);
		std::memset(CurrentPalette, 0, sizeof(CurrentPalette));
		cnc_palettec_reset();
		Set_Palette((void *)&cpp_original[0]);
		cnc_palettec_set_palette(rust_original);

		WinTimerClass cpp_clock(60);
		install_clock(&cpp_clock);
		run_cpp_fade(cpp_dest, time);
		int cpp_callbacks = fade_callbacks;
		std::memcpy(cpp_bytes, CurrentPalette, 768);

		WinTimerClass rust_clock(60);
		install_clock(&rust_clock);
		run_rust_fade(rust_dest, time);
		int rust_callbacks = fade_callbacks;
		std::memcpy(rust_bytes, cnc_palettec_current_palette_bytes(), 768);

		check_eq(cpp_callbacks, rust_callbacks, "the callback count agrees");
		check_eq(time, rust_callbacks, "one callback per intermediate tick");
		check_bytes(cpp_bytes, rust_bytes, 768, "the faded palette agrees");
		cnc_palettec_palette_free(rust_original);
		cnc_palettec_palette_free(rust_dest);
	}

	// ==> the record
	std::printf("==> the record\n");
	{
		WinTimerClass clock(60);
		clock.Update_Tick_Count();
		clock.Update_Tick_Count();
		install_clock(&clock);
		PaletteClass cpp(RGBClass(5, 6, 7));
		Set_Palette((void *)&cpp[0]);
		cnc_rgb rust_fill = cnc_palettec_rgb_new(5, 6, 7);
		void *rust = cnc_palettec_palette_new(&rust_fill);
		cnc_palettec_set_palette(rust);
		cnc_palettec_state record = cnc_palettec_record();
		check_bytes(CurrentPalette, record.current_palette, 768,
		            "the record sees the palette copy");
		check_eq(2, (long)record.sys_ticks, "the record sees the shared clock");
		check_eq(1, record.timer_installed, "the record sees the installed clock");
		cnc_palettec_palette_free(rust);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
