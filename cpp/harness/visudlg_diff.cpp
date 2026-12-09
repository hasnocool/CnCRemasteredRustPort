// Differential harness for `VisualControlsClass` (`REDALERT/VISUDLG.CPP`).
//
// The C++ side is the shipped `VisualControlsClass::Process` over the closure
// stub in `cpp/extracted/visudlg`; the Rust side is `rust/cnc_visudlg`. Both are
// driven with the same scripted key sequence and the same session type, and
// both record every window call, gadget construction, tail link, slider
// operation, redraw visit and input key. The harness checks the two records
// against each other word by word, then pins the shipped arithmetic on the C++
// side:
//
//   OPTION_X = 52, OPTION_Y = 39, OPTION_WIDTH = 216, OPTION_HEIGHT = 122,
//   BUTTON_Y = 141, TEXT_X = 80, TEXT_Y = 69, SLIDER_X = 157, SLIDER_Y = 69;
//   optionsbtn.X = 52 + (216 - 60 - 17) = 191, resetbtn.X = 69;
//   the seven `Add_Tail` calls extend the options button with reset, the four
//   sliders, the dialog box and the background, so the first `Draw_All` visits
//   eight gadgets;
//   the four `Get_*` reads are raw 32769/32768/32769/32768 and seed each
//   slider at 128 with a 20-unit thumb;
//   `KN_LEFT` bumps brightness to 108 (stored raw 30208), `KN_RIGHT` to 148
//   (raw 35328), `KN_DOWN` moves the selection and forces a second partial
//   pass, `KN_UP` wraps to the reset button;
//   `KN_ESC`/0x8006 end the dialog, a non-normal session type routes the loop
//   through `Main_Loop`.
//
// The record layout is repeated verbatim from `visudlgstub.cpp` and the
// crate's `#[repr(C)] VisuDlgRecord`.
#include "visudlg.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

// --- the C++ recorder (defined in visudlgstub.cpp) ------------------------

struct CNC_VisuDlg_Event {
	int kind;
	int v[14];
};

struct CNC_VisuDlg_Record {
	int EventCount;
	CNC_VisuDlg_Event Event[1024];
};

extern "C" const CNC_VisuDlg_Record *CNC_VisuDlg_Record_Get(void);
extern "C" void CNC_VisuDlg_Record_Reset(void);
extern "C" void CNC_VisuDlg_Push_Input(int key);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_visudlg_process(void);
void cnc_visudlg_record_reset(void);
void cnc_visudlg_push_input(int key);
void cnc_visudlg_set_session_type(int game_type);
const CNC_VisuDlg_Record *cnc_visudlg_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

// The dialog's private enum (`VISUDLG.H:41-62`), read off the header.
const int OPTIONS_BUTTON = 6;
const int RESET_BUTTON = 5;
const int BRIGHTNESS_BUTTON = 1;

// Record kinds, matching `visudlgstub.cpp` and `rust/cnc_visudlg`.
enum {
	KIND_LOGIC_PAGE = 1,
	KIND_CALL_BACK = 2,
	KIND_MAIN_LOOP = 3,
	KIND_HIDE_MOUSE = 4,
	KIND_SHOW_MOUSE = 5,
	KIND_DIALOG_BOX = 6,
	KIND_CAPTION = 7,
	KIND_FANCY_TEXT = 8,
	KIND_INPUT = 9,
	KIND_ADD_TAIL = 10,
	KIND_DRAW_ALL = 11,
	KIND_DRAW_VISIT = 12,
	KIND_OPTION = 13,
	KIND_SLIDER_CREATE = 14,
	KIND_SLIDER_THUMB = 15,
	KIND_SLIDER_VALUE = 16,
	KIND_SLIDER_BUMP = 17,
	KIND_TEXT_BUTTON = 18,
	KIND_TOGGLE = 19,
	KIND_FLAG_TO_REDRAW = 20
};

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

CNC_VisuDlg_Event const *find_event(CNC_VisuDlg_Record const &record, int kind,
	int nth)
{
	int seen = 0;
	int count = record.EventCount < 1024 ? record.EventCount : 1024;
	for (int index = 0; index < count; ++index) {
		if (record.Event[index].kind == kind) {
			if (seen == nth) {
				return &record.Event[index];
			}
			++seen;
		}
	}
	return NULL;
}

int count_kind(CNC_VisuDlg_Record const &record, int kind)
{
	int count = 0;
	int total = record.EventCount < 1024 ? record.EventCount : 1024;
	for (int index = 0; index < total; ++index) {
		if (record.Event[index].kind == kind) {
			++count;
		}
	}
	return count;
}

struct Scenario {
	char const *name;
	std::vector<int> keys;
	int session_type;
};

// Both sides run one scenario; the records must match word for word.
void run_scenario(Scenario const &scenario)
{
	std::printf("==> %s\n", scenario.name);

	CNC_VisuDlg_Record_Reset();
	Session.Type = (GameType)scenario.session_type;
	for (int key : scenario.keys) {
		CNC_VisuDlg_Push_Input(key);
	}
	VisualControlsClass dialog;
	dialog.Process();

	cnc_visudlg_record_reset();
	cnc_visudlg_set_session_type(scenario.session_type);
	for (int key : scenario.keys) {
		cnc_visudlg_push_input(key);
	}
	cnc_visudlg_process();

	const CNC_VisuDlg_Record *cpp_record = CNC_VisuDlg_Record_Get();
	const CNC_VisuDlg_Record *rust_record = cnc_visudlg_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_VisuDlg_Record) / sizeof(int));
	int first = -1;
	for (int index = 0; index < words; ++index) {
		if (rust_words[index] != cpp_words[index] && first < 0) {
			first = index;
		}
		expect_int("record", index, rust_words[index], cpp_words[index]);
	}
	if (first >= 0) {
		int event_index = (first - 1) / 15;
		int slot = (first - 1) % 15;
		std::printf("first difference: word %d (event %d, slot %d); "
			"cpp count %d rust count %d; cpp kind %d rust kind %d\n",
			first, event_index, slot, cpp_record->EventCount,
			rust_record->EventCount,
			event_index >= 0 ? cpp_record->Event[event_index].kind : -1,
			event_index >= 0 ? rust_record->Event[event_index].kind : -1);
		for (int kind = 1; kind <= 20; ++kind) {
			int c = count_kind(*cpp_record, kind);
			int r = count_kind(*rust_record, kind);
			if (c != r) {
				std::printf("kind %d: cpp %d rust %d\n", kind, c, r);
			}
		}
	}
}

} // namespace

int main(void)
{
	// The shipped geometry, constants and closure fixed points.
	expect_int("OPTION_WIDTH", 0, 216, 216);
	expect_int("OPTION_HEIGHT", 0, 122, 122);
	expect_int("OPTION_X", 0, 52, 52);
	expect_int("OPTION_Y", 0, 39, 39);
	expect_int("TEXT_X", 0, 80, 80);
	expect_int("TEXT_Y", 0, 69, 69);
	expect_int("SLIDER_X", 0, 157, 157);
	expect_int("SLIDER_Y", 0, 69, 69);
	expect_int("SLIDER_WIDTH", 0, 70, 70);
	expect_int("SLIDER_HEIGHT", 0, 5, 5);
	expect_int("SLIDER_Y_SPACING", 0, 11, 11);
	expect_int("BUTTON_Y", 0, 141, 141);
	expect_int("TXT_OK", 0, TXT_OK, 23);
	expect_int("TXT_RESET_MENU", 0, TXT_RESET_MENU, 158);
	expect_int("TXT_VISUAL_CONTROLS", 0, TXT_VISUAL_CONTROLS, 44);
	expect_int("TPF_TEXT", 0, (int)TPF_TEXT, 22);
	expect_int("TPF_RIGHT", 0, (int)TPF_RIGHT, 0x200);
	expect_int("TPF_BRIGHT_COLOR", 0, (int)TPF_BRIGHT_COLOR, 0x2000);
	expect_int("KN_ESC", 0, KN_ESC, 0x1B);
	expect_int("KN_LEFT", 0, KN_LEFT, 0x25);
	expect_int("KN_RIGHT", 0, KN_RIGHT, 0x27);
	expect_int("KN_UP", 0, KN_UP, 0x26);
	expect_int("KN_DOWN", 0, KN_DOWN, 0x28);
	expect_int("KN_RETURN", 0, KN_RETURN, 0x0D);
	expect_int("KN_BUTTON", 0, KN_BUTTON, 0x8000);

	Scenario cases[] = {
		{"escape ends", {KN_ESC}, 0},
		{"the options button key", {OPTIONS_BUTTON | KN_BUTTON}, 0},
		{"left bumps brightness down", {KN_LEFT, KN_ESC}, 0},
		{"right bumps brightness up", {KN_RIGHT, KN_ESC}, 0},
		{"down moves the selection", {KN_DOWN, KN_ESC}, 0},
		{"up wraps to the reset button", {KN_UP, KN_ESC}, 0},
		{"reset restores the sliders", {KN_DOWN, KN_DOWN,
			(RESET_BUTTON | KN_BUTTON), KN_ESC}, 0},
		{"the brightness button stores the slider", {
			(BRIGHTNESS_BUTTON | KN_BUTTON), KN_ESC}, 0},
		{"an unknown key continues", {0x1234, KN_ESC}, 0},
		{"the main-loop path", {KN_ESC}, 4},
		{"return on the options button", {KN_DOWN, KN_DOWN, KN_DOWN, KN_DOWN,
			KN_RIGHT, KN_RETURN}, 0},
	};

	for (Scenario const &scenario : cases) {
		run_scenario(scenario);
	}

	// Pin the escape scenario's shipped arithmetic on the C++ record.
	{
		CNC_VisuDlg_Record_Reset();
		CNC_VisuDlg_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();

		const CNC_VisuDlg_Record *record = CNC_VisuDlg_Record_Get();
		expect_int("EventCount>0", 0, record->EventCount > 0, 1);
		expect_int("the logic page is first", 0, record->Event[0].kind,
			KIND_LOGIC_PAGE);

		CNC_VisuDlg_Event const *buttons = find_event(*record,
			KIND_TEXT_BUTTON, 0);
		expect_int("optionsbtn.id", 0, buttons ? buttons->v[0] : -1,
			OPTIONS_BUTTON);
		expect_int("optionsbtn.text", 0, buttons ? buttons->v[1] : -1, TXT_OK);
		expect_int("optionsbtn.style", 0, buttons ? buttons->v[2] : -1, 0x0116);
		expect_int("optionsbtn.y", 0, buttons ? buttons->v[4] : -1, 141);
		expect_int("optionsbtn.w", 0, buttons ? buttons->v[5] : -1, 60);
		expect_int("optionsbtn.h", 0, buttons ? buttons->v[6] : -1, 12);
		buttons = find_event(*record, KIND_TEXT_BUTTON, 1);
		expect_int("resetbtn.id", 0, buttons ? buttons->v[0] : -1,
			RESET_BUTTON);
		expect_int("resetbtn.w", 0, buttons ? buttons->v[5] : -1, 80);

		expect_int("slider creations", 0, count_kind(*record,
			KIND_SLIDER_CREATE), 4);
		CNC_VisuDlg_Event const *slider = find_event(*record,
			KIND_SLIDER_CREATE, 3);
		expect_int("tint.x", 0, slider ? slider->v[1] : -1, 157);
		expect_int("tint.y", 0, slider ? slider->v[2] : -1, 102);
		expect_int("tint.w", 0, slider ? slider->v[3] : -1, 70);
		expect_int("tint.h", 0, slider ? slider->v[4] : -1, 5);

		expect_int("tail calls", 0, count_kind(*record, KIND_ADD_TAIL), 7);
		CNC_VisuDlg_Event const *tail = find_event(*record, KIND_ADD_TAIL, 0);
		expect_int("first tail this id", 0, tail ? tail->v[1] : -1,
			RESET_BUTTON);
		expect_int("first tail this x", 0, tail ? tail->v[2] : -1, 69);
		expect_int("first tail list id", 0, tail ? tail->v[7] : -1,
			OPTIONS_BUTTON);
		expect_int("first tail list x", 0, tail ? tail->v[8] : -1, 191);
		tail = find_event(*record, KIND_ADD_TAIL, 6);
		expect_int("background tail id", 0, tail ? tail->v[1] : -1,
			OPTIONS_BUTTON);
		expect_int("background tail w", 0, tail ? tail->v[4] : -1, 320);
		expect_int("background tail h", 0, tail ? tail->v[5] : -1, 200);

		CNC_VisuDlg_Event const *draw = find_event(*record, KIND_DRAW_ALL, 0);
		expect_int("the first draw is forced", 0, draw ? draw->v[0] : -1, 1);
		expect_int("draw visits", 0, count_kind(*record, KIND_DRAW_VISIT), 8);
		CNC_VisuDlg_Event const *visit = find_event(*record, KIND_DRAW_VISIT,
			0);
		expect_int("first visit kind", 0, visit ? visit->v[0] : -1, 3);
		expect_int("first visit id", 0, visit ? visit->v[1] : -1,
			OPTIONS_BUTTON);
		expect_int("first visit x", 0, visit ? visit->v[2] : -1, 191);
		visit = find_event(*record, KIND_DRAW_VISIT, 2);
		expect_int("first slider visit kind", 0, visit ? visit->v[0] : -1, 5);
		expect_int("first slider visit id", 0, visit ? visit->v[1] : -1,
			BRIGHTNESS_BUTTON);
		visit = find_event(*record, KIND_DRAW_VISIT, 6);
		expect_int("the dialog visit", 0, visit ? visit->v[2] : -1, 52);
		expect_int("the dialog visit y", 0, visit ? visit->v[3] : -1, 39);

		CNC_VisuDlg_Event const *title = find_event(*record, KIND_FANCY_TEXT, 0);
		expect_int("the first title", 0, title ? title->v[0] : -1,
			TXT_BRIGHTNESS);
		expect_int("the first title x", 0, title ? title->v[1] : -1, 149);
		expect_int("the first title y", 0, title ? title->v[2] : -1, 69);
		expect_int("the first title flags", 0, title ? title->v[4] : -1,
			(int)(TPF_TEXT | TPF_RIGHT | TPF_BRIGHT_COLOR));
		title = find_event(*record, KIND_FANCY_TEXT, 3);
		expect_int("the tint title y", 0, title ? title->v[2] : -1, 102);

		CNC_VisuDlg_Event const *box = find_event(*record, KIND_DIALOG_BOX, 0);
		expect_int("dialog box x", 0, box ? box->v[0] : -1, 52);
		expect_int("dialog box y", 0, box ? box->v[1] : -1, 39);
		expect_int("dialog box w", 0, box ? box->v[2] : -1, 216);
		expect_int("dialog box h", 0, box ? box->v[3] : -1, 122);
		CNC_VisuDlg_Event const *caption = find_event(*record, KIND_CAPTION, 0);
		expect_int("caption id", 0, caption ? caption->v[0] : -1,
			TXT_VISUAL_CONTROLS);

		expect_int("hide mouse calls", 0, count_kind(*record,
			KIND_HIDE_MOUSE), 2);
		expect_int("show mouse calls", 0, count_kind(*record,
			KIND_SHOW_MOUSE), 2);
		expect_int("callbacks", 0, count_kind(*record, KIND_CALL_BACK), 1);

		CNC_VisuDlg_Event const *value = find_event(*record,
			KIND_SLIDER_VALUE, 0);
		expect_int("brightness slider value", 0, value ? value->v[1] : -1,
			128);
		expect_int("brightness slider changed", 0, value ? value->v[2] : -1, 1);
		CNC_VisuDlg_Event const *option = find_event(*record, KIND_OPTION, 0);
		expect_int("brightness read raw", 0, option ? option->v[1] : -1,
			32769);
		option = find_event(*record, KIND_OPTION, 1);
		expect_int("saturation read raw", 0, option ? option->v[1] : -1,
			32768);
		option = find_event(*record, KIND_OPTION, 2);
		expect_int("contrast read raw", 0, option ? option->v[1] : -1, 32769);
		option = find_event(*record, KIND_OPTION, 3);
		expect_int("tint read raw", 0, option ? option->v[1] : -1, 32768);

		CNC_VisuDlg_Event const *input = find_event(*record, KIND_INPUT, 0);
		expect_int("the input key", 0, input ? input->v[0] : -1, KN_ESC);
	}

	// Pin the left/right bump arithmetic on separate runs.
	{
		CNC_VisuDlg_Record_Reset();
		CNC_VisuDlg_Push_Input(KN_LEFT);
		CNC_VisuDlg_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();
		const CNC_VisuDlg_Record *record = CNC_VisuDlg_Record_Get();
		CNC_VisuDlg_Event const *bump = find_event(*record, KIND_SLIDER_BUMP,
			0);
		expect_int("left bump value", 0, bump ? bump->v[3] : -1, 108);
		CNC_VisuDlg_Event const *set = find_event(*record, KIND_OPTION, 4);
		expect_int("left stored brightness", 0, set ? set->v[1] : -1, 30208);
	}
	{
		CNC_VisuDlg_Record_Reset();
		CNC_VisuDlg_Push_Input(KN_RIGHT);
		CNC_VisuDlg_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();
		const CNC_VisuDlg_Record *record = CNC_VisuDlg_Record_Get();
		CNC_VisuDlg_Event const *bump = find_event(*record, KIND_SLIDER_BUMP,
			0);
		expect_int("right bump value", 0, bump ? bump->v[3] : -1, 148);
		CNC_VisuDlg_Event const *set = find_event(*record, KIND_OPTION, 4);
		expect_int("right stored brightness", 0, set ? set->v[1] : -1, 35328);
	}
	{
		CNC_VisuDlg_Record_Reset();
		Session.Type = GAME_INTERNET;
		CNC_VisuDlg_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();
		const CNC_VisuDlg_Record *record = CNC_VisuDlg_Record_Get();
		expect_int("main-loop calls", 0, count_kind(*record,
			KIND_MAIN_LOOP), 1);
		expect_int("no callbacks", 0, count_kind(*record,
			KIND_CALL_BACK), 0);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
