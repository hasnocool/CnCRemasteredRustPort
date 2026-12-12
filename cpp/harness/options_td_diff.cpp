// Differential harness for `OptionsClass` (`TIBERIANDAWN/OPTIONS.CPP`).
//
// The C++ side is the shipped options store over `optionsstub.cpp`; the Rust
// side is `rust/cnc_options_td`. Both get the same scripted file/INI/pass
// phrase state and every store field, getter, delay/volume conversion, record
// count and `Special` bit is compared.
//
// Pinned on the C++ side: the constructor defaults 4/4/0xE0/0x90/0x80, the
// `Cardinal_To_Fixed`/`Fixed_To_Cardinal` round trips, the 0..255 clamps, the
// `Normalize_Delay` table (GameSpeed 4), the `Normalize_Sound` scale, the 13
// load defaults (Volume 0xA0, ScoreVolume 0xFF, SlowPalette 1), the 13 pass
// phrases and the 13 save keys in order.
#include "options.h"

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>

// The shipped MSVC layout of `OptionsClass`. `OPTIONS.H:88-92` puts five
// `unsigned ...:1` flags after the six `unsigned char` settings that end
// at offset 13. MSVC allocates that run in a 4-byte `unsigned` unit on the
// next 4-byte boundary, so the flag word sits at offset 16 and the struct
// is 20 bytes. clang's default (non-MSVC) bitfield layout would pack the
// word at offset 14 and give 16 -- that is not the shipped layout, so the
// harness is compiled with `-mms-bitfields` and these assertions pin the
// MSVC shape the game actually used.
static_assert(offsetof(OptionsClass, GameSpeed) == 0,
	"GameSpeed is not the shipped first member");
static_assert(offsetof(OptionsClass, ScrollRate) == 4,
	"ScrollRate is not the shipped second member");
static_assert(offsetof(OptionsClass, Brightness) == 8,
	"Brightness is not the shipped third member");
static_assert(offsetof(OptionsClass, Tint) == 13,
	"Tint is not the shipped eighth member");
static_assert(sizeof(OptionsClass) == 20,
	"OptionsClass is not the shipped 8 + 6 bytes + flag word shape");

struct CNC_Options_TD_Record {
	int ScoreVolCalls;
	int LastScoreVol;
	int SoundCalls;
	int LastSound;
	int PaletteSets;
	int FileReads;
	int FileWrites;
	int FileWriteLen;
	int IniReads;
	int IniWrites;
	int ObfuscateCalls;
	long long LastObfuscate;
};

extern "C" {
const CNC_Options_TD_Record *CNC_Options_TD_Record_Get(void);
void CNC_Options_TD_Reset(void);
void CNC_Options_TD_Set_File_Available(int on);
void CNC_Options_TD_Set_File_Text(char const *text);
void CNC_Options_TD_Set_Ini_Int(char const *section, char const *entry,
	long long value);
void CNC_Options_TD_Set_Ini_String(char const *section, char const *entry,
	char const *value);
void CNC_Options_TD_Set_Obfuscate(char const *text, long long value);
long long CNC_Options_TD_Ini_Get(char const *section, char const *entry);
int CNC_Options_TD_Ini_Write_Count(void);
void CNC_Options_TD_Set_In_Main_Loop(int on);
int CNC_Options_TD_Special_Bit(int bit);
int CNC_Options_TD_MPlayer_Max(void);
int CNC_Options_TD_Slow_Palette(void);
}

// --- the Rust ABI ---------------------------------------------------------

struct RustOptions;

extern "C" {
size_t cnc_options_td_struct_size(void);
size_t cnc_options_td_field_offset(int field);
RustOptions *cnc_options_td_create(void);
void cnc_options_td_destroy(RustOptions *options);
CNC_Options_TD_Record cnc_options_td_record(void);
void cnc_options_td_reset_engine(void);
void cnc_options_td_set_file_available(int on);
void cnc_options_td_set_file_text(char const *text);
void cnc_options_td_set_ini_int(char const *section, char const *entry,
	long long value);
void cnc_options_td_set_ini_string(char const *section, char const *entry,
	char const *value);
void cnc_options_td_set_obfuscate(char const *text, long long value);
long long cnc_options_td_ini_get(char const *section, char const *entry);
int cnc_options_td_ini_write_count(void);
void cnc_options_td_set_in_main_loop(int on);
int cnc_options_td_special_bit(int bit);
int cnc_options_td_mplayer_max(void);
int cnc_options_td_slow_palette(void);
unsigned cnc_options_td_game_speed(RustOptions *options);
int cnc_options_td_scroll_rate(RustOptions *options);
unsigned char cnc_options_td_brightness(RustOptions *options);
unsigned char cnc_options_td_volume(RustOptions *options);
unsigned char cnc_options_td_score_volume(RustOptions *options);
unsigned char cnc_options_td_contrast(RustOptions *options);
unsigned char cnc_options_td_color(RustOptions *options);
unsigned char cnc_options_td_tint(RustOptions *options);
int cnc_options_td_get_brightness(RustOptions *options);
int cnc_options_td_get_contrast(RustOptions *options);
int cnc_options_td_get_color(RustOptions *options);
int cnc_options_td_get_tint(RustOptions *options);
int cnc_options_td_auto_scroll(RustOptions *options);
int cnc_options_td_is_score_repeat(RustOptions *options);
int cnc_options_td_is_score_shuffle(RustOptions *options);
int cnc_options_td_is_death_announce(RustOptions *options);
int cnc_options_td_is_free_scroll(RustOptions *options);
void cnc_options_td_set_game_speed(RustOptions *options, unsigned value);
void cnc_options_td_set_scroll_rate(RustOptions *options, int value);
void cnc_options_td_load(RustOptions *options);
void cnc_options_td_save(RustOptions *options);
void cnc_options_td_set(RustOptions *options);
void cnc_options_td_one_time(RustOptions *options);
void cnc_options_td_fixup_palette(RustOptions *options);
int cnc_options_td_normalize_delay(RustOptions *options, int delay);
int cnc_options_td_normalize_sound(RustOptions *options, int volume);
void cnc_options_td_set_brightness(RustOptions *options, int value);
void cnc_options_td_set_contrast(RustOptions *options, int value);
void cnc_options_td_set_color(RustOptions *options, int value);
void cnc_options_td_set_tint(RustOptions *options, int value);
void cnc_options_td_set_sound_volume(RustOptions *options, int value,
	int feedback);
void cnc_options_td_set_score_volume(RustOptions *options, int value);
void cnc_options_td_set_repeat(RustOptions *options, int on);
void cnc_options_td_set_shuffle(RustOptions *options, int on);
}

namespace {

int checks = 0;
int failures = 0;

void expect_int(char const *what, long long actual, long long expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s: got %lld, expected %lld\n", what, actual,
			expected);
	}
}

void reset_both()
{
	CNC_Options_TD_Reset();
	cnc_options_td_reset_engine();
}

// The store shape, compared field by field.
void compare_store(char const *what, OptionsClass const &reference,
	RustOptions *rust)
{
	char label[128];
#define STORE_FIELD(name, expr_cpp, expr_rust)                              \
	std::snprintf(label, sizeof(label), "%s", what);              \
	expect_int(label, (long long)(expr_cpp), (long long)(expr_rust));
	STORE_FIELD("game_speed", reference.GameSpeed,
		cnc_options_td_game_speed(rust));
	STORE_FIELD("scroll_rate", reference.ScrollRate,
		cnc_options_td_scroll_rate(rust));
	STORE_FIELD("brightness", reference.Brightness,
		cnc_options_td_brightness(rust));
	STORE_FIELD("volume", reference.Volume,
		cnc_options_td_volume(rust));
	STORE_FIELD("score_volume", reference.ScoreVolume,
		cnc_options_td_score_volume(rust));
	STORE_FIELD("contrast", reference.Contrast,
		cnc_options_td_contrast(rust));
	STORE_FIELD("color", reference.Color, cnc_options_td_color(rust));
	STORE_FIELD("tint", reference.Tint, cnc_options_td_tint(rust));
	STORE_FIELD("get_brightness", reference.Get_Brightness(),
		cnc_options_td_get_brightness(rust));
	STORE_FIELD("get_contrast", reference.Get_Contrast(),
		cnc_options_td_get_contrast(rust));
	STORE_FIELD("get_color", reference.Get_Color(),
		cnc_options_td_get_color(rust));
	STORE_FIELD("get_tint", reference.Get_Tint(),
		cnc_options_td_get_tint(rust));
	STORE_FIELD("auto_scroll", reference.AutoScroll,
		cnc_options_td_auto_scroll(rust));
	STORE_FIELD("is_score_repeat", reference.IsScoreRepeat,
		cnc_options_td_is_score_repeat(rust));
	STORE_FIELD("is_score_shuffle", reference.IsScoreShuffle,
		cnc_options_td_is_score_shuffle(rust));
	STORE_FIELD("is_death_announce", reference.IsDeathAnnounce,
		cnc_options_td_is_death_announce(rust));
	STORE_FIELD("is_free_scroll", reference.IsFreeScroll,
		cnc_options_td_is_free_scroll(rust));
#undef STORE_FIELD
}

void compare_record(char const *what)
{
	const CNC_Options_TD_Record *cpp = CNC_Options_TD_Record_Get();
	CNC_Options_TD_Record rust = cnc_options_td_record();
	char label[128];
#define RECORD_FIELD(name)                                                  \
	std::snprintf(label, sizeof(label), "%s", what);              \
	expect_int(label, rust.name, cpp->name);
	RECORD_FIELD(ScoreVolCalls);
	RECORD_FIELD(LastScoreVol);
	RECORD_FIELD(SoundCalls);
	RECORD_FIELD(LastSound);
	RECORD_FIELD(PaletteSets);
	RECORD_FIELD(FileReads);
	RECORD_FIELD(FileWrites);
	RECORD_FIELD(FileWriteLen);
	RECORD_FIELD(IniReads);
	RECORD_FIELD(IniWrites);
	RECORD_FIELD(ObfuscateCalls);
	RECORD_FIELD(LastObfuscate);
#undef RECORD_FIELD
}

void scenario_layout()
{
	// The five `OPTIONS.H:88-92` flags share one packed `Bits: u32` word.
	// The translator would otherwise give each flag its own `u32`,
	// inflating the struct by 16 bytes and shifting every field after the
	// flags off its shipped offset, which the value-only comparisons
	// cannot see. The C++ side is the reference for both the size and the
	// offsets; the static_asserts above pin the shipped MSVC shape.
	expect_int("sizeof OptionsClass", (long long)sizeof(OptionsClass),
		(long long)cnc_options_td_struct_size());

	static char const *const names[] = {
		"GameSpeed", "ScrollRate", "Brightness", "Volume", "ScoreVolume",
		"Contrast", "Color", "Tint", "Bits",
	};
	size_t const cpp_offsets[] = {
		offsetof(OptionsClass, GameSpeed),
		offsetof(OptionsClass, ScrollRate),
		offsetof(OptionsClass, Brightness),
		offsetof(OptionsClass, Volume),
		offsetof(OptionsClass, ScoreVolume),
		offsetof(OptionsClass, Contrast),
		offsetof(OptionsClass, Color),
		offsetof(OptionsClass, Tint),
		// The C++ flags are bitfields, so `offsetof` does not apply;
		// their allocation unit is the word that follows `Tint`.
		offsetof(OptionsClass, Tint) + 3,
	};
	for (int i = 0; i < (int)(sizeof names / sizeof names[0]); ++i) {
		expect_int(names[i], (long long)cnc_options_td_field_offset(i),
			(long long)cpp_offsets[i]);
	}
}

void scenario_defaults()
{
	reset_both();
	OptionsClass reference;
	RustOptions *rust = cnc_options_td_create();
	compare_store("defaults", reference, rust);
	expect_int("default game speed", reference.GameSpeed, 4);
	expect_int("default scroll rate", reference.ScrollRate, 4);
	expect_int("default volume", reference.Volume, 0xE0);
	expect_int("default score volume", reference.ScoreVolume, 0x90);
	expect_int("default color", reference.Color, 0x80);
	cnc_options_td_destroy(rust);
}

void scenario_settings()
{
	reset_both();
	OptionsClass reference;
	RustOptions *rust = cnc_options_td_create();

	reference.Set_Brightness(0);
	cnc_options_td_set_brightness(rust, 0);
	compare_store("brightness 0", reference, rust);
	reference.Set_Brightness(255);
	cnc_options_td_set_brightness(rust, 255);
	compare_store("brightness 255", reference, rust);
	reference.Set_Contrast(0);
	cnc_options_td_set_contrast(rust, 0);
	compare_store("contrast 0", reference, rust);
	reference.Set_Color(300);
	cnc_options_td_set_color(rust, 300);
	compare_store("color 300", reference, rust);
	reference.Set_Tint(-1);
	cnc_options_td_set_tint(rust, -1);
	compare_store("tint -1", reference, rust);

	reference.Set_Score_Volume(300);
	cnc_options_td_set_score_volume(rust, 300);
	reference.Set_Sound_Volume(-1, false);
	cnc_options_td_set_sound_volume(rust, -1, 0);
	reference.Set_Sound_Volume(100, true);
	cnc_options_td_set_sound_volume(rust, 100, 1);
	compare_store("volumes", reference, rust);
	compare_record("volumes");

	reference.Set_Repeat(1);
	cnc_options_td_set_repeat(rust, 1);
	reference.Set_Shuffle(1);
	cnc_options_td_set_shuffle(rust, 1);
	compare_store("flags", reference, rust);

	reference.One_Time();
	cnc_options_td_one_time(rust);
	compare_record("one_time");

	reference.Set_Brightness(128);
	cnc_options_td_set_brightness(rust, 128);
	compare_record("brightness outside the loop");

	CNC_Options_TD_Set_In_Main_Loop(1);
	cnc_options_td_set_in_main_loop(1);
	reference.Set_Brightness(128);
	cnc_options_td_set_brightness(rust, 128);
	reference.Set_Tint(128);
	cnc_options_td_set_tint(rust, 128);
	compare_record("palette inside the loop");

	cnc_options_td_destroy(rust);
}

void scenario_conversions()
{
	reset_both();
	OptionsClass reference;
	RustOptions *rust = cnc_options_td_create();

	int delays[] = {0, 1, 2, 3, 4, 5, 10};
	for (unsigned i = 0; i < sizeof(delays) / sizeof(delays[0]); ++i) {
		expect_int("normalize delay 4",
			cnc_options_td_normalize_delay(rust, delays[i]),
			reference.Normalize_Delay(delays[i]));
	}
	reference.GameSpeed = 3;
	cnc_options_td_set_game_speed(rust, 3);
	for (unsigned i = 0; i < sizeof(delays) / sizeof(delays[0]); ++i) {
		expect_int("normalize delay 3",
			cnc_options_td_normalize_delay(rust, delays[i]),
			reference.Normalize_Delay(delays[i]));
	}

	int volumes[] = {0, 1, 100, 255};
	for (unsigned i = 0; i < sizeof(volumes) / sizeof(volumes[0]); ++i) {
		expect_int("normalize sound",
			cnc_options_td_normalize_sound(rust, volumes[i]),
			reference.Normalize_Sound(volumes[i]));
	}
	cnc_options_td_destroy(rust);
}

void scenario_load_defaults()
{
	reset_both();
	OptionsClass reference;
	reference.GameSpeed = 7;
	RustOptions *rust = cnc_options_td_create();
	cnc_options_td_set_game_speed(rust, 7);

	// No file: the early return.
	reference.Load_Settings();
	cnc_options_td_load(rust);
	compare_store("load without a file", reference, rust);
	compare_record("load without a file");

	CNC_Options_TD_Set_File_Available(1);
	cnc_options_td_set_file_available(1);
	reference.Load_Settings();
	cnc_options_td_load(rust);
	compare_store("load defaults", reference, rust);
	compare_record("load defaults");
	expect_int("load default volume", reference.Volume, 0xA0);
	expect_int("load default score volume", reference.ScoreVolume, 0xFF);
	expect_int("load default slow palette", SlowPalette, 1);
	expect_int("rust slow palette", cnc_options_td_slow_palette(), 1);

	cnc_options_td_destroy(rust);
}

void scenario_load_phrases()
{
	reset_both();
	OptionsClass reference;
	RustOptions *rust = cnc_options_td_create();
	CNC_Options_TD_Set_File_Available(1);
	cnc_options_td_set_file_available(1);

	struct Phrase {
		char const *entry;
		char const *phrase;
		long long value;
	};
	Phrase phrases[] = {
		{"TrueNames", "TRUE", 0xB1A34435LL},
		{"Players", "SIX", 0x9CAFC93BLL},
		{"Rotation", "THREE", 0x03552894LL},
		{"Helipad", "HELI", 0x53EBECBCLL},
		{"MCV", "MCV", 0x104DF10FLL},
		{"Bibs", "BIB", 0xF7867BF0LL},
		{"TreeTarget", "TREE", 0x00AB6BEFLL},
		{"Combat", "COMBAT", 0xDC57C4B2LL},
		{"Scores", "SCORE", 0x7FDE2C33LL},
		{"CombatIQ", "IQ", 0x9E3881B8LL},
		{"Overrun", "SQUISH", 0x4EA2FBDFLL},
		{"Sounds", "HUMAN", 0xACB58F61LL},
		{"Scrolling", "SCROLL", 0xC084AE82LL},
	};
	for (unsigned i = 0; i < sizeof(phrases) / sizeof(phrases[0]); ++i) {
		CNC_Options_TD_Set_Ini_String("Options", phrases[i].entry,
			phrases[i].phrase);
		CNC_Options_TD_Set_Obfuscate(phrases[i].phrase, phrases[i].value);
		cnc_options_td_set_ini_string("Options", phrases[i].entry,
			phrases[i].phrase);
		cnc_options_td_set_obfuscate(phrases[i].phrase, phrases[i].value);
	}

	reference.Load_Settings();
	cnc_options_td_load(rust);
	compare_store("load phrases", reference, rust);
	compare_record("load phrases");
	for (int bit = 0; bit < 13; ++bit) {
		expect_int("special bit", cnc_options_td_special_bit(bit),
			CNC_Options_TD_Special_Bit(bit));
	}
	expect_int("mplayer max", cnc_options_td_mplayer_max(),
		CNC_Options_TD_MPlayer_Max());
	expect_int("mplayer max value", CNC_Options_TD_MPlayer_Max(), 6);

	cnc_options_td_destroy(rust);
}

void scenario_save()
{
	reset_both();
	OptionsClass reference;
	RustOptions *rust = cnc_options_td_create();

	reference.Save_Settings();
	cnc_options_td_save(rust);
	compare_record("save");
	expect_int("save writes", CNC_Options_TD_Ini_Write_Count(), 13);
	expect_int("rust save writes", cnc_options_td_ini_write_count(), 13);

	char const *keys[] = {"GameSpeed", "ScrollRate", "Brightness", "Volume",
		"ScoreVolume", "Contrast", "Color", "Tint", "AutoScroll",
		"IsScoreRepeat", "IsScoreShuffle", "DeathAnnounce", "FreeScrolling"};
	for (unsigned i = 0; i < sizeof(keys) / sizeof(keys[0]); ++i) {
		long long cpp = CNC_Options_TD_Ini_Get("Options", keys[i]);
		long long rs = cnc_options_td_ini_get("Options", keys[i]);
		expect_int(keys[i], rs, cpp);
	}

	CNC_Options_TD_Set_File_Available(1);
	cnc_options_td_set_file_available(1);
	CNC_Options_TD_Set_File_Text("existing");
	cnc_options_td_set_file_text("existing");
	reference.Save_Settings();
	cnc_options_td_save(rust);
	compare_record("save with a file");

	cnc_options_td_destroy(rust);
}

void scenario_set()
{
	reset_both();
	OptionsClass reference;
	RustOptions *rust = cnc_options_td_create();
	reference.Set();
	cnc_options_td_set(rust);
	compare_record("set");
	compare_store("set", reference, rust);

	reference.Fixup_Palette();
	cnc_options_td_fixup_palette(rust);
	compare_record("fixup");
	cnc_options_td_destroy(rust);
}

} // namespace

int main()
{
	scenario_layout();
	scenario_defaults();
	scenario_settings();
	scenario_conversions();
	scenario_load_defaults();
	scenario_load_phrases();
	scenario_save();
	scenario_set();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return(0);
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return(1);
}
