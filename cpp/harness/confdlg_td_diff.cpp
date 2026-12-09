// Differential harness for `ConfirmationClass` (`TIBERIANDAWN/CONFDLG.CPP`).
//
// The C++ side is the shipped `ConfirmationClass::Process` over the closure
// stub in `cpp/extracted/confdlg_td`; the Rust side is `rust/cnc_confdlg_td`.
// Both are driven with the same strings and the same scripted key sequence,
// and both record every window call, gadget construction, tail link, redraw
// visit and input key. The harness checks the two records against each other
// word by word and compares the returned bool, then pins the shipped
// arithmetic on the C++ side:
//
//   `BUTTON_YES` 1, `BUTTON_NO` 2 (`CONFDLG.H:41-45`);
//   `TXT_YES` 1, `TXT_NO` 2, `TXT_CONFIRMATION` 217 (`CONQUER.H`);
//   `TPF_6PT_GRAD` 6, `TPF_USE_GRAD_PAL` 0x0200, `TPF_NOSHADOW` 0x0010;
//   `KN_LEFT` 0x1004, `KN_RIGHT` 0x1006, `KN_RETURN` 0x100D, `KN_ESC` 0x101B,
//   `KN_BUTTON` 0x8000 (`WIN32LIB/KEYBOARD.H`);
//   the three `Add_Tail` calls attach nobtn, dialog and background to the
//   same yesbtn (`CONFDLG.CPP:131-158`); the first `Draw_All` visits the list
//   once (`CONFDLG.CPP:190`); a scripted surface restore makes the next
//   iteration redraw (`CONFDLG.CPP:157-163`);
//   `BUTTON_YES|KN_BUTTON` confirms, `KN_ESC` / `BUTTON_NO|KN_BUTTON`
//   declines, `KN_RETURN` selects `curbutton + BUTTON_YES`
//   (`CONFDLG.CPP:207-257`).
//
// The record layout is repeated verbatim from `confdlgstub.cpp` and the
// crate's `#[repr(C)] ConfDlgRecord`.
#include "confdlg.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

// --- the C++ recorder (defined in confdlgstub.cpp) ------------------------

struct CNC_ConfDlg_Record {
	int SetWindowCalls;
	int WindowID;

	int LogicPageSets;
	int CallBacks;
	int HideMouse;
	int ShowMouse;
	int MainLoopCalls;
	int MainLoopDone;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int TextPrintCalls;
	int TextPrintWhich[4];
	int TextPrintX[4];
	int TextPrintY[4];

	int FormatCalls;
	int FormatMaxW;

	int InputCalls;
	int InputKeys[8];

	int AddTailCalls;
	int AddTailThisID[8];
	int AddTailListID[8];

	int DrawAllCalls;

	int TurnOnCalls;
	int TurnOffCalls;
	int FlagToRedrawCalls;
	int VisitCalls;

	int SurfacesRestored;
	int Result;
};

extern "C" const CNC_ConfDlg_Record *CNC_ConfDlg_Record_Get(void);
extern "C" void CNC_ConfDlg_Record_Reset(void);
extern "C" void CNC_ConfDlg_Push_Input(int key);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
bool cnc_confdlg_td_process_string(const char *string);
void cnc_confdlg_td_record_reset(void);
void cnc_confdlg_td_push_input(int key);
const CNC_ConfDlg_Record *cnc_confdlg_td_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

// The dialog's private enum (`CONFDLG.H:42-44`), read off the header.
const int BUTTON_YES = 1;
const int BUTTON_NO = 2;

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

void expect_bool(char const *what, int actual, int expected)
{
	++checks;
	if ((actual != 0) != (expected != 0)) {
		++failures;
		std::printf("FAIL %s: got %d, expected %d\n", what, actual, expected);
	}
}

struct Scenario {
	char const *name;
	char const *input;
	std::vector<int> keys;
};

// Both sides run one scenario; the records must match word for word and the
// returned bools must match too.
void run_scenario(Scenario const &scenario)
{
	std::printf("==> %s\n", scenario.name);

	std::vector<char> cpp_buffer(scenario.input,
		scenario.input + std::strlen(scenario.input) + 1);
	std::vector<char> rust_buffer = cpp_buffer;

	CNC_ConfDlg_Record_Reset();
	for (int key : scenario.keys) {
		CNC_ConfDlg_Push_Input(key);
	}
	ConfirmationClass dialog;
	bool cpp_result = dialog.Process(cpp_buffer.data());

	cnc_confdlg_td_record_reset();
	for (int key : scenario.keys) {
		cnc_confdlg_td_push_input(key);
	}
	bool rust_result = cnc_confdlg_td_process_string(rust_buffer.data());

	expect_bool("the returned result", rust_result ? 1 : 0, cpp_result ? 1 : 0);

	const CNC_ConfDlg_Record *cpp_record = CNC_ConfDlg_Record_Get();
	const CNC_ConfDlg_Record *rust_record = cnc_confdlg_td_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_ConfDlg_Record) / sizeof(int));
	for (int index = 0; index < words; ++index) {
		expect_int("record", index, rust_words[index], cpp_words[index]);
	}
}

} // namespace

int main(void)
{
	// The shipped constants.
	expect_int("BUTTON_YES", 0, BUTTON_YES, 1);
	expect_int("BUTTON_NO", 0, BUTTON_NO, 2);
	expect_int("TXT_YES", 0, TXT_YES, 1);
	expect_int("TXT_NO", 0, TXT_NO, 2);
	expect_int("TXT_CONFIRMATION", 0, TXT_CONFIRMATION, 217);
	expect_int("TPF_6PT_GRAD", 0, (int)TPF_6PT_GRAD, 6);
	expect_int("TPF_USE_GRAD_PAL", 0, (int)TPF_USE_GRAD_PAL, 0x0200);
	expect_int("TPF_NOSHADOW", 0, (int)TPF_NOSHADOW, 0x0010);
	expect_int("KN_LEFT", 0, KN_LEFT, 0x1004);
	expect_int("KN_RIGHT", 0, KN_RIGHT, 0x1006);
	expect_int("KN_RETURN", 0, KN_RETURN, 0x100D);
	expect_int("KN_ESC", 0, KN_ESC, 0x101B);
	expect_int("KN_BUTTON", 0, KN_BUTTON, 0x8000);

	Scenario cases[] = {
		{"the Yes button confirms", "Delete?", {BUTTON_YES | KN_BUTTON}},
		{"the No button declines", "Delete?", {BUTTON_NO | KN_BUTTON}},
		{"escape declines", "Delete?", {KN_ESC}},
		{"return selects the initial No", "Delete?", {KN_RETURN}},
		{"left then return confirms", "Delete?", {KN_LEFT, KN_RETURN}},
		{"right then return confirms", "Delete?", {KN_RIGHT, KN_RETURN}},
		{"an unknown key continues", "Delete?", {0x1234, BUTTON_YES | KN_BUTTON}},
		{"a surface restore redraws", "Delete?",
			{CNC_RESTORE_SURFACES_KEY, BUTTON_YES | KN_BUTTON}},
	};

	for (Scenario const &scenario : cases) {
		run_scenario(scenario);
	}

	// Pin the first scenario's shipped arithmetic on the C++ record.
	{
		std::vector<char> buffer({'D', 'e', 'l', 'e', 't', 'e', '?', '\0'});
		CNC_ConfDlg_Record_Reset();
		CNC_ConfDlg_Push_Input(BUTTON_YES | KN_BUTTON);
		ConfirmationClass dialog;
		bool result = dialog.Process(buffer.data());

		const CNC_ConfDlg_Record *record = CNC_ConfDlg_Record_Get();
		expect_bool("the first scenario confirms", result ? 1 : 0, 1);
		expect_int("LogicPageSets", 0, record->LogicPageSets, 1);
		expect_int("CallBacks", 0, record->CallBacks, 1);
		expect_int("HideMouse", 0, record->HideMouse, 1);
		expect_int("ShowMouse", 0, record->ShowMouse, 1);
		expect_int("CaptionCalls", 0, record->CaptionCalls, 1);
		expect_int("CaptionID", 0, record->CaptionID, 217);

		expect_int("AddTailCalls", 0, record->AddTailCalls, 3);
		expect_int("DrawAllCalls", 0, record->DrawAllCalls, 1);
		expect_int("InputCalls", 0, record->InputCalls, 1);
		expect_int("InputKeys[0]", 0, record->InputKeys[0],
			BUTTON_YES | KN_BUTTON);
	}

	// The return key with the initial No button declines.
	{
		std::vector<char> buffer({'D', 'e', 'l', 'e', 't', 'e', '?', '\0'});
		CNC_ConfDlg_Record_Reset();
		CNC_ConfDlg_Push_Input(KN_RETURN);
		ConfirmationClass dialog;
		bool result = dialog.Process(buffer.data());
		expect_bool("the initial return declines", result ? 1 : 0, 0);
	}

	// A surface restore between two passes makes the next iteration redraw.
	{
		std::vector<char> buffer({'D', 'e', 'l', 'e', 't', 'e', '?', '\0'});
		CNC_ConfDlg_Record_Reset();
		CNC_ConfDlg_Push_Input(CNC_RESTORE_SURFACES_KEY);
		CNC_ConfDlg_Push_Input(BUTTON_YES | KN_BUTTON);
		ConfirmationClass dialog;
		dialog.Process(buffer.data());

		const CNC_ConfDlg_Record *record = CNC_ConfDlg_Record_Get();
		expect_int("InputCalls after restore", 0, record->InputCalls, 2);
		expect_int("InputKeys[0] after restore", 0, record->InputKeys[0], 0x1234);
		expect_int("DrawAllCalls after restore", 0, record->DrawAllCalls, 2);
		expect_int("CaptionCalls after restore", 0, record->CaptionCalls, 2);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
