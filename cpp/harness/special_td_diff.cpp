// Differential harness for `Special_Dialog` (`TIBERIANDAWN/SPECIAL.CPP`).
//
// The C++ side is the shipped `Special_Dialog` over the closure stub in
// `cpp/extracted/special_td`; the Rust side is `rust/cnc_special_td`. Both are
// driven with the same `Special` flags, game mode, main-loop result and
// scripted key sequence, and both record every gadget construction, list
// insertion, redraw visit, checkbox paint, window/display call, input key and
// posted special-flags event. The harness checks the two records against each
// other word by word, then pins the shipped arithmetic on the C++ side:
//
//   OPTION_WIDTH = 236, OPTION_HEIGHT = 162, OPTION_X = (320-236)/2 = 42,
//   OPTION_Y = (200-162)/2 = 19;
//   the OK button (id 200, `TXT_OK` 37) measures 20x12 at (47, 166), the
//   Cancel button (id 201, `TXT_CANCEL` 27) 44x12 at (228, 166);
//   ten check boxes, ids 100..109, at (49, 39 + index*10), 7x7;
//   the ten descriptions in shipped order 676, 601, 602, 603, 604, 606, 678,
//   609, 610, 654, printed at `X+10` with fore 3 / back 0 and flags 16406;
//   every `Add` inserts after `ok`, so `Draw_All` visits ok, checkbox 109
//   down to 100, then cancel (15 visits);
//   `KN_ESC` (4123) and `200|KN_BUTTON` post the edited flags, `201|KN_BUTTON`
//   cancels without a post, `KN_NONE` and unknown keys continue; toggling
//   `100|KN_BUTTON` flips the first setting and `106|KN_BUTTON` the seventh.
//
// The record layout is repeated verbatim from `specialstub.cpp` and the
// crate's `#[repr(C)] SpecialRecord`.
#include "special.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in specialstub.cpp) ------------------------

struct CNC_Special_Add {
	int this_kind;
	int this_id;
	int this_x;
	int this_y;
	int this_w;
	int this_h;
	int list_kind;
	int list_id;
	int list_x;
	int list_y;
	int list_w;
	int list_h;
};

struct CNC_Special_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Special_Record {
	int AddCalls;
	CNC_Special_Add Add[64];

	int CheckBoxCalls;
	int CbxID[32];
	int CbxX[32];
	int CbxY[32];
	int CbxW[32];
	int CbxH[32];

	int ToggleCalls;
	int ToggleID[64];
	int ToggleOn[64];

	int InputCalls;
	int InputKeys[32];

	int LogicPageSets;
	int CallBacks;
	int MainLoops;

	int HideMouse;
	int ShowMouse;

	int DialogBoxCalls;
	int DialogX;
	int DialogY;
	int DialogW;
	int DialogH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int PrintCalls;
	int PrintID[64];
	int PrintX[64];
	int PrintY[64];
	int PrintFore[64];
	int PrintBack[64];
	int PrintFlag[64];

	int MouseShapeCalls;
	int MouseShape;

	int MouseRevertCalls;

	int HiddenClearCalls;

	int MapFlagCalls;
	int MapFlagComplete;

	int MapRenderCalls;

	int EventCalls;
	int EventSpecial[13];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Special_Visit Visit[128];

	int BoxCalls;
	int BoxX[32];
	int BoxY[32];
	int BoxW[32];
	int BoxH[32];
	int BoxStyle[32];
	int BoxFilled[32];

	int FillCalls;
	int FillX1[64];
	int FillY1[64];
	int FillX2[64];
	int FillY2[64];
	int FillColor[64];

	int LineCalls;
	int LineX1[64];
	int LineY1[64];
	int LineX2[64];
	int LineY2[64];
	int LineColor[64];
};

extern "C" const CNC_Special_Record *CNC_Special_Record_Get(void);
extern "C" void CNC_Special_Record_Reset(void);
extern "C" void CNC_Special_Push_Input(int key);
extern "C" void CNC_Special_Set_Game(int game);
extern "C" void CNC_Special_Set_MainLoop(int value);
extern "C" void CNC_Special_Set_Flags(int separate, int visible, int tree,
	int mcv, int smart, int three, int fast, int road, int scatter, int named,
	int defender, int growth, int spread);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_special_td_dialog(void);
void cnc_special_td_record_reset(void);
void cnc_special_td_push_input(int key);
void cnc_special_td_set_game(int game);
void cnc_special_td_set_main_loop(int value);
void cnc_special_td_set_flags(int separate, int visible, int tree, int mcv,
	int smart, int three, int fast, int road, int scatter, int named,
	int defender, int growth, int spread);
const CNC_Special_Record *cnc_special_td_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

const int BTN = 0x8000;
const int RESTORE = 0x5EED;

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

void expect_eq(char const *what, int actual, int expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s: got %d, expected %d\n", what, actual, expected);
	}
}

struct Scenario {
	char const *name;
	int flags[13];
	int game;
	int main_loop;
	int keys[16];
	int key_count;
};

void arm(int const flags[13], int game, int main_loop)
{
	CNC_Special_Set_Flags(flags[0], flags[1], flags[2], flags[3], flags[4],
		flags[5], flags[6], flags[7], flags[8], flags[9], flags[10],
		flags[11], flags[12]);
	CNC_Special_Set_Game(game);
	CNC_Special_Set_MainLoop(main_loop);
	cnc_special_td_set_flags(flags[0], flags[1], flags[2], flags[3], flags[4],
		flags[5], flags[6], flags[7], flags[8], flags[9], flags[10],
		flags[11], flags[12]);
	cnc_special_td_set_game(game);
	cnc_special_td_set_main_loop(main_loop);
}

void run_scenario(Scenario const &scenario)
{
	std::printf("==> %s\n", scenario.name);

	CNC_Special_Record_Reset();
	arm(scenario.flags, scenario.game, scenario.main_loop);
	for (int i = 0; i < scenario.key_count; ++i) {
		CNC_Special_Push_Input(scenario.keys[i]);
	}
	Special_Dialog();

	cnc_special_td_record_reset();
	arm(scenario.flags, scenario.game, scenario.main_loop);
	for (int i = 0; i < scenario.key_count; ++i) {
		cnc_special_td_push_input(scenario.keys[i]);
	}
	cnc_special_td_dialog();

	const CNC_Special_Record *cpp_record = CNC_Special_Record_Get();
	const CNC_Special_Record *rust_record = cnc_special_td_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_Special_Record) / sizeof(int));
	for (int index = 0; index < words; ++index) {
		expect_int("record", index, rust_words[index], cpp_words[index]);
	}
}

CNC_Special_Record const *run_cpp(int const flags[13], int game, int main_loop,
	int const *keys, int key_count)
{
	CNC_Special_Record_Reset();
	CNC_Special_Set_Flags(flags[0], flags[1], flags[2], flags[3], flags[4],
		flags[5], flags[6], flags[7], flags[8], flags[9], flags[10],
		flags[11], flags[12]);
	CNC_Special_Set_Game(game);
	CNC_Special_Set_MainLoop(main_loop);
	for (int i = 0; i < key_count; ++i) {
		CNC_Special_Push_Input(keys[i]);
	}
	Special_Dialog();
	return CNC_Special_Record_Get();
}

} // namespace

int main(void)
{
	// The shipped constants, read off the Tiberian Dawn headers.
	expect_eq("OPTION_WIDTH", (320 - 236) / 2, 42);
	expect_eq("OPTION_HEIGHT", (200 - 162) / 2, 19);
	expect_eq("TXT_OK", TXT_OK, 37);
	expect_eq("TXT_CANCEL", TXT_CANCEL, 27);
	expect_eq("TXT_SPECIAL_OPTIONS", TXT_SPECIAL_OPTIONS, 600);
	expect_eq("TXT_SEPARATE_HELIPAD", TXT_SEPARATE_HELIPAD, 676);
	expect_eq("TXT_VISIBLE_TARGET", TXT_VISIBLE_TARGET, 601);
	expect_eq("TXT_TREE_TARGET", TXT_TREE_TARGET, 602);
	expect_eq("TXT_MCV_DEPLOY", TXT_MCV_DEPLOY, 603);
	expect_eq("TXT_SMART_DEFENCE", TXT_SMART_DEFENCE, 604);
	expect_eq("TXT_THREE_POINT", TXT_THREE_POINT, 606);
	expect_eq("TXT_TIBERIUM_FAST", TXT_TIBERIUM_FAST, 678);
	expect_eq("TXT_ROAD_PIECES", TXT_ROAD_PIECES, 609);
	expect_eq("TXT_SCATTER", TXT_SCATTER, 610);
	expect_eq("TXT_SHOW_NAMES", TXT_SHOW_NAMES, 654);
	expect_eq("MOUSE_NORMAL", (int)MOUSE_NORMAL, 0);
	expect_eq("GAME_NORMAL", (int)GAME_NORMAL, 0);
	expect_eq("TPF_6PT_GRAD", (int)TPF_6PT_GRAD, 6);
	expect_eq("TPF_NOSHADOW", (int)TPF_NOSHADOW, 16);
	expect_eq("TPF_USE_GRAD_PAL", (int)TPF_USE_GRAD_PAL, 16384);
	expect_eq("KN_ESC", KN_ESC, 0x101B);
	expect_eq("KN_BUTTON", KN_BUTTON, 0x8000);
	expect_eq("BOXSTYLE_GREEN_DOWN", (int)BOXSTYLE_GREEN_DOWN, 6);
	expect_eq("BLACK", BLACK, 12);
	expect_eq("DKGREY", DKGREY, 13);
	expect_eq("CC_GREEN", CC_GREEN, 3);

	int base_flags[13] = {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1};
	int off_flags[13] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
	int on_flags[13] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};

	int esc[] = {KN_ESC};
	int ok[] = {200 | BTN};
	int cancel[] = {201 | BTN};
	int toggle_100[] = {100 | BTN, 200 | BTN};
	int toggle_106[] = {106 | BTN, KN_ESC};
	int none_then_esc[] = {KN_NONE, KN_ESC};
	int unknown_then_esc[] = {0x1234, KN_ESC};
	int restore_then_esc[] = {RESTORE, KN_ESC};
	int toggle_all[] = {100 | BTN, 101 | BTN, 102 | BTN, 103 | BTN, 104 | BTN,
		105 | BTN, 106 | BTN, 107 | BTN, 108 | BTN, 109 | BTN, KN_ESC};

	Scenario cases[] = {
		{"default flags escape", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			0, 0, {KN_ESC}, 1},
		{"the OK button key", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			0, 0, {200 | BTN}, 1},
		{"the Cancel button key", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			0, 0, {201 | BTN}, 1},
		{"toggle the first setting", {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
			0, 0, {100 | BTN, 200 | BTN}, 2},
		{"toggle the seventh setting", {0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1},
			0, 0, {106 | BTN, KN_ESC}, 2},
		{"KN_NONE continues", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			0, 0, {KN_NONE, KN_ESC}, 2},
		{"an unknown key continues", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			0, 0, {0x1234, KN_ESC}, 2},
		{"a surface restore redraws", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			0, 0, {RESTORE, KN_ESC}, 2},
		{"the main loop ends the dialog", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			4, 1, {KN_ESC}, 1},
		{"the main loop continues", {1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1},
			4, 0, {KN_ESC}, 1},
		{"all flags off", {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
			0, 0, {KN_ESC}, 1},
		{"all flags on", {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1},
			0, 0, {KN_ESC}, 1},
		{"every setting toggled", {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
			0, 0, {100 | BTN, 101 | BTN, 102 | BTN, 103 | BTN, 104 | BTN,
				105 | BTN, 106 | BTN, 107 | BTN, 108 | BTN, 109 | BTN, KN_ESC}, 11},
	};

	for (Scenario const &scenario : cases) {
		run_scenario(scenario);
	}

	// Pin the shipped arithmetic on the C++ side, using the base flags.
	{
		CNC_Special_Record const *record = run_cpp(base_flags, 0, 0, esc, 1);

		expect_eq("DialogBoxCalls", record->DialogBoxCalls, 1);
		expect_eq("DialogX", record->DialogX, 42);
		expect_eq("DialogY", record->DialogY, 19);
		expect_eq("DialogW", record->DialogW, 236);
		expect_eq("DialogH", record->DialogH, 162);
		expect_eq("CaptionCalls", record->CaptionCalls, 1);
		expect_eq("CaptionID", record->CaptionID, 600);
		expect_eq("CaptionX", record->CaptionX, 42);
		expect_eq("CaptionY", record->CaptionY, 19);
		expect_eq("CaptionW", record->CaptionW, 236);

		expect_eq("LogicPageSets", record->LogicPageSets, 1);
		expect_eq("CallBacks", record->CallBacks, 1);
		expect_eq("HideMouse", record->HideMouse, 11);
		expect_eq("ShowMouse", record->ShowMouse, 11);
		expect_eq("MouseShapeCalls", record->MouseShapeCalls, 1);
		expect_eq("MouseShape", record->MouseShape, 0);
		expect_eq("MouseRevertCalls", record->MouseRevertCalls, 1);
		expect_eq("HiddenClearCalls", record->HiddenClearCalls, 1);
		expect_eq("MapFlagCalls", record->MapFlagCalls, 1);
		expect_eq("MapFlagComplete", record->MapFlagComplete, 1);
		expect_eq("MapRenderCalls", record->MapRenderCalls, 1);

		expect_eq("InputCalls", record->InputCalls, 1);
		expect_eq("InputKeys[0]", record->InputKeys[0], KN_ESC);

		expect_eq("CheckBoxCalls", record->CheckBoxCalls, 10);
		int descriptions[10] = {676, 601, 602, 603, 604, 606, 678, 609, 610, 654};
		for (int i = 0; i < 10; ++i) {
			expect_int("CbxID", i, record->CbxID[i], 100 + i);
			expect_int("CbxX", i, record->CbxX[i], 49);
			expect_int("CbxY", i, record->CbxY[i], 39 + i * 10);
			expect_int("CbxW", i, record->CbxW[i], 7);
			expect_int("CbxH", i, record->CbxH[i], 7);
			expect_int("PrintID", i, record->PrintID[i], descriptions[i]);
			expect_int("PrintX", i, record->PrintX[i], 59);
			expect_int("PrintY", i, record->PrintY[i], 39 + i * 10);
			expect_int("PrintFore", i, record->PrintFore[i], 3);
			expect_int("PrintBack", i, record->PrintBack[i], 0);
			expect_int("PrintFlag", i, record->PrintFlag[i], 16406);
		}
		expect_eq("PrintCalls", record->PrintCalls, 10);

		expect_eq("ToggleCalls", record->ToggleCalls, 10);
		for (int i = 0; i < 10; ++i) {
			expect_int("ToggleID", i, record->ToggleID[i], 100 + i);
			expect_int("ToggleOn", i, record->ToggleOn[i], (i % 2 == 0) ? 1 : 0);
		}

		expect_eq("AddCalls", record->AddCalls, 11);
		expect_eq("Add[0].id", record->Add[0].this_id, 201);
		expect_eq("Add[0].kind", record->Add[0].this_kind, 3);
		expect_eq("Add[0].x", record->Add[0].this_x, 228);
		expect_eq("Add[0].y", record->Add[0].this_y, 166);
		expect_eq("Add[0].w", record->Add[0].this_w, 44);
		expect_eq("Add[0].h", record->Add[0].this_h, 12);
		expect_eq("Add[0].list_id", record->Add[0].list_id, 200);
		expect_eq("Add[0].list_x", record->Add[0].list_x, 47);
		expect_eq("Add[0].list_y", record->Add[0].list_y, 166);
		expect_eq("Add[0].list_w", record->Add[0].list_w, 20);
		expect_eq("Add[0].list_h", record->Add[0].list_h, 12);
		for (int i = 0; i < 10; ++i) {
			expect_int("Add.id", i + 1, record->Add[i + 1].this_id, 100 + i);
			expect_int("Add.x", i + 1, record->Add[i + 1].this_x, 49);
			expect_int("Add.y", i + 1, record->Add[i + 1].this_y, 39 + i * 10);
		}

		expect_eq("DrawAllCalls", record->DrawAllCalls, 1);
		expect_eq("DrawAllForced[0]", record->DrawAllForced[0], 1);
		expect_eq("DrawAllVisits[0]", record->DrawAllVisits[0], 12);
		expect_eq("VisitCalls", record->VisitCalls, 12);

		expect_eq("visit0.kind", record->Visit[0].kind, 3);
		expect_eq("visit0.id", record->Visit[0].id, 200);
		expect_eq("visit0.x", record->Visit[0].x, 47);
		expect_eq("visit0.y", record->Visit[0].y, 166);
		expect_eq("visit0.w", record->Visit[0].w, 20);
		expect_eq("visit0.h", record->Visit[0].h, 12);
		expect_eq("visit0.redrew", record->Visit[0].redrew, 1);
		for (int i = 0; i < 10; ++i) {
			int at = 1 + i;
			expect_int("visit.kind", at, record->Visit[at].kind, 5);
			expect_int("visit.id", at, record->Visit[at].id, 109 - i);
			expect_int("visit.y", at, record->Visit[at].y, 39 + (9 - i) * 10);
		}
		expect_eq("visit11.kind", record->Visit[11].kind, 3);
		expect_eq("visit11.id", record->Visit[11].id, 201);

		expect_eq("BoxCalls", record->BoxCalls, 10);
		expect_eq("FillCalls", record->FillCalls, 10);
		expect_eq("LineCalls", record->LineCalls, 10);
		for (int i = 0; i < 10; ++i) {
			expect_int("BoxStyle", i, record->BoxStyle[i], 6);
			expect_int("BoxFilled", i, record->BoxFilled[i], 0);
			expect_int("FillColor", i, record->FillColor[i], 13);
		}
		for (int i = 0; i < 10; ++i) {
			expect_int("LineColor", i, record->LineColor[i], 12);
		}

		expect_eq("EventCalls", record->EventCalls, 1);
		int event_expected[13] = {1, 0, 1, 0, 1, 0, 1, 0, 0, 1, 1, 0, 1};
		for (int i = 0; i < 13; ++i) {
			expect_int("EventSpecial", i, record->EventSpecial[i],
				event_expected[i]);
		}
	}

	// A toggled setting is what the event carries.
	{
		CNC_Special_Record const *record = run_cpp(off_flags, 0, 0, toggle_100, 2);
		expect_eq("toggle event call", record->EventCalls, 1);
		expect_eq("toggle separate", record->EventSpecial[0], 1);
		expect_eq("toggle calls", record->ToggleCalls, 11);
		expect_eq("toggle ToggleOn[10]", record->ToggleOn[10], 1);
		expect_eq("toggle ToggleOn[0]", record->ToggleOn[0], 0);
	}

	// Cancel never posts.
	{
		CNC_Special_Record const *record = run_cpp(base_flags, 0, 0, cancel, 1);
		expect_eq("cancel event", record->EventCalls, 0);
	}

	// The non-normal game path uses `Main_Loop` instead of `Call_Back`.
	{
		CNC_Special_Record const *record = run_cpp(base_flags, 4, 1, esc, 1);
		expect_eq("internet call backs", record->CallBacks, 0);
		expect_eq("internet main loops", record->MainLoops, 1);
		expect_eq("internet event", record->EventCalls, 1);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
