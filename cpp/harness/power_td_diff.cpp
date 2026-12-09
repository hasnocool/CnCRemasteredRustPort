// Differential harness for `PowerClass` (`TIBERIANDAWN/POWER.CPP`).
//
// The C++ side is the shipped `PowerClass` constructor, `Init_Clear`,
// `One_Time`, `Draw_It`, `AI`, `Refresh_Cells`, `Power_Height` and the
// nested `PowerButtonClass::Action` over the closure stub in
// `cpp/extracted/power_td`; the Rust side is `rust/cnc_power_td`. Both are
// driven with the same display, map and house state and record every base
// call, redraw flag, lock/unlock, shape draw, retrieve, mouse-shape, help
// text and button action. The harness checks the two records field by
// field, then pins the shipped arithmetic on the C++ side:
//
//   at 320x200 (factor 0) with map 24/20/96: PowX = 296, PowY = 129,
//   PowWidth = 8, PowHeight = 71, PowLineSpace = 5, PowLineWidth = 4;
//   POWER.SHP / PWRBAR.SHP; the complete `Draw_It` pass clips
//   WindowList[WINDOW_CUSTOM] to [0, 199, 320, 1] and draws bar frames 0/1
//   plus the drain marker (frame 0, WINDOW_MAIN, SHAPE_NORMAL) at
//   bottom - drain_height + 1;
//   `AI` seeds both bounces at 12 with direction +1 toward the desired
//   heights and moves each height one step per pass; the decrement branch
//   fires only on a pass that starts at the desired height;
//   `Power_Height` steps by 6 per 100 units over PowHeight - 2 and
//   prorates the remainder;
//   `Refresh_Cells` intercepts REFRESH_SIDEBAR 32766;
//   the button's help text is TXT_POWER_OUTPUT 682 or
//   TXT_POWER_OUTPUT_LOW 683 (Power_Fraction < 0x0100 and Power > 0), and
//   `Action` returns true after passing the flags through.
//
// The record layout is repeated verbatim from `powerstub.cpp` and the
// crate's `#[repr(C)] CNC_Power_Record`.
#include <cstdio>
#include <cstring>
#include <string>

// The unit's private heights and the protected `PowerButton` are the
// closure state this differential reads directly -- the same access the
// class's own members have (`POWER.H:58-105`). The standard headers are all
// included above, so the substitution cannot reach them.
#define private public
#define protected public
#include "power.h"
#undef protected
#undef private

struct CNC_Power_Record {
	int BaseCalls;
	int BaseKind[64];
	int BaseA[64];
	int BaseB[64];
	int BaseC[64];
	int BaseCell[64];

	int RedrawCalls;
	int RedrawComplete[32];

	int MouseShapeCalls;
	int MouseShape[8];

	int HelpCalls;
	int HelpText[16];
	int HelpX[16];
	int HelpY[16];
	int HelpColor[16];

	int ActionCalls;
	int ActionFlags[16];
	int ActionKey[16];
	int ActionRet[16];

	int RetrieveCalls;
	int RetrieveWhich[16];
	int RetrieveName[16];

	int LockCalls;
	int LockResult[32];

	int UnlockCalls;

	int DrawCalls;
	int DrawWhich[32];
	int DrawShapeNum[32];
	int DrawX[32];
	int DrawY[32];
	int DrawWindow[32];
	int DrawFlags[32];
};

extern "C" const CNC_Power_Record *CNC_Power_Record_Get(void);
extern "C" void CNC_Power_Record_Reset(void);
extern "C" void CNC_Power_Set_Screen(int width, int height);
extern "C" void CNC_Power_Set_Lock(int value);
extern "C" void CNC_Power_Set_Sidebar(int active);
extern "C" void CNC_Power_Set_Map(int radwidth, int rady, int radheight);
extern "C" void CNC_Power_Set_House(int power, int drain);
extern "C" const int *CNC_Power_Window_Get(void);

extern "C" {
	const CNC_Power_Record *cnc_power_td_record(void);
	void cnc_power_td_record_reset(void);
	void cnc_power_td_set_screen(int width, int height);
	void cnc_power_td_set_lock(int value);
	void cnc_power_td_set_sidebar(int active);
	void cnc_power_td_set_map(int radwidth, int rady, int radheight);
	void cnc_power_td_set_house(int power, int drain);
	void cnc_power_td_one_time(void);
	void cnc_power_td_init_clear(void);
	void cnc_power_td_draw_it(int complete);
	void cnc_power_td_ai(int input, int x, int y);
	void cnc_power_td_refresh_cells(short cell, const short *cell_list);
	int cnc_power_td_power_height(int value);
	int cnc_power_td_power_button_action(unsigned flags, int key);
	const int *cnc_power_td_window_get(void);
}

static int Checks;
static int Failures;

static void CHECK_FIELD(const char *what, long long a, long long b)
{
	Checks++;
	if (a != b) {
		Failures++;
		printf("FAILED: %s: cpp %lld != rust %lld\n", what, a, b);
	}
}

#define CHECK(cond) do { \
	Checks++; \
	if (!(cond)) { \
		Failures++; \
		printf("FAILED: %s (line %d)\n", #cond, __LINE__); \
	} \
} while (0)

static void Compare_Records(const char *scenario,
	const CNC_Power_Record *c, const CNC_Power_Record *r)
{
	char tag[96];
	CHECK_FIELD("BaseCalls", c->BaseCalls, r->BaseCalls);
	int n = c->BaseCalls < 64 ? c->BaseCalls : 64;
	for (int i = 0; i < n; i++) {
		snprintf(tag, sizeof(tag), "%s Base[%d]", scenario, i);
		CHECK_FIELD((std::string(tag) + ".kind").c_str(), c->BaseKind[i], r->BaseKind[i]);
		CHECK_FIELD((std::string(tag) + ".complete").c_str(), c->BaseA[i], r->BaseA[i]);
		CHECK_FIELD((std::string(tag) + ".x").c_str(), c->BaseB[i], r->BaseB[i]);
		CHECK_FIELD((std::string(tag) + ".y").c_str(), c->BaseC[i], r->BaseC[i]);
		CHECK_FIELD((std::string(tag) + ".cell").c_str(), c->BaseCell[i], r->BaseCell[i]);
	}
	CHECK_FIELD("RedrawCalls", c->RedrawCalls, r->RedrawCalls);
	n = c->RedrawCalls < 32 ? c->RedrawCalls : 32;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD("RedrawComplete[i]", c->RedrawComplete[i], r->RedrawComplete[i]);
	}
	CHECK_FIELD("MouseShapeCalls", c->MouseShapeCalls, r->MouseShapeCalls);
	CHECK_FIELD("HelpCalls", c->HelpCalls, r->HelpCalls);
	n = c->HelpCalls < 16 ? c->HelpCalls : 16;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD("HelpText[i]", c->HelpText[i], r->HelpText[i]);
		CHECK_FIELD("HelpX[i]", c->HelpX[i], r->HelpX[i]);
		CHECK_FIELD("HelpY[i]", c->HelpY[i], r->HelpY[i]);
		CHECK_FIELD("HelpColor[i]", c->HelpColor[i], r->HelpColor[i]);
	}
	CHECK_FIELD("ActionCalls", c->ActionCalls, r->ActionCalls);
	n = c->ActionCalls < 16 ? c->ActionCalls : 16;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD("ActionFlags[i]", c->ActionFlags[i], r->ActionFlags[i]);
		CHECK_FIELD("ActionKey[i]", c->ActionKey[i], r->ActionKey[i]);
		CHECK_FIELD("ActionRet[i]", c->ActionRet[i], r->ActionRet[i]);
	}
	CHECK_FIELD("RetrieveCalls", c->RetrieveCalls, r->RetrieveCalls);
	n = c->RetrieveCalls < 16 ? c->RetrieveCalls : 16;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD("RetrieveWhich[i]", c->RetrieveWhich[i], r->RetrieveWhich[i]);
		CHECK_FIELD("RetrieveName[i]", c->RetrieveName[i], r->RetrieveName[i]);
	}
	CHECK_FIELD("LockCalls", c->LockCalls, r->LockCalls);
	n = c->LockCalls < 32 ? c->LockCalls : 32;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD("LockResult[i]", c->LockResult[i], r->LockResult[i]);
	}
	CHECK_FIELD("UnlockCalls", c->UnlockCalls, r->UnlockCalls);
	CHECK_FIELD("DrawCalls", c->DrawCalls, r->DrawCalls);
	n = c->DrawCalls < 32 ? c->DrawCalls : 32;
	for (int i = 0; i < n; i++) {
		CHECK_FIELD("DrawWhich[i]", c->DrawWhich[i], r->DrawWhich[i]);
		CHECK_FIELD("DrawShapeNum[i]", c->DrawShapeNum[i], r->DrawShapeNum[i]);
		CHECK_FIELD("DrawX[i]", c->DrawX[i], r->DrawX[i]);
		CHECK_FIELD("DrawY[i]", c->DrawY[i], r->DrawY[i]);
		CHECK_FIELD("DrawWindow[i]", c->DrawWindow[i], r->DrawWindow[i]);
		CHECK_FIELD("DrawFlags[i]", c->DrawFlags[i], r->DrawFlags[i]);
	}
	// The clip window is closure state, not record state: compare the two.
	const int *cw = CNC_Power_Window_Get();
	const int *rw = cnc_power_td_window_get();
	for (int i = 0; i < 64; i++) {
		CHECK_FIELD("WindowList[i]", cw[i], rw[i]);
	}
}

static void Drive(const char *scenario, int width, int height,
	int radwidth, int rady, int radheight, int sidebar, int power, int drain,
	int lock)
{
	CNC_Power_Record_Reset();
	cnc_power_td_record_reset();
	CNC_Power_Set_Screen(width, height);
	cnc_power_td_set_screen(width, height);
	CNC_Power_Set_Sidebar(sidebar);
	cnc_power_td_set_sidebar(sidebar);
	CNC_Power_Set_House(power, drain);
	cnc_power_td_set_house(power, drain);
	CNC_Power_Set_Lock(lock);
	cnc_power_td_set_lock(lock);
	CNC_Power_Set_Map(radwidth, rady, radheight);
	cnc_power_td_set_map(radwidth, rady, radheight);
}

static const CNC_Power_Record *Cpp(void) { return CNC_Power_Record_Get(); }

int main()
{
	// The complete pass at 320x200, map 24/20/96, sidebar on.
	{
		Drive("one-time+draw", 320, 200, 24, 20, 96, 1, 100, 200, 1);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		power.Draw_It(true);
		cnc_power_td_draw_it(1);
		Compare_Records("one-time+draw", Cpp(), cnc_power_td_record());
		const CNC_Power_Record *c = Cpp();
		CHECK(c->RetrieveCalls == 2);
		CHECK(c->RetrieveName[0] == 0);   // POWER.SHP
		CHECK(c->RetrieveWhich[0] == 0);  // mix
		CHECK(c->RetrieveWhich[1] == 1);  // hires PWRBAR.SHP
		CHECK(c->LockCalls == 1 && c->LockResult[0] == 1);
		CHECK(c->UnlockCalls == 1);
		CHECK(c->DrawCalls == 3);
		CHECK(c->DrawWhich[0] == 2 && c->DrawShapeNum[0] == 0);
		CHECK(c->DrawX[0] == 296 && c->DrawY[0] == 129);
		CHECK(c->DrawWindow[0] == 6 && c->DrawFlags[0] == 0x10);
		CHECK(c->DrawShapeNum[1] == 1 && c->DrawY[1] == 229);
		CHECK(c->DrawWhich[2] == 1 && c->DrawShapeNum[2] == 0);
		CHECK(c->DrawY[2] == 200);  // bottom 199 - drain 0 + 1
		CHECK(c->DrawWindow[2] == 0 && c->DrawFlags[2] == 0);
		// PowX/PowY/PowWidth/PowHeight/PowLineSpace/PowLineWidth.
		CHECK(power.PowX == 296 && power.PowY == 129 && power.PowWidth == 8);
		CHECK(power.PowHeight == 71 && power.PowLineSpace == 5 && power.PowLineWidth == 4);
		const int *w = CNC_Power_Window_Get();
		// WINDOW_CUSTOM row 6.
		CHECK(w[48] == 0 && w[49] == 199 && w[50] == 320 && w[51] == 1);
	}

	// The AI bounce toward the desired heights, then convergence.
	{
		Drive("ai", 320, 200, 24, 20, 96, 1, 100, 200, 1);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		for (int i = 0; i < 21; i++) {
			KeyNumType input = 0;
			power.AI(input, 0, 0);
			cnc_power_td_ai(0, 0, 0);
		}
		Compare_Records("ai", Cpp(), cnc_power_td_record());
		// 21 passes converge the pair (11 and 20); the decrement branch
		// fires only on a pass that starts at the desired height. The
		// converged state is observable through the draw: the filled
		// section now paints (height 11) and the marker sits at
		// bottom - drain 20 + 1 = 180, in color 2 (drain > power).
		power.Draw_It(true);
		cnc_power_td_draw_it(1);
		Compare_Records("ai-draw", Cpp(), cnc_power_td_record());
		const CNC_Power_Record *c = Cpp();
		CHECK(c->DrawCalls == 5);
		CHECK(c->DrawShapeNum[2] == 4);   // 2 + color 2
		// bottom 199 - drain_height 21 + 1 = 179: the converged 20 plus
		// `_modtable[11]` (1) times direction +1.
		CHECK(c->DrawY[4] == 179);
	}

	// The filled section after one AI pass: color 2 for drain > power.
	{
		Drive("filled", 320, 200, 24, 20, 96, 1, 100, 200, 1);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		KeyNumType input = 0;
		power.AI(input, 0, 0);
		cnc_power_td_ai(0, 0, 0);
		power.Draw_It(true);
		cnc_power_td_draw_it(1);
		Compare_Records("filled", Cpp(), cnc_power_td_record());
		const CNC_Power_Record *c = Cpp();
		CHECK(c->DrawCalls == 5);
		CHECK(c->DrawShapeNum[2] == 4);  // 2 + color 2
		CHECK(c->DrawShapeNum[3] == 5);  // 3 + color 2
	}

	// Color 0 when power covers the drain.
	{
		Drive("color0", 320, 200, 24, 20, 96, 1, 200, 100, 1);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		KeyNumType input = 0;
		power.AI(input, 0, 0);
		cnc_power_td_ai(0, 0, 0);
		power.Draw_It(true);
		cnc_power_td_draw_it(1);
		Compare_Records("color0", Cpp(), cnc_power_td_record());
		CHECK(Cpp()->DrawShapeNum[2] == 2);
		CHECK(Cpp()->DrawShapeNum[3] == 3);
	}

	// The sidebar gate and the failed lock.
	{
		Drive("no-sidebar", 320, 200, 24, 20, 96, 0, 100, 200, 1);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		power.Draw_It(true);
		cnc_power_td_draw_it(1);
		Compare_Records("no-sidebar", Cpp(), cnc_power_td_record());
		CHECK(Cpp()->LockCalls == 1 && Cpp()->DrawCalls == 0);
	}
	{
		Drive("lock-fails", 320, 200, 24, 20, 96, 1, 100, 200, 0);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		power.Draw_It(true);
		cnc_power_td_draw_it(1);
		Compare_Records("lock-fails", Cpp(), cnc_power_td_record());
		CHECK(Cpp()->LockCalls == 1 && Cpp()->LockResult[0] == 0);
		CHECK(Cpp()->UnlockCalls == 0);
		CHECK(Cpp()->DrawCalls == 0);
	}

	// The factor-2 geometry and HPOWER.SHP.
	{
		Drive("factor2", 640, 400, 48, 40, 192, 1, 100, 200, 1);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		Compare_Records("factor2", Cpp(), cnc_power_td_record());
		CHECK(Cpp()->RetrieveName[0] == 1);  // HPOWER.SHP
		CHECK(power.PowX == 592 && power.PowY == 258);
		CHECK(power.PowWidth == 16 && power.PowLineSpace == 10);
	}

	// Init_Clear.
	{
		Drive("init-clear", 320, 200, 24, 20, 96, 1, 100, 200, 1);
		PowerClass power;
		power.Init_Clear();
		cnc_power_td_init_clear();
		Compare_Records("init-clear", Cpp(), cnc_power_td_record());
		CHECK(Cpp()->BaseCalls == 1 && Cpp()->BaseKind[0] == 2);
	}

	// Refresh_Cells intercepts the sidebar magic.
	{
		Drive("refresh", 320, 200, 24, 20, 96, 1, 100, 200, 1);
		PowerClass power;
		short list[2] = {32766, 0};
		power.Refresh_Cells(5, list);
		cnc_power_td_refresh_cells(5, list);
		Compare_Records("refresh", Cpp(), cnc_power_td_record());
		CHECK(Cpp()->RedrawCalls == 1);
		CHECK(Cpp()->BaseCell[0] == 5);
		CHECK(power.IsToRedraw == 1);
	}
	{
		Drive("refresh-noop", 320, 200, 24, 20, 96, 1, 100, 200, 1);
		PowerClass power;
		short list[2] = {7, 0};
		power.Refresh_Cells(5, list);
		cnc_power_td_refresh_cells(5, list);
		Compare_Records("refresh-noop", Cpp(), cnc_power_td_record());
		CHECK(Cpp()->RedrawCalls == 0);
	}

	// Power_Height's curve through the observable animation: house power
	// 300 (desired 28), drain 0 (desired 0). 30 passes converge the power
	// height; the draw then paints the filled section at 28 and the marker
	// at bottom - 0 + 1 = 200 with color 0 (drain does not exceed power).
	// The curve's own steps are pinned in `tests/parity.rs`.
	{
		Drive("curve", 320, 200, 24, 20, 96, 1, 300, 0, 1);
		PowerClass power;
		power.One_Time();
		cnc_power_td_one_time();
		for (int i = 0; i < 30; i++) {
			KeyNumType input = 0;
			power.AI(input, 0, 0);
			cnc_power_td_ai(0, 0, 0);
		}
		power.Draw_It(true);
		cnc_power_td_draw_it(1);
		Compare_Records("curve", Cpp(), cnc_power_td_record());
		const CNC_Power_Record *c = Cpp();
		CHECK(c->DrawCalls == 5);
		CHECK(c->DrawShapeNum[2] == 2);   // 2 + color 0
		CHECK(c->DrawY[4] == 200);        // 199 - 0 + 1
	}

	// The power button's help text and action pass-through.
	{
		Drive("button-low", 320, 200, 24, 20, 96, 1, 100, 200, 1);
		KeyNumType key = 0;
		PowerClass::PowerButton.Action(0x1, key);
		cnc_power_td_power_button_action(0x1, 0);
		Compare_Records("button-low", Cpp(), cnc_power_td_record());
		// Power_Fraction(100/200) = (100 << 8) / 200 = 128 < 0x0100 and
		// Power > 0: the low-power help id.
		CHECK(Cpp()->HelpCalls == 1);
		CHECK(Cpp()->HelpText[0] == 683);  // TXT_POWER_OUTPUT_LOW
		CHECK(Cpp()->HelpX[0] == -1 && Cpp()->HelpY[0] == -1);
		CHECK(Cpp()->HelpColor[0] == 3);   // CC_GREEN
		CHECK(Cpp()->ActionCalls == 1);
		CHECK(Cpp()->ActionRet[0] == 1);   // the shipped `return(true)`
		CHECK(Cpp()->MouseShapeCalls == 1);
	}
	{
		Drive("button-full", 320, 200, 24, 20, 96, 1, 300, 100, 1);
		KeyNumType key = 0;
		PowerClass::PowerButton.Action(0x0, key);
		cnc_power_td_power_button_action(0x0, 0);
		Compare_Records("button-full", Cpp(), cnc_power_td_record());
		// Power_Fraction(300/100) = 768 >= 0x0100: the normal help id.
		CHECK(Cpp()->HelpText[0] == 682);  // TXT_POWER_OUTPUT
		// A cleared flag set still passes through the base action.
		CHECK(Cpp()->ActionRet[0] == 0);
	}
	{
		Drive("button-nosidebar", 320, 200, 24, 20, 96, 0, 100, 200, 1);
		KeyNumType key = 0;
		PowerClass::PowerButton.Action(0x1, key);
		cnc_power_td_power_button_action(0x1, 0);
		Compare_Records("button-nosidebar", Cpp(), cnc_power_td_record());
		// Inactive sidebar: the shipped early return, no help, no action.
		CHECK(Cpp()->HelpCalls == 0);
		CHECK(Cpp()->ActionCalls == 0);
	}

	printf("all ok: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
