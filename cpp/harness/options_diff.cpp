// Differential harness for `OptionsClass` (`REDALERT/OPTIONS.CPP`).
//
// The C++ side is the shipped options store over the extraction in
// `cpp/extracted/options` -- `options.cpp` is the shipped body, and the
// recorder closure it needs (sound, palette, `CCFileClass`, `INIClass`,
// `Theme`, `SlowPalette`) is defined below from `optionsstub.h`. The Rust
// side is `rust/cnc_options`. Both get the same scripted file/INI/theme state
// and every store field, getter, delay/volume conversion and record count is
// compared.
//
// Pinned on the C++ side: the constructor defaults (`Volume` .40 = 26214 raw,
// `ScoreVolume` .25 = 16384, the four colour settings _1_2 = 32768, GameSpeed
// 3, the KEY.H hotkeys), `Get_Brightness`'s rounding division (32769), the
// `Sub_Saturate(volume, 1)` clamps, `Normalize_Volume(100)` = 40,
// `One_Time`'s `Set_Score_Vol(ScoreVolume * 256)` = 64, the 63 load reads and
// the 62 save puts (FIXIT_VERSION_3's MultiplayerScoreVolume included).
//
// Build and run (no other harness target is touched):
//   clang++ -std=c++14 -O2 -fms-extensions -w -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/options -isystem cpp/win32shim \
//     cpp/harness/options_diff.cpp cpp/extracted/options/options.cpp \
//     rust/target/release/libcnc_options.a -lpthread -ldl -lm \
//     -o /tmp/cnc_options_diff && /tmp/cnc_options_diff
#include "options.h"

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <map>
#include <string>

// --- the C++ half of the closure -----------------------------------------

// `FIXED.CPP:49-53`: the out-of-line helper constants the options body reads.
fixed const fixed::_1_2(1, 2);
fixed const fixed::_1_4(1, 4);

struct CNC_Options_Record {
	int ScoreVolCalls;
	int LastScoreVol;
	int SoundCalls;
	int LastSound;
	int LastSoundVol;
	int PaletteSets;
	int FileReads;
	int FileWrites;
	int FileWriteLen;
	int IniLoads;
	int IniSaves;
	int IniReads;
	int IniPuts;
	int ThemeCalls;
};

namespace {

CNC_Options_Record Record;

std::map<std::string, int> IniInts;
std::map<std::string, unsigned> IniFixed;
std::map<std::string, int> IniBools;

bool FileAvailable;
std::string FileText;
bool ThemePlaying;

std::string ini_key(char const *section, char const *entry)
{
	return(std::string(section ? section : "") + "\x1f" + (entry ? entry : ""));
}

void Reset_Reference()
{
	Record = CNC_Options_Record();
	IniInts.clear();
	IniFixed.clear();
	IniBools.clear();
	FileAvailable = false;
	FileText.clear();
	ThemePlaying = false;
	SlowPalette = 0;
	Session.Type = GAME_NORMAL;
}

void Set_Ini_Int(char const *section, char const *entry, int value)
{
	IniInts[ini_key(section, entry)] = value;
}
void Set_Ini_Fixed(char const *section, char const *entry, unsigned bits)
{
	IniFixed[ini_key(section, entry)] = bits;
}
void Set_Ini_Bool(char const *section, char const *entry, int value)
{
	IniBools[ini_key(section, entry)] = value;
}

int Lookup_Ini_Int(char const *section, char const *entry, int def)
{
	std::map<std::string, int>::iterator found =
		IniInts.find(ini_key(section, entry));
	return(found == IniInts.end() ? def : found->second);
}
unsigned Lookup_Ini_Fixed(char const *section, char const *entry,
	unsigned def)
{
	std::map<std::string, unsigned>::iterator found =
		IniFixed.find(ini_key(section, entry));
	return(found == IniFixed.end() ? def : found->second);
}
int Lookup_Ini_Bool(char const *section, char const *entry, int def)
{
	std::map<std::string, int>::iterator found =
		IniBools.find(ini_key(section, entry));
	return(found == IniBools.end() ? def : found->second);
}

} // namespace

// `SOUND.H`'s two calls.
void Set_Score_Vol(int volume)
{
	Record.ScoreVolCalls++;
	Record.LastScoreVol = volume;
}
void Sound_Effect(int voc)
{
	Record.SoundCalls++;
	Record.LastSound = voc;
}
void Sound_Effect(int voc, int volume)
{
	Record.SoundCalls++;
	Record.LastSound = voc;
	Record.LastSoundVol = volume;
}

// `PALETTEC.CPP`'s install, reduced to a recorder.
void CNC_Record_SetPalette(void)
{
	Record.PaletteSets++;
}

// `THEME.H`'s one query.
int CNC_Theme_Still_Playing(void)
{
	Record.ThemeCalls++;
	return(ThemePlaying ? 1 : 0);
}

// `CCFILE.H`'s four calls.
int CNC_File_Is_Available(void)
{
	return(FileAvailable ? 1 : 0);
}
int CNC_File_Read(void *buffer, int size)
{
	Record.FileReads++;
	int count = (int)FileText.size();
	if (count > size) count = size;
	if (buffer && count > 0) {
		std::memcpy(buffer, FileText.data(), (size_t)count);
		((char *)buffer)[count] = '\0';
	}
	return(count);
}
int CNC_File_Write(void *buffer, int size)
{
	Record.FileWrites++;
	Record.FileWriteLen = size;
	if (buffer && size > 0) {
		FileText.assign((char const *)buffer, (size_t)size);
	}
	return(size);
}
void CNC_File_Close(void) {}
void CNC_File_Set_Name(char const *) {}

// `INI.CPP`'s staging buffer.
int CNC_INI_Load(void)
{
	Record.IniLoads++;
	return(1);
}
int CNC_INI_Save(void)
{
	Record.IniSaves++;
	return(1);
}
int CNC_INI_Get_Int(char const *section, char const *entry, int def)
{
	Record.IniReads++;
	return(Lookup_Ini_Int(section, entry, def));
}
unsigned CNC_INI_Get_Fixed_Bits(char const *section, char const *entry,
	unsigned def)
{
	Record.IniReads++;
	return(Lookup_Ini_Fixed(section, entry, def));
}
int CNC_INI_Get_Bool(char const *section, char const *entry, int def)
{
	Record.IniReads++;
	return(Lookup_Ini_Bool(section, entry, def));
}
void CNC_INI_Put_Int(char const *section, char const *entry, int value)
{
	Record.IniPuts++;
	Set_Ini_Int(section, entry, value);
}
void CNC_INI_Put_Fixed(char const *section, char const *entry, unsigned value)
{
	Record.IniPuts++;
	Set_Ini_Fixed(section, entry, value);
}
void CNC_INI_Put_Bool(char const *section, char const *entry, int value)
{
	Record.IniPuts++;
	Set_Ini_Bool(section, entry, value);
}

// `GLOBALS.CPP`'s slow-palette global.
int SlowPalette;

// `SESSION.H`'s session object (one extern instance; see the stub).
SessionClass Session;

// --- the Rust ABI --------------------------------------------------------

struct RustOptions;

extern "C" {
RustOptions *cnc_options_create(void);
void cnc_options_destroy(RustOptions *options);
CNC_Options_Record cnc_options_record(void);
void cnc_options_reset_engine(void);
void cnc_options_set_file_available(int on);
void cnc_options_set_file_text(char const *text);
void cnc_options_set_theme_playing(int on);
void cnc_options_set_ini_int(char const *section, char const *entry, int value);
void cnc_options_set_ini_fixed(char const *section, char const *entry,
	unsigned value);
void cnc_options_set_ini_bool(char const *section, char const *entry, int value);
int cnc_options_ini_get_int(char const *section, char const *entry);
unsigned cnc_options_ini_get_fixed(char const *section, char const *entry);
int cnc_options_ini_get_bool(char const *section, char const *entry);
int cnc_options_slow_palette(void);
size_t cnc_options_struct_size(void);
size_t cnc_options_field_offset(int field);

unsigned cnc_options_game_speed(RustOptions *options);
int cnc_options_scroll_rate(RustOptions *options);
unsigned cnc_options_volume(RustOptions *options);
unsigned cnc_options_score_volume(RustOptions *options);
unsigned cnc_options_multi_score_volume(RustOptions *options);
void cnc_options_set_session_type(int game_type);
unsigned cnc_options_brightness(RustOptions *options);
unsigned cnc_options_saturation(RustOptions *options);
unsigned cnc_options_contrast(RustOptions *options);
unsigned cnc_options_tint(RustOptions *options);
unsigned cnc_options_get_brightness(RustOptions *options);
unsigned cnc_options_get_saturation(RustOptions *options);
unsigned cnc_options_get_contrast(RustOptions *options);
unsigned cnc_options_get_tint(RustOptions *options);
unsigned cnc_options_key_force_move1(RustOptions *options);
unsigned cnc_options_key_team10(RustOptions *options);
int cnc_options_auto_scroll(RustOptions *options);
int cnc_options_is_score_repeat(RustOptions *options);
int cnc_options_is_score_shuffle(RustOptions *options);
int cnc_options_is_palette_scroll(RustOptions *options);

void cnc_options_set_brightness(RustOptions *options, unsigned raw);
void cnc_options_set_contrast(RustOptions *options, unsigned raw);
void cnc_options_set_saturation(RustOptions *options, unsigned raw);
void cnc_options_set_tint(RustOptions *options, unsigned raw);
void cnc_options_set_sound_volume(RustOptions *options, unsigned raw,
	int feedback);
void cnc_options_set_score_volume(RustOptions *options, unsigned raw,
	int feedback);
void cnc_options_load(RustOptions *options);
void cnc_options_save(RustOptions *options);
void cnc_options_set(RustOptions *options);
void cnc_options_one_time(RustOptions *options);
void cnc_options_fixup_palette(RustOptions *options);
int cnc_options_normalize_delay(RustOptions *options, int delay);
int cnc_options_normalize_volume(RustOptions *options, int volume);
void cnc_options_set_repeat(RustOptions *options, int on);
void cnc_options_set_shuffle(RustOptions *options, int on);
}

// --- comparison ----------------------------------------------------------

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
	Reset_Reference();
	cnc_options_reset_engine();
}

void script_both_file(int available, char const *text)
{
	FileAvailable = available != 0;
	FileText = text ? text : "";
	cnc_options_set_file_available(available);
	cnc_options_set_file_text(text ? text : "");
}

void script_both_theme(int playing)
{
	ThemePlaying = playing != 0;
	cnc_options_set_theme_playing(playing);
}

void script_both_int(char const *section, char const *entry, int value)
{
	Set_Ini_Int(section, entry, value);
	cnc_options_set_ini_int(section, entry, value);
}

void script_both_fixed(char const *section, char const *entry, unsigned bits)
{
	Set_Ini_Fixed(section, entry, bits);
	cnc_options_set_ini_fixed(section, entry, bits);
}

void script_both_bool(char const *section, char const *entry, int value)
{
	Set_Ini_Bool(section, entry, value);
	cnc_options_set_ini_bool(section, entry, value);
}

// The shipped Windows build's volume defaults (`OPTIONS.CPP:90-93`: `.40` and
// `.25`, 26214/16384 raw) are what the crate pins. This extraction builds the
// non-WIN32 `#else` branch (`.8`/`.6`), which is also the branch that gives the
// crate its `DOSHotkeys` section and KEY.H table, so only those two volume
// fields are aligned here; every later operation is compared from the same
// state. The constructor's other fields (colour _1_2, GameSpeed 3, hotkeys)
// are the extraction's own.
OptionsClass make_reference()
{
	OptionsClass reference;
	reference.Volume = Fixed_From_Raw(26214);
	reference.ScoreVolume = Fixed_From_Raw(16384);
	// FIXIT_VERSION_3: `MultiScoreVolume("0")` lives in the WIN32 ctor
	// branch, which this extraction does not compile; normalize it here
	// like Volume/ScoreVolume above.
	reference.MultiScoreVolume = Fixed_From_Raw(0);
	return(reference);
}

// The store shape, compared field by field. `what` names the scenario.
void compare_store(char const *what, OptionsClass const &reference,
	RustOptions *rust)
{
	char label[160];
#define FIELD(name, cpp, rs)                                                \
	std::snprintf(label, sizeof(label), "%s/%s", what, name);           \
	expect_int(label, (long long)(cpp), (long long)(rs));
	FIELD("game_speed", reference.GameSpeed, cnc_options_game_speed(rust));
	FIELD("scroll_rate", reference.ScrollRate, cnc_options_scroll_rate(rust));
	FIELD("volume", Fixed_Raw(reference.Volume), cnc_options_volume(rust));
	FIELD("score_volume", Fixed_Raw(reference.ScoreVolume),
		cnc_options_score_volume(rust));
	FIELD("multi_score_volume", Fixed_Raw(reference.MultiScoreVolume),
		cnc_options_multi_score_volume(rust));
	FIELD("brightness", Fixed_Raw(reference.Brightness),
		cnc_options_brightness(rust));
	FIELD("saturation", Fixed_Raw(reference.Saturation),
		cnc_options_saturation(rust));
	FIELD("contrast", Fixed_Raw(reference.Contrast),
		cnc_options_contrast(rust));
	FIELD("tint", Fixed_Raw(reference.Tint), cnc_options_tint(rust));
	FIELD("get_brightness", Fixed_Raw(reference.Get_Brightness()),
		cnc_options_get_brightness(rust));
	FIELD("get_saturation", Fixed_Raw(reference.Get_Saturation()),
		cnc_options_get_saturation(rust));
	FIELD("get_contrast", Fixed_Raw(reference.Get_Contrast()),
		cnc_options_get_contrast(rust));
	FIELD("get_tint", Fixed_Raw(reference.Get_Tint()),
		cnc_options_get_tint(rust));
	FIELD("key_force_move1", reference.KeyForceMove1,
		cnc_options_key_force_move1(rust));
	FIELD("key_team10", reference.KeyTeam10, cnc_options_key_team10(rust));
	FIELD("auto_scroll", reference.AutoScroll,
		cnc_options_auto_scroll(rust));
	FIELD("is_score_repeat", reference.IsScoreRepeat,
		cnc_options_is_score_repeat(rust));
	FIELD("is_score_shuffle", reference.IsScoreShuffle,
		cnc_options_is_score_shuffle(rust));
	FIELD("is_palette_scroll", reference.IsPaletteScroll,
		cnc_options_is_palette_scroll(rust));
#undef FIELD
}

void compare_record(char const *what)
{
	CNC_Options_Record const &cpp = Record;
	CNC_Options_Record rust = cnc_options_record();
	char label[160];
#define FIELD(name)                                                         \
	std::snprintf(label, sizeof(label), "%s/%s", what, #name);          \
	expect_int(label, rust.name, cpp.name);
	FIELD(ScoreVolCalls);
	FIELD(LastScoreVol);
	FIELD(SoundCalls);
	FIELD(LastSound);
	FIELD(LastSoundVol);
	FIELD(PaletteSets);
	FIELD(FileReads);
	FIELD(FileWrites);
	FIELD(FileWriteLen);
	FIELD(IniLoads);
	FIELD(IniSaves);
	FIELD(IniReads);
	FIELD(IniPuts);
	FIELD(ThemeCalls);
#undef FIELD
}

void scenario_layout()
{
	// `OPTIONS.H:91-94` declares `AutoScroll:1`, `IsScoreRepeat:1`,
	// `IsScoreShuffle:1` and `IsPaletteScroll:1` as one contiguous
	// `unsigned` run, so MSVC packs them into a single 32-bit word and
	// `KeyForceMove1` lands right after it. The Rust side lowers the run
	// to one packed `Bits: u32`; a translator regression that gave each
	// flag its own `u32` would inflate the struct by 12 bytes and shift
	// every `Key*` hotkey field off its shipped offset, which the
	// value-only comparisons above cannot see. The C++ side is the
	// reference for both the size and the offsets.
	expect_int("sizeof OptionsClass", (long long)sizeof(OptionsClass),
		(long long)cnc_options_struct_size());

	static char const *const names[] = {
		"GameSpeed", "ScrollRate", "Volume", "ScoreVolume", "MultiScoreVolume",
		"Brightness",
		"Tint", "Saturation", "Contrast", "Bits", "KeyForceMove1",
		"KeyPrevious", "KeyBookmark1",
	};
	size_t const cpp_offsets[] = {
		offsetof(OptionsClass, GameSpeed),
		offsetof(OptionsClass, ScrollRate),
		offsetof(OptionsClass, Volume),
		offsetof(OptionsClass, ScoreVolume),
		offsetof(OptionsClass, MultiScoreVolume),
		offsetof(OptionsClass, Brightness),
		offsetof(OptionsClass, Tint),
		offsetof(OptionsClass, Saturation),
		offsetof(OptionsClass, Contrast),
		// The C++ flags are bitfields, so `offsetof` does not apply;
		// their allocation unit is the word before `KeyForceMove1`.
		offsetof(OptionsClass, KeyForceMove1) - sizeof(unsigned),
		offsetof(OptionsClass, KeyForceMove1),
		offsetof(OptionsClass, KeyPrevious),
		offsetof(OptionsClass, KeyBookmark1),
	};
	for (int i = 0; i < (int)(sizeof names / sizeof names[0]); ++i) {
		expect_int(names[i], (long long)cnc_options_field_offset(i),
			(long long)cpp_offsets[i]);
	}
}

void scenario_defaults()
{
	reset_both();
	OptionsClass reference = make_reference();
	RustOptions *rust = cnc_options_create();
	compare_store("defaults", reference, rust);
	compare_record("defaults");
	expect_int("default volume", Fixed_Raw(reference.Volume), 26214);
	expect_int("default score volume", Fixed_Raw(reference.ScoreVolume),
		16384);
	expect_int("default brightness", Fixed_Raw(reference.Brightness), 32768);
	expect_int("default key force move1", reference.KeyForceMove1, 18);
	expect_int("default key team10", reference.KeyTeam10, 48);
	expect_int("get brightness rounds", Fixed_Raw(reference.Get_Brightness()),
		32769);
	expect_int("get contrast rounds", Fixed_Raw(reference.Get_Contrast()),
		32769);
	cnc_options_destroy(rust);
}

void scenario_settings()
{
	reset_both();
	OptionsClass reference = make_reference();
	RustOptions *rust = cnc_options_create();

	unsigned const values[] = {0, 16384, 32768, 65535, 131072};
	for (unsigned i = 0; i < sizeof(values) / sizeof(values[0]); ++i) {
		fixed raw = Fixed_From_Raw(values[i]);
		reference.Set_Brightness(raw);
		cnc_options_set_brightness(rust, values[i]);
		compare_store("brightness", reference, rust);
		reference.Set_Contrast(raw);
		cnc_options_set_contrast(rust, values[i]);
		compare_store("contrast", reference, rust);
		reference.Set_Saturation(raw);
		cnc_options_set_saturation(rust, values[i]);
		compare_store("saturation", reference, rust);
		reference.Set_Tint(raw);
		cnc_options_set_tint(rust, values[i]);
		compare_store("tint", reference, rust);
	}

	// `Sub_Saturate(volume, 1)`: below 1.0 clamps to 0, 2.0 becomes 1.0.
	reference.Set_Sound_Volume(Fixed_From_Raw(32768), false);
	cnc_options_set_sound_volume(rust, 32768, 0);
	compare_store("sound volume clamp", reference, rust);
	expect_int("clamped sound volume", Fixed_Raw(reference.Volume), 0);

	reference.Set_Sound_Volume(Fixed_From_Raw(131072), true);
	cnc_options_set_sound_volume(rust, 131072, 1);
	compare_store("sound volume subtract", reference, rust);
	compare_record("sound volume subtract");
	expect_int("subtracted sound volume", Fixed_Raw(reference.Volume), 65536);
	expect_int("sound feedback", Record.SoundCalls, 1);
	expect_int("sound feedback voc", Record.LastSound, 62);

	reference.Set_Score_Volume(Fixed_From_Raw(131072), false);
	cnc_options_set_score_volume(rust, 131072, 0);
	compare_store("score volume subtract", reference, rust);
	compare_record("score volume subtract");
	expect_int("subtracted score volume", Fixed_Raw(reference.ScoreVolume),
		65536);
	expect_int("score volume reports int", Record.LastScoreVol, 256);

	// The theme suppresses the feedback beep (`OPTIONS.CPP:266-270`).
	int sounds = Record.SoundCalls;
	script_both_theme(1);
	reference.Set_Score_Volume(Fixed_From_Raw(131072), true);
	cnc_options_set_score_volume(rust, 131072, 1);
	compare_store("score volume themed", reference, rust);
	compare_record("score volume themed");
	expect_int("themed feedback suppressed", Record.SoundCalls, sounds);
	script_both_theme(0);
	reference.Set_Score_Volume(Fixed_From_Raw(131072), true);
	cnc_options_set_score_volume(rust, 131072, 1);
	compare_record("score volume feedback");
	expect_int("feedback restored", Record.SoundCalls, sounds + 1);
	expect_int("feedback volume", Record.LastSoundVol, 1);

	reference.Set_Repeat(1);
	cnc_options_set_repeat(rust, 1);
	reference.Set_Shuffle(1);
	cnc_options_set_shuffle(rust, 1);
	compare_store("flags", reference, rust);

	cnc_options_destroy(rust);
}

void scenario_conversions()
{
	reset_both();
	OptionsClass reference = make_reference();
	RustOptions *rust = cnc_options_create();

	int const delays[] = {0, 1, 2, 3, 4, 5, 10, 100};
	for (unsigned i = 0; i < sizeof(delays) / sizeof(delays[0]); ++i) {
		expect_int("normalize delay 3",
			cnc_options_normalize_delay(rust, delays[i]),
			reference.Normalize_Delay(delays[i]));
	}

	// `OPTIONS.CPP:917-920`: `volume * Volume`; the pinned .40 default makes
	// 100 report 40. This runs before the load below clamps the volume.
	int const volumes[] = {0, 1, 40, 100, 255, 1000};
	for (unsigned i = 0; i < sizeof(volumes) / sizeof(volumes[0]); ++i) {
		expect_int("normalize volume",
			cnc_options_normalize_volume(rust, volumes[i]),
			reference.Normalize_Volume(volumes[i]));
	}
	expect_int("normalize volume 100", reference.Normalize_Volume(100), 40);

	// A different speed arrives through the INI, the only setter the shipped
	// `OptionsClass` exposes (`OPTIONS.CPP:564-712`).
	script_both_int("Options", "GameSpeed", 6);
	reference.Load_Settings();
	cnc_options_load(rust);
	for (unsigned i = 0; i < sizeof(delays) / sizeof(delays[0]); ++i) {
		expect_int("normalize delay 6",
			cnc_options_normalize_delay(rust, delays[i]),
			reference.Normalize_Delay(delays[i]));
	}
	expect_int("normalize delay 100 at speed 6",
		cnc_options_normalize_delay(rust, 100),
		reference.Normalize_Delay(100));
	cnc_options_destroy(rust);
}

void scenario_load()
{
	reset_both();
	OptionsClass reference = make_reference();
	RustOptions *rust = cnc_options_create();

	// `Load_Settings` loads unconditionally: no `Is_Available` early return.
	script_both_file(0, "");
	reference.Load_Settings();
	cnc_options_load(rust);
	compare_store("load without a file", reference, rust);
	compare_record("load without a file");
	expect_int("load without a file reads", Record.IniReads, 63);
	expect_int("load without a file loads", Record.IniLoads, 1);
	expect_int("empty INI volume", Fixed_Raw(reference.Volume), 0);
	expect_int("empty INI score volume", Fixed_Raw(reference.ScoreVolume), 0);

	// An empty INI leaves the defaults except the volume clamps.
	int reads = Record.IniReads;
	script_both_file(1, "");
	reference.Load_Settings();
	cnc_options_load(rust);
	compare_store("load defaults", reference, rust);
	compare_record("load defaults");
	expect_int("load defaults reads", Record.IniReads - reads, 63);

	// Scripted values, including a hotkey key and both volume paths.
	reset_both();
	OptionsClass scripted = make_reference();
	RustOptions *scripted_rust = cnc_options_create();
	script_both_file(1, "");
	script_both_int("Options", "GameSpeed", 6);
	script_both_int("Options", "ScrollRate", 5);
	script_both_fixed("Options", "Volume", 131072);
	script_both_fixed("Options", "ScoreVolume", 196608);
	script_both_fixed("Options", "Brightness", 16384);
	script_both_fixed("Options", "Contrast", 49152);
	script_both_fixed("Options", "Color", 12345);
	script_both_fixed("Options", "Tint", 23456);
	script_both_bool("Options", "AutoScroll", 0);
	script_both_bool("Options", "SlowPalette", 1);
	script_both_bool("Options", "PaletteScroll", 0);
	script_both_bool("Options", "IsScoreRepeat", 1);
	script_both_bool("Options", "IsScoreShuffle", 1);
	script_both_int("DOSHotkeys", "KeyTeam10", 55);
	script_both_int("DOSHotkeys", "KeyForceMove1", 21);
	scripted.Load_Settings();
	cnc_options_load(scripted_rust);
	compare_store("load scripted", scripted, scripted_rust);
	compare_record("load scripted");
	expect_int("scripted volume", Fixed_Raw(scripted.Volume), 65536);
	expect_int("scripted score volume", Fixed_Raw(scripted.ScoreVolume),
		131072);
	expect_int("scripted slow palette", SlowPalette, 1);
	expect_int("rust scripted slow palette", cnc_options_slow_palette(), 1);
	expect_int("scripted hotkey", scripted.KeyTeam10, 55);

	cnc_options_destroy(scripted_rust);
	cnc_options_destroy(rust);
}

void scenario_save()
{
	reset_both();
	OptionsClass reference = make_reference();
	RustOptions *rust = cnc_options_create();

	script_both_file(0, "");
	reference.Save_Settings();
	cnc_options_save(rust);
	compare_record("save");
	expect_int("save puts", Record.IniPuts, 62);
	expect_int("save saves", Record.IniSaves, 1);

	char const *int_keys[] = {"GameSpeed", "ScrollRate"};
	for (unsigned i = 0; i < sizeof(int_keys) / sizeof(int_keys[0]); ++i) {
		expect_int(int_keys[i],
			cnc_options_ini_get_int("Options", int_keys[i]),
			Lookup_Ini_Int("Options", int_keys[i], -1));
	}
	char const *fixed_keys[] = {"Volume", "ScoreVolume", "MultiplayerScoreVolume",
		"Brightness",
		"Color", "Contrast", "Tint"};
	for (unsigned i = 0; i < sizeof(fixed_keys) / sizeof(fixed_keys[0]); ++i) {
		expect_int(fixed_keys[i],
			cnc_options_ini_get_fixed("Options", fixed_keys[i]),
			Lookup_Ini_Fixed("Options", fixed_keys[i], 0xFFFFFFFFU));
	}
	char const *bool_keys[] = {"AutoScroll", "IsScoreRepeat",
		"IsScoreShuffle", "PaletteScroll"};
	for (unsigned i = 0; i < sizeof(bool_keys) / sizeof(bool_keys[0]); ++i) {
		expect_int(bool_keys[i],
			cnc_options_ini_get_bool("Options", bool_keys[i]),
			Lookup_Ini_Bool("Options", bool_keys[i], -1));
	}
	expect_int("saved volume",
		Lookup_Ini_Fixed("Options", "Volume", 0), 26214);
	expect_int("saved multi score volume",
		Lookup_Ini_Fixed("Options", "MultiplayerScoreVolume", 0), 0);
	expect_int("saved brightness",
		Lookup_Ini_Fixed("Options", "Brightness", 0), 32768);
	expect_int("saved hotkey force move1",
		Lookup_Ini_Int("DOSHotkeys", "KeyForceMove1", -1), 18);
	expect_int("saved hotkey team10",
		Lookup_Ini_Int("DOSHotkeys", "KeyTeam10", -1), 48);

	// A staging file present changes nothing in the store write path.
	script_both_file(1, "existing");
	reference.Save_Settings();
	cnc_options_save(rust);
	compare_record("save with a file");

	cnc_options_destroy(rust);
}

void scenario_save_multiplayer()
{
	// FIXIT_VERSION_3 (`OPTIONS.CPP:738-747`): in a multiplayer session
	// `ScoreVolume` is not saved, but `MultiplayerScoreVolume` always is.
	reset_both();
	Session.Type = GAME_MODEM;
	cnc_options_set_session_type(GAME_MODEM);
	OptionsClass reference = make_reference();
	RustOptions *rust = cnc_options_create();

	script_both_file(0, "");
	reference.Save_Settings();
	cnc_options_save(rust);
	compare_record("save multiplayer");
	// 62 puts under GAME_NORMAL, minus the skipped ScoreVolume.
	expect_int("multiplayer save puts", Record.IniPuts, 61);
	expect_int("multiplayer score volume skipped (cpp)",
		(long long)Lookup_Ini_Fixed("Options", "ScoreVolume", 0xFFFFFFFFU),
		(long long)0xFFFFFFFFU);
	expect_int("multiplayer score volume skipped (rs)",
		(long long)cnc_options_ini_get_fixed("Options", "ScoreVolume"),
		(long long)0xFFFFFFFFU);
	expect_int("multiplayer score volume saved (cpp)",
		(long long)Lookup_Ini_Fixed("Options", "MultiplayerScoreVolume",
			0xFFFFFFFFU),
		0);
	expect_int("multiplayer score volume saved (rs)",
		(long long)cnc_options_ini_get_fixed("Options",
			"MultiplayerScoreVolume"),
		0);
	cnc_options_destroy(rust);
}

void scenario_one_time_set()
{
	reset_both();
	OptionsClass reference = make_reference();
	RustOptions *rust = cnc_options_create();

	reference.One_Time();
	cnc_options_one_time(rust);
	compare_record("one_time");
	// `OPTIONS.CPP:178-181`: `Set_Score_Vol(ScoreVolume * 256)`.
	expect_int("one_time score volume", Record.LastScoreVol, 64);

	reference.Set();
	cnc_options_set(rust);
	compare_store("set", reference, rust);
	compare_record("set");
	// `OPTIONS.CPP:827-836`: Set reapplies the four palette setters, each of
	// which installs a palette (`:320,364,409,452`), then the two volumes.
	expect_int("set palette sets", Record.PaletteSets, 4);
	// `Sub_Saturate(.25, 1)` clamps the re-applied score volume to zero.
	expect_int("set score volume", Record.LastScoreVol, 0);

	reference.Fixup_Palette();
	cnc_options_fixup_palette(rust);
	compare_record("fixup");
	// `OPTIONS.CPP:895-899` rebuilds `InGamePalette` but installs nothing.
	expect_int("fixup palette sets", Record.PaletteSets, 4);

	cnc_options_destroy(rust);
}

} // namespace

int main()
{
	scenario_layout();
	scenario_defaults();
	scenario_settings();
	scenario_conversions();
	scenario_load();
	scenario_save();
	scenario_save_multiplayer();
	scenario_one_time_set();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return(0);
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return(1);
}
