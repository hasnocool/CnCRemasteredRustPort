// Differential test: TIBERIANDAWN/MPLAYER.CPP vs the cpp2rust translation
// (rust/cnc_mplayer_td), over the shared closure in
// cpp/extracted/mplayer_td/mplayerstub.cpp (flattened gadget hierarchy,
// scripted key/Main_Loop queues, seeded in-memory INI files).
//
// Measured with tools/measure_units.py --defines shipped: 221 own live
// lines (ENGLISH;WIN32). Select_MPlayer_Game returns GAME_NORMAL
// immediately and Read/Write_MultiPlayer_Settings are `#if (0)` bodies;
// Read/Free_Scenario_Descriptions, Computer_Message/Garble_Message and
// Surrender_Dialog are live.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -Icpp/extracted/mplayer_td -isystem cpp/win32shim \
//     cpp/harness/mplayer_td_diff.cpp cpp/extracted/mplayer_td/mplayer_td.cpp \
//     cpp/extracted/mplayer_td/mplayerstub.cpp \
//     rust/target/release/libcnc_mplayer_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_mplayer_td_diff && /tmp/cnc_mplayer_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "mplayerstub.h"

GameType Select_MPlayer_Game(void);
void Read_MultiPlayer_Settings(void);
void Write_MultiPlayer_Settings(void);
void Read_Scenario_Descriptions(void);
void Free_Scenario_Descriptions(void);
void Computer_Message(void);
int Surrender_Dialog(void);

extern "C" {
void cnc_mplayer_td_reset();
int cnc_mplayer_td_snapshot(int64_t * out, int len);
void cnc_mplayer_td_push_key(int key);
void cnc_mplayer_td_clear_keys();
void cnc_mplayer_td_set_main_loop_results(int const * results, int count);
void cnc_mplayer_td_set_serial_result(int value);
void cnc_mplayer_td_set_ipx_active(int value);
void cnc_mplayer_td_set_session_type(int value);
void cnc_mplayer_td_set_surfaces_restored(int value);
void cnc_mplayer_td_set_visible_page(int width, int height);
void cnc_mplayer_td_set_seen_page(int width, int height);
int cnc_mplayer_td_select_game();
void cnc_mplayer_td_read_settings();
void cnc_mplayer_td_write_settings();
void cnc_mplayer_td_read_scenarios();
void cnc_mplayer_td_free_scenarios();
int cnc_mplayer_td_surrender_dialog();
void cnc_mplayer_td_computer_message();
void cnc_mplayer_td_set_house(int index, int human, int defeated, int remap);
void cnc_mplayer_td_set_mplayer_max(int value);
void cnc_mplayer_td_set_last_message(const char * text);
void cnc_mplayer_td_set_random(uint64_t value);
void cnc_mplayer_td_file_put(const char * name, const unsigned char * data, int64_t len);
void cnc_mplayer_td_file_clear();
int cnc_mplayer_td_file_exists(const char * name);
int cnc_mplayer_td_scenarios_count();
int cnc_mplayer_td_filenum_count();
const char * cnc_mplayer_td_description_at(int index);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long got, long long want, char const * what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: C++ %lld vs Rust %lld\n", what, got, want);
		failures++;
	}
}

void check_pinned(long long got, long long want, char const * what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: got %lld, the shipped value is %lld\n", what, got, want);
		failures++;
	}
}

int64_t hash_buf(char const * s, size_t n)
{
	uint64_t h = 5381;
	for (size_t i = 0; i < n && s[i]; i++) {
		h = h * 33 + (unsigned char)s[i];
	}
	return (int64_t)h;
}

void cpp_snapshot(int64_t * v, int & n)
{
	n = 0;
	MplayerStubRecord & r = StubRecord;
	int ints[] = {
		r.SetLogicPageCalls, r.HideMouseCalls, r.ShowMouseCalls,
		r.CallBackCalls, r.MainLoopCalls, r.LoadTitleCalls,
		r.DialogBoxCalls, r.DrawCaptionCalls, r.FancyTextIntCalls,
		r.FancyTextStrCalls, r.TextStringCalls, r.SerialDialogCalls,
		r.TurnOnCalls, r.TurnOffCalls, r.AddTailCalls,
		r.FlagListRedrawCalls, r.FlagRedrawCalls, r.DrawMeCalls,
		r.InputCalls, r.KeyboardClearCalls, r.PaletteSetCalls,
		r.ButtonCtorCalls, r.LastDialogX, r.LastDialogY, r.LastDialogW,
		r.LastDialogH, r.LastCaptionText, r.LastCaptionX,
		r.LastCaptionY, r.LastCaptionW, r.LastFancyTextId,
		r.LastFancyX, r.LastFancyY, r.LastFancyFlags, r.LastTurnOnId,
		r.LastTurnOffId, r.LastDrawMeId, r.LastDrawMeForced,
		r.LastButtonId, r.LastButtonText, r.LastButtonX, r.LastButtonY,
		r.LastButtonW, r.LastButtonH, r.LastAddTailThisId,
		r.LastAddTailObjectId, r.LastTextStringId,
	};
	for (size_t i = 0; i < sizeof(ints) / sizeof(ints[0]); i++) {
		v[n++] = ints[i];
	}
	v[n++] = hash_buf(r.LastFancyText, sizeof(r.LastFancyText));
	v[n++] = (int)Session.Type;
	v[n++] = Ipx.Active;
	v[n++] = AllSurfaces.SurfacesRestored;
	v[n++] = VisiblePage.Width;
	v[n++] = VisiblePage.Height;
	v[n++] = StubSerialResult;
	v[n++] = StubColorScheme;
	v[n++] = StubKeyIndex;
	v[n++] = StubKeyCount;
	v[n++] = StubMainLoopResultIndex;
	v[n++] = Map.FlagRedrawCalls;
	v[n++] = Map.RenderCalls;
	v[n++] = HidPage.ClearCalls;
	v[n++] = CCPalette.SetCalls;
	v[n++] = VisiblePage.BlitCalls;
	v[n++] = SeenBuff.BlitCalls;
	v[n++] = Keyboard ? Keyboard->ClearCalls : -1;
	v[n++] = r.SetScenarioNameCalls;
	v[n++] = r.LastScenarioNum;
	v[n++] = r.AddMessageCalls;
	v[n++] = r.LastMessageColor;
	v[n++] = r.LastMessageFlags;
	v[n++] = r.LastMessageDuration;
	v[n++] = hash_buf(r.LastMessageText, sizeof(r.LastMessageText));
	v[n++] = r.IRandomCalls;
	v[n++] = r.SimIRandomCalls;
	v[n++] = r.FileReadCalls;
	v[n++] = r.FileAvailableCalls;
	v[n++] = HiddenPage.ClearCalls;
	v[n++] = MPlayerScenarios.ItemCount;
	v[n++] = MPlayerFilenum.ItemCount;
	v[n++] = MPlayerMax;
	v[n++] = hash_buf(LastMessage, sizeof(LastMessage));
}

void compare_snapshots(char const * what)
{
	static int64_t cppv[512];
	static int64_t rsv[512];
	int cn = 0;
	cpp_snapshot(cppv, cn);
	int rn = cnc_mplayer_td_snapshot(rsv, 512);
	check_eq(cn, rn, what);
	int lim = cn < rn ? cn : rn;
	for (int i = 0; i < lim; i++) {
		if (cppv[i] != rsv[i]) {
			char buf[128];
			std::snprintf(buf, sizeof(buf), "%s snapshot[%d]", what, i);
			check_eq(cppv[i], rsv[i], buf);
		} else {
			checks++;
		}
	}
}

void reset_cpp()
{
	Stub_Reset();
	CNC_File_ClearAll();
	Session.Type = GAME_NORMAL;
	Ipx.Active = 0;
	memset(&Map, 0, sizeof(Map));
	AllSurfaces.SurfacesRestored = 0;
	Keyboard = new KeyboardClass();
	memset(&VisiblePage, 0, sizeof(VisiblePage));
	VisiblePage.Width = 320;
	VisiblePage.Height = 200;
	memset(&SeenBuff, 0, sizeof(SeenBuff));
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	memset(&HidPage, 0, sizeof(HidPage));
	memset(&CCPalette, 0, sizeof(CCPalette));
}

void reset_both()
{
	reset_cpp();
	cnc_mplayer_td_reset();
	cnc_mplayer_td_file_clear();
	cnc_mplayer_td_set_seen_page(320, 200);
}

void push_keys_both(int const * keys, int count)
{
	for (int i = 0; i < count; i++) {
		Stub_PushKey(keys[i]);
		cnc_mplayer_td_push_key(keys[i]);
	}
}

void set_mainloop_both(int const * results, int count)
{
	Stub_SetMainLoopResults(results, count);
	cnc_mplayer_td_set_main_loop_results(results, count);
}

unsigned long find_seed(int first_mod4, int second_mod3)
{
	for (unsigned long seed = 0; seed < 100000; seed++) {
		unsigned long st = seed;
		st = st * 1103515245UL + 12345UL;
		if ((int)(((st >> 16) & 0x7FFF) % 4) != first_mod4) continue;
		if (second_mod3 < 0) return seed;
		st = st * 1103515245UL + 12345UL;
		if ((int)(((st >> 16) & 0x7FFF) % 3) == second_mod3) return seed;
	}
	return 0;
}

} // namespace
int main()
{
	// Constants pinned from the shipped TD headers.
	check_pinned(GAME_NORMAL, 0, "GAME_NORMAL");
	check_pinned(GAME_IPX, 3, "GAME_IPX");
	check_pinned(GAME_GLYPHX_MULTIPLAYER, 5, "GAME_GLYPHX_MULTIPLAYER");
	check_pinned(TXT_SURRENDER, 659, "TXT_SURRENDER");
	check_pinned(TXT_FROM_COMPUTER, 613, "TXT_FROM_COMPUTER");
	check_pinned(KN_RETURN, 0x100D, "KN_RETURN");
	check_pinned(KN_BUTTON, 0x8000, "KN_BUTTON");

	// Select + settings are dead/empty in TD.
	{
		reset_both();
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_td_select_game();
		check_eq((int)c, r, "select return");
		check_pinned((int)c, GAME_NORMAL, "select returns GAME_NORMAL");
		Read_MultiPlayer_Settings();
		Write_MultiPlayer_Settings();
		cnc_mplayer_td_read_settings();
		cnc_mplayer_td_write_settings();
		check_eq(StubRecord.DialogBoxCalls, 0, "select dialog calls cpp");
		compare_snapshots("select+settings dead");
	}

	// Read/Free scenario descriptions over seeded INI files.
	{
		reset_both();
		static const char ini0[] = "[Basic]\nName=Alpha Base\n";
		static const char ini2[] = "[Basic]\nName=Beta Strike\n";
		CNC_File_Put("SCEN000.INI", (const unsigned char *)ini0, sizeof(ini0) - 1);
		CNC_File_Put("SCEN002.INI", (const unsigned char *)ini2, sizeof(ini2) - 1);
		cnc_mplayer_td_file_put("SCEN000.INI", (const unsigned char *)ini0, sizeof(ini0) - 1);
		cnc_mplayer_td_file_put("SCEN002.INI", (const unsigned char *)ini2, sizeof(ini2) - 1);
		Read_Scenario_Descriptions();
		cnc_mplayer_td_read_scenarios();
		check_eq(MPlayerFilenum.ItemCount, 2, "filenum count cpp");
		check_eq(MPlayerScenarios.ItemCount, 2, "scenarios count cpp");
		check_eq(cnc_mplayer_td_filenum_count(), 2, "filenum count rs");
		check_eq(cnc_mplayer_td_scenarios_count(), 2, "scenarios count rs");
		check_eq(std::strcmp(MPlayerDescriptions[0], "Alpha Base"), 0, "desc0 cpp");
		check_eq(std::strcmp(MPlayerDescriptions[1], "Beta Strike"), 0, "desc1 cpp");
		check_eq(std::strcmp(cnc_mplayer_td_description_at(0), "Alpha Base"), 0, "desc0 rs");
		check_eq(std::strcmp(cnc_mplayer_td_description_at(1), "Beta Strike"), 0, "desc1 rs");
		check_eq(StubRecord.SetScenarioNameCalls, 102, "set-scenario-name calls cpp");
		compare_snapshots("read scenarios");
		Free_Scenario_Descriptions();
		cnc_mplayer_td_free_scenarios();
		check_eq(MPlayerScenarios.ItemCount, 0, "freed cpp");
		compare_snapshots("free scenarios");
	}

	// Computer_Message: garbled echo branch.
	{
		reset_both();
		HouseClass *h1 = HouseClass::As_Pointer(HOUSE_MULTI1);
		HouseClass *h2 = HouseClass::As_Pointer((HousesType)(HOUSE_MULTI1 + 1));
		h1->IsHuman = 1;
		h2->IsHuman = 0; h2->IsDefeated = 0; h2->RemapColor = 4;
		cnc_mplayer_td_set_house(HOUSE_MULTI1, 1, 0, 0);
		cnc_mplayer_td_set_house(HOUSE_MULTI1 + 1, 0, 0, 4);
		std::strcpy(LastMessage, "hello brave world!");
		cnc_mplayer_td_set_last_message("hello brave world!");
		unsigned long seed = find_seed(2, 1);
		CNC_MPlayer_Random_Set(seed);
		cnc_mplayer_td_set_random(seed);
		Computer_Message();
		cnc_mplayer_td_computer_message();
		check_eq(StubRecord.AddMessageCalls, 1, "garble add calls cpp");
		check_eq(StubRecord.LastMessageColor, 3, "garble color cpp");
		check_eq(StubRecord.LastMessageFlags, 0x4046, "garble flags cpp");
		compare_snapshots("computer garble");
	}

	// Computer_Message: canned branch.
	{
		reset_both();
		HouseClass *h1 = HouseClass::As_Pointer(HOUSE_MULTI1);
		h1->IsHuman = 0; h1->IsDefeated = 0; h1->RemapColor = 0;
		cnc_mplayer_td_set_house(HOUSE_MULTI1, 0, 0, 0);
		std::strcpy(LastMessage, "ignored");
		cnc_mplayer_td_set_last_message("ignored");
		unsigned long seed = find_seed(0, -1);
		CNC_MPlayer_Random_Set(seed);
		cnc_mplayer_td_set_random(seed);
		Computer_Message();
		cnc_mplayer_td_computer_message();
		check_eq(StubRecord.AddMessageCalls, 1, "canned add calls cpp");
		check_eq(StubRecord.LastMessageColor, 5, "canned color cpp");
		compare_snapshots("computer canned");
	}

	// Computer_Message: no computer house.
	{
		reset_both();
		for (int h = 0; h < 6; h++) {
			HouseClass *hp = HouseClass::As_Pointer((HousesType)(HOUSE_MULTI1 + h));
			hp->IsHuman = 1;
			cnc_mplayer_td_set_house(HOUSE_MULTI1 + h, 1, 0, 0);
		}
		Computer_Message();
		cnc_mplayer_td_computer_message();
		check_eq(StubRecord.AddMessageCalls, 0, "none add calls cpp");
		compare_snapshots("computer none");
	}

	// Surrender_Dialog: OK button.
	{
		reset_both();
		int ml[] = {0};
		set_mainloop_both(ml, 1);
		push_keys_both((int const []){ 100 | KN_BUTTON }, 1);
		int c = Surrender_Dialog();
		int r = cnc_mplayer_td_surrender_dialog();
		check_eq(c, r, "surrender ok return");
		check_pinned(c, 1, "OK returns 1");
		check_eq(StubRecord.LastDialogW, 170, "surrender dialog width");
		check_eq(StubRecord.LastDialogH, 53, "surrender dialog height");
		compare_snapshots("surrender ok");
	}

	// Surrender_Dialog: ESC.
	{
		reset_both();
		int ml[] = {0};
		set_mainloop_both(ml, 1);
		push_keys_both((int const []){ KN_ESC }, 1);
		int c = Surrender_Dialog();
		int r = cnc_mplayer_td_surrender_dialog();
		check_eq(c, r, "surrender esc return");
		check_pinned(c, 0, "ESC returns 0");
		compare_snapshots("surrender esc");
	}

	std::printf("mplayer_td_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
