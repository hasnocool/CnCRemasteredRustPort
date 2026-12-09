// Differential harness for the Tiberian Dawn `ToggleClass`.
//
// The C++ side is the shipped `ToggleClass` over the de-virtualised
// `ControlClass` closure (`togglestub.h`/`.cpp`); the Rust side is
// `rust/cnc_toggle_td`. Both are driven with the same ids, coordinates, flags,
// cursor positions and preloaded keys, and every observable -- the return
// value, the in/out pseudo-key, the gadget state and the sticky pointer -- is
// compared after each call and pinned against the shipped arithmetic.
//
// The shipped values being pinned: `LEFTPRESS` 1, `LEFTRELEASE` 4, `KN_NONE` 0,
// `KN_BUTTON` 0x8000, the constructor's sticky mask 1|4, the forced-call region
// test's unsigned offsets, the press path's key erasure, and the release path's
// `ID | KN_BUTTON` pseudo-key.

#include "toggle.h"

#include <cstdint>
#include <cstdio>

// The cursor state the stub TU owns (`WIN32LIB/MOUSE.H:114-117`).
extern int CNC_Toggle_MouseX;
extern int CNC_Toggle_MouseY;

// Expose the shipped protected members for a direct comparison. The subclass
// does not add state and does not change behaviour.
struct CppToggle : ToggleClass {
	using ToggleClass::ToggleClass;

	int do_action(unsigned flags, KeyNumType &key) { return Action(flags, key); }
	static ControlClass *&stuck() { return StuckOn; }
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_toggle_td_create(uint32_t id, int x, int y, int w, int h);
void cnc_toggle_td_destroy(void *toggle);
void cnc_toggle_td_set_mouse(int x, int y);
void cnc_toggle_td_reset_stuck(void);
int cnc_toggle_td_action(void *toggle, unsigned flags, int *key);
void cnc_toggle_td_turn_on(void *toggle);
void cnc_toggle_td_turn_off(void *toggle);
int cnc_toggle_td_get_pressed(void *toggle);
int cnc_toggle_td_get_on(void *toggle);
int cnc_toggle_td_get_toggle_type(void *toggle);
void cnc_toggle_td_set_toggle_type(void *toggle, int on);
void cnc_toggle_td_set_pressed(void *toggle, int on);
void cnc_toggle_td_set_on(void *toggle, int on);
void cnc_toggle_td_set_to_repaint(void *toggle, int on);
void cnc_toggle_td_set_sticky(void *toggle, int on);
int cnc_toggle_td_get_to_repaint(void *toggle);
int cnc_toggle_td_get_sticky(void *toggle);
int cnc_toggle_td_get_disabled(void *toggle);
unsigned cnc_toggle_td_get_flags(void *toggle);
unsigned cnc_toggle_td_get_id(void *toggle);
int cnc_toggle_td_get_x(void *toggle);
int cnc_toggle_td_get_y(void *toggle);
int cnc_toggle_td_get_width(void *toggle);
int cnc_toggle_td_get_height(void *toggle);
int cnc_toggle_td_stuck_state(void *toggle);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct Snapshot {
	int ret;
	int key;
	int id;
	int x, y, width, height;
	int flags;
	int pressed, on, toggle_type, to_repaint, sticky, disabled;
	int stuck; // 0 null, 1 this, 2 another
};

struct Pair {
	CppToggle cpp;
	void *rust;

	Pair(unsigned id, int x, int y, int w, int h)
		: cpp(id, x, y, w, h), rust(cnc_toggle_td_create(id, x, y, w, h))
	{
	}

	~Pair() { cnc_toggle_td_destroy(rust); }
};

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

int cpp_stuck(const Pair &p)
{
	ControlClass *s = CppToggle::stuck();
	if (s == 0) {
		return 0;
	}
	return s == &p.cpp ? 1 : 2;
}

Snapshot cpp_snapshot(const Pair &p)
{
	Snapshot s;
	s.ret = 0;
	s.key = 0;
	s.id = (int)p.cpp.ID;
	s.x = p.cpp.X;
	s.y = p.cpp.Y;
	s.width = p.cpp.Width;
	s.height = p.cpp.Height;
	s.flags = (int)p.cpp.Flags;
	s.pressed = p.cpp.IsPressed ? 1 : 0;
	s.on = p.cpp.IsOn ? 1 : 0;
	s.toggle_type = p.cpp.IsToggleType ? 1 : 0;
	s.to_repaint = p.cpp.IsToRepaint ? 1 : 0;
	s.sticky = p.cpp.IsSticky ? 1 : 0;
	s.disabled = p.cpp.IsDisabled ? 1 : 0;
	s.stuck = cpp_stuck(p);
	return s;
}

Snapshot rust_snapshot(const Pair &p)
{
	Snapshot s;
	s.ret = 0;
	s.key = 0;
	s.id = (int)cnc_toggle_td_get_id(p.rust);
	s.x = cnc_toggle_td_get_x(p.rust);
	s.y = cnc_toggle_td_get_y(p.rust);
	s.width = cnc_toggle_td_get_width(p.rust);
	s.height = cnc_toggle_td_get_height(p.rust);
	s.flags = (int)cnc_toggle_td_get_flags(p.rust);
	s.pressed = cnc_toggle_td_get_pressed(p.rust);
	s.on = cnc_toggle_td_get_on(p.rust);
	s.toggle_type = cnc_toggle_td_get_toggle_type(p.rust);
	s.to_repaint = cnc_toggle_td_get_to_repaint(p.rust);
	s.sticky = cnc_toggle_td_get_sticky(p.rust);
	s.disabled = cnc_toggle_td_get_disabled(p.rust);
	s.stuck = cnc_toggle_td_stuck_state(p.rust);
	return s;
}

void check_same(const Pair &p, const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.ret, rust.ret, "Action return value agrees");
	check_eq(cpp.key, rust.key, "the pseudo-key agrees");
	check_eq(cpp.id, rust.id, "ID agrees");
	check_eq(cpp.x, rust.x, "X agrees");
	check_eq(cpp.y, rust.y, "Y agrees");
	check_eq(cpp.width, rust.width, "Width agrees");
	check_eq(cpp.height, rust.height, "Height agrees");
	check_eq(cpp.flags, rust.flags, "Flags agree");
	check_eq(cpp.pressed, rust.pressed, "IsPressed agrees");
	check_eq(cpp.on, rust.on, "IsOn agrees");
	check_eq(cpp.toggle_type, rust.toggle_type, "IsToggleType agrees");
	check_eq(cpp.to_repaint, rust.to_repaint, "IsToRepaint agrees");
	check_eq(cpp.sticky, rust.sticky, "IsSticky agrees");
	check_eq(cpp.disabled, rust.disabled, "IsDisabled agrees");
	check_eq(cpp.stuck, rust.stuck, "the sticky pointer agrees");
	(void)p;
}

void set_mouse(int x, int y)
{
	CNC_Toggle_MouseX = x;
	CNC_Toggle_MouseY = y;
	cnc_toggle_td_set_mouse(x, y);
}

void set_pressed(Pair &p, bool on)
{
	p.cpp.IsPressed = on ? 1u : 0u;
	cnc_toggle_td_set_pressed(p.rust, on ? 1 : 0);
}

void set_on(Pair &p, bool on)
{
	p.cpp.IsOn = on ? 1u : 0u;
	cnc_toggle_td_set_on(p.rust, on ? 1 : 0);
}

void set_toggle_type(Pair &p, bool on)
{
	p.cpp.IsToggleType = on ? 1u : 0u;
	cnc_toggle_td_set_toggle_type(p.rust, on ? 1 : 0);
}

void set_to_repaint(Pair &p, bool on)
{
	p.cpp.IsToRepaint = on ? 1u : 0u;
	cnc_toggle_td_set_to_repaint(p.rust, on ? 1 : 0);
}

void set_sticky(Pair &p, bool on)
{
	p.cpp.IsSticky = on ? 1u : 0u;
	cnc_toggle_td_set_sticky(p.rust, on ? 1 : 0);
}

void reset_stuck()
{
	CppToggle::stuck() = 0;
	cnc_toggle_td_reset_stuck();
}

// Run one `Action` on both sides from the same preloaded key.
Snapshot action(Pair &p, unsigned flags, int initial_key)
{
	KeyNumType cpp_key = (KeyNumType)initial_key;
	int rust_key = initial_key;
	Snapshot cpp = cpp_snapshot(p);
	Snapshot rust = rust_snapshot(p);
	cpp.ret = p.cpp.do_action(flags, cpp_key);
	rust.ret = cnc_toggle_td_action(p.rust, flags, &rust_key);
	cpp.key = (int)cpp_key;
	rust.key = rust_key;
	Snapshot cpp_after = cpp_snapshot(p);
	Snapshot rust_after = rust_snapshot(p);
	cpp_after.ret = cpp.ret;
	cpp_after.key = cpp.key;
	rust_after.ret = rust.ret;
	rust_after.key = rust.key;
	check_same(p, cpp_after, rust_after);
	(void)cpp;
	(void)rust;
	return cpp_after;
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor\n");
	{
		case_index++;
		reset_stuck();
		Pair p(7, 30, 40, 9, 11);
		Snapshot cpp = cpp_snapshot(p);
		Snapshot rust = rust_snapshot(p);
		check_eq(7, cpp.id, "ID is the shipped id");
		check_eq(30, cpp.x, "X is the shipped x");
		check_eq(40, cpp.y, "Y is the shipped y");
		check_eq(9, cpp.width, "Width is the shipped width");
		check_eq(11, cpp.height, "Height is the shipped height");
		check_eq(5, cpp.flags, "the sticky mask is LEFTPRESS|LEFTRELEASE");
		check_eq(1, cpp.sticky, "the gadget is sticky");
		check_eq(0, cpp.disabled, "the gadget starts enabled");
		check_eq(0, cpp.pressed, "the gadget starts raised");
		check_eq(0, cpp.on, "the gadget starts off");
		check_eq(0, cpp.toggle_type, "the gadget starts non-toggling");
		check_eq(0, cpp.to_repaint, "the gadget starts unpainted");
		check_same(p, cpp, rust);
	}

	std::printf("==> Turn_On and Turn_Off\n");
	{
		case_index++;
		reset_stuck();
		Pair p(1, 0, 0, 7, 7);
		p.cpp.Turn_On();
		cnc_toggle_td_turn_on(p.rust);
		Snapshot cpp = cpp_snapshot(p);
		Snapshot rust = rust_snapshot(p);
		check_eq(1, cpp.on, "Turn_On sets the on state");
		check_eq(1, cpp.to_repaint, "Turn_On flags a repaint");
		check_same(p, cpp, rust);

		set_to_repaint(p, false);
		p.cpp.Turn_Off();
		cnc_toggle_td_turn_off(p.rust);
		cpp = cpp_snapshot(p);
		rust = rust_snapshot(p);
		check_eq(0, cpp.on, "Turn_Off clears the on state");
		check_eq(1, cpp.to_repaint, "Turn_Off flags a repaint");
		check_same(p, cpp, rust);
	}

	std::printf("==> forced call inside the region\n");
	{
		case_index++;
		reset_stuck();
		Pair p(1, 10, 20, 7, 7);
		set_mouse(10, 20);
		Snapshot s = action(p, 0, 1234);
		check_eq(0, s.ret, "the forced call reports false");
		check_eq(1, s.pressed, "the forced call presses the gadget");
		check_eq(1, s.to_repaint, "the press flags a repaint");
		check_eq(1234, s.key, "the forced call leaves the key alone");
	}

	std::printf("==> forced call outside the region\n");
	{
		case_index++;
		reset_stuck();
		Pair p(1, 10, 20, 7, 7);
		set_pressed(p, true);
		set_to_repaint(p, false);
		set_mouse(17, 20);
		Snapshot s = action(p, 0, 0);
		check_eq(0, s.ret, "the forced call reports false");
		check_eq(0, s.pressed, "the cursor past Width releases the press");
		check_eq(1, s.to_repaint, "the release flags a repaint");
	}

	std::printf("==> the forced-call region test is unsigned\n");
	{
		case_index++;
		reset_stuck();
		Pair p(1, 10, 20, 7, 7);

		set_mouse(16, 26);
		Snapshot s = action(p, 0, 0);
		check_eq(1, s.pressed, "X+Width-1 is inside");

		set_mouse(17, 26);
		s = action(p, 0, 0);
		check_eq(0, s.pressed, "X+Width is outside");

		set_pressed(p, true);
		set_mouse(9, 26);
		s = action(p, 0, 0);
		check_eq(0, s.pressed, "a cursor before X underflows to outside");

		set_pressed(p, true);
		set_mouse(10, 19);
		s = action(p, 0, 0);
		check_eq(0, s.pressed, "a cursor before Y underflows to outside");
	}

	std::printf("==> a forced call that changes nothing\n");
	{
		case_index++;
		reset_stuck();
		Pair p(1, 10, 20, 7, 7);
		set_pressed(p, true);
		set_to_repaint(p, false);
		set_mouse(11, 21);
		Snapshot s = action(p, 0, 0);
		check_eq(0, s.ret, "an unchanged forced call reports false");
		check_eq(1, s.pressed, "the press state is unchanged");
		check_eq(0, s.to_repaint, "the repaint flag is untouched");
	}

	std::printf("==> left press\n");
	{
		case_index++;
		reset_stuck();
		Pair p(7, 0, 0, 5, 5);
		Snapshot s = action(p, 1, 0x1234);
		check_eq(1, s.ret, "the press is a recognised action");
		check_eq(1, s.pressed, "the press raises IsPressed");
		check_eq(1, s.to_repaint, "the press flags a repaint");
		check_eq(0, s.key, "the press erases the key");
		check_eq(1, s.stuck, "the press sticks the gadget");
		check_eq(5, s.flags, "the gadget's own flags are untouched");
		check_eq(0, s.on, "the press does not toggle the on state");
	}

	std::printf("==> left release toggles a toggle type\n");
	{
		case_index++;
		reset_stuck();
		Pair p(9, 0, 0, 5, 5);
		set_toggle_type(p, true);
		set_pressed(p, true);
		Snapshot s = action(p, 4, 0x2222);
		check_eq(1, s.ret, "the release is a recognised action");
		check_eq(0, s.pressed, "the release raises IsPressed");
		check_eq(1, s.on, "a toggle type turns on");
		check_eq(9 | 0x8000, s.key, "the release reports ID | KN_BUTTON");
		check_eq(1, s.to_repaint, "the release flags a repaint");
		check_eq(0, s.stuck, "the release unsticks the gadget");

		s = action(p, 1, 0);
		check_eq(1, s.pressed, "the second press raises IsPressed");
		s = action(p, 4, 0);
		check_eq(0, s.on, "the second release turns the toggle off");
	}

	std::printf("==> left release leaves a plain button on state alone\n");
	{
		case_index++;
		reset_stuck();
		Pair p(3, 0, 0, 5, 5);
		set_on(p, true);
		set_pressed(p, true);
		Snapshot s = action(p, 4, 0x3333);
		check_eq(1, s.on, "a non-toggle button keeps its on state");
		check_eq(3 | 0x8000, s.key, "the release reports ID | KN_BUTTON");
	}

	std::printf("==> left release when not pressed\n");
	{
		case_index++;
		reset_stuck();
		Pair p(3, 0, 0, 5, 5);
		Snapshot s = action(p, 4, 0x4444);
		check_eq(0, s.ret, "an unpresssed release reports false");
		check_eq(0x4444, s.key, "the cleared release never reaches the base");
		check_eq(0, s.to_repaint, "the cleared release flags nothing");
	}

	std::printf("==> press and release in one call\n");
	{
		case_index++;
		reset_stuck();
		Pair p(7, 0, 0, 5, 5);
		Snapshot s = action(p, 5, 0x5555);
		check_eq(1, s.ret, "the press wins");
		check_eq(1, s.pressed, "the press state survives");
		check_eq(0, s.key, "the press path erases the key last");
		check_eq(0, s.stuck, "the same call's release unsticks the gadget");
	}

	std::printf("==> a zero ID reports KN_NONE\n");
	{
		case_index++;
		reset_stuck();
		Pair p(0, 0, 0, 5, 5);
		set_pressed(p, true);
		Snapshot s = action(p, 4, 0x6666);
		check_eq(0, s.key, "ID 0 means KN_NONE, not KN_BUTTON");
	}

	std::printf("==> a non-recognised flag still reports the pseudo-key\n");
	{
		case_index++;
		reset_stuck();
		Pair p(7, 0, 0, 5, 5);
		Snapshot s = action(p, 0x0010, 0);
		check_eq(1, s.ret, "RIGHTPRESS reaches the base action");
		check_eq(7 | 0x8000, s.key, "the base reports ID | KN_BUTTON");
		check_eq(1, s.to_repaint, "the base flags a repaint");
		check_eq(0, s.pressed, "the toggle does not raise IsPressed");
		check_eq(0, s.stuck, "no press bit means no sticking");
	}

	std::printf("==> a non-sticky gadget never sticks\n");
	{
		case_index++;
		reset_stuck();
		Pair p(7, 0, 0, 5, 5);
		set_sticky(p, false);
		Snapshot s = action(p, 1, 0);
		check_eq(0, s.key, "the press still erases the key");
		check_eq(0, s.stuck, "IsSticky false leaves StuckOn null");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
