// Differential harness for `LoadOptionsClass` (`REDALERT/LOADDLG.CPP`).
//
// The C++ side is the shipped `LoadOptionsClass` over the closure stub in
// `cpp/extracted/loaddlg`; the Rust side is `rust/cnc_loaddlg`. Both are
// constructed with the same style, driven with the same scripted key and
// message sequences, and both record every gadget construction, tail link,
// window call, redraw, save-game call and input key. The harness checks the
// two records against each other word by word, then pins the shipped
// arithmetic on the C++ side:
//
//   RESFACTOR = 2, so the dialog is 500x312 at (70,44), centre x 320, margin
//   14, x margin 32, text height 22; the list is (436,178) at (102,94) in save
//   mode (208 - 30), the edit box (436,9) at (102,278); the OK and Cancel
//   buttons are 80x12 at x 226 and 334, y 316.
//   The list line height is FontHeight+FontYSpacing-1 = 9, so the save list has
//   (178-1)/9 = 19 lines; the edit height is FontHeight+1 = 9.
//   `LEFTPRESS` 1, `LEFTRELEASE` 4, `KEYBOARD` 256, `KN_RETURN` 0x100D,
//   `KN_ESC` 0x101B, `KN_BUTTON` 0x8000.
//   An empty LOAD/WWDELETE list returns false after `TXT_NO_SAVES` 304; a
//   `KN_RETURN` or the edit key in save mode remaps to `BUTTON_SAVE|KN_BUTTON`,
//   turns the cancel button off and the OK button on, draws the list, and
//   reports `TXT_MUSTENTER_DESCRIPTION` 182 for the empty description.
//
// The record layout is the one in `loaddlgstub.h` and the crate's
// `#[repr(C)] CNC_LoadDlg_Record`.
#include "loaddlg.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
int cnc_loaddlg_process(int style);
void cnc_loaddlg_record_reset(void);
void cnc_loaddlg_push_input(int key);
void cnc_loaddlg_push_message(int result);
const CNC_LoadDlg_Record *cnc_loaddlg_record(void);
void cnc_loaddlg_savegame_name(char *buffer, int number);
}

// --- harness state --------------------------------------------------------

namespace {

// `LOADDLG.H:50-58`.
const int MODE_LOAD = 1;
const int MODE_SAVE = 2;
const int MODE_WWDELETE = 3;

// `LOADDLG.CPP`'s button enum.
const int BUTTON_SAVE = 101;
const int BUTTON_CANCEL = 103;
const int BUTTON_LIST = 104;
const int BUTTON_EDIT = 105;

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

void expect_string(char const *what, char const *actual, char const *expected)
{
	++checks;
	if (std::strcmp(actual, expected) != 0) {
		++failures;
		std::printf("FAIL %s: got \"%s\", expected \"%s\"\n", what, actual,
			expected);
	}
}

struct Scenario {
	char const *name;
	int style;
	std::vector<int> keys;
	std::vector<int> messages;
};

// Both sides run one scenario; the records must match word for word and the
// returned booleans must match too.
void run_scenario(Scenario const &scenario)
{
	std::printf("==> %s\n", scenario.name);

	CNC_LoadDlg_Record_Reset();
	for (int key : scenario.keys) {
		CNC_LoadDlg_Push_Input(key);
	}
	for (int result : scenario.messages) {
		CNC_LoadDlg_Push_Message(result);
	}
	LoadOptionsClass cpp_dialog((LoadOptionsClass::LoadStyleType)scenario.style);
	int cpp_result = cpp_dialog.Process();

	cnc_loaddlg_record_reset();
	for (int key : scenario.keys) {
		cnc_loaddlg_push_input(key);
	}
	for (int result : scenario.messages) {
		cnc_loaddlg_push_message(result);
	}
	int rust_result = cnc_loaddlg_process(scenario.style);

	expect_int("the returned boolean", 0, rust_result, cpp_result);

	const CNC_LoadDlg_Record *cpp_record = CNC_LoadDlg_Record_Get();
	const CNC_LoadDlg_Record *rust_record = cnc_loaddlg_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_LoadDlg_Record) / sizeof(int));
	for (int index = 0; index < words; ++index) {
		expect_int("record", index, rust_words[index], cpp_words[index]);
	}
}

} // namespace

int main(void)
{
	// The shipped constants and closure fixed points.
	expect_int("LEFTPRESS", 0, GadgetClass::LEFTPRESS, 1);
	expect_int("LEFTRELEASE", 0, GadgetClass::LEFTRELEASE, 4);
	expect_int("KEYBOARD", 0, GadgetClass::KEYBOARD, 256);
	expect_int("KN_RETURN", 0, KN_RETURN, 0x100D);
	expect_int("KN_ESC", 0, KN_ESC, 0x101B);
	expect_int("KN_BUTTON", 0, KN_BUTTON, 0x8000);
	expect_int("TXT_NO_SAVES", 0, TXT_NO_SAVES, 304);
	expect_int("TXT_MUSTENTER_DESCRIPTION", 0, TXT_MUSTENTER_DESCRIPTION, 182);
	expect_int("TXT_MISSION_DESCRIPTION", 0, TXT_MISSION_DESCRIPTION, 160);
	expect_int("CC_GREEN", 0, CC_GREEN, 3);
	expect_int("GAME_SKIRMISH", 0, GAME_SKIRMISH, 5);

	Scenario cases[] = {
		{"load with no saves returns early", MODE_LOAD, {}, {}},
		{"delete with no saves returns early", MODE_WWDELETE, {}, {}},
		{"save, escape cancels", MODE_SAVE, {KN_ESC}, {}},
		{"save, the cancel button cancels", MODE_SAVE,
			{BUTTON_CANCEL | KN_BUTTON}, {}},
		{"save, return then escape", MODE_SAVE, {KN_RETURN, KN_ESC}, {}},
		{"save, return then cancel", MODE_SAVE,
			{KN_RETURN, BUTTON_CANCEL | KN_BUTTON}, {}},
		{"save, the edit key then escape", MODE_SAVE,
			{BUTTON_EDIT | KN_BUTTON, KN_ESC}, {}},
		{"save, the save button then escape", MODE_SAVE,
			{BUTTON_SAVE | KN_BUTTON, KN_ESC}, {}},
		{"save, the list key continues", MODE_SAVE,
			{BUTTON_LIST | KN_BUTTON, KN_ESC}, {}},
		{"save, an unknown key continues", MODE_SAVE, {0x1234, KN_ESC}, {}},
		{"save, a scripted message result", MODE_SAVE,
			{KN_RETURN, KN_ESC}, {1}},
	};

	for (Scenario const &scenario : cases) {
		run_scenario(scenario);
	}

	// Pin the shipped save-mode geometry and call sequence on the C++ record.
	{
		CNC_LoadDlg_Record_Reset();
		CNC_LoadDlg_Push_Input(KN_ESC);
		LoadOptionsClass dialog(LoadOptionsClass::SAVE);
		int result = dialog.Process();

		const CNC_LoadDlg_Record *record = CNC_LoadDlg_Record_Get();
		expect_int("the save dialog returns false on escape", 0, result, 0);

		expect_int("SetLogicCalls", 0, record->SetLogicCalls, 1);
		expect_int("SetLogicPages[0]", 0, record->SetLogicPages[0], 0);
		expect_int("ListCtorCalls", 0, record->ListCtorCalls, 1);
		expect_int("ListWidth", 0, record->ListWidth, 436);
		expect_int("ListHeight", 0, record->ListHeight, 178);
		expect_int("ListLineHeight", 0, record->ListLineHeight, 9);
		expect_int("ListLineCount", 0, record->ListLineCount, 19);
		expect_int("EditCtorCalls", 0, record->EditCtorCalls, 1);
		expect_int("EditWidth", 0, record->EditWidth, 436);
		expect_int("EditHeight", 0, record->EditHeight, 9);
		expect_int("EditTextCalls", 0, record->EditTextCalls, 1);
		expect_int("EditTextLen[0]", 0, record->EditTextLen[0], 0);
		expect_int("RetrieveCalls", 0, record->RetrieveCalls, 2);
		expect_int("KeyboardCalls", 0, record->KeyboardCalls, 1);

		expect_int("AddTailCalls", 0, record->AddTailCalls, 3);
		expect_int("AddTail[0].this", 0, record->AddTailThisID[0], 103);
		expect_int("AddTail[0].list", 0, record->AddTailListID[0], 101);
		expect_int("AddTail[0].this_x", 0, record->AddTailThisX[0], 334);
		expect_int("AddTail[0].this_y", 0, record->AddTailThisY[0], 316);
		expect_int("AddTail[0].this_w", 0, record->AddTailThisW[0], 80);
		expect_int("AddTail[0].this_h", 0, record->AddTailThisH[0], 12);
		expect_int("AddTail[0].list_x", 0, record->AddTailListX[0], 226);
		expect_int("AddTail[0].list_y", 0, record->AddTailListY[0], 316);
		expect_int("AddTail[0].list_w", 0, record->AddTailListW[0], 80);
		expect_int("AddTail[0].list_h", 0, record->AddTailListH[0], 12);

		expect_int("AddTail[1].this", 0, record->AddTailThisID[1], 104);
		expect_int("AddTail[1].this_x", 0, record->AddTailThisX[1], 102);
		expect_int("AddTail[1].this_y", 0, record->AddTailThisY[1], 94);
		expect_int("AddTail[1].this_w", 0, record->AddTailThisW[1], 436);
		expect_int("AddTail[1].this_h", 0, record->AddTailThisH[1], 178);

		expect_int("AddTail[2].this", 0, record->AddTailThisID[2], 105);
		expect_int("AddTail[2].this_x", 0, record->AddTailThisX[2], 102);
		expect_int("AddTail[2].this_y", 0, record->AddTailThisY[2], 278);
		expect_int("AddTail[2].this_w", 0, record->AddTailThisW[2], 436);
		expect_int("AddTail[2].this_h", 0, record->AddTailThisH[2], 9);

		expect_int("FocusCalls", 0, record->FocusCalls, 2);
		expect_int("FocusID[0]", 0, record->FocusID[0], 105);
		expect_int("FocusID[1]", 0, record->FocusID[1], 105);

		expect_int("DialogBoxCalls", 0, record->DialogBoxCalls, 1);
		expect_int("DialogX", 0, record->DialogX, 70);
		expect_int("DialogY", 0, record->DialogY, 44);
		expect_int("DialogW", 0, record->DialogW, 500);
		expect_int("DialogH", 0, record->DialogH, 312);
		expect_int("CaptionCalls", 0, record->CaptionCalls, 1);
		expect_int("CaptionID", 0, record->CaptionID, 36);
		expect_int("CaptionX", 0, record->CaptionX, 70);
		expect_int("CaptionY", 0, record->CaptionY, 44);
		expect_int("CaptionW", 0, record->CaptionW, 500);

		expect_int("FancyCalls", 0, record->FancyCalls, 1);
		expect_int("FancyText", 0, record->FancyText, 160);
		expect_int("FancyX", 0, record->FancyX, 320);
		expect_int("FancyY", 0, record->FancyY, 256);
		expect_int("FancyFore", 0, record->FancyFore, 3);
		expect_int("FancyBack", 0, record->FancyBack, 0);
		expect_int("FancyFlags", 0, record->FancyFlags, 278);

		expect_int("FlagListCalls", 0, record->FlagListCalls, 1);
		expect_int("InputCalls", 0, record->InputCalls, 1);
		expect_int("InputKeys[0]", 0, record->InputKeys[0], KN_ESC);
		expect_int("HideMouseCalls", 0, record->HideMouseCalls, 1);
		expect_int("ShowMouseCalls", 0, record->ShowMouseCalls, 1);
		expect_int("HiddenClearCalls", 0, record->HiddenClearCalls, 0);
		expect_int("VisibleClearCalls", 0, record->VisibleClearCalls, 0);
		expect_int("MessageCalls", 0, record->MessageCalls, 0);
		expect_int("ClearListRemoves", 0, record->ClearListRemoves, 0);
		expect_int("DrawAllCalls", 0, record->DrawAllCalls, 0);
		expect_int("ExtractCalls", 0, record->ExtractCalls, 0);
	}

	// The empty-list guard: LOAD and WWDELETE report TXT_NO_SAVES and stop
	// before the gadget list is built.
	{
		CNC_LoadDlg_Record_Reset();
		LoadOptionsClass dialog(LoadOptionsClass::LOAD);
		int result = dialog.Process();

		const CNC_LoadDlg_Record *record = CNC_LoadDlg_Record_Get();
		expect_int("the empty load dialog returns false", 0, result, 0);
		expect_int("MessageCalls", 0, record->MessageCalls, 1);
		expect_int("MessageText[0]", 0, record->MessageText[0], 304);
		expect_int("AddTailCalls", 0, record->AddTailCalls, 0);
		expect_int("InputCalls", 0, record->InputCalls, 0);
		expect_int("DialogBoxCalls", 0, record->DialogBoxCalls, 0);
		expect_int("FocusCalls", 0, record->FocusCalls, 0);
		expect_int("KeyboardCalls", 0, record->KeyboardCalls, 0);
		expect_int("RetrieveCalls", 0, record->RetrieveCalls, 2);
	}

	// `KN_RETURN` in save mode remaps, toggles and redraws the list.
	{
		CNC_LoadDlg_Record_Reset();
		CNC_LoadDlg_Push_Input(KN_RETURN);
		CNC_LoadDlg_Push_Input(KN_ESC);
		LoadOptionsClass dialog(LoadOptionsClass::SAVE);
		int result = dialog.Process();

		const CNC_LoadDlg_Record *record = CNC_LoadDlg_Record_Get();
		expect_int("the remapped save dialog returns false", 0, result, 0);
		expect_int("InputCalls", 0, record->InputCalls, 2);
		expect_int("InputKeys[0]", 0, record->InputKeys[0], KN_RETURN);
		expect_int("InputKeys[1]", 0, record->InputKeys[1], KN_ESC);
		expect_int("MessageCalls", 0, record->MessageCalls, 1);
		expect_int("MessageText[0]", 0, record->MessageText[0], 182);
		expect_int("ToggleOffCalls", 0, record->ToggleOffCalls, 1);
		expect_int("ToggleOnCalls", 0, record->ToggleOnCalls, 1);
		expect_int("ExtractCalls", 0, record->ExtractCalls, 1);
		expect_int("DrawAllCalls", 0, record->DrawAllCalls, 1);
		expect_int("HideMouseCalls", 0, record->HideMouseCalls, 3);
		expect_int("ShowMouseCalls", 0, record->ShowMouseCalls, 3);
		expect_int("DialogBoxCalls", 0, record->DialogBoxCalls, 2);
		expect_int("FocusCalls", 0, record->FocusCalls, 3);
	}

	// `sprintf(fname, "SAVEGAME.%03d", game_num)` is the crate's fixed shim.
	{
		int numbers[] = {0, 1, 7, 42, 99, 100, 999, -5};
		for (int number : numbers) {
			char rust_name[16];
			char cpp_name[16];
			std::memset(rust_name, 0x7f, sizeof(rust_name));
			std::memset(cpp_name, 0x7f, sizeof(cpp_name));
			cnc_loaddlg_savegame_name(rust_name, number);
			std::snprintf(cpp_name, sizeof(cpp_name), "SAVEGAME.%03d", number);
			expect_string("the save-game file name", rust_name, cpp_name);
		}
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
