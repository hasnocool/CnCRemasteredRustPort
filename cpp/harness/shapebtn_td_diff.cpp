// Differential harness for the Tiberian Dawn `ShapeButtonClass`.
//
// The C++ side is the shipped `ShapeButtonClass` over the closure stub; the
// Rust side is `rust/cnc_shapebtn_td`. Both are driven with the same inputs,
// and both record what they asked the shape/display layer to paint. Every
// recorded value is checked against the shipped arithmetic and against the
// other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/shapebtn_td/shapebtnstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#define private public
#include "shapebtn.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in shapebtnstub.cpp) -----------------------

struct CNC_ShapeButton_Record {
	int HideCalls;
	int HideX1[4];
	int HideY1[4];
	int HideX2[4];
	int HideY2[4];

	int ShowCalls;

	int ShapeCalls;
	int ShapeNum[4];
	int ShapeX[4];
	int ShapeY[4];
	int ShapeWindow[4];
	int ShapeFlags[4];
	int ShapeNull[4];
};

extern "C" const CNC_ShapeButton_Record *CNC_ShapeButton_Record_Get(void);
extern "C" void CNC_ShapeButton_Record_Reset(void);

// --- the Rust recorder (`DrawRecord`) -------------------------------------

struct RustDrawRecord {
	int32_t HideCalls;
	int32_t HideX1[4];
	int32_t HideY1[4];
	int32_t HideX2[4];
	int32_t HideY2[4];

	int32_t ShowCalls;

	int32_t ShapeCalls;
	int32_t ShapeNum[4];
	int32_t ShapeX[4];
	int32_t ShapeY[4];
	int32_t ShapeWindow[4];
	int32_t ShapeFlags[4];
	int32_t ShapeNull[4];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_shapebtn_td_create(uint32_t id, const void *shape, int x, int y);
void cnc_shapebtn_td_destroy(void *button);
int cnc_shapebtn_td_draw_me(void *button, int forced);
void cnc_shapebtn_td_set_shape(void *button, const void *shape);
int cnc_shapebtn_td_get_x(void *button);
int cnc_shapebtn_td_get_y(void *button);
int cnc_shapebtn_td_get_width(void *button);
int cnc_shapebtn_td_get_height(void *button);
uint32_t cnc_shapebtn_td_get_flags(void *button);
int cnc_shapebtn_td_get_sticky(void *button);
void cnc_shapebtn_td_set_to_repaint(void *button, int repaint);
int cnc_shapebtn_td_get_to_repaint(void *button);
void cnc_shapebtn_td_set_disabled(void *button, int disabled);
int cnc_shapebtn_td_get_disabled(void *button);
void cnc_shapebtn_td_set_pressed(void *button, int pressed);
int cnc_shapebtn_td_get_pressed(void *button);
void cnc_shapebtn_td_set_on(void *button, int on);
int cnc_shapebtn_td_get_on(void *button);
void cnc_shapebtn_td_set_reflect(void *button, int reflect);
int cnc_shapebtn_td_get_reflect(void *button);
void cnc_shapebtn_td_set_logic_page_seen(int on);
void cnc_shapebtn_td_draw_reset(void);
const RustDrawRecord *cnc_shapebtn_td_draw_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct DrawSnapshot {
	int hide_calls;
	int hide_x1[4], hide_y1[4], hide_x2[4], hide_y2[4];
	int show_calls;
	int shape_calls;
	int shape_num[4], shape_x[4], shape_y[4], shape_window[4], shape_flags[4], shape_null[4];
};

DrawSnapshot from_cpp(void)
{
	const CNC_ShapeButton_Record *r = CNC_ShapeButton_Record_Get();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide_calls = r->HideCalls;
	for (int i = 0; i < 4; i++) {
		s.hide_x1[i] = r->HideX1[i];
		s.hide_y1[i] = r->HideY1[i];
		s.hide_x2[i] = r->HideX2[i];
		s.hide_y2[i] = r->HideY2[i];
	}
	s.show_calls = r->ShowCalls;
	s.shape_calls = r->ShapeCalls;
	for (int i = 0; i < 4; i++) {
		s.shape_num[i] = r->ShapeNum[i];
		s.shape_x[i] = r->ShapeX[i];
		s.shape_y[i] = r->ShapeY[i];
		s.shape_window[i] = r->ShapeWindow[i];
		s.shape_flags[i] = r->ShapeFlags[i];
		s.shape_null[i] = r->ShapeNull[i];
	}
	return s;
}

DrawSnapshot from_rust(void)
{
	const RustDrawRecord *r = cnc_shapebtn_td_draw_record();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide_calls = r->HideCalls;
	for (int i = 0; i < 4; i++) {
		s.hide_x1[i] = r->HideX1[i];
		s.hide_y1[i] = r->HideY1[i];
		s.hide_x2[i] = r->HideX2[i];
		s.hide_y2[i] = r->HideY2[i];
	}
	s.show_calls = r->ShowCalls;
	s.shape_calls = r->ShapeCalls;
	for (int i = 0; i < 4; i++) {
		s.shape_num[i] = r->ShapeNum[i];
		s.shape_x[i] = r->ShapeX[i];
		s.shape_y[i] = r->ShapeY[i];
		s.shape_window[i] = r->ShapeWindow[i];
		s.shape_flags[i] = r->ShapeFlags[i];
		s.shape_null[i] = r->ShapeNull[i];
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
	check_eq(cpp.hide_calls, rust.hide_calls, "Conditional_Hide_Mouse calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.hide_x1[i], rust.hide_x1[i], "hide x1 agrees");
		check_eq(cpp.hide_y1[i], rust.hide_y1[i], "hide y1 agrees");
		check_eq(cpp.hide_x2[i], rust.hide_x2[i], "hide x2 agrees");
		check_eq(cpp.hide_y2[i], rust.hide_y2[i], "hide y2 agrees");
	}
	check_eq(cpp.show_calls, rust.show_calls, "Conditional_Show_Mouse calls agree");
	check_eq(cpp.shape_calls, rust.shape_calls, "CC_Draw_Shape calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.shape_num[i], rust.shape_num[i], "drawn shape index agrees");
		check_eq(cpp.shape_x[i], rust.shape_x[i], "drawn shape x agrees");
		check_eq(cpp.shape_y[i], rust.shape_y[i], "drawn shape y agrees");
		check_eq(cpp.shape_window[i], rust.shape_window[i], "drawn window agrees");
		check_eq(cpp.shape_flags[i], rust.shape_flags[i], "drawn flags agree");
		check_eq(cpp.shape_null[i], rust.shape_null[i], "shape pointer nullity agrees");
	}
}

// `EXTERNS.H`'s two pages: the one the button may paint through.
GraphicViewPortClass OtherPage;

void set_seen_page(bool seen)
{
	LogicPage = seen ? &SeenBuff : &OtherPage;
	cnc_shapebtn_td_set_logic_page_seen(seen ? 1 : 0);
}

struct Pair {
	ShapeButtonClass cpp;
	void *rust;
	Pair(void const *shape, int x, int y)
		: cpp(1u, shape, x, y), rust(cnc_shapebtn_td_create(1u, shape, x, y)) {}
	~Pair() { cnc_shapebtn_td_destroy(rust); }
};

void set_pressed(Pair &p, bool v)
{
	p.cpp.IsPressed = v ? 1u : 0u;
	cnc_shapebtn_td_set_pressed(p.rust, v ? 1 : 0);
}

void set_on(Pair &p, bool v)
{
	p.cpp.IsOn = v ? 1u : 0u;
	cnc_shapebtn_td_set_on(p.rust, v ? 1 : 0);
}

void set_disabled(Pair &p, bool v)
{
	p.cpp.IsDisabled = v ? 1u : 0u;
	cnc_shapebtn_td_set_disabled(p.rust, v ? 1 : 0);
}

void set_reflect(Pair &p, bool v)
{
	p.cpp.ReflectButtonState = v ? 1u : 0u;
	cnc_shapebtn_td_set_reflect(p.rust, v ? 1 : 0);
}

void set_repaint(Pair &p, bool v)
{
	p.cpp.IsToRepaint = v ? 1u : 0u;
	cnc_shapebtn_td_set_to_repaint(p.rust, v ? 1 : 0);
}

// Run one scenario on both sides after a reset and compare the answers.
struct Outcome {
	int cpp_ret, rust_ret;
	DrawSnapshot cpp, rust;
};

Outcome draw(Pair &p, bool forced)
{
	CNC_ShapeButton_Record_Reset();
	cnc_shapebtn_td_draw_reset();
	Outcome o;
	o.cpp_ret = p.cpp.Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_shapebtn_td_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(o.cpp, o.rust);
	return o;
}

} // namespace

int main(void)
{
	KeyFrameHeaderType header;
	std::memset(&header, 0, sizeof(header));
	header.frames = 3;
	header.width = 21;
	header.height = 13;

	std::printf("==> the shipped constructor takes the first shape's extent\n");
	{
		case_index++;
		Pair p(&header, 30, 40);
		check_eq(30, p.cpp.X, "C++ constructor x");
		check_eq(40, p.cpp.Y, "C++ constructor y");
		check_eq(21, p.cpp.Width, "C++ width is the shape's width");
		check_eq(13, p.cpp.Height, "C++ height is the shape's height");
		check_eq(5, (int)p.cpp.Flags, "C++ flags are LEFTPRESS|LEFTRELEASE");
		check_eq(1, (int)p.cpp.IsSticky, "C++ sticky is set");
		check_eq(0, (int)p.cpp.IsPressed, "C++ starts unpressed");
		check_eq(0, (int)p.cpp.IsOn, "C++ starts off");
		check_eq(0, (int)p.cpp.IsDisabled, "C++ starts enabled");
		check_eq(0, (int)p.cpp.ReflectButtonState, "C++ does not reflect the state");
		check_eq(0, (int)p.cpp.IsToRepaint, "C++ starts unrepainted");
		check_eq(30, cnc_shapebtn_td_get_x(p.rust), "Rust constructor x");
		check_eq(40, cnc_shapebtn_td_get_y(p.rust), "Rust constructor y");
		check_eq(21, cnc_shapebtn_td_get_width(p.rust), "Rust width");
		check_eq(13, cnc_shapebtn_td_get_height(p.rust), "Rust height");
		check_eq(5, (int)cnc_shapebtn_td_get_flags(p.rust), "Rust flags");
		check_eq(1, cnc_shapebtn_td_get_sticky(p.rust), "Rust sticky");
		check_eq(0, cnc_shapebtn_td_get_pressed(p.rust), "Rust starts unpressed");
		check_eq(0, cnc_shapebtn_td_get_on(p.rust), "Rust starts off");
		check_eq(0, cnc_shapebtn_td_get_disabled(p.rust), "Rust starts enabled");
		check_eq(0, cnc_shapebtn_td_get_reflect(p.rust), "Rust does not reflect");
		check_eq(0, cnc_shapebtn_td_get_to_repaint(p.rust), "Rust starts unrepainted");
	}

	std::printf("==> forced draw on the seen page brackets the shape with the mouse\n");
	{
		case_index++;
		set_seen_page(true);
		Pair p(&header, 10, 20);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "a forced draw renders");
		check_eq(1, o.cpp.hide_calls, "one Conditional_Hide_Mouse");
		check_eq(10, o.cpp.hide_x1[0], "hide x1 is X");
		check_eq(20, o.cpp.hide_y1[0], "hide y1 is Y");
		check_eq(30, o.cpp.hide_x2[0], "hide x2 is X+Width-1");
		check_eq(32, o.cpp.hide_y2[0], "hide y2 is Y+Height-1");
		check_eq(1, o.cpp.show_calls, "one Conditional_Show_Mouse");
		check_eq(1, o.cpp.shape_calls, "one CC_Draw_Shape");
		check_eq(0, o.cpp.shape_num[0], "UP_SHAPE is 0");
		check_eq(10, o.cpp.shape_x[0], "shape x is X");
		check_eq(20, o.cpp.shape_y[0], "shape y is Y");
		check_eq(0, o.cpp.shape_window[0], "WINDOW_MAIN is 0");
		check_eq(0, o.cpp.shape_flags[0], "SHAPE_NORMAL is 0");
		check_eq(0, o.cpp.shape_null[0], "the shape pointer is passed through");
		check_eq(0, (int)p.cpp.IsToRepaint, "the forced draw clears the flag");
		check_eq(0, cnc_shapebtn_td_get_to_repaint(p.rust), "Rust flag cleared");
	}

	std::printf("==> an unseen page draws without the mouse bracket\n");
	{
		case_index++;
		set_seen_page(false);
		Pair p(&header, 10, 20);
		Outcome o = draw(p, true);
		check_eq(0, o.cpp.hide_calls, "LogicPage is not SeenBuff: no hide");
		check_eq(0, o.cpp.show_calls, "and no show");
		check_eq(1, o.cpp.shape_calls, "the shape is still drawn");
		check_eq(0, o.cpp.shape_num[0], "still UP_SHAPE");
	}

	std::printf("==> an unforced, unaltered draw renders nothing\n");
	{
		case_index++;
		set_seen_page(true);
		Pair p(&header, 10, 20);
		Outcome o = draw(p, false);
		check_eq(0, o.cpp_ret, "nothing is rendered");
		check_eq(0, o.cpp.hide_calls, "no hide");
		check_eq(0, o.cpp.show_calls, "no show");
		check_eq(0, o.cpp.shape_calls, "no shape");
	}

	std::printf("==> the repaint flag forces one draw\n");
	{
		case_index++;
		set_seen_page(true);
		Pair p(&header, 0, 0);
		set_repaint(p, true);
		Outcome o = draw(p, false);
		check_eq(1, o.cpp_ret, "the flag renders once");
		check_eq(1, o.cpp.shape_calls, "one shape");
		check_eq(0, (int)p.cpp.IsToRepaint, "C++ clears the flag");
		check_eq(0, cnc_shapebtn_td_get_to_repaint(p.rust), "Rust clears the flag");

		Outcome again = draw(p, false);
		check_eq(0, again.cpp_ret, "the consumed flag renders nothing");
		check_eq(0, again.cpp.shape_calls, "no second shape");
	}

	std::printf("==> pressed selects DOWN_SHAPE\n");
	{
		case_index++;
		set_seen_page(false);
		Pair p(&header, 0, 0);
		set_pressed(p, true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp.shape_num[0], "DOWN_SHAPE is 1");
	}

	std::printf("==> disabled selects DISABLED_SHAPE before pressed\n");
	{
		case_index++;
		set_seen_page(false);
		Pair p(&header, 0, 0);
		set_pressed(p, true);
		set_disabled(p, true);
		Outcome o = draw(p, true);
		check_eq(2, o.cpp.shape_num[0], "DISABLED_SHAPE is 2");
	}

	std::printf("==> reflecting the button state uses IsOn and ignores IsPressed\n");
	{
		case_index++;
		set_seen_page(false);
		Pair p(&header, 0, 0);
		set_reflect(p, true);
		set_pressed(p, true);
		Outcome off = draw(p, true);
		check_eq(0, off.cpp.shape_num[0], "reflect off state uses UP_SHAPE");

		set_on(p, true);
		Outcome on = draw(p, true);
		check_eq(1, on.cpp.shape_num[0], "reflect on state uses DOWN_SHAPE");
	}

	std::printf("==> a null shape never draws\n");
	{
		case_index++;
		set_seen_page(true);
		Pair p(0, 5, 6);
		check_eq(0, p.cpp.Width, "C++ width zeroed");
		check_eq(0, p.cpp.Height, "C++ height zeroed");
		check_eq(0, cnc_shapebtn_td_get_width(p.rust), "Rust width zeroed");
		check_eq(0, cnc_shapebtn_td_get_height(p.rust), "Rust height zeroed");
		Outcome o = draw(p, true);
		check_eq(0, o.cpp_ret, "the ShapeData guard fails");
		check_eq(0, o.cpp.hide_calls, "no hide");
		check_eq(0, o.cpp.show_calls, "no show");
		check_eq(0, o.cpp.shape_calls, "no shape");
	}

	std::printf("==> Set_Shape takes the new extent and a null leaves it alone\n");
	{
		case_index++;
		set_seen_page(false);
		Pair p(0, 0, 0);
		KeyFrameHeaderType second;
		std::memset(&second, 0, sizeof(second));
		second.width = 17;
		second.height = 12;

		p.cpp.Set_Shape(&second);
		cnc_shapebtn_td_set_shape(p.rust, &second);
		check_eq(17, p.cpp.Width, "C++ width follows the new shape");
		check_eq(12, p.cpp.Height, "C++ height follows the new shape");
		check_eq(17, cnc_shapebtn_td_get_width(p.rust), "Rust width follows");
		check_eq(12, cnc_shapebtn_td_get_height(p.rust), "Rust height follows");

		p.cpp.Set_Shape(0);
		cnc_shapebtn_td_set_shape(p.rust, 0);
		check_eq(17, p.cpp.Width, "a null Set_Shape leaves the extent");
		check_eq(17, cnc_shapebtn_td_get_width(p.rust), "Rust extent is left alone");
	}

	std::printf("==> the mouse rect and shape origin follow the button position\n");
	{
		case_index++;
		set_seen_page(true);
		KeyFrameHeaderType wide;
		std::memset(&wide, 0, sizeof(wide));
		wide.width = 20;
		wide.height = 11;
		Pair p(&wide, 100, 200);
		Outcome o = draw(p, true);
		check_eq(100, o.cpp.hide_x1[0], "hide x1 follows X");
		check_eq(200, o.cpp.hide_y1[0], "hide y1 follows Y");
		check_eq(119, o.cpp.hide_x2[0], "hide x2 is X+Width-1");
		check_eq(210, o.cpp.hide_y2[0], "hide y2 is Y+Height-1");
		check_eq(100, o.cpp.shape_x[0], "shape x follows X");
		check_eq(200, o.cpp.shape_y[0], "shape y follows Y");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
