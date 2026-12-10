// Differential harness for the Tiberian Dawn game options dialog
// (`TIBERIANDAWN/GOPTIONS.CPP`, including its own `Draw_Caption`).
//
// The C++ side is the shipped `GameOptionsClass::Process` /
// `Adjust_Variables_For_Resolution` / `Draw_Caption` over the closure stub;
// the Rust side is `rust/cnc_goptions_td`. Both are driven with the same
// game type, scenario strings, screen size, window list and scripted input
// queue, and both record every window call, button creation, tail link,
// redraw visit, turn, shape/line draw and sub-dialog call. The harness
// checks the two records word by word, then pins the shipped arithmetic on
// the C++ side:
//
//   Adjust at SeenBuff 320x200 (factor 1): OptionWidth 224, OptionHeight
//     100, OptionX 48, OptionY 50, ButtonWidth 130, OButtonHeight 9,
//     CaptionYPos 5, ButtonY 21, Border1Len 72, Border2Len 16,
//     ButtonResumeY 85; at 640x400 (factor 2) the values double except
//     ButtonResumeY 170;
//   NORMAL builds seven buttons, INTERNET four (delete becomes resign);
//   KN_DOWN/KN_UP wrap by the Tiberian Dawn rules, KN_RETURN activates the
//     current button, BUTTON_RESUME|KN_BUTTON and KN_ESC end the dialog
//     (with no Save_Settings call in this build);
//   restate checks `<brief>.VQA` availability, plays brief or action movie,
//     and fades through two palette memsets;
//   Draw_Caption picks filigree frames 2/3 (controls), 4/5 (delete), 0/1
//     (dialog), 6/7 (serial), 8/9 (phone), 10/11 (visual), 12/13 (network),
//     14/15 (join network), 16/17 (sound) at (x+12, y+11) and (x+w-14, y+11).
//
// The record layout is `CNC_GOptions_Record` from `goptionsstub.h`; the Rust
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

extern "C" const CNC_GOptions_Record *CNC_GOptions_Record_Get(void);
extern "C" void CNC_GOptions_Record_Reset(void);
extern "C" void CNC_GOptions_Input_Push(int key);
extern "C" void CNC_GOptions_MainLoop_Set(int result);
extern "C" void CNC_GOptions_LoadResult_Set(int result);
extern "C" void CNC_GOptions_Restate_Set(int result);
extern "C" void CNC_GOptions_Surrender_Set(int result);
extern "C" void CNC_GOptions_MessageBox_Set(int result);
extern "C" void CNC_GOptions_Confirmation_Set(int result);
extern "C" void CNC_GOptions_FileAvailable_Set(int result);
extern "C" void CNC_GOptions_VersionNumber_Set(int result);
extern "C" void CNC_GOptions_Game_Set(int type);
extern "C" void CNC_GOptions_Scen_Set(const char * scenario, const char * brief,
	const char * action, const char * version_text);
extern "C" void CNC_GOptions_Seen_Set(int width, int height);
extern "C" void CNC_GOptions_Window_Set(int window, int x, int y, int w, int h);
extern "C" void CNC_GOptions_Surfaces_Set(int restored);
extern "C" void CNC_GOptions_Flags_Set(int breakout, int restarts);
extern "C" int CNC_GOptions_Breakout_Get(void);
extern "C" int CNC_GOptions_Restarts_Get(void);

extern "C" {
void *cnc_goptions_td_create(void);
void cnc_goptions_td_destroy(void *options);
void cnc_goptions_td_process(void *options);
void cnc_goptions_td_adjust(void *options);
void cnc_goptions_td_fields(const void *options, int *out);
void cnc_goptions_td_draw_caption(int text, int x, int y, int w);
unsigned char *cnc_goptions_td_black_palette(void);
const CNC_GOptions_Record *cnc_goptions_td_record(void);
void cnc_goptions_td_record_reset(void);
void cnc_goptions_td_push_input(int key);
void cnc_goptions_td_set_main_loop(int result);
void cnc_goptions_td_set_load_result(int result);
void cnc_goptions_td_set_restate(int result);
void cnc_goptions_td_set_surrender(int result);
void cnc_goptions_td_set_message_box(int result);
void cnc_goptions_td_set_confirmation(int result);
void cnc_goptions_td_set_file_available(int result);
void cnc_goptions_td_set_version_number(int result);
void cnc_goptions_td_set_game(int type);
void cnc_goptions_td_set_scen(char *scenario, char *brief, char *action,
	char *version_text);
void cnc_goptions_td_set_seen(int width, int height);
void cnc_goptions_td_set_window(int window, int x, int y, int w, int h);
void cnc_goptions_td_set_surfaces(int restored);
void cnc_goptions_td_set_flags(int breakout, int restarts);
int cnc_goptions_td_breakout_get(void);
int cnc_goptions_td_restarts_get(void);
void cnc_goptions_td_init_globals(void);
}

namespace {

const int KN_ESC_V = 0x101B;
const int KN_RETURN_V = 0x100D;
const int KN_UP_V = 0x1026;
const int KN_DOWN_V = 0x1028;
const int KN_BUTTON_V = 0x8000;

const int BUTTON_LOAD_V = 1;
const int BUTTON_SAVE_V = 2;
const int BUTTON_DELETE_V = 3;
const int BUTTON_QUIT_V = 5;
const int BUTTON_RESUME_V = 6;
const int BUTTON_RESTATE_V = 7;

const int GAME_NORMAL_V = 0;
const int GAME_INTERNET_V = 4;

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
char ActionBuf[] = "ACTION.VQA";
char VersionBuf[] = "TD-1.0";

struct Script {
	int surrender;
	int message_box;
	int confirmation;
	int restate;
	int file_available;
	int load_result;
	int version_number;
	int main_loop;
};

struct Side {
	bool rust;
};

void reset_side(Side side)
{
	if (side.rust) {
		cnc_goptions_td_record_reset();
		cnc_goptions_td_set_flags(0, 0);
		cnc_goptions_td_set_load_result(0);
		cnc_goptions_td_set_restate(0);
		cnc_goptions_td_set_surrender(0);
		cnc_goptions_td_set_message_box(0);
		cnc_goptions_td_set_confirmation(0);
		cnc_goptions_td_set_file_available(0);
		cnc_goptions_td_set_version_number(7);
		cnc_goptions_td_set_main_loop(0);
		cnc_goptions_td_set_surfaces(0);
	} else {
		CNC_GOptions_Record_Reset();
		CNC_GOptions_Flags_Set(0, 0);
		CNC_GOptions_LoadResult_Set(0);
		CNC_GOptions_Restate_Set(0);
		CNC_GOptions_Surrender_Set(0);
		CNC_GOptions_MessageBox_Set(0);
		CNC_GOptions_Confirmation_Set(0);
		CNC_GOptions_FileAvailable_Set(0);
		CNC_GOptions_VersionNumber_Set(7);
		CNC_GOptions_MainLoop_Set(0);
		CNC_GOptions_Surfaces_Set(0);
	}
}

void setup_side(Side side, int game_type, int seen_w, int seen_h, Script const &script)
{
	if (side.rust) {
		cnc_goptions_td_set_game(game_type);
		cnc_goptions_td_set_scen(ScenarioBuf, BriefBuf, ActionBuf, VersionBuf);
		cnc_goptions_td_set_seen(seen_w, seen_h);
		cnc_goptions_td_set_window(5, 10, 20, 30, 40);
		cnc_goptions_td_set_surrender(script.surrender);
		cnc_goptions_td_set_message_box(script.message_box);
		cnc_goptions_td_set_confirmation(script.confirmation);
		cnc_goptions_td_set_restate(script.restate);
		cnc_goptions_td_set_file_available(script.file_available);
		cnc_goptions_td_set_load_result(script.load_result);
		cnc_goptions_td_set_version_number(script.version_number);
		cnc_goptions_td_set_main_loop(script.main_loop);
	} else {
		CNC_GOptions_Game_Set(game_type);
		CNC_GOptions_Scen_Set(ScenarioBuf, BriefBuf, ActionBuf, VersionBuf);
		CNC_GOptions_Seen_Set(seen_w, seen_h);
		CNC_GOptions_Window_Set(5, 10, 20, 30, 40);
		CNC_GOptions_Surrender_Set(script.surrender);
		CNC_GOptions_MessageBox_Set(script.message_box);
		CNC_GOptions_Confirmation_Set(script.confirmation);
		CNC_GOptions_Restate_Set(script.restate);
		CNC_GOptions_FileAvailable_Set(script.file_available);
		CNC_GOptions_LoadResult_Set(script.load_result);
		CNC_GOptions_VersionNumber_Set(script.version_number);
		CNC_GOptions_MainLoop_Set(script.main_loop);
	}
}

void push_side(Side side, int key)
{
	if (side.rust) {
		cnc_goptions_td_push_input(key);
	} else {
		CNC_GOptions_Input_Push(key);
	}
}

CNC_GOptions_Record const *record_of(Side side)
{
	return side.rust ? cnc_goptions_td_record() : CNC_GOptions_Record_Get();
}

int breakout_of(Side side)
{
	return side.rust ? cnc_goptions_td_breakout_get() : CNC_GOptions_Breakout_Get();
}

int restarts_of(Side side)
{
	return side.rust ? cnc_goptions_td_restarts_get() : CNC_GOptions_Restarts_Get();
}

CNC_GOptions_Record const *run_scenario(char const *name, int game_type,
	std::vector<int> const &inputs, int seen_w, int seen_h, Script const &script)
{
	Side cpp_side{false};
	Side rust_side{true};

	reset_side(cpp_side);
	reset_side(rust_side);
	setup_side(cpp_side, game_type, seen_w, seen_h, script);
	setup_side(rust_side, game_type, seen_w, seen_h, script);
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

	void *rust_obj = cnc_goptions_td_create();
	cnc_goptions_td_adjust(rust_obj);
	cnc_goptions_td_process(rust_obj);
	int rust_fields[11];
	cnc_goptions_td_fields(rust_obj, rust_fields);

	expect_fields(name, rust_fields, cpp_fields, 11);
	compare_records(name, record_of(cpp_side), record_of(rust_side));
	expect_int(name, 1000, breakout_of(rust_side), breakout_of(cpp_side));
	expect_int(name, 1001, restarts_of(rust_side), restarts_of(cpp_side));

	// The palette buffer ends fully zeroed on both sides (the restate fade
	// writes 0x01 then 0x00 over all 768 bytes).
	{
		unsigned char const *a = BlackPalette;
		unsigned char const *b = cnc_goptions_td_black_palette();
		++checks;
		if (std::memcmp(a, b, 768) != 0) {
			++failures;
			std::printf("FAIL %s: black palette buffers differ\n", name);
		}
	}

	delete cpp_obj;
	cnc_goptions_td_destroy(rust_obj);
	return record_of(cpp_side);
}

} // namespace

int main()
{
	cnc_goptions_td_init_globals();
	Script none{0, 0, 0, 0, 0, 0, 7, 0};

	// Adjust_Variables_For_Resolution at 320x200 (factor 1) and 640x400 (2).
	{
		Side cpp_side{false};
		reset_side(cpp_side);
		setup_side(cpp_side, GAME_NORMAL_V, 320, 200, none);
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		int const expected[11] = {224, 100, 48, 50, 130, 9, 5, 21, 72, 16, 85};
		int actual[11] = {o->OptionWidth, o->OptionHeight, o->OptionX, o->OptionY,
			o->ButtonWidth, o->OButtonHeight, o->CaptionYPos, o->ButtonY,
			o->Border1Len, o->Border2Len, o->ButtonResumeY};
		expect_fields("adjust320", actual, expected, 11);
		delete o;
	}
	{
		Side cpp_side{false};
		reset_side(cpp_side);
		setup_side(cpp_side, GAME_NORMAL_V, 640, 400, none);
		GameOptionsClass *o = new GameOptionsClass();
		o->Adjust_Variables_For_Resolution();
		expect_int("adjust640", 2, o->OptionX, 96);
		expect_int("adjust640", 3, o->OptionY, 100);
		expect_int("adjust640", 10, o->ButtonResumeY, 170);
		delete o;
	}

	// Draw_Caption filigree selection and underline, direct calls.
	{
		struct Case {
			int text;
			int frame;
		};
		Case const cases[] = {
			{65, 2}, {59, 2}, {53, 4}, {54, 4}, {55, 4}, {0, 0}, {251, 0},
			{250, 0}, {303, 0}, {315, 6}, {318, 6}, {307, 8}, {319, 8},
			{326, 8}, {254, 14}, {279, 12}, {62, 10}, {60, 16}, {999, 0},
		};
		for (Case const &c : cases) {
			Side cpp_side{false};
			Side rust_side{true};
			reset_side(cpp_side);
			reset_side(rust_side);
			setup_side(cpp_side, GAME_NORMAL_V, 320, 200, none);
			setup_side(rust_side, GAME_NORMAL_V, 320, 200, none);
			Draw_Caption(c.text, 48, 50, 224);
			cnc_goptions_td_draw_caption(c.text, 48, 50, 224);
			compare_records("draw-caption", record_of(cpp_side), record_of(rust_side));
			CNC_GOptions_Record const *r = record_of(cpp_side);
			expect_int("caption.frame", c.text, r->Shapes[0].frame, c.frame);
			expect_int("caption.frame1", c.text, r->Shapes[1].frame, c.frame + 1);
			expect_int("caption.x0", c.text, r->Shapes[0].x, 60);
			expect_int("caption.x1", c.text, r->Shapes[1].x, 48 + 224 - 14);
			expect_int("caption.calls", c.text, r->ShapeCalls, 2);
			expect_int("caption.mix", c.text, r->MixRetrieveCalls, 2);
			expect_int("caption.mixopt", c.text, r->MixLastIsOptions, 1);
			if (c.text != 0) {
				expect_int("caption.fancy", c.text, r->FancyCalls, 1);
				expect_int("caption.fancyfore", c.text, r->FancyFore, 3);
				expect_int("caption.line", c.text, r->DrawLineCalls, 1);
				expect_int("caption.linecolor", c.text, r->DrawLineColor, 3);
				expect_int("caption.liney", c.text, r->DrawLineY0, 50 + 8 + 2 + 5);
			} else {
				expect_int("caption.fancy", c.text, r->FancyCalls, 0);
				expect_int("caption.line", c.text, r->DrawLineCalls, 0);
			}
		}
	}

	// NORMAL: down/up cycling, then resume (no Save_Settings in this build).
	{
		CNC_GOptions_Record const *r = run_scenario("normal-resume", GAME_NORMAL_V,
			{KN_DOWN_V, KN_UP_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200, none);
		expect_int("normal.buttons", 0, r->ButtonCreations, 7);
		int const ids[7] = {1, 2, 3, 4, 5, 6, 7};
		int const texts[7] = {53, 54, 55, 59, 63, 61, 636};
		for (int i = 0; i < 7; i++) {
			expect_int("normal.button-id", i, r->Buttons[i].id, ids[i]);
			expect_int("normal.button-text", i, r->Buttons[i].text, texts[i]);
			expect_int("normal.button-style", i, r->Buttons[i].style, 0x0016);
		}
		expect_int("normal", 0, r->AddTailCalls, 8);
		expect_int("normal", 1, r->DrawAllCalls, 1);
		expect_int("normal", 2, r->VisitCalls, 9);
		expect_int("normal", 3, r->InputCalls, 3);
		expect_int("normal", 4, r->CallBacks, 5);
		expect_int("normal", 5, r->KeyboardClearCalls, 2);
		expect_int("normal", 6, r->DeleteListCount, 9);
		expect_int("normal", 7, r->WindowBoxCalls, 1);
		expect_int("normal", 8, r->WindowBoxWindow, 5);
		expect_int("normal", 9, r->WindowBoxStyle, 11);
		expect_int("normal", 10, r->FancyVersionCalls, 1);
		expect_int("normal", 11, r->FancyVersionX, 317);
		expect_int("normal", 12, r->FancyVersionY, 28);
		expect_int("normal", 13, r->FancyVersionFore, 13);
		expect_int("normal", 14, r->FancyVersionFlag, 0x0212);
		expect_int("normal", 15, r->FancyVersionScenIsSet, 1);
		expect_int("normal", 16, r->FancyVersionNumber, 7);
		expect_int("normal", 17, r->FancyVersionTextIsSet, 1);
		expect_int("normal", 18, r->FancyFore, 3);
		int const turn_on[5] = {6, 7, 6, 6, 6};
		int const turn_off[3] = {6, 7, 6};
		for (int i = 0; i < 5; i++) {
			expect_int("normal.turnon", i, r->TurnOnIDs[i], turn_on[i]);
		}
		for (int i = 0; i < 3; i++) {
			expect_int("normal.turnoff", i, r->TurnOffIDs[i], turn_off[i]);
		}
		expect_int("normal.turnoffcount", 0, r->TurnOffCalls, 3);
	}

	// INTERNET quit through the confirmation dialog.
	{
		Script script{0, 0, 1, 0, 0, 0, 7, 0};
		CNC_GOptions_Record const *r = run_scenario("internet-quit", GAME_INTERNET_V,
			{BUTTON_QUIT_V | KN_BUTTON_V}, 320, 200, script);
		expect_int("internet.buttons", 0, r->ButtonCreations, 4);
		int const ids[4] = {3, 4, 5, 6};
		int const texts[4] = {677, 59, 63, 61};
		for (int i = 0; i < 4; i++) {
			expect_int("internet.button-id", i, r->Buttons[i].id, ids[i]);
			expect_int("internet.button-text", i, r->Buttons[i].text, texts[i]);
		}
		expect_int("internet", 0, r->ConfirmationCalls, 1);
		expect_int("internet", 1, r->ConfirmationArg, 216);
		expect_int("internet", 2, r->QueueExitCalls, 1);
		expect_int("internet", 3, r->MainLoopCalls, 1);
		expect_int("internet", 4, r->CallBacks, 2);
		expect_int("internet", 5, r->FancyVersionY, 36);
		expect_int("internet", 6, r->DeleteListCount, 6);
	}

	// INTERNET delete through Surrender_Dialog adds a DESTRUCT event.
	{
		Script script{1, 0, 0, 0, 0, 0, 7, 0};
		CNC_GOptions_Record const *r = run_scenario("internet-delete", GAME_INTERNET_V,
			{BUTTON_DELETE_V | KN_BUTTON_V}, 320, 200, script);
		expect_int("delete", 0, r->SurrenderCalls, 1);
		expect_int("delete", 1, r->OutListAddCalls, 1);
		expect_int("delete", 2, r->OutListKinds[0], 5);
	}

	// NORMAL delete goes through WWDELETE; save through SAVE.
	{
		CNC_GOptions_Record const *r = run_scenario("delete-normal", GAME_NORMAL_V,
			{BUTTON_DELETE_V | KN_BUTTON_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200, none);
		expect_int("deletenormal", 0, r->LoadProcessCalls, 1);
		expect_int("deletenormal", 1, r->LoadModes[0], 3);
	}
	{
		CNC_GOptions_Record const *r = run_scenario("save-normal", GAME_NORMAL_V,
			{BUTTON_SAVE_V | KN_BUTTON_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200, none);
		expect_int("savenormal", 0, r->LoadModes[0], 2);
		expect_int("savenormal", 1, r->DrawAllCalls, 2);
	}

	// INTERNET KN_DOWN/KN_UP wrap between DELETE and RESUME.
	{
		CNC_GOptions_Record const *r = run_scenario("internet-wrap", GAME_INTERNET_V,
			{KN_DOWN_V, KN_UP_V, KN_RETURN_V}, 320, 200, none);
		expect_int("wrap", 0, r->TurnOnIDs[0], 6);
		expect_int("wrap", 1, r->TurnOnIDs[1], 3);
		expect_int("wrap", 2, r->TurnOnIDs[2], 6);
		expect_int("wrap", 3, r->DeleteListCount, 6);
	}

	// NORMAL KN_DOWN twice wraps to LOAD; KN_RETURN activates it.
	{
		CNC_GOptions_Record const *r = run_scenario("normal-wrap-load", GAME_NORMAL_V,
			{KN_DOWN_V, KN_DOWN_V, KN_RETURN_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200, none);
		expect_int("wrapload", 0, r->LoadProcessCalls, 1);
		expect_int("wrapload", 1, r->LoadModes[0], 1);
	}

	// QUIT in NORMAL: message box 2 redraws and continues, 1 restarts, 0 exits.
	{
		Script script{0, 2, 0, 0, 0, 0, 7, 0};
		CNC_GOptions_Record const *r = run_scenario("quit-abort", GAME_NORMAL_V,
			{BUTTON_QUIT_V | KN_BUTTON_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200, script);
		expect_int("quitabort", 0, r->MessageBoxCalls, 1);
		expect_int("quitabort", 1, r->MBArgs0, 216);
		expect_int("quitabort", 2, r->MBArgs1, 704);
		expect_int("quitabort", 3, r->MBArgs2, 27);
		expect_int("quitabort", 4, r->MBArgs3, 705);
		expect_int("quitabort", 5, r->QueueExitCalls, 0);
		expect_int("quitabort", 6, r->DrawAllCalls, 2);
	}
	{
		Script script{0, 1, 0, 0, 0, 0, 7, 0};
		CNC_GOptions_Record const *r = run_scenario("quit-restart", GAME_NORMAL_V,
			{BUTTON_QUIT_V | KN_BUTTON_V}, 320, 200, script);
		expect_int("quitrestart", 0, r->QueueExitCalls, 0);
		expect_int("quitrestart", 1, r->DrawAllCalls, 1);
	}
	{
		Script script{0, 0, 0, 0, 0, 0, 7, 0};
		CNC_GOptions_Record const *r = run_scenario("quit-exit", GAME_NORMAL_V,
			{BUTTON_QUIT_V | KN_BUTTON_V}, 320, 200, script);
		expect_int("quitexit", 0, r->QueueExitCalls, 1);
	}

	// RESTATE with the brief movie available: brief plays, palette fades.
	{
		Script script{0, 0, 0, 0, 1, 0, 7, 0};
		CNC_GOptions_Record const *r = run_scenario("restate-brief", GAME_NORMAL_V,
			{BUTTON_RESTATE_V | KN_BUTTON_V}, 320, 200, script);
		expect_int("restate", 0, r->RestateCalls, 1);
		expect_int("restate", 1, r->RestateScenIsSet, 1);
		expect_int("restate", 2, r->RestateText1, 642);
		expect_int("restate", 3, r->RestateText2, 65);
		expect_int("restate", 4, r->SprintfCalls, 1);
		expect_int("restate", 5, r->SprintfArgIsBrief, 1);
		expect_int("restate", 6, r->FileAvailableCalls, 1);
		expect_int("restate", 7, r->FileCheckIsBriefVQA, 1);
		expect_int("restate", 8, r->FileAvailableResult, 1);
		expect_int("restate", 9, r->PlayMovieCalls, 1);
		expect_int("restate", 10, r->PlayMovieWhich[0], 0);
		expect_int("restate", 11, r->MemsetCalls, 2);
		expect_int("restate", 12, r->MemsetVals[0], 1);
		expect_int("restate", 13, r->MemsetVals[1], 0);
		expect_int("restate", 14, r->MemsetNs[0], 768);
		expect_int("restate", 15, r->SetPaletteCalls, 2);
		expect_int("restate", 16, r->ThemeSongLast, -2);
		expect_int("restate", 17, r->MapRedrawCalls, 3);
		expect_int("restate", 18, r->MapRenderCalls, 2);
	}

	// RESTATE without the brief file: the action movie plays instead.
	{
		CNC_GOptions_Record const *r = run_scenario("restate-action", GAME_NORMAL_V,
			{BUTTON_RESTATE_V | KN_BUTTON_V}, 320, 200, none);
		expect_int("restateaction", 0, r->PlayMovieWhich[0], 1);
		expect_int("restateaction", 1, r->FileAvailableResult, 0);
	}

	// RESTATE returning true: no movie work, the dialog continues.
	{
		Script script{0, 0, 0, 1, 1, 0, 7, 0};
		CNC_GOptions_Record const *r = run_scenario("restate-skip", GAME_NORMAL_V,
			{BUTTON_RESTATE_V | KN_BUTTON_V, BUTTON_RESUME_V | KN_BUTTON_V}, 320, 200, script);
		expect_int("restateskip", 0, r->SprintfCalls, 0);
		expect_int("restateskip", 1, r->PlayMovieCalls, 0);
		expect_int("restateskip", 2, r->DrawAllCalls, 2);
	}

	// Empty queue defaults to KN_ESC (the resume path).
	{
		CNC_GOptions_Record const *r = run_scenario("empty-queue", GAME_NORMAL_V,
			{}, 320, 200, none);
		expect_int("empty", 0, r->InputKeys[0], KN_ESC_V);
		expect_int("empty", 1, r->DeleteListCount, 9);
	}

	std::printf("goptions_td_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
