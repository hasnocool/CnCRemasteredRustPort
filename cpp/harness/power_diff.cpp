// Differential harness for `PowerClass` (`REDALERT/POWER.CPP`).
//
// The C++ side is the shipped `PowerClass` constructor initialiser list,
// `Init_Clear`, `One_Time`, `Draw_It`, `AI`, `Refresh_Cells`, `Power_Height`,
// the nested `PowerButtonClass::Action` and `Flash_Power` over the closure
// stub in `cpp/extracted/power`; the Rust side is `rust/cnc_power`. Both are
// driven with the same map, house, lock and flash state and record every base
// call, redraw flag, lock/unlock, shape retrieve/draw, filled rectangle,
// mouse shape, help text and button action. The harness checks the two
// records field by field, then pins the shipped arithmetic:
//
//   * the initialiser list's null state (`POWER.CPP:70-85`);
//   * the fixed `One_Time` geometry at RESFACTOR 1: button 240/97/7/80 and
//     POWER.SHP / POWERBAR.SHP (`:135-145`);
//   * the `Draw_It` gate, flash remap (`FlashTimer > 1` and odd modulo),
//     bar frame 0 at 240/88 with SHAPE_WIN_REL, the drain marker at
//     241/176-(drain+2), and the filled region 245/246 in 211/214 or
//     230/235 (`:163-245`);
//   * `AI` seeds both bounces at 12 with direction +1 toward the desired
//     heights and moves each height one step per pass; the decrement branch
//     fires only on a pass that starts at the desired height (`:265-355`);
//   * `Power_Height` steps by `(POWER_HEIGHT-2)/5` per 100 units and
//     prorates the remainder (`:392-415`);
//   * `Refresh_Cells` intercepts REFRESH_SIDEBAR 32766 (`:375-384`);
//   * the button's help text is TXT_POWER_OUTPUT 682 or
//     TXT_POWER_OUTPUT_LOW 683 (Power_Fraction < 1 and Power > 0), colour 0
//     (`GADGET.CPP:83-84`), and `Action` returns true (`:434-453`);
//   * `Flash_Power` sets TICKS_PER_SECOND 15 and flags a redraw (`:466-472`).
//
// The record layout is repeated verbatim from `powerstub.cpp` and the
// crate's `#[repr(C)] CNC_Power_Record`.
#include <cstdio>
#include <cstring>
#include <string>

// The unit's private fields are the closure state this differential reads
// directly -- the same access the class's own members have. The standard
// headers are all included above, so the substitution cannot reach them.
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
	int DrawFading[32];

	int FillCalls;
	int FillX1[32];
	int FillY1[32];
	int FillX2[32];
	int FillY2[32];
	int FillColor[32];
};

extern "C" const CNC_Power_Record *CNC_Power_Record_Get(void);
extern "C" void CNC_Power_Record_Reset(void);
extern "C" void CNC_Power_Set_Lock(int value);

extern "C" {
	const CNC_Power_Record *cnc_power_record(void);
	void cnc_power_record_reset(void);
	void cnc_power_set_lock(int value);
	void cnc_power_set_flash_timer(unsigned value);
	void cnc_power_set_sidebar(int active);
	void cnc_power_set_house(int power, int drain);
	void cnc_power_one_time(void);
	void cnc_power_init_clear(void);
	void cnc_power_draw_it(int complete);
	void cnc_power_ai(int input, int x, int y);
	void cnc_power_refresh_cells(short cell, const short *cell_list);
	int cnc_power_power_height(int value);
	void cnc_power_flash_power(void);
	int cnc_power_power_button_action(unsigned flags, int key);
}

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

static const CNC_Power_Record *Cpp(void) { return CNC_Power_Record_Get(); }
static const CNC_Power_Record *Rust(void) { return cnc_power_record(); }

static void Compare(const char *where)
{
	std::string w(where);
#define CMP(field) CHECK_FIELD((w + " " #field).c_str(), Cpp()->field, Rust()->field)
	CMP(BaseCalls);
	for (int i = 0; i < 64; i++) {
		CMP(BaseKind[i]); CMP(BaseA[i]); CMP(BaseB[i]); CMP(BaseC[i]);
		CMP(BaseCell[i]);
	}
	CMP(RedrawCalls);
	for (int i = 0; i < 32; i++) CMP(RedrawComplete[i]);
	CMP(MouseShapeCalls);
	for (int i = 0; i < 8; i++) CMP(MouseShape[i]);
	CMP(HelpCalls);
	for (int i = 0; i < 16; i++) {
		CMP(HelpText[i]); CMP(HelpX[i]); CMP(HelpY[i]); CMP(HelpColor[i]);
	}
	CMP(ActionCalls);
	for (int i = 0; i < 16; i++) {
		CMP(ActionFlags[i]); CMP(ActionKey[i]); CMP(ActionRet[i]);
	}
	CMP(RetrieveCalls);
	for (int i = 0; i < 16; i++) { CMP(RetrieveWhich[i]); CMP(RetrieveName[i]); }
	CMP(LockCalls);
	for (int i = 0; i < 32; i++) CMP(LockResult[i]);
	CMP(UnlockCalls);
	CMP(DrawCalls);
	for (int i = 0; i < 32; i++) {
		CMP(DrawWhich[i]); CMP(DrawShapeNum[i]); CMP(DrawX[i]); CMP(DrawY[i]);
		CMP(DrawWindow[i]); CMP(DrawFlags[i]); CMP(DrawFading[i]);
	}
	CMP(FillCalls);
	for (int i = 0; i < 32; i++) {
		CMP(FillX1[i]); CMP(FillY1[i]); CMP(FillX2[i]); CMP(FillY2[i]);
		CMP(FillColor[i]);
	}
#undef CMP
}

static PowerClass CppPower;

static void ResetCppPower(void)
{
	CppPower.IsToRedraw = 0;
	CppPower.IsActive = 0;
	CppPower.FlashTimer = 0;
	CppPower.RecordedDrain = -1;
	CppPower.RecordedPower = -1;
	CppPower.DesiredDrainHeight = 0;
	CppPower.DesiredPowerHeight = 0;
	CppPower.DrainHeight = 0;
	CppPower.PowerHeight = 0;
	CppPower.DrainBounce = 0;
	CppPower.PowerBounce = 0;
	CppPower.PowerDir = 0;
	CppPower.DrainDir = 0;
}

/// Reset both halves and seed the map/house/lock state identically.
static void Reset(int sidebar, int power, int drain, int lock)
{
	CNC_Power_Record_Reset();
	cnc_power_record_reset();
	ResetCppPower();
	CNC_Power_Set_Lock(lock);
	cnc_power_set_lock(lock);
	Map.IsSidebarActive = sidebar;
	cnc_power_set_sidebar(sidebar);
	PlayerPtr->Power = power;
	PlayerPtr->Drain = drain;
	cnc_power_set_house(power, drain);
}

/// Clear both records and the closure globals, then re-seed the controls and
/// re-run One_Time so the shape pointers are re-established on both sides.
static void PrepareDraw(int sidebar, int power, int drain, int lock)
{
	CNC_Power_Record_Reset();
	cnc_power_record_reset();
	CNC_Power_Set_Lock(lock);
	cnc_power_set_lock(lock);
	Map.IsSidebarActive = sidebar;
	cnc_power_set_sidebar(sidebar);
	PlayerPtr->Power = power;
	PlayerPtr->Drain = drain;
	cnc_power_set_house(power, drain);
	CppPower.One_Time();
	cnc_power_one_time();
}

static int main_impl()
{
	// ==> the initialiser-list null state
	std::printf("==> the initialiser-list null state\n");
	Reset(1, 0, 0, 1);
	CHECK("IsToRedraw", CppPower.IsToRedraw, 0);
	CHECK("RecordedDrain", CppPower.RecordedDrain, -1);
	CHECK("RecordedPower", CppPower.RecordedPower, -1);
	CHECK("FlashTimer", CppPower.FlashTimer, 0);
	Compare("constructor");

	// ==> Init_Clear
	std::printf("==> Init_Clear\n");
	Reset(1, 100, 50, 1);
	CppPower.FlashTimer = 7;
	cnc_power_set_flash_timer(7);
	CppPower.Init_Clear();
	cnc_power_init_clear();
	Compare("init_clear");
	CHECK("the base Init_Clear recorded", Cpp()->BaseKind[0], 2);
	CHECK("FlashTimer cleared", CppPower.FlashTimer, 0);

	// ==> One_Time's fixed geometry
	std::printf("==> One_Time\n");
	Reset(1, 0, 0, 1);
	CppPower.One_Time();
	cnc_power_one_time();
	Compare("one_time");
	CHECK("button X", PowerClass::PowerButton.X, 240);
	CHECK("button Y", PowerClass::PowerButton.Y, 97);
	CHECK("button Width", PowerClass::PowerButton.Width, 7);
	CHECK("button Height", PowerClass::PowerButton.Height, 80);
	CHECK("POWER.SHP retrieve", Cpp()->RetrieveName[0], 0);
	CHECK("POWERBAR.SHP retrieve", Cpp()->RetrieveName[1], 1);

	// ==> Draw_It: complete, no animation
	std::printf("==> Draw_It: complete, no animation\n");
	Reset(1, 0, 0, 1);
	PrepareDraw(1, 0, 0, 1);
	CppPower.Draw_It(true);
	cnc_power_draw_it(1);
	Compare("draw_it complete");
	CHECK("bar frame", Cpp()->DrawShapeNum[0], 0);
	CHECK("bar x", Cpp()->DrawX[0], 240);
	CHECK("bar y", Cpp()->DrawY[0], 88);
	CHECK("bar flags", Cpp()->DrawFlags[0], 0x10);
	CHECK("marker x", Cpp()->DrawX[1], 241);
	CHECK("marker y", Cpp()->DrawY[1], 174);
	CHECK("marker flags", Cpp()->DrawFlags[1], 0);
	CHECK("lock", Cpp()->LockCalls, 1);
	CHECK("unlock", Cpp()->UnlockCalls, 1);

	// ==> Draw_It: the flash remap
	std::printf("==> Draw_It: the flash remap\n");
	Reset(1, 0, 0, 1);
	PrepareDraw(1, 0, 0, 1);
	CppPower.FlashTimer = 7;
	cnc_power_set_flash_timer(7);
	CppPower.Draw_It(true);
	cnc_power_draw_it(1);
	Compare("draw_it flash");
	CHECK("bar flash flags", Cpp()->DrawFlags[0], 256 | 16);
	CHECK("bar remap", Cpp()->DrawFading[0], 1);
	CHECK("marker flash flags", Cpp()->DrawFlags[1], 256);
	CHECK("marker remap", Cpp()->DrawFading[1], 1);

	// ==> Draw_It: gated off (not complete, no flag)
	std::printf("==> Draw_It: gated off\n");
	Reset(1, 0, 0, 1);
	PrepareDraw(1, 0, 0, 1);
	CppPower.Draw_It(false);
	cnc_power_draw_it(0);
	Compare("draw_it gated");
	CHECK("no lock", Cpp()->LockCalls, 0);
	CHECK("no draw", Cpp()->DrawCalls, 0);

	// ==> Draw_It: the lock fails
	std::printf("==> Draw_It: the lock fails\n");
	Reset(1, 0, 0, 0);
	PrepareDraw(1, 0, 0, 0);
	CppPower.Draw_It(true);
	cnc_power_draw_it(1);
	Compare("draw_it lock fail");
	CHECK("lock recorded", Cpp()->LockResult[0], 0);
	CHECK("no unlock", Cpp()->UnlockCalls, 0);

	// ==> Draw_It: no sidebar
	std::printf("==> Draw_It: no sidebar\n");
	Reset(0, 0, 0, 1);
	PrepareDraw(0, 0, 0, 1);
	CppPower.Draw_It(true);
	cnc_power_draw_it(1);
	Compare("draw_it no sidebar");
	CHECK("lock still runs", Cpp()->LockCalls, 1);
	CHECK("no draw", Cpp()->DrawCalls, 0);

	// ==> Draw_It: the filled region and colours
	std::printf("==> Draw_It: the filled region and colours\n");
	Reset(1, 100, 200, 1);
	PrepareDraw(1, 100, 200, 1);
	{
		KeyNumType key = 0;
		CppPower.AI(key, 0, 0);
	}
	cnc_power_ai(0, 0, 0);
	CppPower.Draw_It(true);
	cnc_power_draw_it(1);
	Compare("draw_it filled");
	CHECK("two fills", Cpp()->FillCalls, 2);
	CHECK("fill x1", Cpp()->FillX1[0], 245);
	CHECK("fill y1", Cpp()->FillY1[0], 175);
	CHECK("fill colour", Cpp()->FillColor[0], 211);
	CHECK("fill x2", Cpp()->FillX1[1], 246);
	CHECK("fill colour 2", Cpp()->FillColor[1], 214);

	// ==> AI: the bounce seed
	std::printf("==> AI: the bounce seed\n");
	Reset(1, 100, 200, 1);
	CppPower.One_Time();
	cnc_power_one_time();
	{
		KeyNumType key = 0;
		CppPower.AI(key, 0, 0);
		cnc_power_ai(0, 0, 0);
	}
	Compare("ai seed");
	CHECK("desired power", CppPower.DesiredPowerHeight, 15);
	CHECK("desired drain", CppPower.DesiredDrainHeight, 27);
	CHECK("power bounce", CppPower.PowerBounce, 12);
	CHECK("power dir", CppPower.PowerDir, 1);
	CHECK("power height", CppPower.PowerHeight, 1);

	// ==> AI: the convergence
	std::printf("==> AI: the convergence\n");
	Reset(1, 100, 200, 1);
	CppPower.One_Time();
	cnc_power_one_time();
	for (int i = 0; i < 20; i++) {
		KeyNumType key = 0;
		CppPower.AI(key, 0, 0);
		cnc_power_ai(0, 0, 0);
	}
	Compare("ai convergence");
	CHECK("power converged", CppPower.PowerHeight, 15);
	CHECK("drain height", CppPower.DrainHeight, 20);
	CHECK("power bounce", CppPower.PowerBounce, 7);
	CHECK("drain bounce", CppPower.DrainBounce, 12);

	// ==> Refresh_Cells
	std::printf("==> Refresh_Cells\n");
	for (int magic = 0; magic < 2; magic++) {
		Reset(1, 0, 0, 1);
		short list[2] = {(short)(magic ? 32766 : 7), 0};
		CppPower.Refresh_Cells(5, list);
		cnc_power_refresh_cells(5, list);
		Compare("refresh_cells");
		if (magic) {
			CHECK("sidebar magic redraw", Cpp()->RedrawCalls, 1);
			CHECK("IsToRedraw", CppPower.IsToRedraw, 1);
		} else {
			CHECK("no redraw", Cpp()->RedrawCalls, 0);
		}
	}

	// ==> Power_Height's curve
	std::printf("==> Power_Height\n");
	Reset(1, 0, 0, 1);
	static const int curve[] = {0, 50, 100, 200, 300, 512, 1000};
	for (int value : curve) {
		int cpp = CppPower.Power_Height(value);
		int rust = cnc_power_power_height(value);
		CHECK("Power_Height agrees", rust, cpp);
	}
	CHECK("Power_Height(100)", CppPower.Power_Height(100), 15);
	CHECK("Power_Height(200)", CppPower.Power_Height(200), 27);
	CHECK("Power_Height(1000)", CppPower.Power_Height(1000), 68);

	// ==> the button's help text and Action
	std::printf("==> the power button\n");
	Reset(0, 100, 200, 1);
	{
		KeyNumType key = 7;
		int cpp = PowerClass::PowerButton.Action(1, key);
		int rust = cnc_power_power_button_action(1, 7);
		Compare("button inactive");
		CHECK("inactive returns false", cpp, 0);
		CHECK("inactive agrees", rust, cpp);
	}
	Reset(1, 100, 10, 1);
	{
		KeyNumType key = 7;
		int cpp = PowerClass::PowerButton.Action(1, key);
		int rust = cnc_power_power_button_action(1, 7);
		Compare("button normal");
		CHECK("normal returns true", cpp, 1);
		CHECK("normal agrees", rust, cpp);
		CHECK("normal help id", Cpp()->HelpText[0], 682);
		CHECK("normal help colour", Cpp()->HelpColor[0], 0);
	}
	Reset(1, 1, 512, 1);
	{
		KeyNumType key = 0;
		int cpp = PowerClass::PowerButton.Action(1, key);
		int rust = cnc_power_power_button_action(1, 0);
		Compare("button low");
		CHECK("low agrees", rust, cpp);
		CHECK("low help id", Cpp()->HelpText[0], 683);
	}

	// ==> Flash_Power
	std::printf("==> Flash_Power\n");
	Reset(1, 0, 0, 1);
	CppPower.Flash_Power();
	cnc_power_flash_power();
	Compare("flash_power");
	CHECK("FlashTimer", CppPower.FlashTimer, 15);
	CHECK("IsToRedraw", CppPower.IsToRedraw, 1);

	std::printf("all ok: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}

int main() { return main_impl(); }
