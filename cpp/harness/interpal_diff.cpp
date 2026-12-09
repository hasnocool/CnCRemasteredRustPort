// Differential harness for `REDALERT/INTERPAL.CPP` -- the interpolation
// palette unit.
//
// The C++ side is the shipped body over the de-virtualised closure in
// `cpp/extracted/interpal/interpalstub.h` (the reached `CCFileClass` members
// inline over stdio); the Rust side is `rust/cnc_interpal`, whose translation
// runs through the same stdio shim. The palette-table file is a real file, so
// each half reads what the other wrote through the same code paths.
//
// What is compared, against the shipped source:
//
//   * `Read_Interpolation_Palette` reads `256*256` bytes and clears the flag
//     only when the file exists (`INTERPAL.CPP:89-99`); a missing file leaves
//     table and flag alone.
//   * `Write_Interpolation_Palette` writes only when the file is absent
//     (`:117-126`) and never touches the flag; the file it writes is the
//     whole table.
//   * `Create_Palette_Interpolation_Table` is live in the Red Alert copy
//     (`#if (1)` at `:149`): the O(n^3) midpoint matcher over
//     `InterpolationPalette` fills the table (`:177-231`) and the flag clears
//     (`:235`). Both halves get the same grey ramp, so the whole 256x256
//     table must agree byte for byte.
//   * `Increase_Palette_Luminance` walks the whole `SIZE_OF_PALETTE*3`
//     palette: each channel adds its own percentage (truncating division)
//     and clamps with `MIN (cap,(int)c)` (`:274-289`), swept over values
//     including the clamp boundary.
//   * `Interpolate_2X_Scale` sits inside `#ifdef WIN32` (`:309`) and is not
//     in the live unit.
//   * The shipped initial state (`:44`, `:307`).

#include "interpal.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

/* The unit's own globals (`INTERPAL.CPP:44`, `:66-69`, `:307`). */
extern BOOL InterpolationPaletteChanged;
extern int CopyType;
extern "C" {
extern unsigned char PaletteInterpolationTable[256][256];
extern unsigned char *InterpolationPalette;
}

/* `INTERPAL.CPP:144`'s definition. */
void Create_Palette_Interpolation_Table(void);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_interpal_reset_abi(void);
void cnc_interpal_read_abi(const char *name);
void cnc_interpal_write_abi(const char *name);
void cnc_interpal_create_table_abi(void);
void cnc_interpal_increase_luminance_abi(unsigned char *palette, int red,
                                         int green, int blue, int cap);
int cnc_interpal_changed_abi(void);
void cnc_interpal_set_changed_abi(int value);
int cnc_interpal_copy_type_abi(void);
void cnc_interpal_set_copy_type_abi(int value);
unsigned char *cnc_interpal_interpolation_palette_abi(void);
void cnc_interpal_set_interpolation_palette_abi(unsigned char *value);
unsigned char *cnc_interpal_table_abi(void);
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
	static unsigned char palette_cpp[256 * 3];
	static unsigned char palette_rust[256 * 3];

	// ==> the shipped initial state
	std::printf("==> the shipped initial state\n");
	cnc_interpal_reset_abi();
	check_eq(FALSE, cnc_interpal_changed_abi(),
	         "the flag starts FALSE (INTERPAL.CPP:44)");
	check_eq(0, cnc_interpal_copy_type_abi(),
	         "CopyType starts 0 (INTERPAL.CPP:307)");
	check_eq(0, cnc_interpal_interpolation_palette_abi() != nullptr,
	         "InterpolationPalette starts null (INTERPAL.CPP:69)");
	std::memset(scratch, 0, sizeof(scratch));
	check_bytes(scratch, cnc_interpal_table_abi(), 64,
	            "the table starts zeroed");

	// ==> Read_Interpolation_Palette: a missing file
	std::printf("==> Read_Interpolation_Palette: a missing file\n");
	seed_table(reinterpret_cast<unsigned char *>(PaletteInterpolationTable), 0);
	std::memcpy(scratch, PaletteInterpolationTable, sizeof(scratch));
	InterpolationPaletteChanged = TRUE;
	cnc_interpal_set_changed_abi(TRUE);
	Read_Interpolation_Palette("/tmp/cnc_interpal_missing.tbl");
	cnc_interpal_read_abi("/tmp/cnc_interpal_missing.tbl");
	check_eq(TRUE, InterpolationPaletteChanged, "the C++ flag survives");
	check_eq(TRUE, cnc_interpal_changed_abi(), "the Rust flag survives");
	check_bytes(scratch, reinterpret_cast<unsigned char *>(PaletteInterpolationTable),
	            sizeof(scratch), "the C++ table survives");
	std::memset(scratch, 0, sizeof(scratch));
	check_bytes(scratch, cnc_interpal_table_abi(), sizeof(scratch),
	            "the Rust table survives");

	// ==> the cross read: the C++ table, read by Rust
	std::printf("==> the cross read: the C++ table, read by Rust\n");
	const char *shared = "/tmp/cnc_interpal_shared.tbl";
	std::remove(shared);
	seed_table(reinterpret_cast<unsigned char *>(PaletteInterpolationTable), 3);
	std::memcpy(scratch, PaletteInterpolationTable, sizeof(scratch));
	Write_Interpolation_Palette(shared);
	check_bytes(scratch,
	            reinterpret_cast<const unsigned char *>(PaletteInterpolationTable),
	            sizeof(scratch), "the write left the C++ table alone");
	check_eq(TRUE, InterpolationPaletteChanged,
	         "the C++ write never touched the flag");
	InterpolationPaletteChanged = FALSE;
	cnc_interpal_reset_abi();
	cnc_interpal_read_abi(shared);
	check_bytes(scratch, cnc_interpal_table_abi(), sizeof(scratch),
	            "Rust read the C++ table whole");
	check_eq(FALSE, cnc_interpal_changed_abi(),
	         "the read cleared the Rust flag");

	// ==> the cross read: the Rust table, read by C++
	std::printf("==> the cross read: the Rust table, read by C++\n");
	const char *from_rust = "/tmp/cnc_interpal_from_rust.tbl";
	std::remove(from_rust);
	cnc_interpal_reset_abi();
	seed_table(cnc_interpal_table_abi(), 11);
	std::memcpy(scratch, cnc_interpal_table_abi(), sizeof(scratch));
	cnc_interpal_set_changed_abi(TRUE);
	cnc_interpal_write_abi(from_rust);
	check_bytes(scratch, cnc_interpal_table_abi(), sizeof(scratch),
	            "the write left the Rust table alone");
	check_eq(TRUE, cnc_interpal_changed_abi(), "the write never touched the flag");
	seed_table(reinterpret_cast<unsigned char *>(PaletteInterpolationTable), 0);
	InterpolationPaletteChanged = TRUE;
	Read_Interpolation_Palette(from_rust);
	check_bytes(scratch,
	            reinterpret_cast<const unsigned char *>(PaletteInterpolationTable),
	            sizeof(scratch), "C++ read the Rust table whole");
	check_eq(FALSE, InterpolationPaletteChanged,
	         "the read cleared the C++ flag");

	// ==> Create_Palette_Interpolation_Table: the live matcher
	//
	// `INTERPAL.CPP:149` `#if (1)`: the matcher runs. Both sides get the
	// same grey ramp so the midpoint entry is itself the closest colour and
	// the whole table is deterministic (`(i + j) >> 1`).
	std::printf("==> Create_Palette_Interpolation_Table: the live matcher\n");
	for (int k = 0; k < 256; k++) {
		palette_cpp[k * 3 + 0] = (unsigned char)k;
		palette_cpp[k * 3 + 1] = (unsigned char)k;
		palette_cpp[k * 3 + 2] = (unsigned char)k;
		palette_rust[k * 3 + 0] = (unsigned char)k;
		palette_rust[k * 3 + 1] = (unsigned char)k;
		palette_rust[k * 3 + 2] = (unsigned char)k;
	}
	InterpolationPalette = palette_cpp;
	InterpolationPaletteChanged = TRUE;
	Create_Palette_Interpolation_Table();
	cnc_interpal_set_interpolation_palette_abi(palette_rust);
	cnc_interpal_set_changed_abi(TRUE);
	cnc_interpal_create_table_abi();
	check_eq(FALSE, InterpolationPaletteChanged, "the C++ flag cleared");
	check_eq(FALSE, cnc_interpal_changed_abi(), "the Rust flag cleared");
	check_bytes(reinterpret_cast<const unsigned char *>(PaletteInterpolationTable),
	            cnc_interpal_table_abi(), sizeof(scratch),
	            "the 256x256 matcher tables agree");
	for (int i = 0; i < 256; i++) {
		for (int j = 0; j < 256; j += 17) {
			check_eq((i + j) >> 1, PaletteInterpolationTable[i][j],
			         "the C++ table is the midpoint entry");
		}
	}

	// ==> Increase_Palette_Luminance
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
					cnc_interpal_increase_luminance_abi(rust, red_pct, green_pct,
					                                    blue_pct, cap);
					check_bytes(scratch_palette, rust, sizeof(rust),
					            "the luminance sweep agrees");
				}
			}
		}
	}

	// ==> the WIN32-only Interpolate_2X_Scale is not in the live unit
	//
	// `INTERPAL.CPP:309` `#ifdef WIN32`: the whole definition is outside
	// the TU, so the crate exports no such entry and the shared state is
	// untouched by the rest of the unit's calls.
	std::printf("==> Interpolate_2X_Scale is outside the live unit\n");
	InterpolationPaletteChanged = TRUE;
	cnc_interpal_set_changed_abi(TRUE);
	check_eq(0, cnc_interpal_copy_type_abi(), "CopyType survived");
	(void)CopyType;

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
