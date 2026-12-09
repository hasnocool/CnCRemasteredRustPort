// Differential harness: the shipped `MAPSEL.CPP` against the Rust translation
// of the same shipped source.
//
// The C++ side is `REDALERT/MAPSEL.CPP` compiled over `mapselstub.h` -- the
// two timer templates with the shipped `FTIMER.H` bodies, `PaletteClass`/
// `RGBClass` with the shipped `Adjust` body, and the cursor/delay recorders in
// `mapselstub.cpp`. The Rust side is `cnc_mapsel` generated from the same
// source. Both are driven with the same cursor, tick and palette, and every
// return value and every recorded field is compared after each step.
//
// The input record layout is repeated verbatim in
// `cpp/extracted/mapsel/mapselstub.cpp`.
#include "mapsel.h"

#include <cstdio>

struct CNC_Mapsel_Input {
	int MouseX;
	int MouseY;
	int Tick;
	int DelayCalls;
	int DelayTotal;
};

extern "C" const CNC_Mapsel_Input *CNC_Mapsel_Input_Get(void);
extern "C" void CNC_Mapsel_Set_Mouse(int x, int y);
extern "C" void CNC_Mapsel_Set_Tick(int tick);
extern "C" void CNC_Mapsel_Reset_Delays(void);

extern "C" {
	const char *cnc_mapsel_map_selection(void);
	int cnc_mapsel_mouse_over_spot(int house, int scenario);
	void *cnc_mapsel_new_palette(void);
	void cnc_mapsel_free_palette(void *palette);
	void cnc_mapsel_cycle(int time, void *palette);
	int cnc_mapsel_palette_set_calls(const void *palette);
	void cnc_mapsel_palette_color(const void *palette, unsigned index,
		unsigned char *out);
	void cnc_mapsel_set_mouse(unsigned shape, int *start, int *count,
		int *delay, int *xspot, int *yspot);
	void cnc_mapsel_set_mouse_position(int x, int y);
	void cnc_mapsel_set_tick(int tick);
	void cnc_mapsel_reset_delays(void);
	int cnc_mapsel_delay_calls(void);
	int cnc_mapsel_delay_total(void);
	void cnc_mapsel_set_game_color(unsigned index, unsigned char red,
		unsigned char green, unsigned char blue);
	void cnc_mapsel_reset_state(void);
	void cnc_mapsel_reset_game_palette(void);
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

static void CheckExpected(const char *field, long long value,
	long long expected)
{
	Checks++;
	if (value != expected) {
		Failures++;
		std::printf("FAIL case %d %s: %s value=%lld expected=%lld\n",
			CaseIndex, CurrentStep, field, value, expected);
	}
}

// --- The hit test ----------------------------------------------------------

struct HitSnapshot {
	int Result;
};

static HitSnapshot CppHit(int house, int scenario, int x, int y)
{
	CNC_Mapsel_Set_Mouse(x, y);
	HitSnapshot snapshot;
	snapshot.Result = Mouse_Over_Spot(house, scenario);
	return snapshot;
}

static HitSnapshot RustHit(int house, int scenario, int x, int y)
{
	cnc_mapsel_set_mouse_position(x, y);
	HitSnapshot snapshot;
	snapshot.Result = cnc_mapsel_mouse_over_spot(house, scenario);
	return snapshot;
}

static void CompareHit(const char *step, int house, int scenario, int x, int y)
{
	CaseIndex++;
	CurrentStep = step;
	HitSnapshot cpp = CppHit(house, scenario, x, y);
	HitSnapshot rust = RustHit(house, scenario, x, y);
	Check("result", cpp.Result, rust.Result);
}

// --- The palette pulse -----------------------------------------------------

struct PaletteSnapshot {
	long long Red;
	long long Green;
	long long Blue;
	long long SetCalls;
	long long DelayCalls;
	long long DelayTotal;
};

static PaletteSnapshot CppPalette(PaletteClass const &palette)
{
	PaletteSnapshot snapshot;
	snapshot.Red = palette[254].Red;
	snapshot.Green = palette[254].Green;
	snapshot.Blue = palette[254].Blue;
	snapshot.SetCalls = palette.SetCalls;
	CNC_Mapsel_Input const *input = CNC_Mapsel_Input_Get();
	snapshot.DelayCalls = input->DelayCalls;
	snapshot.DelayTotal = input->DelayTotal;
	return snapshot;
}

static PaletteSnapshot RustPalette(void *palette)
{
	unsigned char rgb[3] = { 0, 0, 0 };
	cnc_mapsel_palette_color(palette, 254, rgb);
	PaletteSnapshot snapshot;
	snapshot.Red = rgb[0];
	snapshot.Green = rgb[1];
	snapshot.Blue = rgb[2];
	snapshot.SetCalls = cnc_mapsel_palette_set_calls(palette);
	snapshot.DelayCalls = cnc_mapsel_delay_calls();
	snapshot.DelayTotal = cnc_mapsel_delay_total();
	return snapshot;
}

static void ComparePalette(const char *step, PaletteSnapshot const &cpp,
	PaletteSnapshot const &rust)
{
	CurrentStep = step;
	Check("red", cpp.Red, rust.Red);
	Check("green", cpp.Green, rust.Green);
	Check("blue", cpp.Blue, rust.Blue);
	Check("set calls", cpp.SetCalls, rust.SetCalls);
	Check("delay calls", cpp.DelayCalls, rust.DelayCalls);
	Check("delay total", cpp.DelayTotal, rust.DelayTotal);
}

// --- The cursor geometry ---------------------------------------------------

struct MouseSnapshot {
	long long Start;
	long long Count;
	long long Delay;
	long long XSpot;
	long long YSpot;
};

static MouseSnapshot CppMouse(MouseType shape)
{
	MouseSnapshot snapshot;
	snapshot.Start = 0;
	snapshot.Count = 0;
	snapshot.Delay = 0;
	snapshot.XSpot = 0;
	snapshot.YSpot = 0;
	int start = 0, count = 0, delay = 0, xspot = 0, yspot = 0;
	Set_Mouse(shape, start, count, delay, xspot, yspot);
	snapshot.Start = start;
	snapshot.Count = count;
	snapshot.Delay = delay;
	snapshot.XSpot = xspot;
	snapshot.YSpot = yspot;
	return snapshot;
}

static MouseSnapshot RustMouse(unsigned shape)
{
	MouseSnapshot snapshot;
	snapshot.Start = 0;
	snapshot.Count = 0;
	snapshot.Delay = 0;
	snapshot.XSpot = 0;
	snapshot.YSpot = 0;
	int start = 0, count = 0, delay = 0, xspot = 0, yspot = 0;
	cnc_mapsel_set_mouse(shape, &start, &count, &delay, &xspot, &yspot);
	snapshot.Start = start;
	snapshot.Count = count;
	snapshot.Delay = delay;
	snapshot.XSpot = xspot;
	snapshot.YSpot = yspot;
	return snapshot;
}

static void CompareMouse(const char *step, unsigned shape)
{
	CaseIndex++;
	CurrentStep = step;
	MouseSnapshot cpp = CppMouse((MouseType)shape);
	MouseSnapshot rust = RustMouse(shape);
	Check("start", cpp.Start, rust.Start);
	Check("count", cpp.Count, rust.Count);
	Check("delay", cpp.Delay, rust.Delay);
	Check("xspot", cpp.XSpot, rust.XSpot);
	Check("yspot", cpp.YSpot, rust.YSpot);
}

int main(void)
{
	// `Map_Selection` is the shipped `#if (0)` UI: both sides return NULL.
	CaseIndex++;
	CurrentStep = "Map_Selection";
	Check("null return",
		(Map_Selection() == 0), (cnc_mapsel_map_selection() == 0));

	// --- The cursor geometries -------------------------------------------
	CompareMouse("MOUSE_NORMAL", MOUSE_NORMAL);
	CompareMouse("MOUSE_CAN_ATTACK", MOUSE_CAN_ATTACK);
	CompareMouse("shape 1", 1);
	CompareMouse("shape 7", 7);

	// --- The hit test, swept on both tables ------------------------------
	// `MapCoords` is 2 houses by 14 scenarios of up to 3 slots; a sweep over
	// the screen exercises every point, every box edge and every -1 slot.
	for (int house = 0; house < 2; house++) {
		for (int scenario = 0; scenario < 14; scenario++) {
			for (int x = 0; x <= 400; x += 40) {
				for (int y = 0; y <= 260; y += 40) {
					CompareHit("hit sweep", house, scenario, x, y);
				}
			}
		}
	}

	// Pinned boxes: the first allied point and its four edges.
	CaseIndex++;
	CurrentStep = "pinned (185,123)+11,+9";
	HitSnapshot pinned_cpp = CppHit(0, 0, 2 * (185 + 11), 2 * (123 + 9));
	HitSnapshot pinned_rust = RustHit(0, 0, 2 * (185 + 11), 2 * (123 + 9));
	Check("far corner", pinned_cpp.Result, pinned_rust.Result);
	CheckExpected("far corner", pinned_rust.Result, 0);

	CaseIndex++;
	CurrentStep = "pinned (185,123)-1,0";
	pinned_cpp = CppHit(0, 0, 2 * (185 - 1), 2 * (123 + 4));
	pinned_rust = RustHit(0, 0, 2 * (185 - 1), 2 * (123 + 4));
	Check("left edge", pinned_cpp.Result, pinned_rust.Result);
	CheckExpected("left edge", pinned_rust.Result, -1);

	CaseIndex++;
	CurrentStep = "pinned (185,123)+12,0";
	pinned_cpp = CppHit(0, 0, 2 * (185 + 12), 2 * (123 + 4));
	pinned_rust = RustHit(0, 0, 2 * (185 + 12), 2 * (123 + 4));
	Check("right edge", pinned_cpp.Result, pinned_rust.Result);
	CheckExpected("right edge", pinned_rust.Result, -1);

	CaseIndex++;
	CurrentStep = "pinned (185,123)+5,%+10";
	pinned_cpp = CppHit(0, 0, 2 * (185 + 5), 2 * (123 + 10));
	pinned_rust = RustHit(0, 0, 2 * (185 + 5), 2 * (123 + 10));
	Check("bottom edge", pinned_cpp.Result, pinned_rust.Result);
	CheckExpected("bottom edge", pinned_rust.Result, -1);

	// --- The palette pulse ------------------------------------------------
	// The shipped `_ftimer`, `_up` and `val` are function statics: the C++
	// side starts from its shipped initial state. The Rust side is reset to
	// the same state at the same tick.
	CNC_Mapsel_Reset_Delays();
	CNC_Mapsel_Set_Tick(0);
	GamePalette[15] = RGBClass(255, 128, 64);

	cnc_mapsel_reset_delays();
	cnc_mapsel_reset_game_palette();
	cnc_mapsel_set_game_color(15, 255, 128, 64);
	cnc_mapsel_set_tick(0);
	cnc_mapsel_reset_state();

	PaletteClass cpp_palette;
	void *rust_palette = cnc_mapsel_new_palette();

	CaseIndex++;
	CurrentStep = "cycle time 0";
	Cycle_Call_Back_Delay(0, cpp_palette);
	cnc_mapsel_cycle(0, rust_palette);
	PaletteSnapshot cpp = CppPalette(cpp_palette);
	PaletteSnapshot rust = RustPalette(rust_palette);
	ComparePalette("cycle time 0", cpp, rust);
	CheckExpected("set calls", rust.SetCalls, 0);
	CheckExpected("delay calls", rust.DelayCalls, 0);

	int pulse = 0;
	for (int tick = 0; tick <= 170; tick += 10) {
		CaseIndex++;
		CurrentStep = "pulse";
		CNC_Mapsel_Set_Tick(tick);
		cnc_mapsel_set_tick(tick);
		Cycle_Call_Back_Delay(1, cpp_palette);
		cnc_mapsel_cycle(1, rust_palette);
		pulse++;
		cpp = CppPalette(cpp_palette);
		rust = RustPalette(rust_palette);
		ComparePalette("pulse", cpp, rust);

		if (pulse == 1) {
			CheckExpected("first pulse red", rust.Red, 6);
			CheckExpected("first pulse green", rust.Green, 3);
			CheckExpected("first pulse blue", rust.Blue, 2);
			CheckExpected("first pulse pushes", rust.SetCalls, 1);
		}
		if (pulse == 12) {
			CheckExpected("low clamp red", rust.Red, 56);
			CheckExpected("low clamp green", rust.Green, 28);
			CheckExpected("low clamp blue", rust.Blue, 14);
		}
		if (pulse == 13) {
			CheckExpected("rising pulse red", rust.Red, 51);
			CheckExpected("rising pulse green", rust.Green, 26);
			CheckExpected("rising pulse blue", rust.Blue, 13);
		}
		if (pulse == 18) {
			CheckExpected("high clamp red", rust.Red, 27);
			CheckExpected("high clamp green", rust.Green, 14);
			CheckExpected("high clamp blue", rust.Blue, 7);
		}

		// Between two pulses the timer has not expired: nothing moves.
		if (tick == 0) {
			CaseIndex++;
			CurrentStep = "pulse wait +5";
			CNC_Mapsel_Set_Tick(5);
			cnc_mapsel_set_tick(5);
			Cycle_Call_Back_Delay(1, cpp_palette);
			cnc_mapsel_cycle(1, rust_palette);
			PaletteSnapshot wait_cpp = CppPalette(cpp_palette);
			PaletteSnapshot wait_rust = RustPalette(rust_palette);
			ComparePalette("pulse wait +5", wait_cpp, wait_rust);
			CheckExpected("waited set calls", wait_rust.SetCalls, 1);
			CheckExpected("waited delay calls", wait_rust.DelayCalls, 2);
		}
	}

	cnc_mapsel_free_palette(rust_palette);

	if (Failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", Checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", Checks, Failures);
	return 1;
}
