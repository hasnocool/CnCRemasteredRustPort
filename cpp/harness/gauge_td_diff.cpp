// Differential harness for `GaugeClass` / `TriColorGaugeClass`
// (`TIBERIANDAWN/GAUGE.CPP`).
//
// The C++ side is the shipped translation unit over the closure stub in
// `cpp/extracted/gauge_td`; the Rust side is `rust/cnc_gauge_td`. Both are
// driven with the same construction, the same values and the same mouse
// positions, and both record every `Draw_Box`, `Fill_Rect` and mouse-bracket
// call. The harness checks the two records word by word and compares the
// returned values and the gauge state, then pins the shipped arithmetic on the
// C++ side:
//
//   `BOXSTYLE_GREEN_DOWN` 6, `BOXSTYLE_GREEN_RAISED` 7
//   (`DEFINES.H:1758-1773`); `CC_BRIGHT_GREEN` 167 (`DEFINES.H:2818`);
//   `PINK` 6, `YELLOW` 5, `GREEN` 3 (`WIN32LIB/WWSTD.H:205-220`);
//   the Tiberian Dawn thumb width 8 (`GAUGE.H:54-56`);
//   `Value_To_Pixel(v)` is `start + Fixed_To_Cardinal(extent,
//   Cardinal_To_Fixed(MaxValue, v))` and `Pixel_To_Value(p)` is the reverse
//   (`GAUGE.CPP:146-200`);
//   a thumbless gauge swallows the event and clears the key
//   (`GAUGE.CPP:272-289`);
//   a press updates `ClickDiff` and the value, and the held drag follows the
//   cursor (`GAUGE.CPP:300-360`);
//   the tri-color bands are pink-only, pink+yellow, pink+yellow+green
//   (`GAUGE.CPP:493-514`).
//
// The record layout is repeated verbatim from `gaugestub.cpp` and the crate's
// `#[repr(C)] GaugeRecord`.
#define protected public
#include "gauge.h"
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

// --- the C++ recorder (defined in gaugestub.cpp) --------------------------

struct CNC_Gauge_Record {
	int HideCalls;
	int ShowCalls;

	int BoxCalls;
	int BoxX[8];
	int BoxY[8];
	int BoxW[8];
	int BoxH[8];
	int BoxStyle[8];
	int BoxFilled[8];

	int FillCalls;
	int FillX1[8];
	int FillY1[8];
	int FillX2[8];
	int FillY2[8];
	int FillColor[8];
};

extern "C" const CNC_Gauge_Record *CNC_Gauge_Record_Get(void);
extern "C" void CNC_Gauge_Record_Reset(void);
extern "C" void CNC_Gauge_Mouse_Set(int x, int y);
extern "C" void CNC_Gauge_Logic_Page_Set(int seen);

// --- the Rust ABI ---------------------------------------------------------

struct RustGaugeRecord {
	int HideCalls;
	int ShowCalls;

	int BoxCalls;
	int BoxX[8];
	int BoxY[8];
	int BoxW[8];
	int BoxH[8];
	int BoxStyle[8];
	int BoxFilled[8];

	int FillCalls;
	int FillX1[8];
	int FillY1[8];
	int FillX2[8];
	int FillY2[8];
	int FillColor[8];
};

extern "C" {
void *cnc_gauge_td_gauge_create(uint32_t id, int x, int y, int w, int h);
void cnc_gauge_td_gauge_destroy(void *gauge);
int cnc_gauge_td_set_maximum(void *gauge, int value);
int cnc_gauge_td_set_value(void *gauge, int value);
int cnc_gauge_td_pixel_to_value(void *gauge, int pixel);
int cnc_gauge_td_value_to_pixel(void *gauge, int value);
int cnc_gauge_td_draw_me(void *gauge, int forced);
int cnc_gauge_td_action(void *gauge, unsigned flags, int *key);
void cnc_gauge_td_use_thumb(void *gauge, int on);
void cnc_gauge_td_set_colorized(void *gauge, int on);
int cnc_gauge_td_get_value(void *gauge);
int cnc_gauge_td_get_maximum(void *gauge);
int cnc_gauge_td_get_thumb_pixels(void *gauge);
int cnc_gauge_td_get_horizontal(void *gauge);
int cnc_gauge_td_get_colorized(void *gauge);
int cnc_gauge_td_get_has_thumb(void *gauge);
int cnc_gauge_td_get_to_repaint(void *gauge);
int cnc_gauge_td_get_sticky(void *gauge);
unsigned cnc_gauge_td_get_flags(void *gauge);
uint32_t cnc_gauge_td_get_id(void *gauge);
int cnc_gauge_td_get_x(void *gauge);
int cnc_gauge_td_get_y(void *gauge);
int cnc_gauge_td_get_width(void *gauge);
int cnc_gauge_td_get_height(void *gauge);
int cnc_gauge_td_get_click_diff(void *gauge);

void *cnc_gauge_td_tricolor_create(uint32_t id, int x, int y, int w, int h);
void cnc_gauge_td_tricolor_destroy(void *gauge);
int cnc_gauge_td_tricolor_set_red(void *gauge, int value);
int cnc_gauge_td_tricolor_set_yellow(void *gauge, int value);
int cnc_gauge_td_tricolor_set_maximum(void *gauge, int value);
int cnc_gauge_td_tricolor_set_value(void *gauge, int value);
int cnc_gauge_td_tricolor_action(void *gauge, unsigned flags, int *key);
int cnc_gauge_td_tricolor_draw_me(void *gauge, int forced);
int cnc_gauge_td_tricolor_get_value(void *gauge);
int cnc_gauge_td_tricolor_get_maximum(void *gauge);
int cnc_gauge_td_tricolor_get_red(void *gauge);
int cnc_gauge_td_tricolor_get_yellow(void *gauge);
int cnc_gauge_td_tricolor_get_horizontal(void *gauge);
int cnc_gauge_td_tricolor_get_to_repaint(void *gauge);
uint32_t cnc_gauge_td_tricolor_get_id(void *gauge);
int cnc_gauge_td_tricolor_get_x(void *gauge);
int cnc_gauge_td_tricolor_get_y(void *gauge);
int cnc_gauge_td_tricolor_get_width(void *gauge);
int cnc_gauge_td_tricolor_get_height(void *gauge);

const RustGaugeRecord *cnc_gauge_td_record(void);
void cnc_gauge_td_record_reset(void);
void cnc_gauge_td_set_mouse(int x, int y);
void cnc_gauge_td_set_seen_page(int on);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

struct Snapshot {
	int hide, show;
	int box_calls;
	int box_x[8], box_y[8], box_w[8], box_h[8], box_style[8], box_filled[8];
	int fill_calls;
	int fill_x1[8], fill_y1[8], fill_x2[8], fill_y2[8], fill_color[8];
};

Snapshot from_cpp(void)
{
	const CNC_Gauge_Record *r = CNC_Gauge_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	s.box_calls = r->BoxCalls;
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 8; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
		s.fill_x1[i] = r->FillX1[i];
		s.fill_y1[i] = r->FillY1[i];
		s.fill_x2[i] = r->FillX2[i];
		s.fill_y2[i] = r->FillY2[i];
		s.fill_color[i] = r->FillColor[i];
	}
	return s;
}

Snapshot from_rust(void)
{
	const RustGaugeRecord *r = cnc_gauge_td_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	s.box_calls = r->BoxCalls;
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 8; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
		s.fill_x1[i] = r->FillX1[i];
		s.fill_y1[i] = r->FillY1[i];
		s.fill_x2[i] = r->FillX2[i];
		s.fill_y2[i] = r->FillY2[i];
		s.fill_color[i] = r->FillColor[i];
	}
	return s;
}

void check_snapshot_same(const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.hide, rust.hide, "Conditional_Hide_Mouse calls agree");
	check_eq(cpp.show, rust.show, "Conditional_Show_Mouse calls agree");
	check_eq(cpp.box_calls, rust.box_calls, "Draw_Box calls agree");
	check_eq(cpp.fill_calls, rust.fill_calls, "Fill_Rect calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(cpp.box_x[i], rust.box_x[i], "Draw_Box x agrees");
		check_eq(cpp.box_y[i], rust.box_y[i], "Draw_Box y agrees");
		check_eq(cpp.box_w[i], rust.box_w[i], "Draw_Box width agrees");
		check_eq(cpp.box_h[i], rust.box_h[i], "Draw_Box height agrees");
		check_eq(cpp.box_style[i], rust.box_style[i], "Draw_Box style agrees");
		check_eq(cpp.box_filled[i], rust.box_filled[i], "Draw_Box filled agrees");
		check_eq(cpp.fill_x1[i], rust.fill_x1[i], "Fill_Rect x1 agrees");
		check_eq(cpp.fill_y1[i], rust.fill_y1[i], "Fill_Rect y1 agrees");
		check_eq(cpp.fill_x2[i], rust.fill_x2[i], "Fill_Rect x2 agrees");
		check_eq(cpp.fill_y2[i], rust.fill_y2[i], "Fill_Rect y2 agrees");
		check_eq(cpp.fill_color[i], rust.fill_color[i], "Fill_Rect color agrees");
	}
}

void reset_records(void)
{
	CNC_Gauge_Record_Reset();
	cnc_gauge_td_record_reset();
}

void set_seen(bool seen)
{
	CNC_Gauge_Logic_Page_Set(seen ? 1 : 0);
	cnc_gauge_td_set_seen_page(seen ? 1 : 0);
}

void set_mouse(int x, int y)
{
	CNC_Gauge_Mouse_Set(x, y);
	cnc_gauge_td_set_mouse(x, y);
}

// The shipped `GaugeClass` constructor calls `Set_Maximum(255)` before it
// assigns `MaxValue`, so the body reads an indeterminate member. The Rust
// translation zero-initialises every field first (cpp2rust's shape), so the
// C++ side is constructed over zeroed storage to pin the same deterministic
// starting state.
struct Pair {
	alignas(GaugeClass) unsigned char storage[sizeof(GaugeClass)];
	GaugeClass *cpp;
	void *rust;

	Pair(uint32_t id, int x, int y, int w, int h)
	{
		std::memset(storage, 0, sizeof(storage));
		cpp = new (storage) GaugeClass(id, x, y, w, h);
		rust = cnc_gauge_td_gauge_create(id, x, y, w, h);
	}

	~Pair()
	{
		cpp->~GaugeClass();
		cnc_gauge_td_gauge_destroy(rust);
	}

	private:
	Pair(const Pair &);
	Pair &operator=(const Pair &);
};

void compare_state(Pair &p)
{
	check_eq((int)p.cpp->ID, (int)cnc_gauge_td_get_id(p.rust), "id agrees");
	check_eq(p.cpp->X, cnc_gauge_td_get_x(p.rust), "x agrees");
	check_eq(p.cpp->Y, cnc_gauge_td_get_y(p.rust), "y agrees");
	check_eq(p.cpp->Width, cnc_gauge_td_get_width(p.rust), "width agrees");
	check_eq(p.cpp->Height, cnc_gauge_td_get_height(p.rust), "height agrees");
	check_eq(p.cpp->MaxValue, cnc_gauge_td_get_maximum(p.rust), "maximum agrees");
	check_eq(p.cpp->CurValue, cnc_gauge_td_get_value(p.rust), "value agrees");
	check_eq(p.cpp->ClickDiff, cnc_gauge_td_get_click_diff(p.rust), "click offset agrees");
	check_eq((int)p.cpp->IsHorizontal, cnc_gauge_td_get_horizontal(p.rust), "orientation agrees");
	check_eq((int)p.cpp->IsColorized, cnc_gauge_td_get_colorized(p.rust), "colorized agrees");
	check_eq((int)p.cpp->HasThumb, cnc_gauge_td_get_has_thumb(p.rust), "has-thumb agrees");
	check_eq((int)p.cpp->IsToRepaint, cnc_gauge_td_get_to_repaint(p.rust), "repaint flag agrees");
	check_eq((int)p.cpp->IsSticky, cnc_gauge_td_get_sticky(p.rust), "sticky flag agrees");
	check_eq((int)p.cpp->Flags, (int)cnc_gauge_td_get_flags(p.rust), "event flags agree");
}

struct Outcome {
	int cpp_ret, rust_ret;
	Snapshot cpp, rust;
};

Outcome draw(Pair &p, bool forced)
{
	reset_records();
	Outcome o;
	o.cpp_ret = p.cpp->Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_gauge_td_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(o.cpp, o.rust);
	compare_state(p);
	return o;
}

int set_maximum(Pair &p, int value)
{
	int cpp_ret = p.cpp->Set_Maximum(value);
	int rust_ret = cnc_gauge_td_set_maximum(p.rust, value);
	check_eq(cpp_ret, rust_ret, "Set_Maximum return agrees");
	compare_state(p);
	return cpp_ret;
}

int set_value(Pair &p, int value)
{
	int cpp_ret = p.cpp->Set_Value(value);
	int rust_ret = cnc_gauge_td_set_value(p.rust, value);
	check_eq(cpp_ret, rust_ret, "Set_Value return agrees");
	compare_state(p);
	return cpp_ret;
}

Outcome action(Pair &p, unsigned flags, int &cpp_key, int &rust_key)
{
	reset_records();
	Outcome o;
	o.cpp_ret = p.cpp->Action(flags, cpp_key);
	o.rust_ret = cnc_gauge_td_action(p.rust, flags, &rust_key);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Action return agrees");
	check_eq(cpp_key, rust_key, "Action key agrees");
	check_snapshot_same(o.cpp, o.rust);
	compare_state(p);
	return o;
}

struct TriPair {
	alignas(TriColorGaugeClass) unsigned char storage[sizeof(TriColorGaugeClass)];
	TriColorGaugeClass *cpp;
	void *rust;

	TriPair(uint32_t id, int x, int y, int w, int h)
	{
		std::memset(storage, 0, sizeof(storage));
		cpp = new (storage) TriColorGaugeClass(id, x, y, w, h);
		rust = cnc_gauge_td_tricolor_create(id, x, y, w, h);
	}

	~TriPair()
	{
		cpp->~TriColorGaugeClass();
		cnc_gauge_td_tricolor_destroy(rust);
	}

	private:
	TriPair(const TriPair &);
	TriPair &operator=(const TriPair &);
};

void compare_tri_state(TriPair &p)
{
	check_eq((int)p.cpp->ID, (int)cnc_gauge_td_tricolor_get_id(p.rust), "tri id agrees");
	check_eq(p.cpp->X, cnc_gauge_td_tricolor_get_x(p.rust), "tri x agrees");
	check_eq(p.cpp->Y, cnc_gauge_td_tricolor_get_y(p.rust), "tri y agrees");
	check_eq(p.cpp->Width, cnc_gauge_td_tricolor_get_width(p.rust), "tri width agrees");
	check_eq(p.cpp->Height, cnc_gauge_td_tricolor_get_height(p.rust), "tri height agrees");
	check_eq(p.cpp->MaxValue, cnc_gauge_td_tricolor_get_maximum(p.rust), "tri maximum agrees");
	check_eq(p.cpp->CurValue, cnc_gauge_td_tricolor_get_value(p.rust), "tri value agrees");
	check_eq(p.cpp->RedLimit, cnc_gauge_td_tricolor_get_red(p.rust), "tri red limit agrees");
	check_eq(p.cpp->YellowLimit, cnc_gauge_td_tricolor_get_yellow(p.rust), "tri yellow limit agrees");
	check_eq((int)p.cpp->IsHorizontal, cnc_gauge_td_tricolor_get_horizontal(p.rust), "tri orientation agrees");
	check_eq((int)p.cpp->IsToRepaint, cnc_gauge_td_tricolor_get_to_repaint(p.rust), "tri repaint agrees");
}

int tri_set_red(TriPair &p, int value)
{
	int cpp_ret = p.cpp->Set_Red_Limit(value);
	int rust_ret = cnc_gauge_td_tricolor_set_red(p.rust, value);
	check_eq(cpp_ret, rust_ret, "Set_Red_Limit return agrees");
	compare_tri_state(p);
	return cpp_ret;
}

int tri_set_yellow(TriPair &p, int value)
{
	int cpp_ret = p.cpp->Set_Yellow_Limit(value);
	int rust_ret = cnc_gauge_td_tricolor_set_yellow(p.rust, value);
	check_eq(cpp_ret, rust_ret, "Set_Yellow_Limit return agrees");
	compare_tri_state(p);
	return cpp_ret;
}

Outcome tri_draw(TriPair &p, bool forced)
{
	reset_records();
	Outcome o;
	o.cpp_ret = p.cpp->Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_gauge_td_tricolor_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "tri Draw_Me return agrees");
	check_snapshot_same(o.cpp, o.rust);
	compare_tri_state(p);
	return o;
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 10, 20, 100, 20);
		compare_state(p);
		check_eq(255, (int)p.cpp->MaxValue, "the gauge maximum is 255");
		check_eq(0, (int)p.cpp->CurValue, "the gauge value is 0");
		check_eq(1, (int)p.cpp->HasThumb, "a thumb is built");
		check_eq(1, (int)p.cpp->IsHorizontal, "w > h is horizontal");
		check_eq(1, (int)p.cpp->IsColorized, "the gauge is colorized");
		check_eq(0, (int)p.cpp->ClickDiff, "the click offset starts at 0");
		check_eq(1 | 2 | 4, (int)p.cpp->Flags, "LEFTPRESS|LEFTHELD|LEFTRELEASE");
		check_eq(1, (int)p.cpp->IsSticky, "the control is sticky");
		check_eq(8, cnc_gauge_td_get_thumb_pixels(p.rust), "the TD thumb is 8 pixels");
	}

	std::printf("==> a tall gauge is vertical\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 20, 100);
		compare_state(p);
		check_eq(0, (int)p.cpp->IsHorizontal, "w <= h is vertical");
	}

	std::printf("==> Set_Maximum and Set_Value\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 100, 20);
		check_eq(1, set_maximum(p, 1000), "a new maximum changes");
		check_eq(0, set_maximum(p, 1000), "the same maximum does not change");
		check_eq(1, set_value(p, 300), "300 is inside the 1000 maximum");
		check_eq(300, (int)p.cpp->CurValue, "the value is 300");
		check_eq(1, set_value(p, 5000), "5000 clips to the 1000 maximum");
		check_eq(1000, (int)p.cpp->CurValue, "the clipped value is 1000");
		check_eq(1, set_value(p, -40), "-40 clips to 0");
		check_eq(0, (int)p.cpp->CurValue, "the clipped value is 0");
	}

	std::printf("==> Value_To_Pixel / Pixel_To_Value\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20);
		for (int value = 0; value <= 255; value += 15) {
			int cpp = p.cpp->Value_To_Pixel(value);
			int rust = cnc_gauge_td_value_to_pixel(p.rust, value);
			check_eq(cpp, rust, "Value_To_Pixel agrees");
		}
		check_eq(10, p.cpp->Value_To_Pixel(0), "value 0 is X");
		check_eq(108, p.cpp->Value_To_Pixel(255), "value 255 is X+Width-2");
		for (int pixel = 0; pixel <= 120; pixel += 7) {
			int cpp = p.cpp->Pixel_To_Value(pixel);
			int rust = cnc_gauge_td_pixel_to_value(p.rust, pixel);
			check_eq(cpp, rust, "Pixel_To_Value agrees");
		}
		check_eq(128, p.cpp->Pixel_To_Value(60), "pixel 60 is the half-way value 128");
		check_eq(0, p.cpp->Pixel_To_Value(-100), "a pixel before the gauge is 0");
		check_eq(255, p.cpp->Pixel_To_Value(1000), "a pixel after the gauge is 255");
	}

	std::printf("==> a forced horizontal draw\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20);
		set_value(p, 255);
		set_seen(true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "the draw renders");
		check_eq(1, o.cpp.hide, "one mouse hide");
		check_eq(1, o.cpp.show, "one mouse show");
		check_eq(2, o.cpp.box_calls, "the body and the thumb");
		check_eq(10, o.cpp.box_x[0], "body x is X");
		check_eq(20, o.cpp.box_y[0], "body y is Y");
		check_eq(100, o.cpp.box_w[0], "body width is Width");
		check_eq(20, o.cpp.box_h[0], "body height is Height");
		check_eq(6, o.cpp.box_style[0], "the body is BOXSTYLE_GREEN_DOWN 6");
		check_eq(106, o.cpp.box_x[1], "the thumb stops at Value_To_Pixel(255)-2");
		check_eq(4, o.cpp.box_w[1], "the thumb is 4 pixels wide");
		check_eq(7, o.cpp.box_style[1], "the thumb is BOXSTYLE_GREEN_RAISED 7");
		check_eq(1, o.cpp.fill_calls, "one colorize fill");
		check_eq(11, o.cpp.fill_x1[0], "fill x1 is X+1");
		check_eq(21, o.cpp.fill_y1[0], "fill y1 is Y+1");
		check_eq(108, o.cpp.fill_x2[0], "fill x2 is the value pixel");
		check_eq(38, o.cpp.fill_y2[0], "fill y2 is Y+Height-2");
		check_eq(167, o.cpp.fill_color[0], "CC_BRIGHT_GREEN is 167");
	}

	std::printf("==> a forced vertical draw\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 20, 100);
		set_value(p, 255);
		set_seen(true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp.fill_calls, "one colorize fill");
		check_eq(11, o.cpp.fill_x1[0], "fill x1 is X+1");
		check_eq(21, o.cpp.fill_y1[0], "fill y1 is Y+1");
		check_eq(28, o.cpp.fill_x2[0], "fill x2 is X+Width-2");
		check_eq(118, o.cpp.fill_y2[0], "fill y2 is the value pixel");
		check_eq(10, o.cpp.box_x[1], "the vertical thumb keeps X");
		check_eq(116, o.cpp.box_y[1], "the vertical thumb stops 2 short");
		check_eq(20, o.cpp.box_w[1], "the vertical thumb spans Width");
		check_eq(4, o.cpp.box_h[1], "the vertical thumb is 4 tall");
	}

	std::printf("==> a clean draw paints nothing\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20);
		draw(p, true);
		Outcome o = draw(p, false);
		check_eq(0, o.cpp_ret, "the clean draw does not render");
		check_eq(0, o.cpp.box_calls, "no box");
		check_eq(0, o.cpp.fill_calls, "no fill");
	}

	std::printf("==> a hidden page skips the mouse bracket\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20);
		set_seen(false);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "the draw still renders");
		check_eq(0, o.cpp.hide, "no mouse hide off SeenBuff");
		check_eq(0, o.cpp.show, "no mouse show off SeenBuff");
		check_eq(2, o.cpp.box_calls, "the boxes are still drawn");
		set_seen(true);
	}

	std::printf("==> a thumbless gauge swallows the input\n");
	{
		case_index++;
		reset_records();
		Pair p(5, 10, 20, 100, 20);
		p.cpp->Use_Thumb(0);
		cnc_gauge_td_use_thumb(p.rust, 0);
		compare_state(p);
		int cpp_key = 0x1234, rust_key = 0x1234;
		Outcome o = action(p, 1, cpp_key, rust_key);
		check_eq(1, o.cpp_ret, "the event is swallowed");
		check_eq(0, cpp_key, "the key is cleared");
		check_eq(0, (int)p.cpp->CurValue, "the value does not move");
	}

	std::printf("==> a left press sets the value\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 10, 20, 100, 20);
		set_value(p, 0);
		draw(p, true);
		set_mouse(60, 25);
		int cpp_key = 0, rust_key = 0;
		Outcome o = action(p, 1, cpp_key, rust_key);
		check_eq(1, o.cpp_ret, "the press is consumed");
		check_eq(128, (int)p.cpp->CurValue, "pixel 60 is value 128");
		check_eq(0, (int)p.cpp->ClickDiff, "the click was outside the thumb");
		check_eq(7 | 0x8000, cpp_key, "the key is ID | KN_BUTTON");
	}

	std::printf("==> a thumb press that does not move swallows the event\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 10, 20, 100, 20);
		set_value(p, 0);
		draw(p, true);
		set_mouse(14, 25);
		int cpp_key = 0x55, rust_key = 0x55;
		Outcome o = action(p, 1, cpp_key, rust_key);
		check_eq(1, o.cpp_ret, "the event is consumed");
		check_eq(0, cpp_key, "the key is cleared to KN_NONE");
		check_eq(0, (int)p.cpp->CurValue, "the value does not move");
		check_eq(4, (int)p.cpp->ClickDiff, "the click offset is 4");
	}

	std::printf("==> a held drag follows the cursor\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 10, 20, 100, 20);
		set_value(p, 0);
		draw(p, true);
		set_mouse(60, 25);
		int cpp_key = 0, rust_key = 0;
		action(p, 1, cpp_key, rust_key);
		check_eq(128, (int)p.cpp->CurValue, "the press lands on 128");
		set_mouse(30, 25);
		int cpp_key2 = 0, rust_key2 = 0;
		Outcome held = action(p, 2, cpp_key2, rust_key2);
		check_eq(1, held.cpp_ret, "the held event is consumed");
		check_eq(49, (int)p.cpp->CurValue, "pixel 30 is value 49");
	}

	std::printf("==> a left release returns the pseudo-key\n");
	{
		case_index++;
		reset_records();
		Pair p(9, 10, 20, 100, 20);
		int cpp_key = 0, rust_key = 0;
		Outcome o = action(p, 4, cpp_key, rust_key);
		check_eq(1, o.cpp_ret, "the release is consumed");
		check_eq(9 | 0x8000, cpp_key, "the key is ID | KN_BUTTON");
		check_eq(1, (int)p.cpp->IsToRepaint, "the gadget flags a repaint");
	}

	std::printf("==> the tri-color constructor and limits\n");
	{
		case_index++;
		reset_records();
		TriPair p(3, 10, 20, 100, 20);
		compare_tri_state(p);
		check_eq(0, (int)p.cpp->RedLimit, "the red limit starts at 0");
		check_eq(0, (int)p.cpp->YellowLimit, "the yellow limit starts at 0");
		check_eq(255, (int)p.cpp->MaxValue, "the tri-color maximum is 255");
		check_eq(0, tri_set_red(p, -1), "-1 is rejected");
		check_eq(0, tri_set_red(p, 255), "255 is rejected");
		check_eq(1, tri_set_red(p, 50), "50 is accepted");
		check_eq(0, tri_set_yellow(p, 255), "255 is rejected");
		check_eq(1, tri_set_yellow(p, 100), "100 is accepted");
	}

	std::printf("==> the tri-color red band\n");
	{
		case_index++;
		reset_records();
		TriPair p(3, 10, 20, 100, 20);
		tri_set_red(p, 50);
		tri_set_yellow(p, 100);
		cnc_gauge_td_tricolor_set_value(p.rust, 30);
		p.cpp->Set_Value(30);
		set_seen(true);
		Outcome o = tri_draw(p, true);
		check_eq(2, o.cpp.box_calls, "the body and the thumb");
		check_eq(6, o.cpp.box_style[0], "the body is GREEN_DOWN");
		check_eq(7, o.cpp.box_style[1], "the thumb is GREEN_RAISED");
		check_eq(1, o.cpp.fill_calls, "one pink band");
		check_eq(6, o.cpp.fill_color[0], "the band is PINK 6");
		check_eq(21, o.cpp.fill_x2[0], "value 30 maps to pixel 21");
	}

	std::printf("==> the tri-color yellow band\n");
	{
		case_index++;
		reset_records();
		TriPair p(3, 10, 20, 100, 20);
		tri_set_red(p, 50);
		tri_set_yellow(p, 100);
		cnc_gauge_td_tricolor_set_value(p.rust, 75);
		p.cpp->Set_Value(75);
		set_seen(true);
		Outcome o = tri_draw(p, true);
		check_eq(2, o.cpp.fill_calls, "pink and yellow");
		check_eq(6, o.cpp.fill_color[0], "the first is PINK 6");
		check_eq(5, o.cpp.fill_color[1], "the second is YELLOW 5");
		check_eq(11, o.cpp.fill_x1[0], "the pink band starts at X+1");
		check_eq(29, o.cpp.fill_x2[0], "red limit 50 maps to 29");
		check_eq(29, o.cpp.fill_x1[1], "the yellow band starts at the red pixel");
		check_eq(39, o.cpp.fill_x2[1], "value 75 maps to 39");
		check_eq(39, o.cpp.box_x[1], "the thumb sits at the value pixel");
	}

	std::printf("==> the tri-color green band\n");
	{
		case_index++;
		reset_records();
		TriPair p(3, 10, 20, 100, 20);
		tri_set_red(p, 50);
		tri_set_yellow(p, 100);
		cnc_gauge_td_tricolor_set_value(p.rust, 200);
		p.cpp->Set_Value(200);
		set_seen(true);
		Outcome o = tri_draw(p, true);
		check_eq(3, o.cpp.fill_calls, "pink, yellow and green");
		check_eq(6, o.cpp.fill_color[0], "the first is PINK 6");
		check_eq(5, o.cpp.fill_color[1], "the second is YELLOW 5");
		check_eq(3, o.cpp.fill_color[2], "the third is GREEN 3");
		check_eq(48, o.cpp.fill_x1[2], "the green band starts at the yellow pixel");
		check_eq(87, o.cpp.fill_x2[2], "value 200 maps to 87");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
