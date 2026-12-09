// Differential harness for the Tiberian Dawn `CheckBoxClass`.
//
// The C++ side is the shipped `CheckBoxClass::Draw_Me` over the closure stub;
// the Rust side is `rust/cnc_checkbox_td`. Both are driven with the same
// inputs, and both record what they asked the display layer to paint. Every
// recorded value is checked against the shipped arithmetic and against the
// other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/checkbox_td/checkboxstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#define private public
#include "checkbox.h"
#undef private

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

	int LineCalls;
	int LineX1[4];
	int LineY1[4];
	int LineX2[4];
	int LineY2[4];
	int LineColor[4];
};

extern "C" const CNC_CheckBox_Record *CNC_CheckBox_Record_Get(void);
extern "C" void CNC_CheckBox_Record_Reset(void);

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

	int32_t LineCalls;
	int32_t LineX1[4];
	int32_t LineY1[4];
	int32_t LineX2[4];
	int32_t LineY2[4];
	int32_t LineColor[4];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_checkbox_td_create(uint32_t id, int x, int y);
void cnc_checkbox_td_destroy(void *checkbox);
int cnc_checkbox_td_draw_me(void *checkbox, int forced);
void cnc_checkbox_td_set_on(void *checkbox, int on);
int cnc_checkbox_td_get_on(void *checkbox);
void cnc_checkbox_td_set_to_repaint(void *checkbox, int repaint);
int cnc_checkbox_td_get_to_repaint(void *checkbox);
int cnc_checkbox_td_get_x(void *checkbox);
int cnc_checkbox_td_get_y(void *checkbox);
int cnc_checkbox_td_get_width(void *checkbox);
int cnc_checkbox_td_get_height(void *checkbox);
void cnc_checkbox_td_draw_reset(void);
const RustDrawRecord *cnc_checkbox_td_draw_record(void);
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
	int line_calls;
	int line_x1[4], line_y1[4], line_x2[4], line_y2[4], line_color[4];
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
	s.line_calls = r->LineCalls;
	for (int i = 0; i < 4; i++) {
		s.line_x1[i] = r->LineX1[i];
		s.line_y1[i] = r->LineY1[i];
		s.line_x2[i] = r->LineX2[i];
		s.line_y2[i] = r->LineY2[i];
		s.line_color[i] = r->LineColor[i];
	}
	return s;
}

DrawSnapshot from_rust(void)
{
	const RustDrawRecord *r = cnc_checkbox_td_draw_record();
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
	s.line_calls = r->LineCalls;
	for (int i = 0; i < 4; i++) {
		s.line_x1[i] = r->LineX1[i];
		s.line_y1[i] = r->LineY1[i];
		s.line_x2[i] = r->LineX2[i];
		s.line_y2[i] = r->LineY2[i];
		s.line_color[i] = r->LineColor[i];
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
	check_eq(cpp.line_calls, rust.line_calls, "Draw_Line calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.line_x1[i], rust.line_x1[i], "Draw_Line x1 agrees");
		check_eq(cpp.line_y1[i], rust.line_y1[i], "Draw_Line y1 agrees");
		check_eq(cpp.line_x2[i], rust.line_x2[i], "Draw_Line x2 agrees");
		check_eq(cpp.line_y2[i], rust.line_y2[i], "Draw_Line y2 agrees");
		check_eq(cpp.line_color[i], rust.line_color[i], "Draw_Line color agrees");
	}
}

struct Pair {
	CheckBoxClass cpp;
	void *rust;
	explicit Pair(int x, int y) : cpp(1u, x, y), rust(cnc_checkbox_td_create(1u, x, y)) {}
	~Pair() { cnc_checkbox_td_destroy(rust); }
};

void set_on(Pair &p, bool on)
{
	p.cpp.IsOn = on ? 1u : 0u;
	cnc_checkbox_td_set_on(p.rust, on ? 1 : 0);
}

void set_repaint(Pair &p, bool flag)
{
	p.cpp.IsToRepaint = flag ? 1u : 0u;
	cnc_checkbox_td_set_to_repaint(p.rust, flag ? 1 : 0);
}

// Run one scenario on both sides after a reset and compare the answers.
struct Outcome {
	int cpp_ret, rust_ret;
	DrawSnapshot cpp, rust;
};

Outcome draw(Pair &p, bool forced)
{
	CNC_CheckBox_Record_Reset();
	cnc_checkbox_td_draw_reset();
	Outcome o;
	o.cpp_ret = p.cpp.Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_checkbox_td_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(o.cpp, o.rust);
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
		check_eq(0, (int)p.cpp.IsToRepaint, "C++ starts unrepainted");
		check_eq(30, cnc_checkbox_td_get_x(p.rust), "Rust constructor x");
		check_eq(40, cnc_checkbox_td_get_y(p.rust), "Rust constructor y");
		check_eq(7, cnc_checkbox_td_get_width(p.rust), "Rust constructor width is the shipped 7");
		check_eq(7, cnc_checkbox_td_get_height(p.rust), "Rust constructor height is the shipped 7");
		check_eq(0, cnc_checkbox_td_get_on(p.rust), "Rust starts off");
		check_eq(0, cnc_checkbox_td_get_to_repaint(p.rust), "Rust starts unrepainted");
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
		check_eq(6, o.cpp.box_style, "BOXSTYLE_GREEN_DOWN is 6");
		check_eq(0, o.cpp.box_filled, "the border is not filled by Draw_Box");
		check_eq(1, o.cpp.fill_calls, "one Fill_Rect");
		check_eq(11, o.cpp.fill_x1[0], "fill x1 is X+1");
		check_eq(21, o.cpp.fill_y1[0], "fill y1 is Y+1");
		check_eq(15, o.cpp.fill_x2[0], "fill x2 is X+Width-2");
		check_eq(25, o.cpp.fill_y2[0], "fill y2 is Y+Height-2");
		check_eq(13, o.cpp.fill_color[0], "DKGREY is 13");
		check_eq(0, o.cpp.line_calls, "unchecked boxes draw no diagonals");
		check_eq(0, (int)p.cpp.IsToRepaint, "the forced draw clears the flag");
		check_eq(0, cnc_checkbox_td_get_to_repaint(p.rust), "Rust flag cleared");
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
		check_eq(0, o.cpp.line_calls, "no Draw_Line");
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
		check_eq(0, cnc_checkbox_td_get_to_repaint(p.rust), "Rust clears the flag");

		Outcome again = draw(p, false);
		check_eq(0, again.cpp_ret, "the consumed flag renders nothing");
		check_eq(0, again.cpp.box_calls, "no second Draw_Box");
	}

	std::printf("==> checked box, both diagonals\n");
	{
		case_index++;
		Pair p(10, 20);
		set_on(p, true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "a checked box renders");
		check_eq(1, o.cpp.fill_calls, "the fill still happens");
		check_eq(2, o.cpp.line_calls, "two diagonals");
		check_eq(11, o.cpp.line_x1[0], "first diagonal x1");
		check_eq(21, o.cpp.line_y1[0], "first diagonal y1");
		check_eq(15, o.cpp.line_x2[0], "first diagonal x2");
		check_eq(25, o.cpp.line_y2[0], "first diagonal y2");
		check_eq(15, o.cpp.line_x1[1], "second diagonal x1");
		check_eq(21, o.cpp.line_y1[1], "second diagonal y1");
		check_eq(11, o.cpp.line_x2[1], "second diagonal x2");
		check_eq(25, o.cpp.line_y2[1], "second diagonal y2");
		check_eq(12, o.cpp.line_color[0], "BLACK is 12");
		check_eq(12, o.cpp.line_color[1], "both diagonals are BLACK");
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
		check_eq(105, o.cpp.line_x1[1], "second diagonal x1 is X+Width-2");
		check_eq(101, o.cpp.line_x2[1], "second diagonal x2 is X+1");
	}

	std::printf("==> the toggle changes only the diagonals\n");
	{
		case_index++;
		Pair p(5, 6);
		Outcome off = draw(p, true);
		check_eq(0, off.cpp.line_calls, "off draws no diagonals");
		set_on(p, true);
		Outcome on = draw(p, true);
		check_eq(2, on.cpp.line_calls, "on draws the two diagonals");
		check_eq(1, on.cpp.fill_calls, "the fill is unchanged");
		check_eq(6, on.cpp.box_style, "the style is unchanged");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
