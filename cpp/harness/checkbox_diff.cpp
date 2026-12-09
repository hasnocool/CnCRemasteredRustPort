// Differential harness for the Red Alert `CheckBoxClass`.
//
// The C++ side is the shipped `CheckBoxClass::Draw_Me` and
// `CheckBoxClass::Action` over the closure stub; the Rust side is
// `rust/cnc_checkbox`. Both are driven with the same inputs and the same
// cursor, and both record what they asked the display layer to paint. Every
// recorded value is checked against the shipped arithmetic and against the
// other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/checkbox/checkboxstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#include "checkbox.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in checkboxstub.cpp) -----------------------

struct CNC_CheckBox_Record {
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;
	int BoxStyle;
	int BoxFilled;

	int FillCalls;
	int FillX1[4];
	int FillY1[4];
	int FillX2[4];
	int FillY2[4];
	int FillColor[4];
};

extern "C" const CNC_CheckBox_Record *CNC_CheckBox_Record_Get(void);
extern "C" void CNC_CheckBox_Record_Reset(void);
extern "C" void CNC_CheckBox_Mouse_Set(int x, int y);

// --- the Rust recorder (`DrawRecord`) -------------------------------------

struct RustDrawRecord {
	int32_t HideMouse;
	int32_t ShowMouse;

	int32_t BoxCalls;
	int32_t BoxX;
	int32_t BoxY;
	int32_t BoxW;
	int32_t BoxH;
	int32_t BoxStyle;
	int32_t BoxFilled;

	int32_t FillCalls;
	int32_t FillX1[4];
	int32_t FillY1[4];
	int32_t FillX2[4];
	int32_t FillY2[4];
	int32_t FillColor[4];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_checkbox_create(uint32_t id, int x, int y);
void cnc_checkbox_destroy(void *checkbox);
int cnc_checkbox_draw_me(void *checkbox, int forced);
int cnc_checkbox_action(void *checkbox, uint32_t flags, uint32_t *key);
void cnc_checkbox_set_on(void *checkbox, int on);
int cnc_checkbox_get_on(void *checkbox);
void cnc_checkbox_set_pressed(void *checkbox, int pressed);
int cnc_checkbox_get_pressed(void *checkbox);
void cnc_checkbox_set_toggle_type(void *checkbox, int on);
int cnc_checkbox_get_toggle_type(void *checkbox);
void cnc_checkbox_set_to_repaint(void *checkbox, int repaint);
int cnc_checkbox_get_to_repaint(void *checkbox);
uint32_t cnc_checkbox_get_flags(void *checkbox);
int cnc_checkbox_get_x(void *checkbox);
int cnc_checkbox_get_y(void *checkbox);
int cnc_checkbox_get_width(void *checkbox);
int cnc_checkbox_get_height(void *checkbox);
void cnc_checkbox_set_mouse(int x, int y);
void cnc_checkbox_draw_reset(void);
const RustDrawRecord *cnc_checkbox_draw_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct DrawSnapshot {
	int hide, show;
	int box_calls, box_x, box_y, box_w, box_h, box_style, box_filled;
	int fill_calls;
	int fill_x1[4], fill_y1[4], fill_x2[4], fill_y2[4], fill_color[4];
};

DrawSnapshot from_cpp(void)
{
	const CNC_CheckBox_Record *r = CNC_CheckBox_Record_Get();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideMouse;
	s.show = r->ShowMouse;
	s.box_calls = r->BoxCalls;
	s.box_x = r->BoxX;
	s.box_y = r->BoxY;
	s.box_w = r->BoxW;
	s.box_h = r->BoxH;
	s.box_style = r->BoxStyle;
	s.box_filled = r->BoxFilled;
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 4; i++) {
		s.fill_x1[i] = r->FillX1[i];
		s.fill_y1[i] = r->FillY1[i];
		s.fill_x2[i] = r->FillX2[i];
		s.fill_y2[i] = r->FillY2[i];
		s.fill_color[i] = r->FillColor[i];
	}
	return s;
}

DrawSnapshot from_rust(void)
{
	const RustDrawRecord *r = cnc_checkbox_draw_record();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideMouse;
	s.show = r->ShowMouse;
	s.box_calls = r->BoxCalls;
	s.box_x = r->BoxX;
	s.box_y = r->BoxY;
	s.box_w = r->BoxW;
	s.box_h = r->BoxH;
	s.box_style = r->BoxStyle;
	s.box_filled = r->BoxFilled;
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 4; i++) {
		s.fill_x1[i] = r->FillX1[i];
		s.fill_y1[i] = r->FillY1[i];
		s.fill_x2[i] = r->FillX2[i];
		s.fill_y2[i] = r->FillY2[i];
		s.fill_color[i] = r->FillColor[i];
	}
	return s;
}

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

void check_snapshot_same(const DrawSnapshot &cpp, const DrawSnapshot &rust)
{
	check_eq(cpp.hide, rust.hide, "Hide_Mouse calls agree");
	check_eq(cpp.show, rust.show, "Show_Mouse calls agree");
	check_eq(cpp.box_calls, rust.box_calls, "Draw_Box calls agree");
	check_eq(cpp.box_x, rust.box_x, "Draw_Box x agrees");
	check_eq(cpp.box_y, rust.box_y, "Draw_Box y agrees");
	check_eq(cpp.box_w, rust.box_w, "Draw_Box width agrees");
	check_eq(cpp.box_h, rust.box_h, "Draw_Box height agrees");
	check_eq(cpp.box_style, rust.box_style, "Draw_Box style agrees");
	check_eq(cpp.box_filled, rust.box_filled, "Draw_Box filled agrees");
	check_eq(cpp.fill_calls, rust.fill_calls, "Fill_Rect calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.fill_x1[i], rust.fill_x1[i], "Fill_Rect x1 agrees");
		check_eq(cpp.fill_y1[i], rust.fill_y1[i], "Fill_Rect y1 agrees");
		check_eq(cpp.fill_x2[i], rust.fill_x2[i], "Fill_Rect x2 agrees");
		check_eq(cpp.fill_y2[i], rust.fill_y2[i], "Fill_Rect y2 agrees");
		check_eq(cpp.fill_color[i], rust.fill_color[i], "Fill_Rect color agrees");
	}
}

struct Pair {
	CheckBoxClass cpp;
	void *rust;
	explicit Pair(int x, int y, unsigned id = 1u)
		: cpp(id, x, y), rust(cnc_checkbox_create(id, x, y)) {}
	~Pair() { cnc_checkbox_destroy(rust); }
};

void set_mouse(int x, int y)
{
	CNC_CheckBox_Mouse_Set(x, y);
	cnc_checkbox_set_mouse(x, y);
}

void set_on(Pair &p, bool on)
{
	p.cpp.IsOn = on ? 1u : 0u;
	cnc_checkbox_set_on(p.rust, on ? 1 : 0);
}

void set_pressed(Pair &p, bool pressed)
{
	p.cpp.IsPressed = pressed ? 1u : 0u;
	cnc_checkbox_set_pressed(p.rust, pressed ? 1 : 0);
}

void set_toggle_type(Pair &p, bool on)
{
	p.cpp.IsToggleType = on ? 1u : 0u;
	cnc_checkbox_set_toggle_type(p.rust, on ? 1 : 0);
}

void set_repaint(Pair &p, bool flag)
{
	p.cpp.IsToRepaint = flag ? 1u : 0u;
	cnc_checkbox_set_to_repaint(p.rust, flag ? 1 : 0);
}

// Run one draw scenario on both sides after a reset and compare the answers.
struct Outcome {
	int cpp_ret, rust_ret;
	DrawSnapshot cpp, rust;
};

Outcome draw(Pair &p, bool forced)
{
	CNC_CheckBox_Record_Reset();
	cnc_checkbox_draw_reset();
	Outcome o;
	o.cpp_ret = p.cpp.Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_checkbox_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(o.cpp, o.rust);
	return o;
}

// Run one Action scenario on both sides and compare every visible result.
struct ActionOutcome {
	int cpp_ret, rust_ret;
	uint32_t cpp_key, rust_key;
};

ActionOutcome action(Pair &p, uint32_t flags, uint32_t sentinel)
{
	KeyNumType cpp_key = (KeyNumType)sentinel;
	uint32_t rust_key = sentinel;
	ActionOutcome o;
	o.cpp_ret = p.cpp.Action(flags, cpp_key);
	o.rust_ret = cnc_checkbox_action(p.rust, flags, &rust_key);
	o.cpp_key = (uint32_t)cpp_key;
	o.rust_key = rust_key;
	check_eq(o.cpp_ret, o.rust_ret, "Action return value agrees");
	check_eq((int)o.cpp_key, (int)o.rust_key, "Action key agrees");
	check_eq((int)p.cpp.IsOn, cnc_checkbox_get_on(p.rust), "IsOn agrees");
	check_eq((int)p.cpp.IsPressed, cnc_checkbox_get_pressed(p.rust),
		"IsPressed agrees");
	check_eq((int)p.cpp.IsToRepaint, cnc_checkbox_get_to_repaint(p.rust),
		"IsToRepaint agrees");
	return o;
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor (7 by 7)\n");
	{
		case_index++;
		Pair p(30, 40);
		check_eq(30, p.cpp.X, "C++ constructor x");
		check_eq(40, p.cpp.Y, "C++ constructor y");
		check_eq(7, p.cpp.Width, "C++ constructor width is the shipped 7");
		check_eq(7, p.cpp.Height, "C++ constructor height is the shipped 7");
		check_eq(0, (int)p.cpp.IsOn, "C++ starts off");
		check_eq(0, (int)p.cpp.IsPressed, "C++ starts unpressed");
		check_eq(0, (int)p.cpp.IsToRepaint, "C++ starts unrepainted");
		check_eq(5, (int)p.cpp.Flags, "the left press/release flags");
		check_eq(30, cnc_checkbox_get_x(p.rust), "Rust constructor x");
		check_eq(40, cnc_checkbox_get_y(p.rust), "Rust constructor y");
		check_eq(7, cnc_checkbox_get_width(p.rust), "Rust constructor width is the shipped 7");
		check_eq(7, cnc_checkbox_get_height(p.rust), "Rust constructor height is the shipped 7");
		check_eq(0, cnc_checkbox_get_on(p.rust), "Rust starts off");
		check_eq(0, cnc_checkbox_get_pressed(p.rust), "Rust starts unpressed");
		check_eq(0, cnc_checkbox_get_to_repaint(p.rust), "Rust starts unrepainted");
		check_eq(5, (int)cnc_checkbox_get_flags(p.rust), "Rust left press/release flags");
	}

	std::printf("==> forced draw, unchecked\n");
	{
		case_index++;
		Pair p(10, 20);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "C++ forced draw renders");
		check_eq(1, o.cpp.hide, "one Hide_Mouse");
		check_eq(1, o.cpp.show, "one Show_Mouse");
		check_eq(1, o.cpp.box_calls, "one Draw_Box");
		check_eq(10, o.cpp.box_x, "box x");
		check_eq(20, o.cpp.box_y, "box y");
		check_eq(7, o.cpp.box_w, "box w");
		check_eq(7, o.cpp.box_h, "box h");
		check_eq(0, o.cpp.box_style, "BOXSTYLE_DOWN is 0");
		check_eq(0, o.cpp.box_filled, "the border is not filled by Draw_Box");
		check_eq(1, o.cpp.fill_calls, "one Fill_Rect");
		check_eq(11, o.cpp.fill_x1[0], "fill x1 is X+1");
		check_eq(21, o.cpp.fill_y1[0], "fill y1 is Y+1");
		check_eq(15, o.cpp.fill_x2[0], "fill x2 is X+Width-2");
		check_eq(25, o.cpp.fill_y2[0], "fill y2 is Y+Height-2");
		check_eq(13, o.cpp.fill_color[0], "DKGREY is 13");
		check_eq(0, (int)p.cpp.IsToRepaint, "the forced draw clears the flag");
		check_eq(0, cnc_checkbox_get_to_repaint(p.rust), "Rust flag cleared");
	}

	std::printf("==> unforced draw with no repaint flag\n");
	{
		case_index++;
		Pair p(10, 20);
		Outcome o = draw(p, false);
		check_eq(0, o.cpp_ret, "nothing is rendered");
		check_eq(0, o.cpp.hide, "no Hide_Mouse");
		check_eq(0, o.cpp.show, "no Show_Mouse");
		check_eq(0, o.cpp.box_calls, "no Draw_Box");
		check_eq(0, o.cpp.fill_calls, "no Fill_Rect");
	}

	std::printf("==> the repaint flag forces one draw\n");
	{
		case_index++;
		Pair p(0, 0);
		set_repaint(p, true);
		Outcome o = draw(p, false);
		check_eq(1, o.cpp_ret, "the flag renders once");
		check_eq(1, o.cpp.box_calls, "one Draw_Box");
		check_eq(0, (int)p.cpp.IsToRepaint, "C++ clears the flag");
		check_eq(0, cnc_checkbox_get_to_repaint(p.rust), "Rust clears the flag");

		Outcome again = draw(p, false);
		check_eq(0, again.cpp_ret, "the consumed flag renders nothing");
		check_eq(0, again.cpp.box_calls, "no second Draw_Box");
	}

	std::printf("==> checked box, the light green fill\n");
	{
		case_index++;
		Pair p(10, 20);
		set_on(p, true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "a checked box renders");
		check_eq(2, o.cpp.fill_calls, "the dark fill then the green fill");
		check_eq(11, o.cpp.fill_x1[0], "first fill x1");
		check_eq(21, o.cpp.fill_y1[0], "first fill y1");
		check_eq(15, o.cpp.fill_x2[0], "first fill x2");
		check_eq(25, o.cpp.fill_y2[0], "first fill y2");
		check_eq(13, o.cpp.fill_color[0], "first fill is DKGREY 13");
		check_eq(11, o.cpp.fill_x1[1], "second fill x1");
		check_eq(21, o.cpp.fill_y1[1], "second fill y1");
		check_eq(15, o.cpp.fill_x2[1], "second fill x2");
		check_eq(25, o.cpp.fill_y2[1], "second fill y2");
		check_eq(4, o.cpp.fill_color[1], "LTGREEN is 4");
	}

	std::printf("==> the paint coordinates follow the gadget origin\n");
	{
		case_index++;
		Pair p(100, 200);
		set_on(p, true);
		Outcome o = draw(p, true);
		check_eq(100, o.cpp.box_x, "box x follows X");
		check_eq(200, o.cpp.box_y, "box y follows Y");
		check_eq(101, o.cpp.fill_x1[0], "fill x1 is X+1");
		check_eq(201, o.cpp.fill_y1[0], "fill y1 is Y+1");
		check_eq(105, o.cpp.fill_x2[0], "fill x2 is X+Width-2");
		check_eq(205, o.cpp.fill_y2[0], "fill y2 is Y+Height-2");
		check_eq(105, o.cpp.fill_x2[1], "the green fill uses the same rectangle");
	}

	std::printf("==> a left release toggles the check\n");
	{
		case_index++;
		set_mouse(10, 20);
		Pair p(10, 20);
		ActionOutcome o = action(p, LEFTRELEASE, 0xABCD);
		check_eq(0, o.cpp_ret, "the base returns false once the release is stripped");
		check_eq(0xABCD, (int)o.cpp_key, "the key is untouched");
		check_eq(1, (int)p.cpp.IsOn, "the checkbox toggles on");
		check_eq(1, (int)p.cpp.IsToRepaint, "Turn_On flags a redraw");

		ActionOutcome again = action(p, LEFTRELEASE, 0xABCD);
		check_eq(0, again.cpp_ret, "the second release also returns false");
		check_eq(0, (int)p.cpp.IsOn, "the second release toggles it off");
	}

	std::printf("==> a left press is consumed\n");
	{
		case_index++;
		set_mouse(10, 20);
		Pair p(10, 20);
		ActionOutcome o = action(p, LEFTPRESS, 0xABCD);
		check_eq(1, o.cpp_ret, "the press branch returns true");
		check_eq(0, (int)o.cpp_key, "the press branch erases the event (KN_NONE)");
		check_eq(1, (int)p.cpp.IsPressed, "the gadget is pressed");
		check_eq(0, (int)p.cpp.IsOn, "a press alone does not check the box");
	}

	std::printf("==> a keyboard event returns the gadget id\n");
	{
		case_index++;
		set_mouse(10, 20);
		Pair p(10, 20, 7u);
		ActionOutcome o = action(p, KEYBOARD, 0xABCD);
		check_eq(1, o.cpp_ret, "the base returns true");
		check_eq(7 | 0x8000, (int)o.cpp_key, "ID | KN_BUTTON");
		check_eq(0, (int)p.cpp.IsOn, "the keyboard event does not check the box");
	}

	std::printf("==> a forced call inside and outside the button\n");
	{
		case_index++;
		set_mouse(10, 20);
		Pair p(10, 20);
		ActionOutcome inside = action(p, 0, 0xABCD);
		check_eq(0, inside.cpp_ret, "a forced call returns false");
		check_eq(1, (int)p.cpp.IsPressed, "inside sets the pressed bit");

		set_mouse(17, 20);
		ActionOutcome outside = action(p, 0, 0xABCD);
		check_eq(0, outside.cpp_ret, "a forced call returns false");
		check_eq(0, (int)p.cpp.IsPressed, "outside clears the pressed bit");
	}

	std::printf("==> a release over a pressed gadget returns the id\n");
	{
		case_index++;
		set_mouse(10, 20);
		Pair p(10, 20, 3u);
		set_pressed(p, true);
		ActionOutcome o = action(p, LEFTRELEASE, 0xABCD);
		check_eq(1, o.cpp_ret, "the base returns true");
		check_eq(3 | 0x8000, (int)o.cpp_key, "ID | KN_BUTTON");
		check_eq(1, (int)p.cpp.IsOn, "the checkbox toggles on");
		check_eq(0, (int)p.cpp.IsPressed, "the release clears the pressed bit");
	}

	std::printf("==> a toggle-type box double toggles on a release\n");
	{
		case_index++;
		set_mouse(10, 20);
		Pair p(10, 20);
		set_toggle_type(p, true);
		set_pressed(p, true);
		ActionOutcome o = action(p, LEFTRELEASE, 0xABCD);
		check_eq(1, o.cpp_ret, "the base returns true");
		check_eq(0, (int)p.cpp.IsOn, "the checkbox and base toggles cancel");
		check_eq(0, (int)p.cpp.IsPressed, "the release clears the pressed bit");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
