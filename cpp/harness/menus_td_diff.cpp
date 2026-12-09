// Differential test: the shipped `TIBERIANDAWN/MENUS.CPP` against the cpp2rust
// translation of the same source.
//
// Both sides are driven through the same scripted key sequences and the same
// engine configuration (expansions present/absent, pending DDE game, mouse
// state, DLL mode, version). `Main_Menu` returns the selected index, and both
// sides record the button construction, the tail links, the current-button
// turn bookkeeping, the paint pass, the redraw flags, the input keys and the
// engine queries.
//
// The scenarios cover every shipped branch the unit owns:
//
//   * a plain button key (`BUTTON_LOAD|KN_BUTTON` returns 4) and every other
//     button's offset;
//   * `Down` twice then `Return` (1 -> 2 -> 3, returns 3);
//   * `Up` from the start button (wraps to 6), and six `Down`s (6 + 1 wraps
//     back to 1 -- the shipped `> 6` bound);
//   * the expansions present: the extra button, the 22-pixel step and the
//     start button at index 0;
//   * a pending DDE internet game (returns `BUTTON_INTERNET - BUTTON_EXPAND`);
//   * running as a DLL (ends the second pass with -1);
//   * a DirectDraw surface restore (repaints the whole dialog);
//   * a non-zero mouse state (drains it with `Show_Mouse`).
//
// The record layout is repeated verbatim from `menusstub.cpp` and the crate's
// `#[repr(C)] MenusRecord`.
#include "menus.h"

#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in menusstub.cpp) --------------------------

struct CNC_Menus_Fancy {
	int kind;
	int id;
	char text[32];
	int version;
	int x;
	int y;
	int fore;
	int back;
	int flags;
};

struct CNC_Menus_AddTail {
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

struct CNC_Menus_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Menus_Record {
	int LogicPageSets;
	int LastLogicPage;
	int KeyboardClears;

	int TitleCalls;
	char TitleName[32];
	int BlitCalls;

	int BoxCalls;
	int Box[4];

	int CaptionCalls;
	int Caption[4];

	int FancyCalls;
	CNC_Menus_Fancy Fancy[8];

	int HideMouse;
	int ShowMouse;
	int CallBacks;

	int DdeQueries;
	int DdeResult;

	int MapRedraws;
	int MapForced;

	int MouseStateQueries;

	int TurnCalls;
	int TurnID[16];
	int TurnOn[16];

	int FlagRedrawCalls;
	int FlagRedrawID[32];

	int AddTailCalls;
	CNC_Menus_AddTail AddTail[8];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Menus_Visit Visit[16];

	int InputCalls;
	int InputKeys[8];
};

extern "C" {
	CNC_Menus_Record const *CNC_Menus_Record_Get(void);
	void CNC_Menus_Record_Reset(void);
	void CNC_Menus_Push_Input(int key);
	void CNC_Menus_Configure(int expansions, int dde, int mouse_state,
		int running_as_dll, int screen_width, int version,
		char const * version_text);

	int cnc_menus_td_run(unsigned long long timeout);
	CNC_Menus_Record const *cnc_menus_td_record(void);
	void cnc_menus_td_record_reset(void);
	void cnc_menus_td_push_input(int key);
	void cnc_menus_td_configure(int expansions, int dde, int mouse_state,
		int running_as_dll, int screen_width, int version,
		char const * version_text);
}

static int Checks = 0;
static int Failures = 0;
static const char *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		std::printf("FAIL %s: %s C++=%lld Rust=%lld\n",
			CurrentStep, field, cpp_value, rust_value);
	}
}

static void CompareText(const char *field, char const *a, char const *b)
{
	Checks++;
	if (std::strcmp(a, b) != 0) {
		Failures++;
		std::printf("FAIL %s: %s C++=%s Rust=%s\n", CurrentStep, field, a, b);
	}
}

static void CompareFancy(const CNC_Menus_Record &c, const CNC_Menus_Record &r)
{
	for (int i = 0; i < c.FancyCalls && i < 8; i++) {
		char label[64];
		std::snprintf(label, sizeof(label), "Fancy[%d].kind", i);
		Check(label, c.Fancy[i].kind, r.Fancy[i].kind);
		std::snprintf(label, sizeof(label), "Fancy[%d].id", i);
		Check(label, c.Fancy[i].id, r.Fancy[i].id);
		std::snprintf(label, sizeof(label), "Fancy[%d].version", i);
		Check(label, c.Fancy[i].version, r.Fancy[i].version);
		std::snprintf(label, sizeof(label), "Fancy[%d].pos", i);
		Check(label,
			(long long)c.Fancy[i].x * 100000 + c.Fancy[i].y,
			(long long)r.Fancy[i].x * 100000 + r.Fancy[i].y);
		std::snprintf(label, sizeof(label), "Fancy[%d].color", i);
		Check(label,
			(long long)c.Fancy[i].fore * 1000 + c.Fancy[i].back,
			(long long)r.Fancy[i].fore * 1000 + r.Fancy[i].back);
		std::snprintf(label, sizeof(label), "Fancy[%d].flags", i);
		Check(label, c.Fancy[i].flags, r.Fancy[i].flags);
		std::snprintf(label, sizeof(label), "Fancy[%d].text", i);
		CompareText(label, c.Fancy[i].text, r.Fancy[i].text);
	}
}

static void CompareRecords(const CNC_Menus_Record &c,
	const CNC_Menus_Record &r)
{
	Check("LogicPageSets", c.LogicPageSets, r.LogicPageSets);
	Check("LastLogicPage", c.LastLogicPage, r.LastLogicPage);
	Check("KeyboardClears", c.KeyboardClears, r.KeyboardClears);
	Check("TitleCalls", c.TitleCalls, r.TitleCalls);
	CompareText("TitleName", c.TitleName, r.TitleName);
	Check("BlitCalls", c.BlitCalls, r.BlitCalls);
	Check("BoxCalls", c.BoxCalls, r.BoxCalls);
	for (int i = 0; i < 4; i++) {
		Check("Box", c.Box[i], r.Box[i]);
	}
	Check("CaptionCalls", c.CaptionCalls, r.CaptionCalls);
	for (int i = 0; i < 4; i++) {
		Check("Caption", c.Caption[i], r.Caption[i]);
	}
	Check("FancyCalls", c.FancyCalls, r.FancyCalls);
	CompareFancy(c, r);
	Check("HideMouse", c.HideMouse, r.HideMouse);
	Check("ShowMouse", c.ShowMouse, r.ShowMouse);
	Check("CallBacks", c.CallBacks, r.CallBacks);
	Check("DdeQueries", c.DdeQueries, r.DdeQueries);
	Check("DdeResult", c.DdeResult, r.DdeResult);
	Check("MapRedraws", c.MapRedraws, r.MapRedraws);
	Check("MouseStateQueries", c.MouseStateQueries, r.MouseStateQueries);
	Check("TurnCalls", c.TurnCalls, r.TurnCalls);
	for (int i = 0; i < c.TurnCalls && i < 16; i++) {
		Check("TurnID", c.TurnID[i], r.TurnID[i]);
		Check("TurnOn", c.TurnOn[i], r.TurnOn[i]);
	}
	Check("FlagRedrawCalls", c.FlagRedrawCalls, r.FlagRedrawCalls);
	Check("AddTailCalls", c.AddTailCalls, r.AddTailCalls);
	for (int i = 0; i < c.AddTailCalls && i < 8; i++) {
		CNC_Menus_AddTail const &a = c.AddTail[i];
		CNC_Menus_AddTail const &b = r.AddTail[i];
		Check("AddTail this", (long long)a.this_kind * 1000 + a.this_id,
			(long long)b.this_kind * 1000 + b.this_id);
		Check("AddTail list", (long long)a.list_kind * 1000 + a.list_id,
			(long long)b.list_kind * 1000 + b.list_id);
		Check("AddTail this pos", (long long)a.this_x * 1000 + a.this_y,
			(long long)b.this_x * 1000 + b.this_y);
		Check("AddTail this size", (long long)a.this_w * 1000 + a.this_h,
			(long long)b.this_w * 1000 + b.this_h);
	}
	Check("DrawAllCalls", c.DrawAllCalls, r.DrawAllCalls);
	for (int i = 0; i < c.DrawAllCalls && i < 8; i++) {
		Check("DrawAllForced", c.DrawAllForced[i], r.DrawAllForced[i]);
		Check("DrawAllVisits", c.DrawAllVisits[i], r.DrawAllVisits[i]);
	}
	Check("VisitCalls", c.VisitCalls, r.VisitCalls);
	for (int i = 0; i < c.VisitCalls && i < 16; i++) {
		CNC_Menus_Visit const &a = c.Visit[i];
		CNC_Menus_Visit const &b = r.Visit[i];
		Check("Visit id", (long long)a.kind * 1000 + a.id,
			(long long)b.kind * 1000 + b.id);
		Check("Visit pos", (long long)a.x * 1000 + a.y,
			(long long)b.x * 1000 + b.y);
		Check("Visit redrew/repaint", (long long)a.redrew * 10 + a.repaint,
			(long long)b.redrew * 10 + b.repaint);
	}
	Check("InputCalls", c.InputCalls, r.InputCalls);
	for (int i = 0; i < c.InputCalls && i < 8; i++) {
		Check("InputKeys", c.InputKeys[i], r.InputKeys[i]);
	}
}

static void RunCase(const char *step, int const *keys, int key_count,
	int expansions, int dde, int mouse_state, int running_as_dll,
	int screen_width, int version, char const * version_text)
{
	CurrentStep = step;
	CNC_Menus_Record_Reset();
	CNC_Menus_Configure(expansions, dde, mouse_state, running_as_dll,
		screen_width, version, version_text);
	for (int i = 0; i < key_count; i++) {
		CNC_Menus_Push_Input(keys[i]);
	}

	cnc_menus_td_record_reset();
	cnc_menus_td_configure(expansions, dde, mouse_state, running_as_dll,
		screen_width, version, version_text);
	for (int i = 0; i < key_count; i++) {
		cnc_menus_td_push_input(keys[i]);
	}

	int cpp_retval = Main_Menu(0);
	int rust_retval = cnc_menus_td_run(0);
	Check("retval", cpp_retval, rust_retval);
	CompareRecords(*CNC_Menus_Record_Get(), *cnc_menus_td_record());
}

int main(void)
{
	static const int LOAD[] = {204 | 0x8000};
	static const int START[] = {201 | 0x8000};
	static const int EXIT[] = {207 | 0x8000};
	static const int DOWN_RETURN[] = {0x1028, 0x1028, 0x100D};
	static const int UP_RETURN[] = {0x1026, 0x100D};
	static const int SIX_DOWN[] = {0x1028, 0x1028, 0x1028, 0x1028,
		0x1028, 0x1028, 0x100D};
	static const int DLL[] = {0x1234, 0};
	static const int RESTORE[] = {0x5EED, 0x100D};

	RunCase("plain LOAD key", LOAD, 1, 0, 0, 0, 0, 320, 7, "V");
	RunCase("expansions START key", START, 1, 1, 0, 0, 0, 320, 7, "V");
	RunCase("down twice then return", DOWN_RETURN, 3, 0, 0, 0, 0, 320, 7, "V");
	RunCase("up from start", UP_RETURN, 2, 0, 0, 0, 0, 320, 7, "V");
	RunCase("six downs then return", SIX_DOWN, 7, 0, 0, 0, 0, 320, 7, "V");
	RunCase("expansions up from expand", UP_RETURN, 2, 1, 0, 0, 0, 320, 7, "V");
	RunCase("pending DDE game", 0, 0, 0, 1, 0, 0, 320, 7, "V");
	RunCase("running as DLL", DLL, 2, 0, 0, 0, 1, 320, 7, "V");
	RunCase("surface restore", RESTORE, 2, 0, 0, 0, 0, 320, 7, "V");
	RunCase("mouse drain", EXIT, 1, 0, 0, 3, 0, 320, 7, "V");
	RunCase("640-wide screen", EXIT, 1, 0, 0, 0, 0, 640, 9, "v9");

	std::printf("%s: %d checks, %d failures\n",
		Failures == 0 ? "all ok" : "FAILED", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
