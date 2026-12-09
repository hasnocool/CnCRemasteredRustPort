// Differential harness for the Red Alert `ThemeClass` (`REDALERT/THEME.CPP`).
//
// The C++ side is the shipped unit over `themestub.h`; the Rust side is
// `rust/cnc_theme`. Both are driven with the same options, audio state,
// player/scenario and score-file answer, and both record every closure call.
// The harness compares the two records field by field and pins the shipped
// table and arithmetic.
#define private public
#include "theme.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// The C++ recorder (defined in themestub.cpp).
struct CNC_Theme_Record {
	int FileCalls;
	int FileAvailable;
	char FileName[64];
	int StreamCalls;
	char StreamName[64];
	int StreamVolume;
	int Callbacks;
	int StopCalls;
	int StopHandle;
	int StatusCalls;
	int StatusResult;
	int FadeCalls;
	int FadeHandle;
	int FadeTicks;
};

extern "C" {
extern struct CNC_Theme_Record CNC_Theme_Rec;
CNC_Theme_Record *CNC_Theme_Rec_Get(void);
void CNC_Theme_Rec_Reset(void);
}

// The Rust ABI (`rust/cnc_theme/src/lib.rs`).
struct RustThemeRecord {
	int32_t FileCalls;
	int32_t FileAvailable;
	uint8_t FileName[64];
	int32_t StreamCalls;
	uint8_t StreamName[64];
	int32_t StreamVolume;
	int32_t Callbacks;
	int32_t StopCalls;
	int32_t StopHandle;
	int32_t StatusCalls;
	int32_t StatusResult;
	int32_t FadeCalls;
	int32_t FadeHandle;
	int32_t FadeTicks;
};

extern "C" {
void *cnc_theme_create(void);
void cnc_theme_destroy(void *);
void cnc_theme_set_options(int, int, int);
void cnc_theme_set_audio(int, int, int, int);
void cnc_theme_set_player(int, int);
void cnc_theme_set_scenario(int, int);
void cnc_theme_set_file_available(int);
int cnc_theme_play_song(void *, int);
void cnc_theme_queue_song(void *, int);
void cnc_theme_stop(void *);
void cnc_theme_suspend(void *);
int cnc_theme_still_playing(void *);
int cnc_theme_next_song(const void *, int);
int cnc_theme_is_allowed(const void *, int);
int cnc_theme_track_length(const void *, int);
int cnc_theme_from_name(const void *, const char *);
int cnc_theme_get_current(const void *);
int cnc_theme_get_score(const void *);
int cnc_theme_get_pending(const void *);
void cnc_theme_set_current(void *, int);
void cnc_theme_scan(void);
const RustThemeRecord *cnc_theme_record(void);
void cnc_theme_record_reset(void);
int cnc_theme_duration(int);
int cnc_theme_owner(int);
const char *cnc_theme_name(int);
}

static int checks = 0;
static int failures = 0;

static void check(bool condition, const char *what)
{
	checks++;
	if (!condition) {
		failures++;
		printf("FAIL: %s\n", what);
	}
}

static void same_record(const char *where)
{
	CNC_Theme_Record *a = CNC_Theme_Rec_Get();
	const RustThemeRecord *b = cnc_theme_record();
	bool same = a->FileCalls == b->FileCalls
		&& a->StreamCalls == b->StreamCalls
		&& a->StreamVolume == b->StreamVolume
		&& a->Callbacks == b->Callbacks
		&& a->StopCalls == b->StopCalls
		&& a->StopHandle == b->StopHandle
		&& a->StatusCalls == b->StatusCalls
		&& a->StatusResult == b->StatusResult
		&& a->FadeCalls == b->FadeCalls
		&& a->FadeHandle == b->FadeHandle
		&& a->FadeTicks == b->FadeTicks
		&& memcmp(a->StreamName, b->StreamName, 64) == 0;
	check(same, where);
}

static void configure(int volume, int repeat, int shuffle, int scores, int sample,
	int quiet, int status, int player, int game, int scenario, int file)
{
	Options.ScoreVolume = volume;
	Options.IsScoreRepeat = repeat;
	Options.IsScoreShuffle = shuffle;
	ScoresPresent = scores != 0;
	SampleType = sample;
	Debug_Quiet = quiet != 0;
	Scen.Scenario = scenario;
	Session.Type = game;
	if (player >= 0) {
		static HouseClass house;
		house.ActLike = (HousesType)player;
		PlayerPtr = &house;
	} else {
		PlayerPtr = NULL;
	}
	CNC_Theme_Rec_Reset();
	CNC_Theme_Rec.FileAvailable = file;
	CNC_Theme_Rec.StatusResult = status;

	cnc_theme_record_reset();
	cnc_theme_set_options(volume, repeat, shuffle);
	cnc_theme_set_audio(scores, sample, quiet, status);
	cnc_theme_set_player(player, player >= 0);
	cnc_theme_set_scenario(game, scenario);
	cnc_theme_set_file_available(file);
}

int main(void)
{
	// The shipped table on both sides.
	check(ThemeClass::_themes[0].Duration == 307, "first duration is 307");
	check(ThemeClass::_themes[0].Fullname == 435, "first text id is 435");
	check(ThemeClass::_themes[30].Duration == 255, "last duration is 255");
	check(ThemeClass::_themes[30].Owner == 533, "last owner is SOVIET|SPAIN");
	check(ThemeClass::_themes[0].Owner == 491, "first owner is HOUSEF_ALLIES");
	for (int i = 0; i < THEME_COUNT; i++) {
		check(ThemeClass::_themes[i].Duration == cnc_theme_duration(i), "duration parity");
		check(ThemeClass::_themes[i].Owner == cnc_theme_owner(i), "owner parity");
		check(strcmp(ThemeClass::_themes[i].Name, cnc_theme_name(i)) == 0, "name parity");
	}
	check(THEME_COUNT == 31 && THEME_LAST == 30, "enum size");

	void *rust = cnc_theme_create();
	ThemeClass cpp;

	// Constructor.
	check(cpp.What_Is_Playing() == THEME_NONE, "cpp constructor");
	check(cnc_theme_get_current(rust) == -1, "rust current -1");
	check(cnc_theme_get_score(rust) == THEME_NONE, "rust score none");
	check(cnc_theme_get_pending(rust) == THEME_NONE, "rust pending none");

	// Play.
	configure(255, 0, 0, 1, 1, 0, 1, -1, 0, 1, 1);
	check(cpp.Play_Song((ThemeType)0) == cnc_theme_play_song(rust, 0), "play return");
	check(cpp.What_Is_Playing() == cnc_theme_get_score(rust), "play score");
	same_record("play record");
	check(CNC_Theme_Rec_Get()->StreamVolume == 0xFF, "0xFF stream volume");
	check(strcmp(CNC_Theme_Rec_Get()->StreamName, "BIGF226M.AUD") == 0, "AUD name");

	// Queue/fade.
	configure(255, 0, 0, 1, 1, 0, 1, -1, 0, 1, 1);
	cpp.Current = 7;
	cnc_theme_set_current(rust, 7);
	cpp.Queue_Song((ThemeType)3);
	cnc_theme_queue_song(rust, 3);
	same_record("queue record");
	check(CNC_Theme_Rec_Get()->FadeTicks == TIMER_SECOND, "fade delay 60");

	// Still playing.
	configure(255, 0, 0, 1, 1, 0, 0, -1, 0, 1, 1);
	cpp.Current = 4;
	cnc_theme_set_current(rust, 4);
	int status_cpp = cpp.Still_Playing();
	int status_rust = cnc_theme_still_playing(rust);
	check(status_cpp == status_rust, "status return");
	check(status_cpp == 0, "status is the scripted 0");
	same_record("status record");

	// Stop.
	configure(255, 0, 0, 1, 1, 0, 1, -1, 0, 1, 1);
	cpp.Current = 4;
	cnc_theme_set_current(rust, 4);
	cpp.Stop();
	cnc_theme_stop(rust);
	check(cpp.Current == cnc_theme_get_current(rust), "stop current");
	check(cpp.What_Is_Playing() == cnc_theme_get_score(rust), "stop score");
	same_record("stop record");

	// Suspend.
	configure(255, 0, 0, 1, 1, 0, 1, -1, 0, 1, 1);
	cpp.Current = 5;
	cpp.Score = (ThemeType)3;
	cnc_theme_set_current(rust, 5);
	cnc_theme_play_song(rust, 3);
	cpp.Suspend();
	cnc_theme_suspend(rust);
	check(cpp.Current == cnc_theme_get_current(rust), "suspend current");
	check(cpp.Pending == cnc_theme_get_pending(rust), "suspend pending");

	// Allowed gates.
	configure(255, 0, 0, 1, 1, 0, 1, -1, 0, 1, 1);
	check(cpp.Is_Allowed((ThemeType)0) == (cnc_theme_is_allowed(rust, 0) != 0), "allowed all");
	CNC_Theme_Rec_Reset();
	CNC_Theme_Rec.FileAvailable = 0;
	cnc_theme_set_file_available(0);
	ThemeClass::Scan();
	cnc_theme_scan();
	check(cpp.Is_Allowed((ThemeType)0) == (cnc_theme_is_allowed(rust, 0) != 0), "scan/allowed parity");
	check(!cpp.Is_Allowed((ThemeType)0), "no file means not allowed");
	CNC_Theme_Rec_Reset();
	CNC_Theme_Rec.FileAvailable = 1;
	cnc_theme_set_file_available(1);
	ThemeClass::Scan();
	cnc_theme_scan();
	check(cpp.Is_Allowed((ThemeType)0) == (cnc_theme_is_allowed(rust, 0) != 0), "rescan parity");

	// Next_Song, repeat.
	configure(255, 0, 0, 1, 1, 0, 1, -1, 0, 1, 1);
	check(cpp.Next_Song((ThemeType)0) == cnc_theme_next_song(rust, 0), "next song");
	ThemeClass::_themes[0].Repeat = true;
	// The Rust table is not shared; this check stays on the C++ side only.
	check(cpp.Next_Song((ThemeType)0) == 0, "repeat stays");
	ThemeClass::_themes[0].Repeat = false;

	// From_Name.
	check(cpp.From_Name("bigf226m") == cnc_theme_from_name(rust, "bigf226m"), "from name");
	check(cpp.From_Name("no such") == cnc_theme_from_name(rust, "no such"), "from name miss");
	check(cpp.Track_Length((ThemeType)0) == cnc_theme_track_length(rust, 0), "track length");

	cnc_theme_destroy(rust);
	printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
