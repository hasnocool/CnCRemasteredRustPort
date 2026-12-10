// Differential harness: the shipped `TIBERIANDAWN/MAPSEL.CPP` against the
// Rust translation of the same shipped source.
//
// The C++ side is `MAPSEL.CPP` compiled over `mapsel_tdstub.h` -- real
// pixel buffers, the animation/mix/sample/palette recorders, and the
// scripted keyboard/mouse/timer/RNG devices in `mapsel_tdstub.cpp`. The
// Rust side is `cnc_mapsel_td` generated from the same source over the
// translated stub. Both are driven with the same setup and every
// recorded event, counter and output pixel is compared.
//
//   `LowMedHiStr` thresholds at 30/70 (`MAPSEL.CPP:1166`);
//   `Cycle_Call_Back_Delay` rotates palette 249..254 every fourth tick
//   (`:1137`);
//   `Bit_It_In_Scale` shuffle-copies the source block, dagger included
//   (`:1205`);
//   `Print_Statistics` lays out the GDI/Nod cards (`:817`);
//   `Map_Selection` runs the full sequence and leaves the shipped
//   `ScenVar`/`ScenDir` for the clicked country (`:210`).
#include "mapsel_td.h"

#include <cstdio>
#include <cstring>

extern "C" {
const CNC_MapselTD_Record *CNC_MapselTD_Record_Get(void);
void CNC_MapselTD_Record_Reset(void);
void CNC_MapselTD_Set_House(int house);
void CNC_MapselTD_Set_Scenario(int scenario);
void CNC_MapselTD_Set_Scen_Dir(int dir);
void CNC_MapselTD_Set_Mouse(int x, int y);
void CNC_MapselTD_Set_Mouse_State(int state);
void CNC_MapselTD_Arm_Click_After_Clears(int clears, int key);
void CNC_MapselTD_Set_Control_Q(int value);
void CNC_MapselTD_Set_Countdown(int value);
void CNC_MapselTD_Reset_Rng(unsigned seed);
void CNC_MapselTD_Set_Click_Pixel(int x, int y, int color);
int CNC_MapselTD_Scen_Dir(void);
int CNC_MapselTD_Scen_Var(void);
}

extern "C" {
void cnc_mapsel_td_map_selection(void);
void cnc_mapsel_td_print_statistics(int country, int xpos, int ypos);
void cnc_mapsel_td_cycle(int time, unsigned char *pal);
int cnc_mapsel_td_low_med_hi(int percentage);
void cnc_mapsel_td_bit_it_in_scale(int x, int y, int w, int h, void *src,
	void *dest, int delay, int dagger);
void *cnc_mapsel_td_new_buffer(int w, int h);
void cnc_mapsel_td_free_buffer(void *buffer);
void cnc_mapsel_td_buffer_set_pixel(void *buffer, int x, int y, int color);
int cnc_mapsel_td_buffer_get_pixel(void *buffer, int x, int y);
const CNC_MapselTD_Record *cnc_mapsel_td_record(void);
void cnc_mapsel_td_record_reset(void);
void cnc_mapsel_td_set_house(int house);
void cnc_mapsel_td_set_scenario(int scenario);
void cnc_mapsel_td_set_scen_dir(int dir);
void cnc_mapsel_td_set_mouse(int x, int y);
void cnc_mapsel_td_set_mouse_state(int state);
void cnc_mapsel_td_arm_click_after_clears(int clears, int key);
void cnc_mapsel_td_set_control_q(int value);
void cnc_mapsel_td_set_countdown(int value);
void cnc_mapsel_td_reset_rng(unsigned seed);
void cnc_mapsel_td_set_click_pixel(int x, int y, int color);
int cnc_mapsel_td_scen_dir(void);
int cnc_mapsel_td_scen_var(void);
}

static int Checks = 0;
static int Failures = 0;
static int CaseIndex = 0;
static const char *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		std::printf("FAIL case %d %s: %s C++=%lld Rust=%lld\n",
			CaseIndex, CurrentStep, field, cpp_value, rust_value);
	}
}

static void CheckExpected(const char *field, long long value, long long expected)
{
	Checks++;
	if (value != expected) {
		Failures++;
		std::printf("FAIL case %d %s: %s value=%lld expected=%lld\n",
			CaseIndex, CurrentStep, field, value, expected);
	}
}

static CNC_MapselTD_Record CppRecord(void)
{
	CNC_MapselTD_Record copy;
	std::memcpy(&copy, CNC_MapselTD_Record_Get(), sizeof(copy));
	return copy;
}

static CNC_MapselTD_Record RustRecord(void)
{
	CNC_MapselTD_Record copy;
	std::memcpy(&copy, cnc_mapsel_td_record(), sizeof(copy));
	return copy;
}

static void CompareRecords(const CNC_MapselTD_Record &cpp,
	const CNC_MapselTD_Record &rust)
{
	Check("mouse_state_calls", cpp.MouseStateCalls, rust.MouseStateCalls);
	Check("overflow", cpp.Overflow, rust.Overflow);
	Check("delay_calls", cpp.DelayCalls, rust.DelayCalls);
	Check("delay_total", cpp.DelayTotal, rust.DelayTotal);
	Check("callback_calls", cpp.CallbackCalls, rust.CallbackCalls);
	Check("keyboard_clears", cpp.KeyboardClears, rust.KeyboardClears);
	Check("keyboard_checks", cpp.KeyboardChecks, rust.KeyboardChecks);
	Check("keyboard_gets", cpp.KeyboardGets, rust.KeyboardGets);
	Check("events_count", cpp.EventsCount, rust.EventsCount);
	int common = cpp.EventsCount < rust.EventsCount
		? cpp.EventsCount : rust.EventsCount;
	if (common > 8192) common = 8192;
	for (int i = 0; i < common; i++) {
		const CNC_MapselTD_Event &a = cpp.Events[i];
		const CNC_MapselTD_Event &b = rust.Events[i];
		if (a.Code != b.Code || a.A != b.A || a.B != b.B || a.C != b.C ||
			a.D != b.D || a.E != b.E) {
			Checks++;
			Failures++;
			std::printf(
				"FAIL case %d %s: event %d C++={%d,%d,%d,%d,%d,%d} "
				"Rust={%d,%d,%d,%d,%d,%d}\n",
				CaseIndex, CurrentStep, i, a.Code, a.A, a.B, a.C, a.D,
				a.E, b.Code, b.A, b.B, b.C, b.D, b.E);
			return;
		}
	}
	Checks++;
}

static void BeginCase(const char *step)
{
	CaseIndex++;
	CurrentStep = step;
	CNC_MapselTD_Record_Reset();
	cnc_mapsel_td_record_reset();
}

// --- LowMedHiStr -----------------------------------------------------------

static void RunLowMedHi(void)
{
	static const int kValues[] = {-5, 0, 29, 30, 69, 70, 100};
	static const int kExpected[] = {TXT_MAP_LMH0, TXT_MAP_LMH0,
		TXT_MAP_LMH0, TXT_MAP_LMH1, TXT_MAP_LMH1, TXT_MAP_LMH2,
		TXT_MAP_LMH2};
	for (unsigned i = 0; i < sizeof(kValues) / sizeof(kValues[0]); i++) {
		BeginCase("low_med_hi");
		int cpp = LowMedHiStr(kValues[i]);
		int rust = cnc_mapsel_td_low_med_hi(kValues[i]);
		Check("result", cpp, rust);
		CheckExpected("result", cpp, kExpected[i]);
	}
}

// --- Cycle_Call_Back_Delay -------------------------------------------------

static void FillPalette(unsigned char *pal)
{
	for (int i = 0; i < 768; i++) pal[i] = (unsigned char)(i * 7 + 3);
}

static void RunCycle(void)
{
	unsigned char cpp_pal[768];
	unsigned char rust_pal[768];
	FillPalette(cpp_pal);
	std::memcpy(rust_pal, cpp_pal, sizeof(cpp_pal));
	unsigned char orig[768];
	std::memcpy(orig, cpp_pal, sizeof(orig));

	// The function static counter persists across calls on both sides,
	// so run the same tick sequence in the same order.
	static const int kTimes[] = {9, 1, 3, 4};
	for (unsigned t = 0; t < sizeof(kTimes) / sizeof(kTimes[0]); t++) {
		BeginCase("cycle");
		Cycle_Call_Back_Delay(kTimes[t], cpp_pal);
		cnc_mapsel_td_cycle(kTimes[t], rust_pal);
		for (int i = 0; i < 768; i++) {
			Check("pal", cpp_pal[i], rust_pal[i]);
		}
		CompareRecords(CppRecord(), RustRecord());
	}
	// Seventeen ticks rotate at ticks 4, 8, 12 and 16: four left
	// rotations of entries 249..254.
	CheckExpected("pal249", cpp_pal[249 * 3], orig[253 * 3]);
	CheckExpected("pal254", cpp_pal[254 * 3], orig[252 * 3]);
	CheckExpected("pal248", cpp_pal[248 * 3], orig[248 * 3]);
}

// --- Bit_It_In_Scale -------------------------------------------------------

static void RunBitItIn(int w, int h, int delay, int dagger, const char *step)
{
	BeginCase(step);
	CNC_MapselTD_Reset_Rng(42);
	cnc_mapsel_td_reset_rng(42);
	GraphicBufferClass cpp_src(w, h);
	GraphicBufferClass cpp_dest(w, h);
	for (int y = 0; y < h; y++) {
		for (int x = 0; x < w; x++) {
			cpp_src.Put_Pixel(x, y, (x * 3 + y * 5) & 0xFF);
		}
	}
	void *rust_src = cnc_mapsel_td_new_buffer(w, h);
	void *rust_dest = cnc_mapsel_td_new_buffer(w, h);
	for (int y = 0; y < h; y++) {
		for (int x = 0; x < w; x++) {
			cnc_mapsel_td_buffer_set_pixel(rust_src, x, y,
				(x * 3 + y * 5) & 0xFF);
		}
	}
	CNC_MapselTD_Record_Reset();
	cnc_mapsel_td_record_reset();
	CNC_MapselTD_Reset_Rng(42);
	cnc_mapsel_td_reset_rng(42);
	Bit_It_In_Scale(0, 0, w, h, &cpp_src, &cpp_dest, NULL, delay, dagger);
	cnc_mapsel_td_bit_it_in_scale(0, 0, w, h, rust_src, rust_dest, delay,
		dagger);
	for (int y = 0; y < h; y++) {
		for (int x = 0; x < w; x++) {
			Check("dest_pixel", cpp_dest.Get_Pixel(x, y),
				cnc_mapsel_td_buffer_get_pixel(rust_dest, x, y));
		}
	}
	CompareRecords(CppRecord(), RustRecord());
	cnc_mapsel_td_free_buffer(rust_src);
	cnc_mapsel_td_free_buffer(rust_dest);
}

// --- Print_Statistics ------------------------------------------------------

static void RunPrintStatistics(int house, int country, int xpos, int ypos,
	const char *step)
{
	BeginCase(step);
	CNC_MapselTD_Set_House(house);
	cnc_mapsel_td_set_house(house);
	CNC_MapselTD_Set_Control_Q(1);
	cnc_mapsel_td_set_control_q(1);
	Print_Statistics(country, xpos, ypos);
	cnc_mapsel_td_print_statistics(country, xpos, ypos);
	CompareRecords(CppRecord(), RustRecord());
}

// --- Map_Selection ---------------------------------------------------------

static void RunMapSelection(int house, int scenario, int scen_dir,
	int click_color, int expected_var, int expected_dir, const char *step)
{
	BeginCase(step);
	CNC_MapselTD_Set_House(house);
	cnc_mapsel_td_set_house(house);
	CNC_MapselTD_Set_Scenario(scenario);
	cnc_mapsel_td_set_scenario(scenario);
	CNC_MapselTD_Set_Scen_Dir(scen_dir);
	cnc_mapsel_td_set_scen_dir(scen_dir);
	CNC_MapselTD_Set_Mouse(20, 20);
	cnc_mapsel_td_set_mouse(20, 20);
	CNC_MapselTD_Set_Click_Pixel(10, 10, click_color);
	cnc_mapsel_td_set_click_pixel(10, 10, click_color);
	CNC_MapselTD_Arm_Click_After_Clears(3, KN_LMOUSE);
	cnc_mapsel_td_arm_click_after_clears(3, KN_LMOUSE);
	CNC_MapselTD_Set_Control_Q(1);
	cnc_mapsel_td_set_control_q(1);
	CNC_MapselTD_Set_Countdown(2);
	cnc_mapsel_td_set_countdown(2);
	CNC_MapselTD_Set_Mouse_State(0);
	cnc_mapsel_td_set_mouse_state(0);
	Map_Selection();
	CNC_MapselTD_Record cpp = CppRecord();
	int cpp_dir = CNC_MapselTD_Scen_Dir();
	int cpp_var = CNC_MapselTD_Scen_Var();
	// The Rust record was reset by BeginCase and shared the setup; the
	// C++ run does not touch it. Run Rust with a fresh identical setup.
	CNC_MapselTD_Record_Reset();
	cnc_mapsel_td_record_reset();
	cnc_mapsel_td_set_house(house);
	cnc_mapsel_td_set_scenario(scenario);
	cnc_mapsel_td_set_scen_dir(scen_dir);
	cnc_mapsel_td_set_mouse(20, 20);
	cnc_mapsel_td_set_click_pixel(10, 10, click_color);
	cnc_mapsel_td_arm_click_after_clears(3, KN_LMOUSE);
	cnc_mapsel_td_set_control_q(1);
	cnc_mapsel_td_set_countdown(2);
	cnc_mapsel_td_set_mouse_state(0);
	cnc_mapsel_td_map_selection();
	CompareRecords(cpp, RustRecord());
	Check("scen_dir", cpp_dir, cnc_mapsel_td_scen_dir());
	Check("scen_var", cpp_var, cnc_mapsel_td_scen_var());
	CheckExpected("scen_dir", cpp_dir, expected_dir);
	CheckExpected("scen_var", cpp_var, expected_var);
}

int main(void)
{
	RunLowMedHi();
	RunCycle();
	RunBitItIn(16, 8, 1, 0, "bit_it_in_scale_small");
	RunBitItIn(320, 20, 0, 1, "bit_it_in_scale_dagger");
	RunPrintStatistics(HOUSE_GOOD, 1, 200, 50, "print_statistics_gdi");
	RunPrintStatistics(HOUSE_BAD, 5, 10, 150, "print_statistics_nod");
	RunPrintStatistics(HOUSE_BAD, 31, 10, 150, "print_statistics_nod_egypt");
	// GDI scenario 1 east: first choice color 0x95, variant A, dir east.
	RunMapSelection(HOUSE_GOOD, 1, SCEN_DIR_EAST, 0x95, SCEN_VAR_A,
		SCEN_DIR_EAST, "map_selection_gdi");
	// Nod scenario 1 east: second choice color 0x81, variant B, dir east.
	RunMapSelection(HOUSE_BAD, 1, SCEN_DIR_EAST, 0x81, SCEN_VAR_B,
		SCEN_DIR_EAST, "map_selection_nod");
	// GDI last scenario (14) east: second choice 0x82, variant B, dir east.
	RunMapSelection(HOUSE_GOOD, 14, SCEN_DIR_EAST, 0x82, SCEN_VAR_B,
		SCEN_DIR_EAST, "map_selection_gdi_last");
	std::printf("mapsel_td_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
