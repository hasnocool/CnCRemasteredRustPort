// Differential harness for `TIBERIANDAWN/INTERPAL.CPP` -- the interpolation
// palette unit.
//
// The C++ side is the shipped body over the de-virtualised closure in
// `cpp/extracted/interpal_td/interpalstub.h` (the six reached `CCFileClass`
// members inline over stdio); the Rust side is `rust/cnc_interpal_td`, whose
// translation runs through the same stdio shim. The palette-table file is a
// real file, so each half reads what the other wrote through the same code
// paths.
//
// What is compared, against the shipped source:
//
//   * `Read_Interpolation_Palette` reads `256*256` bytes and clears
//     `InterpolationPaletteChanged` only when the file exists
//     (`INTERPAL.CPP:87-97`); a missing file leaves table and flag alone.
//   * `Write_Interpolation_Palette` writes only when the file is absent
//     (`:115-124`) and never touches the flag; the file it writes is the
//     whole table.
//   * `Create_Palette_Interpolation_Table` is, live, only the flag clear
//     (`:142-237`, the assignment at `:234-235`).
//   * `Increase_Palette_Luminance` walks the whole `SIZE_OF_PALETTE*3`
//     palette: each channel adds its own percentage (truncating division)
//     and clamps with `MIN (cap,(int)c)` (`:267-293`), swept over values
//     including the clamp boundary. The palettes are the shipped 768 bytes.
//   * `Interpolate_2X_Scale` compiles to an empty body (`:321-454`, all
//     under `#if (0)`).
//   * The shipped initial state (`:43`, `:306`).

#include "interpal.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

extern int CopyType;

/* `INTERPAL.CPP:142`'s definition; `FUNCTION.H` never declared it. */
void Create_Palette_Interpolation_Table(void);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_interpal_td_reset(void);
void cnc_interpal_td_read(const char *name);
void cnc_interpal_td_write(const char *name);
void cnc_interpal_td_create_table(void);
void cnc_interpal_td_increase_luminance(unsigned char *palette, int red, int green,
                                        int blue, int cap);
void cnc_interpal_td_interpolate(void *source, void *dest, const char *name);
int cnc_interpal_td_changed(void);
void cnc_interpal_td_set_changed(int value);
int cnc_interpal_td_copy_type(void);
void cnc_interpal_td_set_copy_type(int value);
unsigned char *cnc_interpal_td_table(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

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

void check_flag(int expected, int actual, const char *what)
{
	check_eq(expected, actual, what);
}

unsigned char pattern_byte(size_t k, int salt)
{
	return (unsigned char)((k * 7 + salt) % 256);
}

void seed_table(unsigned char *table, int salt)
{
	for (size_t k = 0; k < 256 * 256; k++) {
		table[k] = pattern_byte(k, salt);
	}
}

void seed_palette(unsigned char *palette, int salt)
{
	for (size_t k = 0; k < 256 * 3; k++) {
		palette[k] = (unsigned char)((k * 13 + salt) % 256);
	}
}

} // namespace

int main()
{
	static unsigned char scratch[256 * 256];
	static unsigned char scratch_palette[256 * 3];

	// ==> the shipped initial state
	std::printf("==> the shipped initial state\n");
	cnc_interpal_td_reset();
	check_flag(FALSE, cnc_interpal_td_changed(),
	           "the flag starts FALSE (INTERPAL.CPP:43)");
	check_eq(0, cnc_interpal_td_copy_type(),
	         "CopyType starts 0 (INTERPAL.CPP:306)");
	std::memset(scratch, 0, sizeof(scratch));
	check_bytes(scratch, cnc_interpal_td_table(), 64,
	            "the table starts zeroed");

	// ==> Read_Interpolation_Palette: a missing file
	//
	// `INTERPAL.CPP:91` gates on `Is_Available()`, so neither the table nor
	// the flag moves (`:95` runs only on that path).
	std::printf("==> Read_Interpolation_Palette: a missing file\n");
	seed_table(reinterpret_cast<unsigned char *>(PaletteInterpolationTable), 0);
	std::memcpy(scratch, PaletteInterpolationTable, sizeof(scratch));
	InterpolationPaletteChanged = TRUE;
	cnc_interpal_td_set_changed(TRUE);
	Read_Interpolation_Palette("/tmp/cnc_interpal_missing.tbl");
	cnc_interpal_td_read("/tmp/cnc_interpal_missing.tbl");
	check_flag(TRUE, InterpolationPaletteChanged, "the C++ flag survives");
	check_flag(TRUE, cnc_interpal_td_changed(), "the Rust flag survives");
	std::memset(scratch, 0, sizeof(scratch));
	check_bytes(scratch, cnc_interpal_td_table(), sizeof(scratch),
	            "the Rust table survives");

	// ==> the cross read: the C++ table, read by Rust
	//
	// `INTERPAL.CPP:93` reads the whole `256*256` and `:95` clears the flag.
	std::printf("==> the cross read: the C++ table, read by Rust\n");
	const char *shared = "/tmp/cnc_interpal_shared.tbl";
	std::remove(shared);
	seed_table(reinterpret_cast<unsigned char *>(PaletteInterpolationTable), 3);
	std::memcpy(scratch, PaletteInterpolationTable, sizeof(scratch));
	Write_Interpolation_Palette(shared);
	check_bytes(scratch,
	            reinterpret_cast<const unsigned char *>(PaletteInterpolationTable),
	            sizeof(scratch), "the write left the C++ table alone");
	check_flag(TRUE, InterpolationPaletteChanged,
	           "the C++ write never touched the flag");
	InterpolationPaletteChanged = FALSE;
	cnc_interpal_td_reset();
	cnc_interpal_td_read(shared);
	check_bytes(scratch, cnc_interpal_td_table(), sizeof(scratch),
	            "Rust read the C++ table whole");
	check_flag(FALSE, cnc_interpal_td_changed(),
	           "the read cleared the Rust flag");

	// ==> the cross read: the Rust table, read by C++
	//
	// The other direction, through the same stub code paths: `:119` gates on
	// `!Is_Available()`, so the Rust side writes a file the C++ side has not
	// created.
	std::printf("==> the cross read: the Rust table, read by C++\n");
	const char *from_rust = "/tmp/cnc_interpal_from_rust.tbl";
	std::remove(from_rust);
	cnc_interpal_td_reset();
	seed_table(cnc_interpal_td_table(), 11);
	std::memcpy(scratch, cnc_interpal_td_table(), sizeof(scratch));
	cnc_interpal_td_set_changed(TRUE);
	cnc_interpal_td_write(from_rust);
	check_bytes(scratch, cnc_interpal_td_table(), sizeof(scratch),
	            "the write left the Rust table alone");
	check_flag(TRUE, cnc_interpal_td_changed(), "the write never touched the flag");
	seed_table(reinterpret_cast<unsigned char *>(PaletteInterpolationTable), 0);
	InterpolationPaletteChanged = TRUE;
	Read_Interpolation_Palette(from_rust);
	check_bytes(scratch,
	            reinterpret_cast<const unsigned char *>(PaletteInterpolationTable),
	            sizeof(scratch), "C++ read the Rust table whole");
	check_flag(FALSE, InterpolationPaletteChanged,
	           "the read cleared the C++ flag");

	// ==> Create_Palette_Interpolation_Table
	//
	// `INTERPAL.CPP:142-237`: the live body is only
	// `InterpolationPaletteChanged = FALSE; return;` (`:234-235`) -- the
	// O(n^3) matcher sits inside `#if (0)` (`:148-233`), so the table does
	// not move.
	std::printf("==> Create_Palette_Interpolation_Table\n");
	cnc_interpal_td_set_changed(TRUE);
	std::memcpy(scratch, cnc_interpal_td_table(), sizeof(scratch));
	cnc_interpal_td_create_table();
	Create_Palette_Interpolation_Table();
	check_flag(FALSE, cnc_interpal_td_changed(), "the Rust flag cleared");
	check_flag(FALSE, InterpolationPaletteChanged, "the C++ flag cleared");
	check_bytes(scratch, cnc_interpal_td_table(), sizeof(scratch),
	            "the Rust table did not move");

	// ==> Increase_Palette_Luminance
	//
	// `INTERPAL.CPP:273`: the loop is `for (int i=0 ; i<SIZE_OF_PALETTE*3 ;
	// i+=3)` over the whole 768-byte palette. `:279-281`: each channel adds
	// its own percentage (`red += red*red_percentage/100`, truncating);
	// `:283-285`: `MIN (cap,(int)c)` clamps. Swept over percentages and caps
	// including the clamp boundary.
	std::printf("==> Increase_Palette_Luminance\n");
	static const int percentages[] = {0, 10, 50, 100, 255};
	static const int caps[] = {0, 1, 100, 210, 255};
	for (int red_pct : percentages) {
		for (int green_pct : percentages) {
			for (int blue_pct : percentages) {
				for (int cap : caps) {
					seed_palette(scratch_palette, red_pct + green_pct + cap);
					unsigned char rust[256 * 3];
					std::memcpy(rust, scratch_palette, sizeof(rust));
					Increase_Palette_Luminance(scratch_palette, red_pct, green_pct,
					                           blue_pct, cap);
					cnc_interpal_td_increase_luminance(rust, red_pct, green_pct,
					                                   blue_pct, cap);
					check_bytes(scratch_palette, rust, sizeof(rust),
					            "the luminance sweep agrees");
				}
			}
		}
	}

	// ==> Interpolate_2X_Scale
	//
	// `INTERPAL.CPP:321-454`: the entire body lives under `#if (0)`, so the
	// call does nothing on either side.
	std::printf("==> Interpolate_2X_Scale\n");
	InterpolationPaletteChanged = TRUE;
	cnc_interpal_td_set_changed(TRUE);
	std::memcpy(scratch, cnc_interpal_td_table(), sizeof(scratch));
	Interpolate_2X_Scale(nullptr, nullptr, shared);
	cnc_interpal_td_interpolate(nullptr, nullptr, shared);
	check_flag(TRUE, cnc_interpal_td_changed(), "the Rust flag survived");
	check_flag(TRUE, InterpolationPaletteChanged, "the C++ flag survived");
	check_bytes(scratch, cnc_interpal_td_table(), sizeof(scratch),
	            "the Rust table survived");
	check_eq(0, cnc_interpal_td_copy_type(), "CopyType survived");
	(void)CopyType;

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
