// Differential harness: the shipped `ToggleClass::Action` against the Rust
// translation of the same shipped source.
//
// Both sides start from the shipped constructor (`TOGGLE.CPP:62-68`) and are
// driven with the same flags and cursor. The C++ side is the shipped
// `REDALERT/TOGGLE.CPP` compiled over `togglestub.h`'s de-virtualised
// `ControlClass`; the Rust side is `cnc_toggle`. Every observable field, the
// return value, the written key and the static sticky pointer are compared
// after each step.
//
// The mouse record layout is repeated verbatim in
// `cpp/extracted/toggle/togglestub.cpp`.
#include "toggle.h"

#include <cstdio>

struct CNC_Toggle_Mouse {
	int X;
	int Y;
};

extern "C" const CNC_Toggle_Mouse *CNC_Toggle_Mouse_Get(void);
extern "C" void CNC_Toggle_Mouse_Set(int x, int y);

extern "C" {
	void *cnc_toggle_create(unsigned id, int x, int y, int w, int h);
	void cnc_toggle_destroy(void *toggle);
	int cnc_toggle_action(void *toggle, unsigned flags, unsigned *key);
	void cnc_toggle_turn_on(void *toggle);
	void cnc_toggle_turn_off(void *toggle);
	void cnc_toggle_set_toggle_type(void *toggle, int on);
	int cnc_toggle_get_pressed(void *toggle);
	int cnc_toggle_get_on(void *toggle);
	int cnc_toggle_get_toggle_type(void *toggle);
	int cnc_toggle_get_to_repaint(void *toggle);
	int cnc_toggle_get_sticky(void *toggle);
	int cnc_toggle_get_disabled(void *toggle);
	unsigned cnc_toggle_get_flags(void *toggle);
	unsigned cnc_toggle_get_id(void *toggle);
	int cnc_toggle_get_x(void *toggle);
	int cnc_toggle_get_y(void *toggle);
	int cnc_toggle_get_width(void *toggle);
	int cnc_toggle_get_height(void *toggle);
	void cnc_toggle_set_mouse(int x, int y);
	void cnc_toggle_reset_stuck_on(void);
	int cnc_toggle_stuck_on(void);
}

// `ToggleClass::Action` is protected in the shipped header; the harness is a
// derived class so it can call it exactly as the gadget list would.
struct TestToggle : ToggleClass {
	TestToggle(unsigned id, int x, int y, int w, int h)
		: ToggleClass(id, x, y, w, h) {}

	int Act(unsigned flags, KeyNumType &key) { return Action(flags, key); }
	unsigned FlagsValue(void) const { return Flags; }
	unsigned DisabledValue(void) const { return IsDisabled; }
};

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

struct State {
	long long Pressed;
	long long On;
	long long ToggleType;
	long long ToRepaint;
	long long Sticky;
	long long Disabled;
	long long Flags;
	long long ID;
	long long X;
	long long Y;
	long long Width;
	long long Height;
	long long StuckOn;
};

static State CppState(TestToggle const &toggle)
{
	State state;
	state.Pressed = toggle.IsPressed;
	state.On = toggle.IsOn;
	state.ToggleType = toggle.IsToggleType;
	state.ToRepaint = toggle.IsToRepaint;
	state.Sticky = toggle.IsSticky;
	state.Disabled = toggle.DisabledValue();
	state.Flags = toggle.FlagsValue();
	state.ID = toggle.ID;
	state.X = toggle.X;
	state.Y = toggle.Y;
	state.Width = toggle.Width;
	state.Height = toggle.Height;
	state.StuckOn = (ControlClass::StuckOn != 0);
	return state;
}

static State RustState(void *toggle)
{
	State state;
	state.Pressed = cnc_toggle_get_pressed(toggle);
	state.On = cnc_toggle_get_on(toggle);
	state.ToggleType = cnc_toggle_get_toggle_type(toggle);
	state.ToRepaint = cnc_toggle_get_to_repaint(toggle);
	state.Sticky = cnc_toggle_get_sticky(toggle);
	state.Disabled = cnc_toggle_get_disabled(toggle);
	state.Flags = cnc_toggle_get_flags(toggle);
	state.ID = cnc_toggle_get_id(toggle);
	state.X = cnc_toggle_get_x(toggle);
	state.Y = cnc_toggle_get_y(toggle);
	state.Width = cnc_toggle_get_width(toggle);
	state.Height = cnc_toggle_get_height(toggle);
	state.StuckOn = cnc_toggle_stuck_on();
	return state;
}

static void CompareState(const char *step, TestToggle const &cpp, void *rust)
{
	CurrentStep = step;
	State a = CppState(cpp);
	State b = RustState(rust);

	Check("IsPressed", a.Pressed, b.Pressed);
	Check("IsOn", a.On, b.On);
	Check("IsToggleType", a.ToggleType, b.ToggleType);
	Check("IsToRepaint", a.ToRepaint, b.ToRepaint);
	Check("IsSticky", a.Sticky, b.Sticky);
	Check("IsDisabled", a.Disabled, b.Disabled);
	Check("Flags", a.Flags, b.Flags);
	Check("ID", a.ID, b.ID);
	Check("X", a.X, b.X);
	Check("Y", a.Y, b.Y);
	Check("Width", a.Width, b.Width);
	Check("Height", a.Height, b.Height);
	Check("StuckOn", a.StuckOn, b.StuckOn);
}

static void Step(const char *label, TestToggle &cpp, void *rust,
		unsigned flags, int mouse_x, int mouse_y)
{
	CNC_Toggle_Mouse_Set(mouse_x, mouse_y);
	cnc_toggle_set_mouse(mouse_x, mouse_y);

	KeyNumType cpp_key = (KeyNumType)0x1234;
	unsigned rust_key = 0x1234;
	int cpp_result = cpp.Act(flags, cpp_key);
	int rust_result = cnc_toggle_action(rust, flags, &rust_key);

	CurrentStep = label;
	Check("Action return", cpp_result, rust_result);
	Check("key", (long long)cpp_key, (long long)rust_key);
	CompareState(label, cpp, rust);
}

static void TurnStep(const char *label, TestToggle &cpp, void *rust, bool on)
{
	if (on) {
		cpp.Turn_On();
		cnc_toggle_turn_on(rust);
	} else {
		cpp.Turn_Off();
		cnc_toggle_turn_off(rust);
	}
	CompareState(label, cpp, rust);
}

int main(void)
{
	TestToggle cpp(7, 10, 20, 30, 40);
	void *rust = cnc_toggle_create(7, 10, 20, 30, 40);

	ControlClass::StuckOn = 0;
	cnc_toggle_reset_stuck_on();
	CompareState("initial constructor", cpp, rust);

	Step("forced call over the button", cpp, rust, 0, 15, 25);
	Step("forced call outside, releases", cpp, rust, 0, 100, 100);
	Step("forced call outside while idle", cpp, rust, 0, 100, 100);
	Step("negative offset is over", cpp, rust, 0, 0, 0);
	Step("far edge is outside", cpp, rust, 0, 40, 20);
	Step("back over", cpp, rust, 0, 15, 25);

	cpp.IsToggleType = 1;
	cnc_toggle_set_toggle_type(rust, 1);
	CompareState("mark the toggle type", cpp, rust);

	Step("left press", cpp, rust, LEFTPRESS, 15, 25);
	Step("left release over", cpp, rust, LEFTRELEASE, 15, 25);
	Step("left press again", cpp, rust, LEFTPRESS, 15, 25);
	Step("left release over again", cpp, rust, LEFTRELEASE, 15, 25);
	Step("left release without a press", cpp, rust, LEFTRELEASE, 15, 25);
	Step("combined press and release", cpp, rust, LEFTPRESS | LEFTRELEASE, 15, 25);
	Step("release after combined", cpp, rust, LEFTRELEASE, 15, 25);
	Step("press outside", cpp, rust, LEFTPRESS, 100, 100);
	Step("release outside", cpp, rust, LEFTRELEASE, 100, 100);

	TurnStep("turn off", cpp, rust, false);
	TurnStep("turn on", cpp, rust, true);

	TestToggle cpp_zero(0, 5, 6, 7, 8);
	void *rust_zero = cnc_toggle_create(0, 5, 6, 7, 8);
	ControlClass::StuckOn = 0;
	cnc_toggle_reset_stuck_on();
	CompareState("zero-ID constructor", cpp_zero, rust_zero);
	Step("zero-ID press", cpp_zero, rust_zero, LEFTPRESS, 6, 7);
	Step("zero-ID release", cpp_zero, rust_zero, LEFTRELEASE, 6, 7);
	Step("zero-ID release without a press", cpp_zero, rust_zero, LEFTRELEASE, 6, 7);

	cnc_toggle_destroy(rust);
	cnc_toggle_destroy(rust_zero);

	std::printf("%s: %d checks, %d failures\n",
		Failures == 0 ? "all ok" : "FAILED", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
