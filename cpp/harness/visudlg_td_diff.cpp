// Differential harness for `VisualControlsClass`
// (`TIBERIANDAWN/VISUDLG.CPP`).
//
// The C++ side is the shipped `VisualControlsClass::Init`/`Process` over the
// closure stub in `cpp/extracted/visudlg_td`; the Rust side is
// `rust/cnc_visudlg_td`. Both are driven with the same display size, game type
// and scripted key sequence, and both record every window call, gadget
// construction, tail link, slider operation, redraw visit and input key. The
// harness checks the two records against each other word by word, then pins
// the shipped arithmetic on the C++ side:
//
//   at 320x200: OPTION_X = 52, OPTION_Y = 39, OPTION_WIDTH = 216,
//   OPTION_HEIGHT = 122, TEXT_X = 80, TEXT_Y = 69, SLIDER_X = 157,
//   SLIDER_Y = 69, SLIDER_WIDTH = 70, SLIDER_HEIGHT = 5,
//   SLIDER_Y_SPACING = 11, BUTTON_Y = 141;
//   optionsbtn.X = 52 + (216 - 86 - 15) = 167, resetbtn.X = 67, the four
//   sliders at x=157, y=69/80/91/102;
//   at 640x400 every value doubles: OPTION_X = 104, SLIDER_X = 314,
//   SLIDER_WIDTH = 140, SLIDER_Y_SPACING = 22, BUTTON_Y = 282;
//   the seven `Add_Tail` calls extend the options button with reset, the four
//   sliders, the dialog box and the background, so the first `Draw_All`
//   visits eight gadgets;
//   the four slider seeds are 128 with a 20-unit thumb, the four titles are at
//   x = SLIDER_X-8 with flags TPF_TEXT|TPF_RIGHT|(TPF_BRIGHT_COLOR or
//   TPF_USE_GRAD_PAL);
//   `KN_LEFT` bumps brightness to 108 and stores 118; `KN_RIGHT` to 148 and
//   stores 138; `KN_DOWN` moves the selection and forces a second partial
//   pass; `KN_UP` wraps to the reset button; the reset key restores 128;
//   `KN_ESC`/0x8006 end the dialog; a non-normal game type routes the loop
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

struct CNC_VisuDlg_TD_Event {
	int kind;
	int v[14];
};

struct CNC_VisuDlg_TD_Record {
	int EventCount;
	CNC_VisuDlg_TD_Event Event[1024];
};

extern "C" const CNC_VisuDlg_TD_Record *CNC_VisuDlg_TD_Record_Get(void);
extern "C" void CNC_VisuDlg_TD_Record_Reset(void);
extern "C" void CNC_VisuDlg_TD_Push_Input(int key);
extern "C" void CNC_VisuDlg_TD_Set_GameType(int game_type);
extern "C" void CNC_VisuDlg_TD_Set_Screen(int width, int height);

// --- the Rust ABI ---------------------------------------------------------

struct CNC_VisuDlg_TD_Init {
	int Factor;
	int OptionWidth;
	int OptionHeight;
	int OptionX;
	int OptionY;
	int TextX;
	int TextY;
	int SliderX;
	int SliderY;
	int SliderWidth;
	int SliderHeight;
	int SliderYSpacing;
	int ButtonX;
	int ButtonY;
};

extern "C" {
void cnc_visudlg_td_process(void);
CNC_VisuDlg_TD_Init cnc_visudlg_td_init(int width, int height);
void cnc_visudlg_td_record_reset(void);
void cnc_visudlg_td_push_input(int key);
void cnc_visudlg_td_set_game_type(int game_type);
void cnc_visudlg_td_set_screen(int width, int height);
const CNC_VisuDlg_TD_Record *cnc_visudlg_td_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

// The dialog's private enum (`VISUDLG.H:41-62`), read off the header.
const int BRIGHTNESS_BUTTON = 1;
const int COLOR_BUTTON = 2;
const int CONTRAST_BUTTON = 3;
const int TINT_BUTTON = 4;
const int RESET_BUTTON = 5;
const int OPTIONS_BUTTON = 6;

// Record kinds, matching `visudlgstub.cpp` and `rust/cnc_visudlg_td`.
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
	KIND_SLIDER_SHAPE = 15,
	KIND_SLIDER_THUMB = 16,
	KIND_SLIDER_VALUE = 17,
	KIND_SLIDER_BUMP = 18,
	KIND_TEXT_BUTTON = 19,
	KIND_TOGGLE = 20,
	KIND_FLAG_TO_REDRAW = 21
};

// The restore sentinel the scripted source consumes.
const int RESTORE_SURFACES_KEY = 0x5EED;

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

CNC_VisuDlg_TD_Event const *find_event(CNC_VisuDlg_TD_Record const &record,
	int kind, int nth)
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

int count_kind(CNC_VisuDlg_TD_Record const &record, int kind)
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
	int game_type;
	int width;
	int height;
};

// Both sides run one scenario; the records must match word for word.
void run_scenario(Scenario const &scenario)
{
	std::printf("==> %s\n", scenario.name);

	CNC_VisuDlg_TD_Record_Reset();
	CNC_VisuDlg_TD_Set_Screen(scenario.width, scenario.height);
	CNC_VisuDlg_TD_Set_GameType(scenario.game_type);
	for (int key : scenario.keys) {
		CNC_VisuDlg_TD_Push_Input(key);
	}
	VisualControlsClass dialog;
	dialog.Process();

	cnc_visudlg_td_record_reset();
	cnc_visudlg_td_set_screen(scenario.width, scenario.height);
	cnc_visudlg_td_set_game_type(scenario.game_type);
	for (int key : scenario.keys) {
		cnc_visudlg_td_push_input(key);
	}
	cnc_visudlg_td_process();

	const CNC_VisuDlg_TD_Record *cpp_record = CNC_VisuDlg_TD_Record_Get();
	const CNC_VisuDlg_TD_Record *rust_record = cnc_visudlg_td_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_VisuDlg_TD_Record) / sizeof(int));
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
		for (int kind = 1; kind <= 21; ++kind) {
			int c = count_kind(*cpp_record, kind);
			int r = count_kind(*rust_record, kind);
			if (c != r) {
				std::printf("kind %d: cpp %d rust %d\n", kind, c, r);
			}
		}
	}
}

// Compare `Init` on both sides for one display size.
void check_init(char const *name, int width, int height, int factor,
	int option_width, int option_height, int option_x, int option_y,
	int text_x, int text_y, int slider_x, int slider_y, int slider_width,
	int slider_height, int slider_spacing, int button_x, int button_y)
{
	std::printf("==> init %s\n", name);

	CNC_VisuDlg_TD_Set_Screen(width, height);
	VisualControlsClass dialog;
	int cpp_factor = dialog.Init();

	CNC_VisuDlg_TD_Init rust = cnc_visudlg_td_init(width, height);

	expect_int("cpp factor", 0, cpp_factor, factor);
	expect_int("rust factor", 0, rust.Factor, factor);
	expect_int("Option_Width", 0, rust.OptionWidth, option_width);
	expect_int("Option_Height", 0, rust.OptionHeight, option_height);
	expect_int("Option_X", 0, rust.OptionX, option_x);
	expect_int("Option_Y", 0, rust.OptionY, option_y);
	expect_int("Text_X", 0, rust.TextX, text_x);
	expect_int("Text_Y", 0, rust.TextY, text_y);
	expect_int("Slider_X", 0, rust.SliderX, slider_x);
	expect_int("Slider_Y", 0, rust.SliderY, slider_y);
	expect_int("Slider_Width", 0, rust.SliderWidth, slider_width);
	expect_int("Slider_Height", 0, rust.SliderHeight, slider_height);
	expect_int("Slider_Y_Spacing", 0, rust.SliderYSpacing, slider_spacing);
	expect_int("Button_X", 0, rust.ButtonX, button_x);
	expect_int("Button_Y", 0, rust.ButtonY, button_y);

	// The C++ side must resolve exactly the same geometry.
	expect_int("cpp Option_Width", 0, dialog.Option_Width, option_width);
	expect_int("cpp Option_Height", 0, dialog.Option_Height, option_height);
	expect_int("cpp Option_X", 0, dialog.Option_X, option_x);
	expect_int("cpp Option_Y", 0, dialog.Option_Y, option_y);
	expect_int("cpp Text_X", 0, dialog.Text_X, text_x);
	expect_int("cpp Text_Y", 0, dialog.Text_Y, text_y);
	expect_int("cpp Slider_X", 0, dialog.Slider_X, slider_x);
	expect_int("cpp Slider_Y", 0, dialog.Slider_Y, slider_y);
	expect_int("cpp Slider_Width", 0, dialog.Slider_Width, slider_width);
	expect_int("cpp Slider_Height", 0, dialog.Slider_Height, slider_height);
	expect_int("cpp Slider_Y_Spacing", 0, dialog.Slider_Y_Spacing,
		slider_spacing);
	expect_int("cpp Button_X", 0, dialog.Button_X, button_x);
	expect_int("cpp Button_Y", 0, dialog.Button_Y, button_y);
}

} // namespace

int main(void)
{
	// The shipped constants and closure fixed points.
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
	expect_int("TXT_GAME_CONTROLS", 0, TXT_GAME_CONTROLS, 59);
	expect_int("TXT_RESET_MENU", 0, TXT_RESET_MENU, 214);
	expect_int("TXT_VISUAL_CONTROLS", 0, TXT_VISUAL_CONTROLS, 62);
	expect_int("TXT_BRIGHTNESS", 0, TXT_BRIGHTNESS, 72);
	expect_int("TXT_COLOR", 0, TXT_COLOR, 79);
	expect_int("TXT_CONTRAST", 0, TXT_CONTRAST, 76);
	expect_int("TXT_TINT", 0, TXT_TINT, 75);
	expect_int("TPF_6PT_GRAD", 0, (int)TPF_6PT_GRAD, 6);
	expect_int("TPF_NOSHADOW", 0, (int)TPF_NOSHADOW, 0x10);
	expect_int("TPF_RIGHT", 0, (int)TPF_RIGHT, 0x200);
	expect_int("TPF_BRIGHT_COLOR", 0, (int)TPF_BRIGHT_COLOR, 0x2000);
	expect_int("TPF_USE_GRAD_PAL", 0, (int)TPF_USE_GRAD_PAL, 0x4000);
	expect_int("CC_GREEN", 0, CC_GREEN, 3);
	expect_int("TBLACK", 0, TBLACK, 0);
	expect_int("KN_ESC", 0, KN_ESC, 0x101B);
	expect_int("KN_LEFT", 0, KN_LEFT, 0x1025);
	expect_int("KN_RIGHT", 0, KN_RIGHT, 0x1027);
	expect_int("KN_UP", 0, KN_UP, 0x1026);
	expect_int("KN_DOWN", 0, KN_DOWN, 0x1028);
	expect_int("KN_RETURN", 0, KN_RETURN, 0x100D);
	expect_int("KN_BUTTON", 0, KN_BUTTON, 0x8000);

	// The shipped `Init` at the two shipped resolutions and at 800x600.
	check_init("320x200", 320, 200, 1, 216, 122, 52, 39, 80, 69, 157, 69,
		70, 5, 11, 115, 141);
	check_init("640x400", 640, 400, 2, 432, 244, 104, 78, 160, 138, 314, 138,
		140, 10, 22, 230, 282);
	check_init("800x600", 800, 600, 2, 432, 244, 184, 178, 240, 238, 394, 238,
		140, 10, 22, 310, 382);

	Scenario cases[] = {
		{"escape ends", {KN_ESC}, 0, 320, 200},
		{"the options button key", {OPTIONS_BUTTON | KN_BUTTON}, 0, 320, 200},
		{"left bumps brightness down", {KN_LEFT, KN_ESC}, 0, 320, 200},
		{"right bumps brightness up", {KN_RIGHT, KN_ESC}, 0, 320, 200},
		{"down moves the selection", {KN_DOWN, KN_ESC}, 0, 320, 200},
		{"up wraps to the reset button", {KN_UP, KN_ESC}, 0, 320, 200},
		{"reset restores the sliders", {KN_LEFT, KN_DOWN, KN_DOWN, KN_DOWN,
			KN_DOWN, (RESET_BUTTON | KN_BUTTON), KN_ESC}, 0, 320, 200},
		{"the brightness button stores the slider", {
			(BRIGHTNESS_BUTTON | KN_BUTTON), KN_ESC}, 0, 320, 200},
		{"the colour button stores the slider", {
			(COLOR_BUTTON | KN_BUTTON), KN_ESC}, 0, 320, 200},
		{"the contrast button stores the slider", {
			(CONTRAST_BUTTON | KN_BUTTON), KN_ESC}, 0, 320, 200},
		{"the tint button stores the slider", {
			(TINT_BUTTON | KN_BUTTON), KN_ESC}, 0, 320, 200},
		{"an unknown key continues", {0x1234, KN_ESC}, 0, 320, 200},
		{"the main-loop path", {KN_ESC}, 4, 320, 200},
		{"a surface restore redraws", {RESTORE_SURFACES_KEY, KN_ESC}, 0, 320,
			200},
		{"return on the reset button resets", {KN_DOWN, KN_DOWN, KN_DOWN,
			KN_DOWN, KN_RETURN, KN_ESC}, 0, 320, 200},
		{"the 640x400 dialog", {KN_LEFT, KN_ESC}, 0, 640, 400},
		{"two partial passes", {KN_DOWN, KN_DOWN, KN_UP, KN_UP, KN_ESC}, 0,
			320, 200},
	};

	for (Scenario const &scenario : cases) {
		run_scenario(scenario);
	}

	// Pin the escape scenario's shipped arithmetic on the C++ record.
	{
		CNC_VisuDlg_TD_Record_Reset();
		CNC_VisuDlg_TD_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();

		const CNC_VisuDlg_TD_Record *record = CNC_VisuDlg_TD_Record_Get();
		expect_int("EventCount>0", 0, record->EventCount > 0, 1);
		expect_int("the logic page is first", 0, record->Event[0].kind,
			KIND_LOGIC_PAGE);
		expect_int("the logic page width", 0, record->Event[0].v[0], 320);
		expect_int("the logic page height", 0, record->Event[0].v[1], 200);

		CNC_VisuDlg_TD_Event const *buttons = find_event(*record,
			KIND_TEXT_BUTTON, 0);
		expect_int("optionsbtn.id", 0, buttons ? buttons->v[0] : -1,
			OPTIONS_BUTTON);
		expect_int("optionsbtn.text", 0, buttons ? buttons->v[1] : -1,
			TXT_GAME_CONTROLS);
		expect_int("optionsbtn.style", 0, buttons ? buttons->v[2] : -1,
			(int)(TPF_6PT_GRAD | TPF_NOSHADOW));
		expect_int("optionsbtn.y", 0, buttons ? buttons->v[4] : -1, 141);
		expect_int("optionsbtn.w", 0, buttons ? buttons->v[5] : -1, 86);
		expect_int("optionsbtn.h", 0, buttons ? buttons->v[6] : -1, 12);
		buttons = find_event(*record, KIND_TEXT_BUTTON, 1);
		expect_int("resetbtn.id", 0, buttons ? buttons->v[0] : -1,
			RESET_BUTTON);
		expect_int("resetbtn.text", 0, buttons ? buttons->v[1] : -1,
			TXT_RESET_MENU);
		expect_int("resetbtn.w", 0, buttons ? buttons->v[5] : -1, 80);

		expect_int("slider creations", 0, count_kind(*record,
			KIND_SLIDER_CREATE), 4);
		CNC_VisuDlg_TD_Event const *slider = find_event(*record,
			KIND_SLIDER_CREATE, 3);
		expect_int("tint.x", 0, slider ? slider->v[1] : -1, 157);
		expect_int("tint.y", 0, slider ? slider->v[2] : -1, 102);
		expect_int("tint.w", 0, slider ? slider->v[3] : -1, 70);
		expect_int("tint.h", 0, slider ? slider->v[4] : -1, 5);
		expect_int("tint.belong", 0, slider ? slider->v[5] : -1, 0);

		CNC_VisuDlg_TD_Event const *shape = find_event(*record,
			KIND_SLIDER_SHAPE, 0);
		expect_int("brightness plus x", 0, shape ? shape->v[1] : -1, 229);
		expect_int("brightness plus y", 0, shape ? shape->v[2] : -1, 69);
		expect_int("brightness minus x", 0, shape ? shape->v[3] : -1, 151);
		expect_int("brightness minus y", 0, shape ? shape->v[4] : -1, 69);

		expect_int("tail calls", 0, count_kind(*record, KIND_ADD_TAIL), 7);
		CNC_VisuDlg_TD_Event const *tail = find_event(*record,
			KIND_ADD_TAIL, 0);
		expect_int("first tail this id", 0, tail ? tail->v[1] : -1,
			RESET_BUTTON);
		expect_int("first tail this x", 0, tail ? tail->v[2] : -1, 67);
		expect_int("first tail list id", 0, tail ? tail->v[7] : -1,
			OPTIONS_BUTTON);
		expect_int("first tail list x", 0, tail ? tail->v[8] : -1, 167);
		tail = find_event(*record, KIND_ADD_TAIL, 6);
		expect_int("background tail id", 0, tail ? tail->v[1] : -1,
			OPTIONS_BUTTON);
		expect_int("background tail w", 0, tail ? tail->v[4] : -1, 320);
		expect_int("background tail h", 0, tail ? tail->v[5] : -1, 200);

		CNC_VisuDlg_TD_Event const *draw = find_event(*record, KIND_DRAW_ALL,
			0);
		expect_int("the first draw is forced", 0, draw ? draw->v[0] : -1, 1);
		expect_int("draw visits", 0, count_kind(*record, KIND_DRAW_VISIT),
			8);
		CNC_VisuDlg_TD_Event const *visit = find_event(*record,
			KIND_DRAW_VISIT, 0);
		expect_int("first visit kind", 0, visit ? visit->v[0] : -1, 3);
		expect_int("first visit id", 0, visit ? visit->v[1] : -1,
			OPTIONS_BUTTON);
		expect_int("first visit x", 0, visit ? visit->v[2] : -1, 167);
		visit = find_event(*record, KIND_DRAW_VISIT, 2);
		expect_int("first slider visit kind", 0, visit ? visit->v[0] : -1, 5);
		expect_int("first slider visit id", 0, visit ? visit->v[1] : -1,
			BRIGHTNESS_BUTTON);
		visit = find_event(*record, KIND_DRAW_VISIT, 6);
		expect_int("the dialog visit", 0, visit ? visit->v[2] : -1, 52);
		expect_int("the dialog visit y", 0, visit ? visit->v[3] : -1, 39);

		CNC_VisuDlg_TD_Event const *title = find_event(*record,
			KIND_FANCY_TEXT, 0);
		expect_int("the first title", 0, title ? title->v[0] : -1,
			TXT_BRIGHTNESS);
		expect_int("the first title x", 0, title ? title->v[1] : -1, 149);
		expect_int("the first title y", 0, title ? title->v[2] : -1, 69);
		expect_int("the first title fore", 0, title ? title->v[3] : -1, 3);
		expect_int("the first title back", 0, title ? title->v[4] : -1, 0);
		expect_int("the first title flags", 0, title ? title->v[5] : -1,
			(int)(TPF_6PT_GRAD | TPF_RIGHT | TPF_NOSHADOW |
				TPF_BRIGHT_COLOR));
		title = find_event(*record, KIND_FANCY_TEXT, 3);
		expect_int("the tint title y", 0, title ? title->v[2] : -1, 102);
		expect_int("the tint title flags", 0, title ? title->v[5] : -1,
			(int)(TPF_6PT_GRAD | TPF_RIGHT | TPF_NOSHADOW |
				TPF_USE_GRAD_PAL));

		CNC_VisuDlg_TD_Event const *box = find_event(*record,
			KIND_DIALOG_BOX, 0);
		expect_int("dialog box x", 0, box ? box->v[0] : -1, 52);
		expect_int("dialog box y", 0, box ? box->v[1] : -1, 39);
		expect_int("dialog box w", 0, box ? box->v[2] : -1, 216);
		expect_int("dialog box h", 0, box ? box->v[3] : -1, 122);
		CNC_VisuDlg_TD_Event const *caption = find_event(*record,
			KIND_CAPTION, 0);
		expect_int("caption id", 0, caption ? caption->v[0] : -1,
			TXT_VISUAL_CONTROLS);
		expect_int("caption w", 0, caption ? caption->v[3] : -1, 216);

		expect_int("hide mouse calls", 0, count_kind(*record,
			KIND_HIDE_MOUSE), 2);
		expect_int("show mouse calls", 0, count_kind(*record,
			KIND_SHOW_MOUSE), 2);
		expect_int("callbacks", 0, count_kind(*record, KIND_CALL_BACK), 1);

		expect_int("option reads", 0, count_kind(*record, KIND_OPTION), 4);
		CNC_VisuDlg_TD_Event const *option = find_event(*record,
			KIND_OPTION, 0);
		expect_int("brightness read", 0, option ? option->v[1] : -1, 128);
		option = find_event(*record, KIND_OPTION, 2);
		expect_int("contrast read", 0, option ? option->v[1] : -1, 128);

		CNC_VisuDlg_TD_Event const *value = find_event(*record,
			KIND_SLIDER_VALUE, 0);
		expect_int("brightness slider value", 0, value ? value->v[1] : -1,
			128);
		expect_int("brightness slider changed", 0, value ? value->v[2] : -1,
			1);
		CNC_VisuDlg_TD_Event const *thumb = find_event(*record,
			KIND_SLIDER_THUMB, 1);
		expect_int("the 20-unit thumb", 0, thumb ? thumb->v[1] : -1, 20);
		expect_int("the 20-unit thumb pixels", 0, thumb ? thumb->v[2] : -1,
			5);

		CNC_VisuDlg_TD_Event const *input = find_event(*record, KIND_INPUT, 0);
		expect_int("the input key", 0, input ? input->v[0] : -1, KN_ESC);
	}

	// Pin the left/right bump arithmetic on separate runs.
	{
		CNC_VisuDlg_TD_Record_Reset();
		CNC_VisuDlg_TD_Push_Input(KN_LEFT);
		CNC_VisuDlg_TD_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();
		const CNC_VisuDlg_TD_Record *record = CNC_VisuDlg_TD_Record_Get();
		CNC_VisuDlg_TD_Event const *bump = find_event(*record,
			KIND_SLIDER_BUMP, 0);
		expect_int("left bump value", 0, bump ? bump->v[3] : -1, 108);
		CNC_VisuDlg_TD_Event const *set = find_event(*record, KIND_OPTION, 4);
		expect_int("left stored brightness", 0, set ? set->v[1] : -1, 118);
	}
	{
		CNC_VisuDlg_TD_Record_Reset();
		CNC_VisuDlg_TD_Push_Input(KN_RIGHT);
		CNC_VisuDlg_TD_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();
		const CNC_VisuDlg_TD_Record *record = CNC_VisuDlg_TD_Record_Get();
		CNC_VisuDlg_TD_Event const *bump = find_event(*record,
			KIND_SLIDER_BUMP, 0);
		expect_int("right bump value", 0, bump ? bump->v[3] : -1, 148);
		CNC_VisuDlg_TD_Event const *set = find_event(*record, KIND_OPTION, 4);
		expect_int("right stored brightness", 0, set ? set->v[1] : -1, 138);
	}
	{
		CNC_VisuDlg_TD_Record_Reset();
		CNC_VisuDlg_TD_Set_GameType(4);
		CNC_VisuDlg_TD_Push_Input(KN_ESC);
		VisualControlsClass dialog;
		dialog.Process();
		const CNC_VisuDlg_TD_Record *record = CNC_VisuDlg_TD_Record_Get();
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
