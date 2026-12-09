// Differential harness for the Red Alert `TabClass`.
//
// The C++ side is the shipped `TabClass` over the closure stub; the Rust side
// is `rust/cnc_tab`. Both are driven with the same inputs, and both record
// what they asked the display, the mix file and the countdown clock to do.
// Every recorded value is checked against the shipped arguments and against
// the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/tab/tabstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate, field for field.

#define protected public
#define private public
#include "tab.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the shared recorder layout (the C++ side defines it) ---------------

struct CNC_Tab_Record {
	int BaseDrawItCalls;
	int BaseDrawItComplete[4];

	int ShapeCalls;
	int ShapeNum[4];
	int ShapeX[4];
	int ShapeY[4];
	int ShapeWindow[4];
	int ShapeFlags[4];

	int TextCalls;
	int TextNum[4];
	int TextX[4];
	int TextY[4];
	int TextForeColor[4];
	int TextBack[4];
	int TextFlag[4];

	int BaseAICalls;
	int BaseAIInput[4];
	int BaseAIX[4];
	int BaseAIY[4];

	int CreditsAICalls;
	int OneTimeCalls;

	int QueueOptionsCalls;

	int ActivateCalls;
	int ActivateControl[4];

	int MouseShapeCalls;
	int MouseShapeType[4];
	int MouseShapeSmall[4];

	int RetrieveCalls;
	char RetrieveName[32];

	int RawFileCalls;
	char RawFileName[32];

	int FlagToRedrawCalls;
	int FlagToRedrawComplete[4];

	int TheWidth;
	int MissionTimerActive;
	int MissionTimerValue;
};

extern "C" const CNC_Tab_Record *CNC_Tab_Record_Get(void);
extern "C" void CNC_Tab_Record_Reset(void);
extern "C" void CNC_Tab_Record_SetWidth(int width);
extern "C" void CNC_Tab_Record_SetMissionTimer(int value, int active);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_tab_create(void);
void cnc_tab_destroy(void *tab);
void cnc_tab_draw_it(void *tab, int complete);
void cnc_tab_draw_credits_tab(void);
void cnc_tab_hilite_tab(int tab);
uint32_t cnc_tab_ai(void *tab, uint32_t input, int x, int y);
void cnc_tab_one_time(void *tab);
void cnc_tab_redraw_tab(void *tab);
void cnc_tab_flash_money(void *tab);
void cnc_tab_set_active(void *tab, int select);
int cnc_tab_get_to_redraw(void *tab);
uint64_t cnc_tab_get_money_flash_timer(void *tab);
uint64_t cnc_tab_get_flasher_timer(void *tab);
void cnc_tab_set_money_flash_timer(void *tab, uint64_t value);
void cnc_tab_set_flasher_timer(void *tab, uint64_t value);
void cnc_tab_set_width(int width);
void cnc_tab_set_debug_map(int on);
void cnc_tab_set_mission_timer(int value, int active);
void cnc_tab_set_timer_warning(int value);
void cnc_tab_set_map_money_flash_timer(uint64_t value);
void cnc_tab_set_map_flasher_timer(uint64_t value);
uint8_t cnc_tab_metal_scheme_color(void);
void cnc_tab_draw_reset(void);
const CNC_Tab_Record *cnc_tab_draw_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long expected, long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %ld, got %ld)\n",
			case_index, what, expected, actual);
	}
}

void check_same(const CNC_Tab_Record &cpp, const CNC_Tab_Record &rust)
{
	check_eq(cpp.BaseDrawItCalls, rust.BaseDrawItCalls, "base Draw_It calls agree");
	check_eq(cpp.ShapeCalls, rust.ShapeCalls, "CC_Draw_Shape calls agree");
	check_eq(cpp.TextCalls, rust.TextCalls, "Fancy_Text_Print calls agree");
	check_eq(cpp.BaseAICalls, rust.BaseAICalls, "base AI calls agree");
	check_eq(cpp.CreditsAICalls, rust.CreditsAICalls, "CreditClass::AI calls agree");
	check_eq(cpp.OneTimeCalls, rust.OneTimeCalls, "base One_Time calls agree");
	check_eq(cpp.QueueOptionsCalls, rust.QueueOptionsCalls, "Queue_Options calls agree");
	check_eq(cpp.ActivateCalls, rust.ActivateCalls, "SidebarClass::Activate calls agree");
	check_eq(cpp.MouseShapeCalls, rust.MouseShapeCalls, "Override_Mouse_Shape calls agree");
	check_eq(cpp.RetrieveCalls, rust.RetrieveCalls, "MFCD::Retrieve calls agree");
	check_eq(cpp.RawFileCalls, rust.RawFileCalls, "RawFileClass constructions agree");
	check_eq(cpp.FlagToRedrawCalls, rust.FlagToRedrawCalls, "Flag_To_Redraw calls agree");
	check_eq(cpp.TheWidth, rust.TheWidth, "the seen-buffer width input agrees");
	check_eq(cpp.MissionTimerActive, rust.MissionTimerActive,
		"the mission timer active input agrees");
	check_eq(cpp.MissionTimerValue, rust.MissionTimerValue,
		"the mission timer value input agrees");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.BaseDrawItComplete[i], rust.BaseDrawItComplete[i],
			"the base Draw_It argument agrees");
		check_eq(cpp.ShapeNum[i], rust.ShapeNum[i], "the shape number agrees");
		check_eq(cpp.ShapeX[i], rust.ShapeX[i], "the shape x agrees");
		check_eq(cpp.ShapeY[i], rust.ShapeY[i], "the shape y agrees");
		check_eq(cpp.ShapeWindow[i], rust.ShapeWindow[i], "the shape window agrees");
		check_eq(cpp.ShapeFlags[i], rust.ShapeFlags[i], "the shape flags agree");
		check_eq(cpp.TextNum[i], rust.TextNum[i], "the printed text id agrees");
		check_eq(cpp.TextX[i], rust.TextX[i], "the printed x agrees");
		check_eq(cpp.TextY[i], rust.TextY[i], "the printed y agrees");
		check_eq(cpp.TextForeColor[i], rust.TextForeColor[i],
			"the printed remap color agrees");
		check_eq(cpp.TextBack[i], rust.TextBack[i], "the printed background agrees");
		check_eq(cpp.TextFlag[i], rust.TextFlag[i], "the print flags agree");
		check_eq(cpp.BaseAIInput[i], rust.BaseAIInput[i], "the base AI input agrees");
		check_eq(cpp.BaseAIX[i], rust.BaseAIX[i], "the base AI x agrees");
		check_eq(cpp.BaseAIY[i], rust.BaseAIY[i], "the base AI y agrees");
		check_eq(cpp.ActivateControl[i], rust.ActivateControl[i],
			"the Activate control agrees");
		check_eq(cpp.MouseShapeType[i], rust.MouseShapeType[i],
			"the mouse shape agrees");
		check_eq(cpp.MouseShapeSmall[i], rust.MouseShapeSmall[i],
			"the mouse shape size agrees");
		check_eq(cpp.FlagToRedrawComplete[i], rust.FlagToRedrawComplete[i],
			"the Flag_To_Redraw argument agrees");
	}
	checks++;
	if (std::memcmp(cpp.RetrieveName, rust.RetrieveName, 32) != 0) {
		failures++;
		std::printf("FAIL case %d: the retrieved mix name agrees (\"%s\" vs \"%s\")\n",
			case_index, cpp.RetrieveName, rust.RetrieveName);
	}
	checks++;
	if (std::memcmp(cpp.RawFileName, rust.RawFileName, 32) != 0) {
		failures++;
		std::printf("FAIL case %d: the raw file name agrees (\"%s\" vs \"%s\")\n",
			case_index, cpp.RawFileName, rust.RawFileName);
	}
}

void compare_state(TabClass &cpp, void *rust)
{
	check_eq(cpp.IsToRedraw ? 1 : 0, cnc_tab_get_to_redraw(rust),
		"IsToRedraw agrees");
	check_eq((long)cpp.MoneyFlashTimer, (long)cnc_tab_get_money_flash_timer(rust),
		"MoneyFlashTimer agrees");
	check_eq((long)cpp.FlasherTimer, (long)cnc_tab_get_flasher_timer(rust),
		"FlasherTimer agrees");
	check_eq((long)MetalScheme.Color, (long)cnc_tab_metal_scheme_color(),
		"MetalScheme.Color agrees");
}

struct Pair {
	TabClass cpp;
	void *rust;

	Pair() : rust(cnc_tab_create()) {}
	~Pair() { cnc_tab_destroy(rust); }
};

/* Both recorders cleared and both sides driven with the same inputs. */
void reset_case(int width, int debug_map, int timer_active, int timer_value,
	int timer_warning, unsigned long map_money_flash, unsigned long map_flasher)
{
	CNC_Tab_Record_Reset();
	CNC_Tab_Record_SetWidth(width);
	CNC_Tab_Record_SetMissionTimer(timer_value, timer_active);
	cnc_tab_set_width(width);
	cnc_tab_set_mission_timer(timer_value, timer_active);
	cnc_tab_set_timer_warning(timer_warning);
	cnc_tab_set_map_money_flash_timer(map_money_flash);
	cnc_tab_set_map_flasher_timer(map_flasher);
	cnc_tab_draw_reset();

	Debug_Map = debug_map != 0;
	cnc_tab_set_debug_map(debug_map);
	Map.MoneyFlashTimer = map_money_flash;
	Map.FlasherTimer = map_flasher;
	Rule.TimerWarning = timer_warning;
}

/* Clear only the recorders and keep the inputs. */
void clear_records(int width, int timer_active, int timer_value)
{
	CNC_Tab_Record_Reset();
	CNC_Tab_Record_SetWidth(width);
	CNC_Tab_Record_SetMissionTimer(timer_value, timer_active);
	cnc_tab_set_width(width);
	cnc_tab_set_mission_timer(timer_value, timer_active);
	cnc_tab_draw_reset();
}

} // namespace

int main()
{
	// --- the constructor ---------------------------------------------------
	std::printf("==> the constructor only clears the state it reads\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		Pair p;
		check_eq(0, p.cpp.IsToRedraw ? 1 : 0, "C++ clears IsToRedraw");
		check_eq(0, cnc_tab_get_to_redraw(p.rust), "Rust clears IsToRedraw");
		check_eq(0, (long)p.cpp.MoneyFlashTimer, "C++ zeroes MoneyFlashTimer");
		check_eq(0, (long)p.cpp.FlasherTimer, "C++ zeroes FlasherTimer");
		compare_state(p.cpp, p.rust);
	}

	// --- One_Time ----------------------------------------------------------
	std::printf("==> One_Time calls the base, opens tabs.shp and retrieves TABS.SHP\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_one_time(p.rust);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.OneTimeCalls, "the base One_Time is called once");
		check_eq(1, c.RawFileCalls, "the tabs.shp local is constructed once");
		check_eq(0, std::strcmp(c.RawFileName, "tabs.shp"),
			"the raw file name is tabs.shp");
		check_eq(1, c.RetrieveCalls, "TABS.SHP is retrieved once");
		check_eq(0, std::strcmp(c.RetrieveName, "TABS.SHP"),
			"the retrieved name is TABS.SHP");
		check_eq(0, c.ShapeCalls, "One_Time draws no shape");
		compare_state(p.cpp, p.rust);
		check_same(c, *cnc_tab_draw_record());
	}

	// --- Draw_It -----------------------------------------------------------
	std::printf("==> Draw_It calls the base and clears the flag\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		Pair p;
		p.cpp.Redraw_Tab();
		cnc_tab_redraw_tab(p.rust);
		clear_records(640, 0, 0);
		p.cpp.Draw_It(false);
		cnc_tab_draw_it(p.rust, 0);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.BaseDrawItCalls, "the base Draw_It runs once");
		check_eq(0, c.BaseDrawItComplete[0], "the base gets complete=false");
		compare_state(p.cpp, p.rust);
		check_same(c, *cnc_tab_draw_record());
	}

	std::printf("==> Draw_It(complete) passes the forced argument\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		Pair p;
		p.cpp.Redraw_Tab();
		cnc_tab_redraw_tab(p.rust);
		clear_records(640, 0, 0);
		p.cpp.Draw_It(true);
		cnc_tab_draw_it(p.rust, 1);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.BaseDrawItComplete[0], "the base gets complete=true");
		compare_state(p.cpp, p.rust);
		check_same(c, *cnc_tab_draw_record());
	}

	std::printf("==> Debug_Map short-circuits the flag clear\n");
	{
		case_index++;
		reset_case(640, 1, 0, 0, 2, 0, 0);
		Pair p;
		p.cpp.Redraw_Tab();
		cnc_tab_redraw_tab(p.rust);
		clear_records(640, 0, 0);
		p.cpp.Draw_It(false);
		cnc_tab_draw_it(p.rust, 0);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.BaseDrawItCalls, "the base Draw_It still runs");
		check_eq(1, p.cpp.IsToRedraw ? 1 : 0, "C++ leaves the flag set");
		compare_state(p.cpp, p.rust);
		check_same(c, *cnc_tab_draw_record());
	}

	// --- Draw_Credits_Tab --------------------------------------------------
	std::printf("==> Draw_Credits_Tab selects shape 6/8 from MoneyFlashTimer\n");
	for (unsigned long flash = 0; flash <= 2; flash += 2) {
		case_index++;
		reset_case(640, 0, 0, 0, 2, flash, 0);
		TabClass::Draw_Credits_Tab();
		cnc_tab_draw_credits_tab();
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.ShapeCalls, "a stopped mission timer draws once");
		check_eq(flash > 1 ? 8 : 6, c.ShapeNum[0],
			"the flash shape is MoneyFlashTimer > 1 ? 8 : 6");
		check_eq(480, c.ShapeX[0], "the credits shape is at (320-80)*2");
		check_eq(0, c.ShapeY[0], "the credits shape is at y=0");
		check_eq(0, c.ShapeWindow[0], "the credits shape is in WINDOW_MAIN");
		check_eq(0, c.ShapeFlags[0], "the credits shape uses SHAPE_NORMAL");
		check_eq(0, c.TextCalls, "no label is printed");
		check_same(c, *cnc_tab_draw_record());
	}

	std::printf("==> the mission timer warning shape is light ? 4 : 2 at 320\n");
	{
		struct WarnCase {
			int value;
			int warning;
			unsigned long flasher;
			int shape;
		};
		const WarnCase cases[] = {
			{100, 2, 0, 4},		// 100 < 900*2
			{2000, 2, 0, 2},	// 2000 < 900*2 is false
			{2000, 2, 1, 4},	// Map.FlasherTimer > 0
			{900 * 2, 2, 0, 2},	// the shipped bound is strict
			{1000, 1, 0, 2},		// TimerWarning 1 narrows the threshold
		};
		const int count = (int)(sizeof(cases) / sizeof(cases[0]));
		for (int i = 0; i < count; i++) {
			case_index++;
			const WarnCase &w = cases[i];
			reset_case(640, 0, 1, w.value, w.warning, 0, w.flasher);
			TabClass::Draw_Credits_Tab();
			cnc_tab_draw_credits_tab();
			const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
			check_eq(2, c.ShapeCalls, "an active timer draws the warning too");
			check_eq(6, c.ShapeNum[0], "the credits shape stays 6");
			check_eq(w.shape, c.ShapeNum[1], "the warning shape is light ? 4 : 2");
			check_eq(320, c.ShapeX[1], "the warning shape is at x=320");
			check_eq(0, c.ShapeY[1], "the warning shape is at y=0");
			check_same(c, *cnc_tab_draw_record());
		}
	}

	// --- Hilite_Tab --------------------------------------------------------
	std::printf("==> Hilite_Tab draws shape 1 and prints the controls label\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		TabClass::Hilite_Tab(0);
		cnc_tab_hilite_tab(0);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.ShapeCalls, "one shape is drawn");
		check_eq(1, c.ShapeNum[0], "the highlighted shape is number 1");
		check_eq(0, c.ShapeX[0], "unselected is drawn at x=0");
		check_eq(0, c.ShapeY[0], "the highlighted shape is at y=0");
		check_eq(0, c.ShapeWindow[0], "the highlighted shape is in WINDOW_MAIN");
		check_eq(0, c.ShapeFlags[0], "the highlighted shape uses SHAPE_NORMAL");
		check_eq(1, c.TextCalls, "one label is printed");
		check_eq(142, c.TextNum[0], "TXT_TAB_BUTTON_CONTROLS is 142");
		check_eq(80, c.TextX[0], "the label is printed at x=80");
		check_eq(0, c.TextY[0], "the label is printed at y=0");
		check_eq(134, c.TextForeColor[0], "MetalScheme.Color is 128+6");
		check_eq(0, c.TextBack[0], "TBLACK is 0");
		check_eq(0x4108, c.TextFlag[0],
			"TPF_METAL12|TPF_CENTER|TPF_USE_GRAD_PAL is 0x4108");
		check_eq(128, (long)MetalScheme.Color, "the restore write is 128");
		check_eq((long)MetalScheme.Color, (long)cnc_tab_metal_scheme_color(),
			"MetalScheme.Color agrees");
		check_same(c, *cnc_tab_draw_record());
	}

	std::printf("==> Hilite_Tab(1) moves the shape and keeps the controls label\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		TabClass::Hilite_Tab(1);
		cnc_tab_hilite_tab(1);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.ShapeCalls, "one shape is drawn");
		check_eq(1, c.ShapeNum[0], "the highlighted shape is still number 1");
		check_eq(480, c.ShapeX[0], "selected is drawn at (320-80)*2");
		check_eq(1, c.TextCalls, "one label is printed");
		check_eq(142, c.TextNum[0],
			"the WIN32 branch always prints TXT_TAB_BUTTON_CONTROLS");
		check_eq(80, c.TextX[0], "the label is printed at (80/2)*2");
		check_eq(134, c.TextForeColor[0], "MetalScheme.Color is 128+6");
		check_eq(0x4108, c.TextFlag[0], "the shipped print flags");
		check_eq(128, (long)MetalScheme.Color, "the restore write is 128");
		check_same(c, *cnc_tab_draw_record());
	}

	// --- AI ---------------------------------------------------------------
	std::printf("==> AI's hit test, tab region and key rewrite\n");
	{
		struct AiCase {
			int width;
			uint32_t input;
			int x;
			int y;
			int money_flash;
		};
		const AiCase cases[] = {
			{640, 0x1001, 10, 4, 0},	// left tab
			{640, 0x1001, 500, 4, 0},	// right tab is #ifndef WIN32
			{640, 0x1001, 300, 4, 0},	// between the tabs
			{640, 0x1001, 10, 0, 0},	// top row, no modification
			{640, 0x1001, 10, 16, 0},	// y == TAB_HEIGHT * RESFACTOR
			{640, 0x1001, 639, 4, 0},	// x == width - 1
			{640, 0x1001, 0, 4, 0},		// x == 0
			{640, 0x1001, 638, 4, 0},	// x == width - 2 passes the gate
			{640, 0x1001, 10, 15, 0},	// the last live row
			{640, 0x1026, 10, 4, 0},	// a non-mouse key
			{640, 0x1001, 500, 4, 1},	// the money flash branch
			{320, 0x1001, 100, 8, 0},	// narrow, left tab
			{320, 0x1001, 100, 15, 0},	// narrow, last live row
			{320, 0x1001, 100, 16, 0},	// narrow, y == 16
			{320, 0x1001, 500, 4, 0},	// narrow, right side
		};
		const int count = (int)(sizeof(cases) / sizeof(cases[0]));
		for (int i = 0; i < count; i++) {
			case_index++;
			const AiCase &c = cases[i];
			reset_case(c.width, 0, 0, 0, 2, 0, 0);
			Pair p;
			p.cpp.MoneyFlashTimer = (unsigned long)c.money_flash;
			cnc_tab_set_money_flash_timer(p.rust, (uint64_t)c.money_flash);
			clear_records(c.width, 0, 0);

			KeyNumType cpp_key = (KeyNumType)c.input;
			p.cpp.AI(cpp_key, c.x, c.y);
			uint32_t rust_key = cnc_tab_ai(p.rust, c.input, c.x, c.y);

			check_eq((long)cpp_key, (long)rust_key, "the rewritten key agrees");
			compare_state(p.cpp, p.rust);
			check_same(*CNC_Tab_Record_Get(), *cnc_tab_draw_record());
		}
	}

	std::printf("==> AI's outer gate keeps Credits.AI and the base AI alive\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		Pair p;
		clear_records(640, 0, 0);
		KeyNumType cpp_key = (KeyNumType)0x1026;
		p.cpp.AI(cpp_key, 700, 4);	// fails x < width - 1
		uint32_t rust_key = cnc_tab_ai(p.rust, 0x1026, 700, 4);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(0, c.MouseShapeCalls, "the dead gate overrides nothing");
		check_eq(1, c.CreditsAICalls, "Credits.AI always runs");
		check_eq(1, c.BaseAICalls, "the base AI always runs");
		check_eq((long)cpp_key, (long)rust_key, "the key is untouched");
		check_same(c, *cnc_tab_draw_record());
	}

	// --- Set_Active --------------------------------------------------------
	std::printf("==> Set_Active queues options or activates the sidebar\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		Pair p;
		clear_records(640, 0, 0);
		p.cpp.Set_Active(0);
		cnc_tab_set_active(p.rust, 0);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.QueueOptionsCalls, "Set_Active(0) queues the options dialog");
		check_eq(0, c.ActivateCalls, "Set_Active(0) does not activate the sidebar");
		check_same(c, *cnc_tab_draw_record());

		clear_records(640, 0, 0);
		p.cpp.Set_Active(1);
		cnc_tab_set_active(p.rust, 1);
		const CNC_Tab_Record &c2 = *CNC_Tab_Record_Get();
		check_eq(1, c2.ActivateCalls, "Set_Active(1) activates the base");
		check_eq(-1, c2.ActivateControl[0], "the base gets Activate(-1)");
		check_eq(0, c2.QueueOptionsCalls, "Set_Active(1) queues nothing");
		check_same(c2, *cnc_tab_draw_record());

		clear_records(640, 0, 0);
		p.cpp.Set_Active(2);
		cnc_tab_set_active(p.rust, 2);
		const CNC_Tab_Record &c3 = *CNC_Tab_Record_Get();
		check_eq(0, c3.ActivateCalls, "the default arm does nothing");
		check_eq(0, c3.QueueOptionsCalls, "the default arm queues nothing");
		check_same(c3, *cnc_tab_draw_record());
	}

	// --- Flash_Money -------------------------------------------------------
	std::printf("==> Flash_Money flags the redraw and starts seven ticks\n");
	{
		case_index++;
		reset_case(640, 0, 0, 0, 2, 0, 0);
		Pair p;
		clear_records(640, 0, 0);
		p.cpp.Flash_Money();
		cnc_tab_flash_money(p.rust);
		check_eq(7, (long)p.cpp.MoneyFlashTimer, "the countdown starts at 7");
		check_eq(1, p.cpp.IsToRedraw ? 1 : 0, "the redraw flag is set");
		compare_state(p.cpp, p.rust);
		const CNC_Tab_Record &c = *CNC_Tab_Record_Get();
		check_eq(1, c.FlagToRedrawCalls, "Flag_To_Redraw runs once");
		check_eq(0, c.FlagToRedrawComplete[0], "the flag request is not complete");
		check_same(c, *cnc_tab_draw_record());
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
