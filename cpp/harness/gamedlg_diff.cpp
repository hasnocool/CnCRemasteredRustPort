// Differential harness for `REDALERT/GAMEDLG.CPP`.
//
// The C++ side is the shipped `GameControlsClass::Process` over the closure
// stub in `cpp/extracted/gamedlg`; the Rust side is `rust/cnc_gamedlg`. Both
// are driven with the same session, sound, option, screen and scripted input
// state and record every callback, dialog box, caption, mouse hide/show,
// gadget tail/visit, toggle, slider operation, event, save, map redraw,
// dialog launch and message.
//
// The expected values are read off the shipped Red Alert source: the dialog
// is 232x141 at (44,29) on 320x200 (`GAMEDLG.CPP:64-96`), the OK button is
// re-centred to 120, the four gadgets are appended in shipped order, the
// labels use the grey scheme's colour 0, the `Session.Type` values are 0
// (`GAME_NORMAL`) and 5 (`GAME_SKIRMISH`), and the `AllSurfaces` restore
// block is inside `#ifdef WIN32`.
//
// The record layout is repeated verbatim from `gamedlgstub.cpp` and the
// crate's `#[repr(C)] GamedlgRecord`.
#include <cstdio>
#include <cstring>

#include "gamedlg.h"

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
	int MapFlagCalls;
	int MapFlagComplete[8];
	int MapRenderCalls;
};

extern "C" const CNC_Gamedlg_Record *CNC_Gamedlg_Record_Get(void);
extern "C" void CNC_Gamedlg_Record_Reset(int session, int sound_type,
	int gamespeed, int scrollrate, int main_loop_result, int seen_width,
	int seen_height);
extern "C" void CNC_Gamedlg_Set_Session(int type);
extern "C" void CNC_Gamedlg_Push_Input(int key);

extern "C" {
	const CNC_Gamedlg_Record *cnc_gamedlg_record(void);
	void cnc_gamedlg_record_reset(int session, int sound_type, int gamespeed,
		int scrollrate, int main_loop_result, int seen_width, int seen_height);
	void cnc_gamedlg_set_session(int type);
	void cnc_gamedlg_push_input(int key);
	void cnc_gamedlg_process(void);
}

// The dialog's private button enum (`GAMEDLG.CPP:101-109`).
static const int BUTTON_SPEED = 100;
static const int BUTTON_SCROLLRATE = 101;
static const int BUTTON_VISUAL = 102;
static const int BUTTON_SOUND = 103;
static const int BUTTON_OK = 104;

static int Checks;
static int Failures;

static void CHECK_FIELD(const char *what, long long a, long long b)
{
	Checks++;
	if (a != b) {
		Failures++;
		std::printf("FAILED: %s: cpp %lld != rust %lld\n", what, a, b);
	}
}

static void CHECK(const char *what, long long value, long long expected)
{
	Checks++;
	if (value != expected) {
		Failures++;
		std::printf("FAILED: %s: got %lld, expected %lld\n", what, value,
		            expected);
	}
}

static const CNC_Gamedlg_Record *Cpp(void) { return CNC_Gamedlg_Record_Get(); }
static const CNC_Gamedlg_Record *Rust(void) { return cnc_gamedlg_record(); }

static void Compare(const char *where)
{
	Checks++;
	if (std::memcmp(Cpp(), Rust(), sizeof(CNC_Gamedlg_Record)) != 0) {
		Failures++;
		std::printf("FAILED: %s: records differ\n", where);
	}
}

static void Run(int session, int sound, int speed, int scroll, int main_loop,
                int width, int height, const int *keys, int key_count)
{
	CNC_Gamedlg_Record_Reset(session, sound, speed, scroll, main_loop,
	                         width, height);
	cnc_gamedlg_record_reset(session, sound, speed, scroll, main_loop,
	                         width, height);
	CNC_Gamedlg_Set_Session(session);
	cnc_gamedlg_set_session(session);
	for (int i = 0; i < key_count; i++) {
		CNC_Gamedlg_Push_Input(keys[i]);
		cnc_gamedlg_push_input(keys[i]);
	}
	GameControlsClass dialog;
	dialog.Process();
	cnc_gamedlg_process();
}

int main()
{
	static const int esc_only[] = {KN_ESC};
	static const int return_only[] = {KN_RETURN};
	static const int left_return[] = {KN_LEFT, KN_RETURN};
	static const int right_return[] = {KN_RIGHT, KN_RETURN};
	static const int down3_return_esc[] = {KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC};
	static const int down2_return_esc[] = {KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC};
	static const int sentinel_esc[] = {CNC_RESTORE_SURFACES_KEY, KN_ESC};

	// ==> the shipped geometry at 320x200
	std::printf("==> the shipped geometry\n");
	Run(0, 1, 4, 4, 0, 320, 200, esc_only, 1);
	Compare("escape run");
	CHECK("dialog x", Cpp()->BoxX, 44);
	CHECK("dialog y", Cpp()->BoxY, 29);
	CHECK("dialog width", Cpp()->BoxW, 232);
	CHECK("dialog height", Cpp()->BoxH, 141);
	CHECK("caption id", Cpp()->CaptionID, TXT_GAME_CONTROLS);
	CHECK("logic page", Cpp()->LogicPageSets, 1);
	CHECK("callbacks", Cpp()->CallBacks, 1);
	CHECK("map flag", Cpp()->MapFlagCalls, 1);
	CHECK("map flag complete", Cpp()->MapFlagComplete[0], 1);
	CHECK("map render", Cpp()->MapRenderCalls, 1);
	CHECK("hide mouse", Cpp()->HideMouse, 2);
	CHECK("show mouse", Cpp()->ShowMouse, 2);

	// ==> the four-gadget list
	std::printf("==> the four-gadget list\n");
	CHECK("add tail", Cpp()->AddTailCalls, 4);
	CHECK("ok id", Cpp()->AddTail[0].list_id, BUTTON_OK);
	CHECK("ok x", Cpp()->AddTail[0].list_x, 120);
	CHECK("ok y", Cpp()->AddTail[0].list_y, 152);
	CHECK("ok w", Cpp()->AddTail[0].list_w, 80);
	CHECK("ok h", Cpp()->AddTail[0].list_h, 12);
	CHECK("speed id", Cpp()->AddTail[0].this_id, BUTTON_SPEED);
	CHECK("speed x", Cpp()->AddTail[0].this_x, 61);
	CHECK("speed y", Cpp()->AddTail[0].this_y, 66);
	CHECK("speed w", Cpp()->AddTail[0].this_w, 198);
	CHECK("speed h", Cpp()->AddTail[0].this_h, 6);
	CHECK("scroll id", Cpp()->AddTail[1].this_id, BUTTON_SCROLLRATE);
	CHECK("scroll y", Cpp()->AddTail[1].this_y, 96);
	CHECK("visual id", Cpp()->AddTail[2].this_id, BUTTON_VISUAL);
	CHECK("visual y", Cpp()->AddTail[2].this_y, 119);
	CHECK("sound id", Cpp()->AddTail[3].this_id, BUTTON_SOUND);
	CHECK("sound y", Cpp()->AddTail[3].this_y, 133);
	CHECK("draw all", Cpp()->DrawAllCalls, 1);
	CHECK("visits", Cpp()->VisitCalls, 5);
	CHECK("visit root", Cpp()->Visit[0].id, BUTTON_OK);

	// ==> the labels
	std::printf("==> the labels\n");
	CHECK("fancy calls", Cpp()->FancyCalls, 7);
	CHECK("speed label id", Cpp()->Fancy[1].text, TXT_SPEED);
	CHECK("speed label x", Cpp()->Fancy[1].x, 61);
	CHECK("speed label y", Cpp()->Fancy[1].y, 59);
	CHECK("speed label fore", Cpp()->Fancy[1].fore, 0);
	CHECK("speed label style", Cpp()->Fancy[1].flag,
	      TPF_TEXT | TPF_BRIGHT_COLOR);
	CHECK("faster x", Cpp()->Fancy[3].x, 61 + 198);
	CHECK("faster style", Cpp()->Fancy[3].flag, TPF_TEXT | TPF_RIGHT);
	CHECK("scroll label y", Cpp()->Fancy[4].y, 89);
	CHECK("scroll style", Cpp()->Fancy[4].flag, TPF_TEXT);

	// ==> return saves the temporary speed (GAME_NORMAL)
	std::printf("==> return saves the temporary speed\n");
	Run(0, 1, 4, 4, 0, 320, 200, return_only, 1);
	Compare("return run");
	CHECK("save calls", Cpp()->SaveCalls, 1);
	CHECK("saved speed", Cpp()->SaveGameSpeed[0], 4);
	CHECK("no event", Cpp()->EventCalls, 0);

	// ==> skirmish restores the temporary speed
	std::printf("==> skirmish save\n");
	Run(5, 1, 4, 4, 0, 320, 200, return_only, 1);
	Compare("skirmish run");
	CHECK("skirmish callbacks", Cpp()->CallBacks, 1);
	CHECK("skirmish save", Cpp()->SaveCalls, 1);
	CHECK("skirmish saved speed", Cpp()->SaveGameSpeed[0], 4);

	// ==> the slider keys
	std::printf("==> the slider keys\n");
	Run(0, 1, 4, 4, 0, 320, 200, left_return, 2);
	Compare("left run");
	CHECK("left slider calls", Cpp()->SliderCalls, 9);
	CHECK("left value", Cpp()->Slider[8].value, 1);
	CHECK("left event", Cpp()->EventValue[0], 5);
	Run(0, 1, 4, 4, 0, 320, 200, right_return, 2);
	Compare("right run");
	CHECK("right value", Cpp()->Slider[8].value, 3);
	CHECK("right event", Cpp()->EventValue[0], 3);

	// ==> focus, toggles and the launches
	std::printf("==> focus and launches\n");
	Run(0, 1, 4, 4, 0, 320, 200, down2_return_esc, 4);
	Compare("visual run");
	CHECK("visual launch", Cpp()->VisualCalls, 1);
	CHECK("visual sound", Cpp()->SoundCalls, 0);
	Run(0, 1, 4, 4, 0, 320, 200, down3_return_esc, 5);
	Compare("sound run");
	CHECK("sound launch", Cpp()->SoundCalls, 1);
	CHECK("toggles", Cpp()->TurnOnCalls, 2);

	// ==> the missing sound card message
	std::printf("==> the missing sound card\n");
	Run(0, 0, 4, 4, 0, 320, 200, down3_return_esc, 5);
	Compare("no sound run");
	CHECK("message box", Cpp()->MessageBoxCalls, 1);
	CHECK("no sound launch", Cpp()->SoundCalls, 0);

	// ==> the WIN32-only surface restore is not live
	std::printf("==> the surface restore is not live\n");
	Run(0, 1, 4, 4, 0, 320, 200, sentinel_esc, 2);
	Compare("sentinel run");
	CHECK("one dialog box", Cpp()->BoxCalls, 1);
	CHECK("one draw all", Cpp()->DrawAllCalls, 1);
	CHECK("two callbacks", Cpp()->CallBacks, 2);

	// ==> the main loop takes over
	std::printf("==> the main loop takes over\n");
	Run(1, 1, 4, 4, 1, 320, 200, esc_only, 1);
	Compare("main loop run");
	CHECK("no callback", Cpp()->CallBacks, 0);
	CHECK("main loop", Cpp()->MainLoopCalls, 1);

	// ==> the fixed layout at 640x400
	std::printf("==> the layout at 640x400\n");
	Run(0, 1, 4, 4, 0, 640, 400, esc_only, 1);
	Compare("640x400 run");
	CHECK("640 dialog x", Cpp()->BoxX, 204);
	CHECK("640 dialog y", Cpp()->BoxY, 129);
	CHECK("640 dialog width", Cpp()->BoxW, 232);
	CHECK("640 ok x", Cpp()->AddTail[0].list_x, 280);
	CHECK("640 speed x", Cpp()->AddTail[0].this_x, 221);

	std::printf("all ok: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
