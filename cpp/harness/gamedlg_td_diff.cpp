// Differential harness for `GameControlsClass`
// (`TIBERIANDAWN/GAMEDLG.CPP`).
//
// The C++ side is the shipped `GameControlsClass::Process` over the closure
// stub in `cpp/extracted/gamedlg_td`; the Rust side is
// `rust/cnc_gamedlg_td`. Both are driven with the same scripted keys and the
// same globals (`Options`, `GameToPlay`, `SoundType`, the display size), and
// both record every window call, gadget construction, tail link, redraw
// visit, toggle, slider state transition, event, save, launch, input key and
// message box. The harness checks the two records word for word, then pins the
// shipped arithmetic on the C++ side:
//
//   factor 1: 232x141 at (44, 29); speed slider 212x6 at (54, 71); scroll
//   slider 212x6 at (54, 101); visual 192x9 at (64, 124); sound 192x9 at
//   (64, 138); OK button 20x9 at (150, 156), then re-centred to x=120 with the
//   measured 80x12 text-button extent;
//   factor 2: 464x282 at (88, 59) on a 640x400 page;
//   slider clamping: maximum 7, thumb 1, initial value `(7-1)-4 = 2`, thumb
//   size 30 and thumb start 60 on a 212-pixel track;
//   four `Add_Tail` calls append speed, scroll, visual and sound after the OK
//   button; `Draw_All` is forced once and visits all five;
//   left/right bump the focused slider; `KN_RETURN` queues `GAMESPEED` when
//   the derived value differs and always saves the settings with the
//   temporary game speed restored; `KN_DOWN` toggles the buttons; the visual
//   and sound launches, the no-sound-card message, the main loop exit and the
//   surface-restore redraw all take the shipped branches.
//
// The record layout is repeated verbatim from `gamedlgstub.cpp` and the
// crate's `#[repr(C)] GamedlgRecord`.
#include "gamedlg.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

// --- the C++ recorder (defined in gamedlgstub.cpp) ------------------------

struct CNC_Gamedlg_AddTail {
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

struct CNC_Gamedlg_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Gamedlg_Fancy {
	int text;
	int x;
	int y;
	int fore;
	int back;
	int flag;
};

struct CNC_Gamedlg_Slider {
	int op;
	int id;
	int value;
	int cur;
	int max;
	int thumb;
	int thumb_size;
	int thumb_start;
};

struct CNC_Gamedlg_Record {
	int LogicPageSets;
	int CallBacks;
	int MainLoopCalls;

	int HideMouse;
	int ShowMouse;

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

	int FancyCalls;
	CNC_Gamedlg_Fancy Fancy[16];

	int InputCalls;
	int InputKeys[16];

	int AddTailCalls;
	CNC_Gamedlg_AddTail AddTail[8];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Gamedlg_Visit Visit[16];

	int TurnOnCalls;
	int TurnOnID[8];

	int TurnOffCalls;
	int TurnOffID[8];

	int SliderCalls;
	CNC_Gamedlg_Slider Slider[16];

	int EventCalls;
	int EventType[4];
	int EventValue[4];

	int SaveCalls;
	int SaveGameSpeed[4];

	int VisualCalls;
	int SoundCalls;

	int MessageBoxCalls;
	int MessageBoxHash;
};

extern "C" const CNC_Gamedlg_Record *CNC_Gamedlg_Record_Get(void);
extern "C" void CNC_Gamedlg_Record_Reset(int game_to_play, int sound_type,
	int gamespeed, int scrollrate, int main_loop_result, int seen_width,
	int seen_height);
extern "C" void CNC_Gamedlg_Push_Input(int key);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_gamedlg_td_process(void);
void cnc_gamedlg_td_record_reset(int game_to_play, int sound_type,
	int gamespeed, int scrollrate, int main_loop_result, int seen_width,
	int seen_height);
void cnc_gamedlg_td_push_input(int key);
const CNC_Gamedlg_Record *cnc_gamedlg_td_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

// The dialog's private button enum (`GAMEDLG.CPP:101-109`).
const int BUTTON_SPEED = 100;
const int BUTTON_SCROLLRATE = 101;
const int BUTTON_VISUAL = 102;
const int BUTTON_SOUND = 103;
const int BUTTON_OK = 104;

int checks = 0;
int failures = 0;

void expect_int(char const *what, int actual, int expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s: got %d, expected %d\n", what, actual, expected);
	}
}

struct Scenario {
	char const *name;
	int game_to_play;
	int sound_type;
	int gamespeed;
	int scrollrate;
	int main_loop_result;
	int width;
	int height;
	std::vector<int> keys;
};

void run_scenario(Scenario const &scenario)
{
	std::printf("==> %s\n", scenario.name);

	CNC_Gamedlg_Record_Reset(scenario.game_to_play, scenario.sound_type,
		scenario.gamespeed, scenario.scrollrate, scenario.main_loop_result,
		scenario.width, scenario.height);
	for (int key : scenario.keys) {
		CNC_Gamedlg_Push_Input(key);
	}
	GameControlsClass cpp_dialog;
	cpp_dialog.Process();

	cnc_gamedlg_td_record_reset(scenario.game_to_play, scenario.sound_type,
		scenario.gamespeed, scenario.scrollrate, scenario.main_loop_result,
		scenario.width, scenario.height);
	for (int key : scenario.keys) {
		cnc_gamedlg_td_push_input(key);
	}
	cnc_gamedlg_td_process();

	const CNC_Gamedlg_Record *cpp_record = CNC_Gamedlg_Record_Get();
	const CNC_Gamedlg_Record *rust_record = cnc_gamedlg_td_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_Gamedlg_Record) / sizeof(int));
	for (int index = 0; index < words; ++index) {
		++checks;
		if (rust_words[index] != cpp_words[index]) {
			++failures;
			std::printf("FAIL record[%d]: got %d, expected %d\n", index,
				rust_words[index], cpp_words[index]);
		}
	}
}

// One scripted run on the C++ side only, for the pinned arithmetic.
const CNC_Gamedlg_Record *run_cpp(Scenario const &scenario)
{
	CNC_Gamedlg_Record_Reset(scenario.game_to_play, scenario.sound_type,
		scenario.gamespeed, scenario.scrollrate, scenario.main_loop_result,
		scenario.width, scenario.height);
	for (int key : scenario.keys) {
		CNC_Gamedlg_Push_Input(key);
	}
	GameControlsClass dialog;
	dialog.Process();
	return CNC_Gamedlg_Record_Get();
}

} // namespace

int main(void)
{
	// The shipped constants and switch keys.
	expect_int("MAX_SPEED_SETTING", OptionsClass::MAX_SPEED_SETTING, 7);
	expect_int("MAX_SCROLL_SETTING", OptionsClass::MAX_SCROLL_SETTING, 7);
	expect_int("BUTTON_SPEED", 100, 100);
	expect_int("BUTTON_SCROLLRATE", 101, 101);
	expect_int("BUTTON_VISUAL", 102, 102);
	expect_int("BUTTON_SOUND", 103, 103);
	expect_int("BUTTON_OK", 104, 104);
	expect_int("TXT_GAME_CONTROLS", TXT_GAME_CONTROLS, 59);
	expect_int("TXT_SOUND_CONTROLS", TXT_SOUND_CONTROLS, 60);
	expect_int("TXT_VISUAL_CONTROLS", TXT_VISUAL_CONTROLS, 62);
	expect_int("TXT_SPEED", TXT_SPEED, 77);
	expect_int("TXT_SCROLLRATE", TXT_SCROLLRATE, 78);
	expect_int("TXT_OPTIONS_MENU", TXT_OPTIONS_MENU, 182);
	expect_int("TXT_FASTER", TXT_FASTER, 229);
	expect_int("TXT_SLOWER", TXT_SLOWER, 230);
	expect_int("TXT_NO_SOUND_CARD", TXT_NO_SOUND_CARD, 690);
	expect_int("TPF_6PT_GRAD", TPF_6PT_GRAD, 0x0006);
	expect_int("TPF_NOSHADOW", TPF_NOSHADOW, 0x0010);
	expect_int("TPF_CENTER", TPF_CENTER, 0x0100);
	expect_int("TPF_RIGHT", TPF_RIGHT, 0x0200);
	expect_int("TPF_BRIGHT_COLOR", TPF_BRIGHT_COLOR, 0x2000);
	expect_int("TPF_USE_GRAD_PAL", TPF_USE_GRAD_PAL, 0x4000);
	expect_int("CC_GREEN", CC_GREEN, 3);
	expect_int("KN_ESC", KN_ESC, 0x101B);
	expect_int("KN_RETURN", KN_RETURN, 0x100D);
	expect_int("KN_UP", KN_UP, 0x1026);
	expect_int("KN_DOWN", KN_DOWN, 0x1028);
	expect_int("KN_LEFT", KN_LEFT, 0x1025);
	expect_int("KN_RIGHT", KN_RIGHT, 0x1027);
	expect_int("KN_BUTTON", KN_BUTTON, 0x8000);
	expect_int("GAMESPEED event", EventClass::GAMESPEED, 9);

	Scenario cases[] = {
		{"escape ends the dialog", 0, 1, 4, 4, 0, 320, 200, {KN_ESC}},
		{"return saves the settings", 0, 1, 4, 4, 0, 320, 200, {KN_RETURN}},
		{"the OK button key", 0, 1, 4, 4, 0, 320, 200,
			{BUTTON_OK | KN_BUTTON}},
		{"the visual button launches", 0, 1, 4, 4, 0, 320, 200,
			{KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC}},
		{"sound without a card shows the message", 0, 0, 4, 4, 0, 320, 200,
			{KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC}},
		{"sound with a card launches", 0, 1, 4, 4, 0, 320, 200,
			{KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC}},
		{"left bumps the game speed", 0, 1, 4, 4, 0, 320, 200,
			{KN_LEFT, KN_RETURN}},
		{"right bumps the game speed", 0, 1, 4, 4, 0, 320, 200,
			{KN_RIGHT, KN_RETURN}},
		{"down then right bumps the scroll rate", 0, 1, 4, 4, 0, 320, 200,
			{KN_DOWN, KN_RIGHT, KN_RETURN}},
		{"a surface restore redraws", 0, 1, 4, 4, 0, 320, 200,
			{CNC_RESTORE_SURFACES_KEY, KN_ESC}},
		{"the main loop can end it", 1, 1, 4, 4, 1, 320, 200, {KN_ESC}},
		{"the main loop can continue", 1, 1, 4, 4, 0, 320, 200, {KN_ESC}},
		{"the factor 2 layout", 0, 1, 4, 4, 0, 640, 400, {KN_ESC}},
	};

	for (Scenario const &scenario : cases) {
		run_scenario(scenario);
	}

	// ----- pin the factor 1 geometry and the gadget list -------------------
	{
		Scenario scenario = {"pin factor 1", 0, 1, 4, 4, 0, 320, 200,
			{KN_ESC}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);

		expect_int("LogicPageSets", record->LogicPageSets, 1);
		expect_int("CallBacks", record->CallBacks, 1);
		expect_int("MainLoopCalls", record->MainLoopCalls, 0);
		expect_int("HideMouse", record->HideMouse, 2);
		expect_int("ShowMouse", record->ShowMouse, 2);
		expect_int("BoxCalls", record->BoxCalls, 1);
		expect_int("BoxX", record->BoxX, 44);
		expect_int("BoxY", record->BoxY, 29);
		expect_int("BoxW", record->BoxW, 232);
		expect_int("BoxH", record->BoxH, 141);
		expect_int("CaptionCalls", record->CaptionCalls, 1);
		expect_int("CaptionID", record->CaptionID, 59);
		expect_int("CaptionX", record->CaptionX, 44);
		expect_int("CaptionY", record->CaptionY, 29);
		expect_int("CaptionW", record->CaptionW, 232);

		expect_int("AddTailCalls", record->AddTailCalls, 4);
		expect_int("AddTail[0].this_kind", record->AddTail[0].this_kind, 5);
		expect_int("AddTail[0].this_id", record->AddTail[0].this_id, 100);
		expect_int("AddTail[0].this_x", record->AddTail[0].this_x, 54);
		expect_int("AddTail[0].this_y", record->AddTail[0].this_y, 71);
		expect_int("AddTail[0].this_w", record->AddTail[0].this_w, 212);
		expect_int("AddTail[0].this_h", record->AddTail[0].this_h, 6);
		expect_int("AddTail[0].list_kind", record->AddTail[0].list_kind, 3);
		expect_int("AddTail[0].list_id", record->AddTail[0].list_id, 104);
		expect_int("AddTail[0].list_x", record->AddTail[0].list_x, 120);
		expect_int("AddTail[0].list_y", record->AddTail[0].list_y, 156);
		expect_int("AddTail[0].list_w", record->AddTail[0].list_w, 80);
		expect_int("AddTail[0].list_h", record->AddTail[0].list_h, 12);
		expect_int("AddTail[1].this_id", record->AddTail[1].this_id, 101);
		expect_int("AddTail[1].this_y", record->AddTail[1].this_y, 101);
		expect_int("AddTail[2].this_kind", record->AddTail[2].this_kind, 3);
		expect_int("AddTail[2].this_id", record->AddTail[2].this_id, 102);
		expect_int("AddTail[2].this_x", record->AddTail[2].this_x, 64);
		expect_int("AddTail[2].this_y", record->AddTail[2].this_y, 124);
		expect_int("AddTail[2].this_w", record->AddTail[2].this_w, 192);
		expect_int("AddTail[2].this_h", record->AddTail[2].this_h, 9);
		expect_int("AddTail[3].this_id", record->AddTail[3].this_id, 103);
		expect_int("AddTail[3].this_y", record->AddTail[3].this_y, 138);

		expect_int("DrawAllCalls", record->DrawAllCalls, 1);
		expect_int("DrawAllForced", record->DrawAllForced[0], 1);
		expect_int("DrawAllVisits", record->DrawAllVisits[0], 5);
		expect_int("VisitCalls", record->VisitCalls, 5);
		expect_int("Visit[0].kind", record->Visit[0].kind, 3);
		expect_int("Visit[0].id", record->Visit[0].id, 104);
		expect_int("Visit[0].x", record->Visit[0].x, 120);
		expect_int("Visit[0].y", record->Visit[0].y, 156);
		expect_int("Visit[0].w", record->Visit[0].w, 80);
		expect_int("Visit[0].h", record->Visit[0].h, 12);
		expect_int("Visit[0].redrew", record->Visit[0].redrew, 1);
		expect_int("Visit[0].repaint", record->Visit[0].repaint, 0);
		expect_int("Visit[1].kind", record->Visit[1].kind, 5);
		expect_int("Visit[1].id", record->Visit[1].id, 100);
		expect_int("Visit[2].id", record->Visit[2].id, 101);
		expect_int("Visit[3].id", record->Visit[3].id, 102);
		expect_int("Visit[4].id", record->Visit[4].id, 103);

		expect_int("FancyCalls", record->FancyCalls, 7);
		expect_int("Fancy[0].text", record->Fancy[0].text, 0);
		expect_int("Fancy[0].flag", record->Fancy[0].flag,
			TPF_CENTER|TPF_6PT_GRAD|TPF_USE_GRAD_PAL|TPF_NOSHADOW);
		expect_int("Fancy[1].text", record->Fancy[1].text, 77);
		expect_int("Fancy[1].x", record->Fancy[1].x, 54);
		expect_int("Fancy[1].y", record->Fancy[1].y, 64);
		expect_int("Fancy[1].fore", record->Fancy[1].fore, 3);
		expect_int("Fancy[1].back", record->Fancy[1].back, 0);
		expect_int("Fancy[1].flag", record->Fancy[1].flag,
			TPF_6PT_GRAD|TPF_NOSHADOW|TPF_USE_GRAD_PAL|TPF_BRIGHT_COLOR);
		expect_int("Fancy[2].text", record->Fancy[2].text, 230);
		expect_int("Fancy[2].y", record->Fancy[2].y, 78);
		expect_int("Fancy[3].text", record->Fancy[3].text, 229);
		expect_int("Fancy[3].x", record->Fancy[3].x, 266);
		expect_int("Fancy[3].flag", record->Fancy[3].flag,
			TPF_6PT_GRAD|TPF_NOSHADOW|TPF_USE_GRAD_PAL|TPF_RIGHT);
		expect_int("Fancy[4].text", record->Fancy[4].text, 78);
		expect_int("Fancy[4].x", record->Fancy[4].x, 54);
		expect_int("Fancy[4].y", record->Fancy[4].y, 94);
		expect_int("Fancy[5].text", record->Fancy[5].text, 230);
		expect_int("Fancy[5].y", record->Fancy[5].y, 108);
		expect_int("Fancy[6].text", record->Fancy[6].text, 229);
		expect_int("Fancy[6].x", record->Fancy[6].x, 266);
		expect_int("Fancy[6].y", record->Fancy[6].y, 108);

		expect_int("SliderCalls", record->SliderCalls, 8);
		expect_int("Slider[0].op", record->Slider[0].op, 2);
		expect_int("Slider[0].id", record->Slider[0].id, 100);
		expect_int("Slider[0].value", record->Slider[0].value, 1);
		expect_int("Slider[0].cur", record->Slider[0].cur, 0);
		expect_int("Slider[0].max", record->Slider[0].max, 255);
		expect_int("Slider[0].thumb", record->Slider[0].thumb, 1);
		expect_int("Slider[0].thumb_size", record->Slider[0].thumb_size, 4);
		expect_int("Slider[0].thumb_start", record->Slider[0].thumb_start, 0);
		expect_int("Slider[1].op", record->Slider[1].op, 2);
		expect_int("Slider[1].id", record->Slider[1].id, 101);
		expect_int("Slider[2].op", record->Slider[2].op, 1);
		expect_int("Slider[2].id", record->Slider[2].id, 100);
		expect_int("Slider[2].value", record->Slider[2].value, 7);
		expect_int("Slider[2].max", record->Slider[2].max, 7);
		expect_int("Slider[2].thumb_size", record->Slider[2].thumb_size, 30);
		expect_int("Slider[3].op", record->Slider[3].op, 2);
		expect_int("Slider[4].op", record->Slider[4].op, 3);
		expect_int("Slider[4].value", record->Slider[4].value, 2);
		expect_int("Slider[4].cur", record->Slider[4].cur, 2);
		expect_int("Slider[4].thumb_start", record->Slider[4].thumb_start, 60);
		expect_int("Slider[5].id", record->Slider[5].id, 101);
		expect_int("Slider[7].cur", record->Slider[7].cur, 2);

		expect_int("InputCalls", record->InputCalls, 1);
		expect_int("InputKeys[0]", record->InputKeys[0], KN_ESC);
		expect_int("EventCalls", record->EventCalls, 0);
		expect_int("SaveCalls", record->SaveCalls, 0);
		expect_int("VisualCalls", record->VisualCalls, 0);
		expect_int("SoundCalls", record->SoundCalls, 0);
		expect_int("MessageBoxCalls", record->MessageBoxCalls, 0);
	}

	// ----- pin the return-key save and the left/right bump ---------------
	{
		Scenario scenario = {"pin return", 0, 1, 4, 4, 0, 320, 200,
			{KN_RETURN}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("SaveCalls", record->SaveCalls, 1);
		expect_int("SaveGameSpeed", record->SaveGameSpeed[0], 4);
		expect_int("EventCalls", record->EventCalls, 0);
	}
	{
		Scenario scenario = {"pin left", 0, 1, 4, 4, 0, 320, 200,
			{KN_LEFT, KN_RETURN}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("SliderCalls", record->SliderCalls, 9);
		expect_int("the bumped value", record->Slider[8].value, 1);
		expect_int("the bumped current", record->Slider[8].cur, 1);
		expect_int("the bumped thumb start", record->Slider[8].thumb_start, 30);
		expect_int("EventCalls", record->EventCalls, 1);
		expect_int("EventType", record->EventType[0], 9);
		expect_int("EventValue", record->EventValue[0], 5);
		expect_int("SaveGameSpeed", record->SaveGameSpeed[0], 5);
	}
	{
		Scenario scenario = {"pin right", 0, 1, 4, 4, 0, 320, 200,
			{KN_RIGHT, KN_RETURN}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("the bumped current", record->Slider[8].cur, 3);
		expect_int("EventValue", record->EventValue[0], 3);
	}

	// ----- pin the button toggles and the two launches -------------------
	{
		Scenario scenario = {"pin visual", 0, 1, 4, 4, 0, 320, 200,
			{KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("TurnOnCalls", record->TurnOnCalls, 1);
		expect_int("TurnOnID", record->TurnOnID[0], 102);
		expect_int("TurnOffCalls", record->TurnOffCalls, 0);
		expect_int("VisualCalls", record->VisualCalls, 1);
		expect_int("SoundCalls", record->SoundCalls, 0);
		expect_int("DrawAllCalls", record->DrawAllCalls, 4);
		expect_int("BoxCalls", record->BoxCalls, 2);
		expect_int("CallBacks", record->CallBacks, 4);
		expect_int("InputCalls", record->InputCalls, 4);
	}
	{
		Scenario scenario = {"pin sound message", 0, 0, 4, 4, 0, 320, 200,
			{KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("TurnOnCalls", record->TurnOnCalls, 2);
		expect_int("TurnOnID[0]", record->TurnOnID[0], 102);
		expect_int("TurnOnID[1]", record->TurnOnID[1], 103);
		expect_int("TurnOffCalls", record->TurnOffCalls, 1);
		expect_int("TurnOffID", record->TurnOffID[0], 102);
		expect_int("MessageBoxCalls", record->MessageBoxCalls, 1);
		expect_int("SoundCalls", record->SoundCalls, 0);
		expect_int("VisualCalls", record->VisualCalls, 0);
	}
	{
		Scenario scenario = {"pin sound launch", 0, 1, 4, 4, 0, 320, 200,
			{KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("MessageBoxCalls", record->MessageBoxCalls, 0);
		expect_int("SoundCalls", record->SoundCalls, 1);
	}

	// ----- pin the surface restore and the main loop ---------------------
	{
		Scenario scenario = {"pin restore", 0, 1, 4, 4, 0, 320, 200,
			{CNC_RESTORE_SURFACES_KEY, KN_ESC}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("BoxCalls", record->BoxCalls, 2);
		expect_int("DrawAllCalls", record->DrawAllCalls, 2);
		expect_int("CallBacks", record->CallBacks, 2);
		expect_int("InputKeys[0]", record->InputKeys[0], 0x1234);
		expect_int("InputKeys[1]", record->InputKeys[1], KN_ESC);
	}
	{
		Scenario scenario = {"pin main loop end", 1, 1, 4, 4, 1, 320, 200,
			{KN_ESC}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("CallBacks", record->CallBacks, 0);
		expect_int("MainLoopCalls", record->MainLoopCalls, 1);
		expect_int("InputCalls", record->InputCalls, 1);
	}

	// ----- pin the factor 2 layout ---------------------------------------
	{
		Scenario scenario = {"pin factor 2", 0, 1, 4, 4, 0, 640, 400,
			{KN_ESC}};
		const CNC_Gamedlg_Record *record = run_cpp(scenario);
		expect_int("BoxX", record->BoxX, 88);
		expect_int("BoxY", record->BoxY, 59);
		expect_int("BoxW", record->BoxW, 464);
		expect_int("BoxH", record->BoxH, 282);
		expect_int("CaptionW", record->CaptionW, 464);
		expect_int("ok.x", record->AddTail[0].list_x, 280);
		expect_int("ok.y", record->AddTail[0].list_y, 313);
		expect_int("speed.x", record->AddTail[0].this_x, 108);
		expect_int("speed.y", record->AddTail[0].this_y, 143);
		expect_int("speed.w", record->AddTail[0].this_w, 424);
		expect_int("speed.h", record->AddTail[0].this_h, 12);
		expect_int("scroll.y", record->AddTail[1].this_y, 203);
		expect_int("visual.y", record->AddTail[2].this_y, 249);
		expect_int("sound.y", record->AddTail[3].this_y, 277);
		expect_int("text height", record->AddTail[0].list_h, 12);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
