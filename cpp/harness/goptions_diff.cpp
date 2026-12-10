// Differential harness for the Red Alert game options dialog
// (`REDALERT/GOPTIONS.CPP`).
//
// The C++ side is the shipped `GameOptionsClass::Process` /
// `Adjust_Variables_For_Resolution` over the closure stub; the Rust side is
// `rust/cnc_goptions`. Both are driven with the same session type, player
// list, scenario strings, screen size and scripted input queue, and both
// record every window call, button creation, tail link, redraw visit, turn
// and sub-dialog call. The harness checks the two records word by word,
// then pins the shipped arithmetic on the C++ side:
//
//   Adjust (SeenBuff 320x200, RESFACTOR 2): OptionWidth 448, OptionHeight
//     200, OptionX -64, OptionY 0, ButtonWidth 260, OButtonHeight 18,
//     CaptionYPos 10, ButtonY 42, Border1Len 144, Border2Len 32,
//     ButtonResumeY 162;
//   NORMAL builds seven buttons (load/save/delete/game/quit/resume/restate),
//     INTERNET four (delete-as-resign/game/quit/resume), SKIRMISH three
//     (game/quit/resume);
//   KN_DOWN/KN_UP cycle the turned-on button, KN_RETURN activates it,
//     BUTTON_RESUME|KN_BUTTON and KN_ESC end through Save_Settings;
//   restate plays the brief movie and fades through the palettes unless the
//     restate dialog says otherwise.
//
// The record layout is repeated verbatim from `goptionsstub.h`; the Rust
// recorder layout is the generated `CNC_GOptions_Record` in that crate.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#define protected public
#define private public
#include "goptions.h"
#undef private
#undef protected

extern bool RedrawOptionsMenu;

extern "C" const CNC_GOptions_Record *CNC_GOptions_Record_Get(void);
extern "C" void CNC_GOptions_Record_Reset(void);
extern "C" void CNC_GOptions_Input_Push(int key);
extern "C" void CNC_GOptions_MainLoop_Set(int result);
extern "C" void CNC_GOptions_LoadResult_Set(int result);
extern "C" void CNC_GOptions_Restate_Set(int result);
extern "C" void CNC_GOptions_Surrender_Set(int result);
extern "C" void CNC_GOptions_MessageBox_Set(int result);
extern "C" void CNC_GOptions_Session_Set(int type);
extern "C" void CNC_GOptions_Players_Set(int count);
extern "C" void CNC_GOptions_Player_Set(int index, int id, int defeated);
extern "C" void CNC_GOptions_Scen_Set(const char * scenario, const char * brief);
extern "C" void CNC_GOptions_Seen_Set(int width, int height);
extern "C" void CNC_GOptions_Surfaces_Set(int restored);
extern "C" void CNC_GOptions_Flags_Set(int breakout, int restarts);
extern "C" int CNC_GOptions_Breakout_Get(void);
extern "C" int CNC_GOptions_Restarts_Get(void);

extern "C" {
void *cnc_goptions_create(void);
void cnc_goptions_destroy(void *options);
void cnc_goptions_process(void *options);
void cnc_goptions_adjust(void *options);
void cnc_goptions_fields(const void *options, int *out);
const CNC_GOptions_Record *cnc_goptions_record(void);
void cnc_goptions_record_reset(void);
void cnc_goptions_push_input(int key);
void cnc_goptions_set_main_loop(int result);
void cnc_goptions_set_load_result(int result);
void cnc_goptions_set_restate(int result);
void cnc_goptions_set_surrender(int result);
void cnc_goptions_set_message_box(int result);
void cnc_goptions_set_session_type(int type);
void cnc_goptions_set_players(int count);
void cnc_goptions_set_player(int index, int id, int defeated);
void cnc_goptions_set_scen(char *scenario, char *brief);
void cnc_goptions_set_seen(int width, int height);
void cnc_goptions_set_surfaces(int restored);
void cnc_goptions_set_flags(int breakout, int restarts);
int cnc_goptions_breakout_get(void);
int cnc_goptions_restarts_get(void);
int cnc_goptions_redraw_get(void);
void cnc_goptions_redraw_set(int value);
void cnc_goptions_init_globals(void);
}

namespace {

const int KN_ESC_V = 0x1B;
const int KN_RETURN_V = 0x0D;
const int KN_UP_V = 0x26;
const int KN_DOWN_V = 0x28;
const int KN_BUTTON_V = 0x8000;

const int BUTTON_LOAD_V = 1;
const int BUTTON_SAVE_V = 2;
const int BUTTON_DELETE_V = 3;
const int BUTTON_GAME_V = 4;
const int BUTTON_QUIT_V = 5;
const int BUTTON_RESUME_V = 6;
const int BUTTON_RESTATE_V = 7;

int checks = 0;
int failures = 0;

void expect_int(char const *what, int index, int actual, int expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s[%d]: got %d, expected %d\n", what, index, actual,
			expected);
	}
}

void expect_fields(char const *what, int const *actual, int const *expected, int count)
{
	for (int i = 0; i < count; i++) {
		expect_int(what, i, actual[i], expected[i]);
	}
}

void compare_records(char const *scenario, CNC_GOptions_Record const *cpp_rec,
	CNC_GOptions_Record const *rust_rec)
{
	++checks;
	if (std::memcmp(cpp_rec, rust_rec, sizeof(CNC_GOptions_Record)) != 0) {
		++failures;
		std::printf("FAIL %s: records differ\n", scenario);
		int const *a = reinterpret_cast<int const *>(cpp_rec);
		int const *b = reinterpret_cast<int const *>(rust_rec);
		int words = (int)(sizeof(CNC_GOptions_Record) / sizeof(int));
		for (int i = 0; i < words; i++) {
			if (a[i] != b[i]) {
				std::printf("  word %d: cpp %d rust %d\n", i, a[i], b[i]);
			}
		}
	}
}

char ScenarioBuf[] = "SCENARIO.INI";
char BriefBuf[] = "MOVIE.VQA";

struct Side {
	bool rust;
};

void reset_side(Side side)
{
	if (side.rust) {
		cnc_goptions_record_reset();
		cnc_goptions_set_flags(0, 0);
		cnc_goptions_redraw_set(0);
		cnc_goptions_set_load_result(0);
		cnc_goptions_set_restate(0);
		cnc_goptions_set_surrender(0);
		cnc_goptions_set_message_box(0);
		cnc_goptions_set_main_loop(0);
		cnc_goptions_set_surfaces(0);
	} else {
		CNC_GOptions_Record_Reset();
		CNC_GOptions_Flags_Set(0, 0);
		RedrawOptionsMenu = false;
		CNC_GOptions_LoadResult_Set(0);
		CNC_GOptions_Restate_Set(0);
		CNC_GOptions_Surrender_Set(0);
		CNC_GOptions_MessageBox_Set(0);
		CNC_GOptions_MainLoop_Set(0);
		CNC_GOptions_Surfaces_Set(0);
	}
}

void setup_side(Side side, int session_type, int seen_w, int seen_h)
{
	if (side.rust) {
		cnc_goptions_set_session_type(session_type);
		cnc_goptions_set_players(2);
		cnc_goptions_set_player(0, 10, 0);
		cnc_goptions_set_player(1, 11, 0);
		cnc_goptions_set_scen(ScenarioBuf, BriefBuf);
		cnc_goptions_set_seen(seen_w, seen_h);
	} else {
		CNC_GOptions_Session_Set(session_type);
		CNC_GOptions_Players_Set(2);
		CNC_GOptions_Player_Set(0, 10, 0);
		CNC_GOptions_Player_Set(1, 11, 0);
		CNC_GOptions_Scen_Set(ScenarioBuf, BriefBuf);
		CNC_GOptions_Seen_Set(seen_w, seen_h);
	}
}

void push_side(Side side, int key)
{
	if (side.rust) {
		cnc_goptions_push_input(key);
	} else {
		CNC_GOptions_Input_Push(key);
	}
}

CNC_GOptions_Record const *record_of(Side side)
{
	return side.rust ? cnc_goptions_record() : CNC_GOptions_Record_Get();
}

int breakout_of(Side side)
{
	return side.rust ? cnc_goptions_breakout_get() : CNC_GOptions_Breakout_Get();
}

int restarts_of(Side side)
{
	return side.rust ? cnc_goptions_restarts_get() : CNC_GOptions_Restarts_Get();
}

int redraw_of(Side side)
{
	return side.rust ? cnc_goptions_redraw_get() : (RedrawOptionsMenu ? 1 : 0);
}

// Run one scenario on both sides; returns the C++ record for pin checks.
CNC_GOptions_Record const *run_scenario(char const *name, int session_type,
	std::vector<int> const &inputs, int seen_w, int seen_h)
{
	Side cpp_side{false};
	Side rust_side{true};

	reset_side(cpp_side);
	reset_side(rust_side);
	setup_side(cpp_side, session_type, seen_w, seen_h);
	setup_side(rust_side, session_type, seen_w, seen_h);
	for (int key : inputs) {
		push_side(cpp_side, key);
		push_side(rust_side, key);
	}

	GameOptionsClass *cpp_obj = new GameOptionsClass();
	cpp_obj->Adjust_Variables_For_Resolution();
	cpp_obj->Process();
	int cpp_fields[11];
	cpp_fields[0] = cpp_obj->OptionWidth;
	cpp_fields[1] = cpp_obj->OptionHeight;
	cpp_fields[2] = cpp_obj->OptionX;
	cpp_fields[3] = cpp_obj->OptionY;
	cpp_fields[4] = cpp_obj->ButtonWidth;
	cpp_fields[5] = cpp_obj->OButtonHeight;
	cpp_fields[6] = cpp_obj->CaptionYPos;
	cpp_fields[7] = cpp_obj->ButtonY;
	cpp_fields[8] = cpp_obj->Border1Len;
	cpp_fields[9] = cpp_obj->Border2Len;
	cpp_fields[10] = cpp_obj->ButtonResumeY;

	void *rust_obj = cnc_goptions_create();
	cnc_goptions_adjust(rust_obj);
	cnc_goptions_process(rust_obj);
	int rust_fields[11];
	cnc_goptions_fields(rust_obj, rust_fields);

	expect_fields(name, rust_fields, cpp_fields, 11);
	compare_records(name, record_of(cpp_side), record_of(rust_side));
	expect_int(name, 1000, breakout_of(rust_side), breakout_of(cpp_side));
	expect_int(name, 1001, restarts_of(rust_side), restarts_of(cpp_side));
	expect_int(name, 1002, redraw_of(rust_side), redraw_of(cpp_side));

	delete cpp_obj;
	cnc_goptions_destroy(rust_obj);
	return record_of(cpp_side);
}

} // namespace

int main()
{
	cnc_goptions_init_globals();

	// Adjust_Variables_For_Resolution at 320x200 and 640x400 (RESFACTOR 2).
	{
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		int const expected[11] = {448, 200, -64, 0, 260, 18, 10, 42, 144, 32, 162};
		int actual[11] = {o->OptionWidth, o->OptionHeight, o->OptionX, o->OptionY,
			o->ButtonWidth, o->OButtonHeight, o->CaptionYPos, o->ButtonY,
			o->Border1Len, o->Border2Len, o->ButtonResumeY};
		expect_fields("adjust320", actual, expected, 11);
		delete o;
	}
	{
		Side cpp_side{false};
		reset_side(cpp_side);
		setup_side(cpp_side, 0, 640, 400);
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		expect_int("adjust640", 2, o->OptionX, 96);
		expect_int("adjust640", 3, o->OptionY, 100);
		delete o;
	}

	// NORMAL: down/up cycling, then resume through Save_Settings.
	{
		CNC_GOptions_Record const *r = run_scenario("normal-resume", 0,
			{KN_DOWN_V, KN_UP_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200);
		expect_int("normal.buttons", 0, r->ButtonCreations, 7);
		int const ids[7] = {1, 2, 3, 4, 5, 6, 7};
		int const texts[7] = {35, 36, 37, 41, 45, 43, 293};
		for (int i = 0; i < 7; i++) {
			expect_int("normal.button-id", i, r->Buttons[i].id, ids[i]);
			expect_int("normal.button-text", i, r->Buttons[i].text, texts[i]);
			expect_int("normal.button-style", i, r->Buttons[i].style, 0x0116);
		}
		expect_int("normal", 0, r->AddTailCalls, 8);
		expect_int("normal", 1, r->DrawAllCalls, 1);
		expect_int("normal", 2, r->VisitCalls, 9);
		expect_int("normal", 3, r->InputCalls, 3);
		expect_int("normal", 4, r->CallBacks, 3);
		expect_int("normal", 5, r->SaveSettingsCalls, 1);
		expect_int("normal", 6, r->KeyboardClearCalls, 2);
		expect_int("normal", 7, r->DeleteListCount, 9);
		expect_int("normal", 8, r->FancyCalls, 1);
		expect_int("normal", 9, r->FancyForeIsScheme, 1);
		expect_int("normal", 10, r->FancyFlag, 0x0116);
		expect_int("normal", 11, r->CaptionID, 47);
		expect_int("normal", 12, r->HiliteTabID, 0);
		int const turn_on[4] = {6, 7, 6, 6};
		int const turn_off[4] = {6, 7, 6, 6};
		for (int i = 0; i < 4; i++) {
			expect_int("normal.turnon", i, r->TurnOnIDs[i], turn_on[i]);
			expect_int("normal.turnoff", i, r->TurnOffIDs[i], turn_off[i]);
		}
	}

	// INTERNET: four buttons (delete becomes resign), quit via surrender.
	{
		Side cpp_side{false};
		reset_side(cpp_side);
		setup_side(cpp_side, 4, 320, 200);
		CNC_GOptions_Surrender_Set(1);
		Side rust_side{true};
		reset_side(rust_side);
		setup_side(rust_side, 4, 320, 200);
		cnc_goptions_set_surrender(1);
		push_side(cpp_side, BUTTON_QUIT_V | KN_BUTTON_V);
		push_side(rust_side, BUTTON_QUIT_V | KN_BUTTON_V);
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		o->Process();
		void *ro = cnc_goptions_create();
		cnc_goptions_adjust(ro);
		cnc_goptions_process(ro);
		compare_records("internet-quit", record_of(cpp_side), record_of(rust_side));
		CNC_GOptions_Record const *r = record_of(cpp_side);
		expect_int("internet.buttons", 0, r->ButtonCreations, 4);
		int const ids[4] = {3, 4, 5, 6};
		int const texts[4] = {327, 41, 45, 43};
		for (int i = 0; i < 4; i++) {
			expect_int("internet.button-id", i, r->Buttons[i].id, ids[i]);
			expect_int("internet.button-text", i, r->Buttons[i].text, texts[i]);
		}
		expect_int("internet", 0, r->SurrenderCalls, 1);
		expect_int("internet", 1, r->SurrenderArgs[0], 159);
		expect_int("internet", 2, r->QueueExitCalls, 1);
		expect_int("internet", 3, r->MainLoopCalls, 1);
		expect_int("internet", 4, r->CallBacks, 0);
		expect_int("internet", 5, r->DeleteListCount, 6);
		delete o;
		cnc_goptions_destroy(ro);
	}

	// SKIRMISH: KN_DOWN wraps past the missing buttons to GAME, KN_RETURN
	// activates it, then resume ends the dialog.
	{
		CNC_GOptions_Record const *r = run_scenario("skirmish-game", 5,
			{KN_DOWN_V, KN_RETURN_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200);
		expect_int("skirmish.buttons", 0, r->ButtonCreations, 3);
		expect_int("skirmish", 0, r->GameControlsCalls, 1);
		expect_int("skirmish", 1, r->SaveSettingsCalls, 1);
	}

	// LOAD with a false result continues; resume then ends.
	{
		CNC_GOptions_Record const *r = run_scenario("load-false", 0,
			{BUTTON_LOAD_V | KN_BUTTON_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200);
		expect_int("load", 0, r->LoadProcessCalls, 1);
		expect_int("load", 1, r->LoadModes[0], 1);
		expect_int("load", 2, r->DrawAllCalls, 2);
	}

	// SAVE and DELETE in NORMAL go through the load dialog modes.
	{
		CNC_GOptions_Record const *r = run_scenario("save-normal", 0,
			{BUTTON_SAVE_V | KN_BUTTON_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200);
		expect_int("save", 0, r->LoadProcessCalls, 1);
		expect_int("save", 1, r->LoadModes[0], 2);
	}
	{
		CNC_GOptions_Record const *r = run_scenario("delete-normal", 0,
			{BUTTON_DELETE_V | KN_BUTTON_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200);
		expect_int("delete", 0, r->LoadProcessCalls, 1);
		expect_int("delete", 1, r->LoadModes[0], 3);
	}

	// QUIT in NORMAL: message box 1 (abort) redraws and continues.
	{
		Side cpp_side{false};
		reset_side(cpp_side);
		setup_side(cpp_side, 0, 320, 200);
		CNC_GOptions_MessageBox_Set(1);
		Side rust_side{true};
		reset_side(rust_side);
		setup_side(rust_side, 0, 320, 200);
		cnc_goptions_set_message_box(1);
		push_side(cpp_side, BUTTON_QUIT_V | KN_BUTTON_V);
		push_side(rust_side, BUTTON_QUIT_V | KN_BUTTON_V);
		push_side(cpp_side, BUTTON_RESUME_V | KN_BUTTON_V);
		push_side(rust_side, BUTTON_RESUME_V | KN_BUTTON_V);
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		o->Process();
		void *ro = cnc_goptions_create();
		cnc_goptions_adjust(ro);
		cnc_goptions_process(ro);
		compare_records("quit-abort", record_of(cpp_side), record_of(rust_side));
		CNC_GOptions_Record const *r = record_of(cpp_side);
		expect_int("quit-abort", 0, r->MessageBoxCalls, 1);
		expect_int("quit-abort", 1, r->MBArgs0, 159);
		expect_int("quit-abort", 2, r->MBArgs1, 354);
		expect_int("quit-abort", 3, r->MBArgs2, 19);
		expect_int("quit-abort", 4, r->MBArgs3, 355);
		expect_int("quit-abort", 5, r->QueueExitCalls, 0);
		expect_int("quit-abort", 6, r->DrawAllCalls, 2);
		delete o;
		cnc_goptions_destroy(ro);
	}

	// QUIT in NORMAL: message box 2 (restart) sets PlayerRestarts and ends.
	{
		Side cpp_side{false};
		reset_side(cpp_side);
		setup_side(cpp_side, 0, 320, 200);
		CNC_GOptions_MessageBox_Set(2);
		Side rust_side{true};
		reset_side(rust_side);
		setup_side(rust_side, 0, 320, 200);
		cnc_goptions_set_message_box(2);
		push_side(cpp_side, BUTTON_QUIT_V | KN_BUTTON_V);
		push_side(rust_side, BUTTON_QUIT_V | KN_BUTTON_V);
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		o->Process();
		void *ro = cnc_goptions_create();
		cnc_goptions_adjust(ro);
		cnc_goptions_process(ro);
		compare_records("quit-restart", record_of(cpp_side), record_of(rust_side));
		expect_int("quit-restart", 0, restarts_of(cpp_side), 1);
		expect_int("quit-restart", 1, restarts_of(rust_side), 1);
		delete o;
		cnc_goptions_destroy(ro);
	}

	// RESTATE with a false result: brief movie, palette fade, theme song.
	{
		CNC_GOptions_Record const *r = run_scenario("restate-movie", 0,
			{BUTTON_RESTATE_V | KN_BUTTON_V}, 320, 200);
		expect_int("restate", 0, r->RestateCalls, 1);
		expect_int("restate", 1, r->RestateScenIsSet, 1);
		expect_int("restate", 2, r->RestateText1, 299);
		expect_int("restate", 3, r->RestateText2, 43);
		expect_int("restate", 4, r->PlayMovieCalls, 1);
		expect_int("restate", 5, r->PlayMovieArgIsBrief, 1);
		expect_int("restate", 6, r->PaletteAdjustCalls, 2);
		expect_int("restate", 7, r->PaletteAdjustArgs[0], 8);
		expect_int("restate", 8, r->PaletteAdjustWithPal[0], 1);
		expect_int("restate", 9, r->PaletteAdjustArgs[1], 255);
		expect_int("restate", 10, r->PaletteSetCalls, 3);
		expect_int("restate", 11, r->PaletteSetWhich[0], 0);
		expect_int("restate", 12, r->PaletteSetWhich[2], 2);
		expect_int("restate", 13, r->ThemeSongCalls, 1);
		expect_int("restate", 14, r->ThemeSongLast, -2);
		expect_int("restate", 15, r->MapRedrawCalls, 3);
		expect_int("restate", 16, r->MapRenderCalls, 2);
	}

	// RESTATE with a true result: no movie, no theme, still ends.
	{
		Side cpp_side{false};
		reset_side(cpp_side);
		setup_side(cpp_side, 0, 320, 200);
		CNC_GOptions_Restate_Set(1);
		Side rust_side{true};
		reset_side(rust_side);
		setup_side(rust_side, 0, 320, 200);
		cnc_goptions_set_restate(1);
		push_side(cpp_side, BUTTON_RESTATE_V | KN_BUTTON_V);
		push_side(rust_side, BUTTON_RESTATE_V | KN_BUTTON_V);
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		o->Process();
		void *ro = cnc_goptions_create();
		cnc_goptions_adjust(ro);
		cnc_goptions_process(ro);
		compare_records("restate-skip", record_of(cpp_side), record_of(rust_side));
		CNC_GOptions_Record const *r = record_of(cpp_side);
		expect_int("restate-skip", 0, r->PlayMovieCalls, 0);
		expect_int("restate-skip", 1, r->ThemeSongCalls, 0);
		expect_int("restate-skip", 2, r->PaletteSetCalls, 3);
		delete o;
		cnc_goptions_destroy(ro);
	}

	// KN_ESC ends through the resume path; an empty queue defaults to it.
	{
		CNC_GOptions_Record const *r = run_scenario("escape", 0, {KN_ESC_V}, 320, 200);
		expect_int("escape", 0, r->SaveSettingsCalls, 1);
		expect_int("escape", 1, r->InputKeys[0], KN_ESC_V);
	}
	{
		CNC_GOptions_Record const *r = run_scenario("empty-queue", 0, {}, 320, 200);
		expect_int("empty", 0, r->SaveSettingsCalls, 1);
		expect_int("empty", 1, r->InputKeys[0], KN_ESC_V);
	}

	std::printf("goptions_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
