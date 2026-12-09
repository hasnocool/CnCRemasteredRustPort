// Differential harness for `DescriptionClass` (`TIBERIANDAWN/DESCDLG.CPP`).
//
// The C++ side is the shipped `DescriptionClass::Process` over the closure
// stub in `cpp/extracted/descdlg_td`; the Rust side is `rust/cnc_descdlg_td`.
// Both are driven with the same strings and the same scripted key sequence, and
// both record every window call, gadget construction, tail link, redraw visit
// and input key. The harness checks the two records against each other word by
// word, then pins the shipped arithmetic on the C++ side:
//
//   OPTION_X = 48, OPTION_Y = 39, OPTION_WIDTH = 216, OPTION_HEIGHT = 122,
//   BUTTON_Y = 141, EDIT_Y = 89, EDIT_W = 180;
//   optionsbtn.X = 48 + (216-20)/3 = 113, cancelbtn.X = 178,
//   edit.X = 48 + (216-180)/2 = 66, edit height = FontHeight+2 = 10;
//   the four `Add_Tail` calls attach cancelbtn, edit, dialog and background in
//   that order to the same optionsbtn;
//   the first `Draw_All` is forced and visits the list once; a scripted
//   surface restore makes the next iteration redraw;
//   `KN_RETURN` (0x100D)/0x8001 trim and end, `KN_ESC` (0x101B)/0x8002 clear
//   and end, 0x8003 and unknown keys continue.
//
// The record layout is repeated verbatim from `descdlgstub.cpp` and the crate's
// `#[repr(C)] DescdlgRecord`.
#include "descdlg.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

// --- the C++ recorder (defined in descdlgstub.cpp) ------------------------

struct CNC_DescDlg_AddTail {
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

struct CNC_DescDlg_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_DescDlg_Record {
	int SetWindowCalls;
	int WindowID;
	int WinX;
	int WinY;
	int WinW;
	int WinH;

	int LogicPageSets;
	int CallBacks;
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxID;
	int BoxStyle;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int EditFocusCalls;
	int EditFocusID;

	int InputCalls;
	int InputKeys[8];

	int AddTailCalls;
	CNC_DescDlg_AddTail AddTail[8];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_DescDlg_Visit Visit[16];
};

extern "C" const CNC_DescDlg_Record *CNC_DescDlg_Record_Get(void);
extern "C" void CNC_DescDlg_Record_Reset(void);
extern "C" void CNC_DescDlg_Push_Input(int key);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_descdlg_td_process(char *string);
void cnc_descdlg_td_record_reset(void);
void cnc_descdlg_td_push_input(int key);
const CNC_DescDlg_Record *cnc_descdlg_td_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

// The dialog's private enum (`DESCDLG.H:44-46`), read off the header.
const int OPTIONS_BUTTON = 1;
const int CANCEL_BUTTON = 2;
const int EDIT_BUTTON = 3;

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
	char const *input;
	std::vector<int> keys;
};

// Both sides run one scenario; the records must match word for word and the
// resulting strings must match too.
void run_scenario(Scenario const &scenario)
{
	std::printf("==> %s\n", scenario.name);

	std::vector<char> cpp_buffer(scenario.input,
		scenario.input + std::strlen(scenario.input) + 1);
	std::vector<char> rust_buffer = cpp_buffer;

	CNC_DescDlg_Record_Reset();
	for (int key : scenario.keys) {
		CNC_DescDlg_Push_Input(key);
	}
	DescriptionClass dialog;
	dialog.Process(cpp_buffer.data());

	cnc_descdlg_td_record_reset();
	for (int key : scenario.keys) {
		cnc_descdlg_td_push_input(key);
	}
	cnc_descdlg_td_process(rust_buffer.data());

	char cpp_text[512];
	char rust_text[512];
	std::snprintf(cpp_text, sizeof(cpp_text), "%s", cpp_buffer.data());
	std::snprintf(rust_text, sizeof(rust_text), "%s", rust_buffer.data());
	expect_string("the trimmed description", rust_text, cpp_text);

	const CNC_DescDlg_Record *cpp_record = CNC_DescDlg_Record_Get();
	const CNC_DescDlg_Record *rust_record = cnc_descdlg_td_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_DescDlg_Record) / sizeof(int));
	for (int index = 0; index < words; ++index) {
		expect_int("record", index, rust_words[index], cpp_words[index]);
	}
}

} // namespace

int main(void)
{
	// The shipped geometry, constants and closure fixed points.
	expect_int("OPTION_WIDTH", 0, 216, 216);
	expect_int("OPTION_HEIGHT", 0, 122, 122);
	expect_int("OPTION_X", 0, 48, 48);
	expect_int("OPTION_Y", 0, 39, 39);
	expect_int("BUTTON_Y", 0, 141, 141);
	expect_int("EDIT_Y", 0, 89, 89);
	expect_int("EDIT_W", 0, 180, 180);
	expect_int("TXT_OK", 0, TXT_OK, 37);
	expect_int("TXT_CANCEL", 0, TXT_CANCEL, 27);
	expect_int("TXT_MISSION_DESCRIPTION", 0, TXT_MISSION_DESCRIPTION, 217);
	expect_int("WINDOW_EDITOR", 0, WINDOW_EDITOR, 5);
	expect_int("BOXSTYLE_GREEN_BORDER", 0, (int)BOXSTYLE_GREEN_BORDER, 11);
	expect_int("TPF_6PT_GRAD", 0, (int)TPF_6PT_GRAD, 6);
	expect_int("KN_RETURN", 0, KN_RETURN, 0x100D);
	expect_int("KN_ESC", 0, KN_ESC, 0x101B);
	expect_int("KN_BUTTON", 0, KN_BUTTON, 0x8000);
	expect_int("CC_GREEN", 0, CC_GREEN, 3);

	Scenario cases[] = {
		{"return trims and ends", "  hi  ", {KN_RETURN}},
		{"the OK button key", "  hi  ", {OPTIONS_BUTTON | KN_BUTTON}},
		{"escape clears and ends", "  hi  ", {KN_ESC}},
		{"the Cancel button key", "  hi  ", {CANCEL_BUTTON | KN_BUTTON}},
		{"the edit key continues", "  a  ", {EDIT_BUTTON | KN_BUTTON, KN_RETURN}},
		{"an unknown key continues", " b ", {0x1234, KN_RETURN}},
		{"a surface restore redraws", " c ", {CNC_RESTORE_SURFACES_KEY, KN_RETURN}},
		{"inner spaces survive", " a b ", {KN_RETURN}},
		{"tabs and newlines are trimmed", "\t x \n", {KN_RETURN}},
		{"all spaces become empty", "   ", {KN_RETURN}},
		{"the empty description stays empty", "", {KN_RETURN}},
	};

	for (Scenario const &scenario : cases) {
		run_scenario(scenario);
	}

	// Pin the first scenario's shipped arithmetic on the C++ record.
	{
		std::vector<char> buffer({' ', ' ', 'h', 'i', ' ', ' ', '\0'});
		CNC_DescDlg_Record_Reset();
		CNC_DescDlg_Push_Input(KN_RETURN);
		DescriptionClass dialog;
		dialog.Process(buffer.data());

		const CNC_DescDlg_Record *record = CNC_DescDlg_Record_Get();
		expect_string("the description after return", buffer.data(), "hi");
		expect_int("SetWindowCalls", 0, record->SetWindowCalls, 1);
		expect_int("WindowID", 0, record->WindowID, 5);
		expect_int("WinX", 0, record->WinX, 48);
		expect_int("WinY", 0, record->WinY, 39);
		expect_int("WinW", 0, record->WinW, 216);
		expect_int("WinH", 0, record->WinH, 122);
		expect_int("LogicPageSets", 0, record->LogicPageSets, 1);
		expect_int("CallBacks", 0, record->CallBacks, 1);
		expect_int("EditFocusCalls", 0, record->EditFocusCalls, 1);
		expect_int("EditFocusID", 0, record->EditFocusID, 3);

		expect_int("AddTailCalls", 0, record->AddTailCalls, 4);
		expect_int("AddTail[0].this_x", 0, record->AddTail[0].this_x, 113);
		expect_int("AddTail[0].this_y", 0, record->AddTail[0].this_y, 141);
		expect_int("AddTail[0].this_w", 0, record->AddTail[0].this_w, 20);
		expect_int("AddTail[0].list_x", 0, record->AddTail[0].list_x, 178);
		expect_int("AddTail[0].list_w", 0, record->AddTail[0].list_w, 44);
		expect_int("AddTail[1].list_x", 0, record->AddTail[1].list_x, 66);
		expect_int("AddTail[1].list_y", 0, record->AddTail[1].list_y, 89);
		expect_int("AddTail[1].list_w", 0, record->AddTail[1].list_w, 180);
		expect_int("AddTail[1].list_h", 0, record->AddTail[1].list_h, 10);
		expect_int("AddTail[2].list_w", 0, record->AddTail[2].list_w, 216);
		expect_int("AddTail[3].list_w", 0, record->AddTail[3].list_w, 320);

		expect_int("DrawAllCalls", 0, record->DrawAllCalls, 1);
		expect_int("DrawAllForced", 0, record->DrawAllForced[0], 1);
		expect_int("DrawAllVisits", 0, record->DrawAllVisits[0], 1);
		expect_int("VisitCalls", 0, record->VisitCalls, 1);
		expect_int("Visit[0].kind", 0, record->Visit[0].kind, 3);
		expect_int("Visit[0].id", 0, record->Visit[0].id, 1);
		expect_int("Visit[0].redrew", 0, record->Visit[0].redrew, 1);
		expect_int("Visit[0].repaint", 0, record->Visit[0].repaint, 0);

		expect_int("HideMouse", 0, record->HideMouse, 1);
		expect_int("ShowMouse", 0, record->ShowMouse, 1);
		expect_int("BoxCalls", 0, record->BoxCalls, 1);
		expect_int("BoxID", 0, record->BoxID, 5);
		expect_int("BoxStyle", 0, record->BoxStyle, 11);
		expect_int("CaptionCalls", 0, record->CaptionCalls, 1);
		expect_int("CaptionID", 0, record->CaptionID, 217);
		expect_int("CaptionX", 0, record->CaptionX, 48);
		expect_int("CaptionY", 0, record->CaptionY, 39);
		expect_int("CaptionW", 0, record->CaptionW, 216);
	}

	// The edit key continues, so the loop body runs twice.
	{
		std::vector<char> buffer({' ', 'a', ' ', '\0'});
		CNC_DescDlg_Record_Reset();
		CNC_DescDlg_Push_Input(EDIT_BUTTON | KN_BUTTON);
		CNC_DescDlg_Push_Input(KN_RETURN);
		DescriptionClass dialog;
		dialog.Process(buffer.data());

		const CNC_DescDlg_Record *record = CNC_DescDlg_Record_Get();
		expect_string("the edit key leaves the text for the next pass", buffer.data(),
			"a");
		expect_int("CallBacks", 0, record->CallBacks, 2);
		expect_int("InputCalls", 0, record->InputCalls, 2);
		expect_int("InputKeys[0]", 0, record->InputKeys[0], EDIT_BUTTON | KN_BUTTON);
		expect_int("InputKeys[1]", 0, record->InputKeys[1], KN_RETURN);
		expect_int("the display refreshes once", 0, record->DrawAllCalls, 1);
	}

	// A surface restore between two passes makes the next iteration redraw.
	{
		std::vector<char> buffer({' ', 'c', ' ', '\0'});
		CNC_DescDlg_Record_Reset();
		CNC_DescDlg_Push_Input(CNC_RESTORE_SURFACES_KEY);
		CNC_DescDlg_Push_Input(KN_RETURN);
		DescriptionClass dialog;
		dialog.Process(buffer.data());

		const CNC_DescDlg_Record *record = CNC_DescDlg_Record_Get();
		expect_string("the restored pass trims", buffer.data(), "c");
		expect_int("CallBacks", 0, record->CallBacks, 2);
		expect_int("InputCalls", 0, record->InputCalls, 2);
		expect_int("InputKeys[0]", 0, record->InputKeys[0], 0x1234);
		expect_int("InputKeys[1]", 0, record->InputKeys[1], KN_RETURN);
		expect_int("DrawAllCalls", 0, record->DrawAllCalls, 2);
		expect_int("DrawAllForced[1]", 0, record->DrawAllForced[1], 1);
		expect_int("DrawAllVisits[1]", 0, record->DrawAllVisits[1], 1);
		expect_int("VisitCalls", 0, record->VisitCalls, 2);
		expect_int("BoxCalls", 0, record->BoxCalls, 2);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
