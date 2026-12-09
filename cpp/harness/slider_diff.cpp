// Differential harness for the Red Alert `SliderClass`.
//
// The C++ side is the shipped `SLIDER.CPP` over the closure stub; the Rust
// side is `rust/cnc_slider`. Both are driven with the same inputs, and both
// record what they asked the display layer to paint. Every recorded value is
// checked against the shipped arithmetic and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/slider/sliderstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#include <stdint.h>
#include <stddef.h>
#include <cstdio>
#include <cstring>

#define protected public
#define private public
#include "slider.h"
#undef private
#undef protected

// --- the C++ recorder (defined in sliderstub.cpp) -------------------------

struct CNC_Slider_Record {
	int HideCalls;
	int HideX1[8];
	int HideY1[8];
	int HideX2[8];
	int HideY2[8];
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

	int MouseX;
	int MouseY;
};

extern "C" const CNC_Slider_Record *CNC_Slider_Record_Get(void);
extern "C" void CNC_Slider_Record_Reset(void);
extern "C" void CNC_Slider_Set_Mouse(int x, int y);

// --- the Rust recorder (`DrawRecord`) -------------------------------------

struct RustDrawRecord {
	int32_t HideCalls;
	int32_t HideX1[8];
	int32_t HideY1[8];
	int32_t HideX2[8];
	int32_t HideY2[8];
	int32_t ShowCalls;

	int32_t BoxCalls;
	int32_t BoxX[8];
	int32_t BoxY[8];
	int32_t BoxW[8];
	int32_t BoxH[8];
	int32_t BoxStyle[8];
	int32_t BoxFilled[8];

	int32_t FillCalls;
	int32_t FillX1[8];
	int32_t FillY1[8];
	int32_t FillX2[8];
	int32_t FillY2[8];
	int32_t FillColor[8];

	int32_t MouseX;
	int32_t MouseY;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_slider_create(uint32_t id, int x, int y, int w, int h, int belong_to_list);
void cnc_slider_destroy(void *slider);
int cnc_slider_draw_me(void *slider, int forced);
void cnc_slider_set_thumb_size(void *slider, int value);
int cnc_slider_set_maximum(void *slider, int value);
int cnc_slider_set_value(void *slider, int value);
int cnc_slider_bump(void *slider, int up);
int cnc_slider_step(void *slider, int up);
int cnc_slider_action(void *slider, uint32_t flags, uint32_t *key);
int cnc_slider_peer_to_peer(void *slider, uint32_t flags, int which);
int cnc_slider_get_maximum(void *slider);
int cnc_slider_get_value(void *slider);
int cnc_slider_get_thumb(void *slider);
int cnc_slider_get_thumb_size(void *slider);
int cnc_slider_get_thumb_start(void *slider);
int cnc_slider_get_horizontal(void *slider);
int cnc_slider_get_belongs(void *slider);
int cnc_slider_get_colorized(void *slider);
int cnc_slider_get_to_repaint(void *slider);
int cnc_slider_get_x(void *slider);
int cnc_slider_get_y(void *slider);
int cnc_slider_get_width(void *slider);
int cnc_slider_get_height(void *slider);
int cnc_slider_get_gadget(void *slider, int plus,
	uint32_t *out_id, int *out_x, int *out_y, int *out_width, int *out_height,
	size_t *out_shape, int *out_peer_calls, int *out_add_calls, int *out_redraw_calls);
void cnc_slider_draw_reset(void);
void cnc_slider_set_mouse(int x, int y);
const RustDrawRecord *cnc_slider_draw_record(void);
void *cnc_slider_stuck_on(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct DrawSnapshot {
	int hide, show;
	int hide_x1[8], hide_y1[8], hide_x2[8], hide_y2[8];
	int box_calls;
	int box_x[8], box_y[8], box_w[8], box_h[8], box_style[8], box_filled[8];
	int fill_calls;
	int fill_x1[8], fill_y1[8], fill_x2[8], fill_y2[8], fill_color[8];
};

DrawSnapshot from_cpp(void)
{
	const CNC_Slider_Record *r = CNC_Slider_Record_Get();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	for (int i = 0; i < 8; i++) {
		s.hide_x1[i] = r->HideX1[i];
		s.hide_y1[i] = r->HideY1[i];
		s.hide_x2[i] = r->HideX2[i];
		s.hide_y2[i] = r->HideY2[i];
	}
	s.box_calls = r->BoxCalls;
	for (int i = 0; i < 8; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
	}
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 8; i++) {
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
	const RustDrawRecord *r = cnc_slider_draw_record();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	for (int i = 0; i < 8; i++) {
		s.hide_x1[i] = r->HideX1[i];
		s.hide_y1[i] = r->HideY1[i];
		s.hide_x2[i] = r->HideX2[i];
		s.hide_y2[i] = r->HideY2[i];
	}
	s.box_calls = r->BoxCalls;
	for (int i = 0; i < 8; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
	}
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 8; i++) {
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

void check_ptr_same(bool cpp_present, bool rust_present, const char *what)
{
	checks++;
	if (cpp_present != rust_present) {
		failures++;
		std::printf("FAIL case %d: %s (C++ %d, Rust %d)\n",
			case_index, what, cpp_present ? 1 : 0, rust_present ? 1 : 0);
	}
}

void check_snapshot_same(const DrawSnapshot &cpp, const DrawSnapshot &rust)
{
	check_eq(cpp.hide, rust.hide, "Hide calls agree");
	check_eq(cpp.show, rust.show, "Show calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(cpp.hide_x1[i], rust.hide_x1[i], "Hide x1 agrees");
		check_eq(cpp.hide_y1[i], rust.hide_y1[i], "Hide y1 agrees");
		check_eq(cpp.hide_x2[i], rust.hide_x2[i], "Hide x2 agrees");
		check_eq(cpp.hide_y2[i], rust.hide_y2[i], "Hide y2 agrees");
	}
	check_eq(cpp.box_calls, rust.box_calls, "Draw_Box calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(cpp.box_x[i], rust.box_x[i], "Box x agrees");
		check_eq(cpp.box_y[i], rust.box_y[i], "Box y agrees");
		check_eq(cpp.box_w[i], rust.box_w[i], "Box width agrees");
		check_eq(cpp.box_h[i], rust.box_h[i], "Box height agrees");
		check_eq(cpp.box_style[i], rust.box_style[i], "Box style agrees");
		check_eq(cpp.box_filled[i], rust.box_filled[i], "Box filled agrees");
	}
	check_eq(cpp.fill_calls, rust.fill_calls, "Fill_Rect calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(cpp.fill_x1[i], rust.fill_x1[i], "Fill x1 agrees");
		check_eq(cpp.fill_y1[i], rust.fill_y1[i], "Fill y1 agrees");
		check_eq(cpp.fill_x2[i], rust.fill_x2[i], "Fill x2 agrees");
		check_eq(cpp.fill_y2[i], rust.fill_y2[i], "Fill y2 agrees");
		check_eq(cpp.fill_color[i], rust.fill_color[i], "Fill color agrees");
	}
}

struct Pair {
	SliderClass cpp;
	void *rust;
	explicit Pair(int id, int x, int y, int w, int h, int belong) :
		cpp((unsigned)id, x, y, w, h, belong),
		rust(cnc_slider_create((uint32_t)id, x, y, w, h, belong))
	{}
	~Pair() { cnc_slider_destroy(rust); }
};

void check_slider_state(Pair &p, const char *when)
{
	check_eq(p.cpp.MaxValue, cnc_slider_get_maximum(p.rust), "maximum agrees");
	check_eq(p.cpp.CurValue, cnc_slider_get_value(p.rust), "value agrees");
	check_eq(p.cpp.Thumb, cnc_slider_get_thumb(p.rust), "thumb agrees");
	check_eq(p.cpp.ThumbSize, cnc_slider_get_thumb_size(p.rust), "thumb size agrees");
	check_eq(p.cpp.ThumbStart, cnc_slider_get_thumb_start(p.rust), "thumb start agrees");
	check_eq((int)p.cpp.IsHorizontal, cnc_slider_get_horizontal(p.rust), "orientation agrees");
	check_eq((int)p.cpp.BelongToList, cnc_slider_get_belongs(p.rust), "list flag agrees");
	check_eq((int)p.cpp.IsColorized, cnc_slider_get_colorized(p.rust), "colorize flag agrees");
	check_eq((int)p.cpp.IsToRepaint, cnc_slider_get_to_repaint(p.rust), "repaint flag agrees");
	check_eq(p.cpp.X, cnc_slider_get_x(p.rust), "x agrees");
	check_eq(p.cpp.Y, cnc_slider_get_y(p.rust), "y agrees");
	check_eq(p.cpp.Width, cnc_slider_get_width(p.rust), "width agrees");
	check_eq(p.cpp.Height, cnc_slider_get_height(p.rust), "height agrees");
	(void)when;
}

void check_gadget(Pair &p, bool plus, const char *what)
{
	ShapeButtonClass *g = plus ? p.cpp.PlusGadget : p.cpp.MinusGadget;
	uint32_t id = 0;
	int x = 0, y = 0, w = 0, h = 0, peer = 0, add = 0, redraw = 0;
	size_t shape = 0;
	int present = cnc_slider_get_gadget(p.rust, plus ? 1 : 0,
		&id, &x, &y, &w, &h, &shape, &peer, &add, &redraw);
	check_ptr_same(g != 0, present != 0, what);
	if (g == 0 || present == 0) {
		return;
	}
	check_eq((int)g->ID, (int)id, "gadget id agrees");
	check_eq(g->X, x, "gadget x agrees");
	check_eq(g->Y, y, "gadget y agrees");
	check_eq(g->Width, w, "gadget width agrees");
	check_eq(g->Height, h, "gadget height agrees");
	check_eq((int)(size_t)g->ShapeData, (int)shape, "gadget shape token agrees");
	check_eq(g->PeerCount, peer, "gadget peer calls agree");
	check_eq(g->AddCount, add, "gadget add calls agree");
	check_eq(g->RedrawCount, redraw, "gadget redraw calls agree");
}

void set_mouse_both(int x, int y)
{
	CNC_Slider_Set_Mouse(x, y);
	cnc_slider_set_mouse(x, y);
}

struct DrawOutcome {
	int cpp_ret, rust_ret;
	DrawSnapshot cpp, rust;
};

DrawOutcome draw_both(Pair &p, bool forced)
{
	CNC_Slider_Record_Reset();
	cnc_slider_draw_reset();
	DrawOutcome o;
	o.cpp_ret = p.cpp.Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_slider_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(o.cpp, o.rust);
	return o;
}

struct ActionResult {
	int cpp_ret, rust_ret;
	unsigned cpp_key, rust_key;
};

ActionResult action_both(Pair &p, unsigned flags)
{
	unsigned cpp_key = 0xFFFFFFFFu;
	unsigned rust_key = 0xFFFFFFFFu;
	ActionResult r;
	r.cpp_ret = p.cpp.Action(flags, *reinterpret_cast<KeyNumType *>(&cpp_key));
	r.rust_ret = cnc_slider_action(p.rust, flags, &rust_key);
	r.cpp_key = cpp_key;
	r.rust_key = rust_key;
	check_eq(r.cpp_ret, r.rust_ret, "Action return value agrees");
	check_eq((int)r.cpp_key, (int)r.rust_key, "Action key agrees");
	return r;
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor, list slider\n");
	{
		case_index++;
		Pair p(7, 10, 20, 100, 20, 1);
		check_eq(255, p.cpp.MaxValue, "gauge maximum starts at 255");
		check_eq(0, p.cpp.CurValue, "gauge value starts at 0");
		check_eq(1, p.cpp.Thumb, "thumb starts at 1");
		check_eq(4, p.cpp.ThumbSize, "the default thumb floor is 4");
		check_eq(0, p.cpp.ThumbStart, "the thumb starts at offset 0");
		check_eq(1, (int)p.cpp.IsHorizontal, "a wide slider is horizontal");
		check_eq(1, (int)p.cpp.BelongToList, "the list flag is set");
		check_eq(0, (int)p.cpp.IsColorized, "sliders clear colorization");
		check_eq(10, p.cpp.X, "x");
		check_eq(20, p.cpp.Y, "y");
		check_eq(100, p.cpp.Width, "width");
		check_eq(20, p.cpp.Height, "height");
		check_ptr_same(p.cpp.PlusGadget != 0, false, "a list slider has no plus button");
		check_ptr_same(p.cpp.MinusGadget != 0, false, "a list slider has no minus button");
		check_slider_state(p, "constructor");
	}

	std::printf("==> the shipped constructor, peer buttons\n");
	{
		case_index++;
		Pair p(3, 30, 40, 60, 20, 0);
		check_slider_state(p, "constructor");
		check_gadget(p, true, "the plus button agrees");
		check_gadget(p, false, "the minus button agrees");
		check_eq(92, p.cpp.PlusGadget->X, "plus sits at X+Width+2");
		check_eq(24, p.cpp.MinusGadget->X, "minus sits at X-6");
		check_eq(0xddb13f65, (int)(size_t)p.cpp.PlusGadget->ShapeData, "plus shape token");
		check_eq(0xb02b1a3d, (int)(size_t)p.cpp.MinusGadget->ShapeData, "minus shape token");
		check_eq(1, p.cpp.PlusGadget->PeerCount, "one peer link on plus");
		check_eq(1, p.cpp.PlusGadget->AddCount, "one list add on plus");
		check_eq(1, p.cpp.PlusGadget->RedrawCount, "one redraw flag on plus");
		check_eq(1, p.cpp.MinusGadget->PeerCount, "one peer link on minus");
		check_eq(1, p.cpp.MinusGadget->AddCount, "one list add on minus");
		check_eq(1, p.cpp.MinusGadget->RedrawCount, "one redraw flag on minus");
	}

	std::printf("==> the vertical slider recomputes from the height\n");
	{
		case_index++;
		Pair p(1, 10, 20, 20, 100, 1);
		check_eq(0, (int)p.cpp.IsHorizontal, "a tall slider is vertical");
		check_eq(4, p.cpp.ThumbSize, "the vertical thumb floor is 4");
		check_eq(0, p.cpp.ThumbStart, "the vertical thumb starts at 0");
		check_slider_state(p, "vertical constructor");
	}

	std::printf("==> maximum, thumb size and value re-derive the thumb\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 20, 1);
		check_eq(1, p.cpp.Set_Maximum(100), "a changed maximum answers true");
		check_eq(0, p.cpp.Set_Maximum(100), "an unchanged maximum answers false");
		p.cpp.Set_Thumb_Size(25);
		cnc_slider_set_maximum(p.rust, 100);
		check_eq(0, cnc_slider_set_maximum(p.rust, 100), "Rust unchanged maximum answers false");
		cnc_slider_set_thumb_size(p.rust, 25);
		check_slider_state(p, "set maximum/thumb");
		check_eq(25, p.cpp.ThumbSize, "the thumb is 25 of 100 over 100 pixels");
		check_eq(0, p.cpp.ThumbStart, "the thumb starts at 0");

		check_eq(1, p.cpp.Set_Value(80), "a changed value answers true");
		check_eq(1, cnc_slider_set_value(p.rust, 80), "Rust changed value answers true");
		check_eq(75, p.cpp.CurValue, "Set_Value clamps to MaxValue-Thumb");
		check_eq(75, p.cpp.ThumbStart, "the thumb follows the clamped value");
		check_slider_state(p, "set value");
	}

	std::printf("==> Bump moves by the thumb and Step by one value\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 20, 1);
		p.cpp.Set_Maximum(100);
		p.cpp.Set_Thumb_Size(25);
		p.cpp.Set_Value(75);
		cnc_slider_set_maximum(p.rust, 100);
		cnc_slider_set_thumb_size(p.rust, 25);
		cnc_slider_set_value(p.rust, 75);
		check_slider_state(p, "setup");

		int cr = p.cpp.Bump(0);
		int rr = cnc_slider_bump(p.rust, 0);
		check_eq(cr, rr, "Bump-down return agrees");
		check_eq(0, cr, "a clamp at the top is unchanged");
		check_eq(75, p.cpp.CurValue, "Bump-down clamps back to 75");
		check_slider_state(p, "bump down");

		cr = p.cpp.Bump(1);
		rr = cnc_slider_bump(p.rust, 1);
		check_eq(cr, rr, "Bump-up return agrees");
		check_eq(1, cr, "Bump-up moves");
		check_eq(50, p.cpp.CurValue, "Bump-up subtracts the thumb");
		check_slider_state(p, "bump up");

		cr = p.cpp.Step(0);
		rr = cnc_slider_step(p.rust, 0);
		check_eq(cr, rr, "Step-down return agrees");
		check_eq(51, p.cpp.CurValue, "Step-down adds one");
		check_slider_state(p, "step down");

		cr = p.cpp.Step(1);
		rr = cnc_slider_step(p.rust, 1);
		check_eq(cr, rr, "Step-up return agrees");
		check_eq(50, p.cpp.CurValue, "Step-up subtracts one");
		check_slider_state(p, "step up");
	}

	std::printf("==> the list slider draws its body and thumb\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 20, 1);
		DrawOutcome o = draw_both(p, true);
		check_eq(1, o.cpp_ret, "the forced draw renders");
		check_eq(1, o.cpp.hide, "one conditional hide");
		check_eq(10, o.cpp.hide_x1[0], "hide x1");
		check_eq(20, o.cpp.hide_y1[0], "hide y1");
		check_eq(110, o.cpp.hide_x2[0], "hide x2 is X+Width");
		check_eq(40, o.cpp.hide_y2[0], "hide y2 is Y+Height");
		check_eq(1, o.cpp.show, "one conditional show");
		check_eq(2, o.cpp.box_calls, "the body and the thumb");
		check_eq(10, o.cpp.box_x[0], "body x");
		check_eq(20, o.cpp.box_y[0], "body y");
		check_eq(100, o.cpp.box_w[0], "body width");
		check_eq(20, o.cpp.box_h[0], "body height");
		check_eq(0, o.cpp.box_style[0], "the body is BOXSTYLE_DOWN");
		check_eq(1, o.cpp.box_filled[0], "the body is filled");
		check_eq(10, o.cpp.box_x[1], "thumb x is X+ThumbStart");
		check_eq(20, o.cpp.box_y[1], "thumb y");
		check_eq(4, o.cpp.box_w[1], "thumb width is ThumbSize");
		check_eq(20, o.cpp.box_h[1], "thumb height");
		check_eq(1, o.cpp.box_style[1], "the thumb is BOXSTYLE_RAISED");
		check_eq(1, o.cpp.box_filled[1], "the thumb is filled");
		check_eq(0, o.cpp.fill_calls, "the slider is not colorized");
		check_eq(0, (int)p.cpp.IsToRepaint, "the draw clears the repaint flag");
	}

	std::printf("==> the non-list slider draws through the gauge body\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 20, 0);
		DrawOutcome o = draw_both(p, true);
		check_eq(1, o.cpp_ret, "the forced draw renders");
		check_eq(2, o.cpp.box_calls, "the gauge body and the slider thumb");
		check_eq(0, o.cpp.box_style[0], "the gauge body is BOXSTYLE_DOWN");
		check_eq(1, o.cpp.box_style[1], "the thumb is BOXSTYLE_RAISED");
		check_eq(4, o.cpp.box_w[1], "the thumb is ThumbSize wide");
		check_eq(0, o.cpp.fill_calls, "the slider cleared IsColorized");
	}

	std::printf("==> the vertical draw uses ThumbStart on the y axis\n");
	{
		case_index++;
		Pair p(1, 10, 20, 20, 100, 1);
		p.cpp.Set_Maximum(100);
		p.cpp.Set_Thumb_Size(20);
		p.cpp.Set_Value(40);
		cnc_slider_set_maximum(p.rust, 100);
		cnc_slider_set_thumb_size(p.rust, 20);
		cnc_slider_set_value(p.rust, 40);
		check_slider_state(p, "vertical setup");
		DrawOutcome o = draw_both(p, true);
		check_eq(10, o.cpp.box_x[1], "the vertical thumb keeps X");
		check_eq(60, o.cpp.box_y[1], "the vertical thumb is Y+ThumbStart");
		check_eq(20, o.cpp.box_w[1], "the vertical thumb spans the width");
		check_eq(20, o.cpp.box_h[1], "the vertical thumb is ThumbSize tall");
	}

	std::printf("==> a left press outside the thumb bumps and swallows the key\n");
	{
		case_index++;
		Pair p(7, 10, 10, 100, 20, 1);
		CNC_Slider_Record_Reset();
		cnc_slider_draw_reset();
		set_mouse_both(5, 0);
		ActionResult a = action_both(p, 1);
		check_eq(1, a.cpp_ret, "the press is consumed");
		check_eq(0, (int)a.cpp_key, "the key is KN_NONE");
		check_eq(0, p.cpp.CurValue, "the low-end bump stays at 0");
		check_ptr_same(p.cpp.StuckOn != 0, cnc_slider_stuck_on() != nullptr,
			"an outside press never sticks");
		check_slider_state(p, "outside press left");

		set_mouse_both(50, 0);
		a = action_both(p, 1);
		check_eq(1, a.cpp_ret, "the right press is consumed");
		check_eq(0, (int)a.cpp_key, "the right key is KN_NONE");
		check_eq(1, p.cpp.CurValue, "the right bump adds one thumb");
		check_ptr_same(p.cpp.StuckOn != 0, cnc_slider_stuck_on() != nullptr,
			"the right press never sticks either");
		check_slider_state(p, "outside press right");
	}

	std::printf("==> a press on the thumb sticks, drags and releases\n");
	{
		case_index++;
		Pair p(7, 10, 10, 100, 20, 1);
		CNC_Slider_Record_Reset();
		cnc_slider_draw_reset();
		set_mouse_both(13, 0);
		ActionResult a = action_both(p, 1);
		check_eq(1, a.cpp_ret, "the thumb press is consumed");
		check_eq(0, (int)a.cpp_key, "a same-value press swallows the key");
		check_eq(0, p.cpp.CurValue, "the value is unchanged");
		check_ptr_same(p.cpp.StuckOn != 0, cnc_slider_stuck_on() != nullptr,
			"the thumb press sticks");
		check_slider_state(p, "thumb press");

		set_mouse_both(40, 0);
		a = action_both(p, 2);
		check_eq(1, a.cpp_ret, "the held drag is consumed");
		check_eq(7 | 0x8000, (int)a.cpp_key, "the held drag returns the gadget id");
		check_eq(68, p.cpp.CurValue, "Pixel_To_Value at pixel 37 of 98");
		check_eq(27, p.cpp.ThumbStart, "the thumb follows the drag");
		check_eq(1, (int)p.cpp.IsToRepaint, "the drag flags a repaint");
		check_slider_state(p, "thumb drag");

		a = action_both(p, 4);
		check_eq(1, a.cpp_ret, "the release is consumed");
		check_eq(7 | 0x8000, (int)a.cpp_key, "the release returns the gadget id");
		check_ptr_same(p.cpp.StuckOn != 0, cnc_slider_stuck_on() != nullptr,
			"the release clears the sticky gadget");
		check_slider_state(p, "thumb release");
	}

	std::printf("==> Peer_To_Peer steps the plus and minus buttons\n");
	{
		case_index++;
		Pair p(7, 10, 10, 100, 20, 0);
		p.cpp.Set_Maximum(100);
		p.cpp.Set_Thumb_Size(10);
		p.cpp.Set_Value(50);
		cnc_slider_set_maximum(p.rust, 100);
		cnc_slider_set_thumb_size(p.rust, 10);
		cnc_slider_set_value(p.rust, 50);
		check_slider_state(p, "peer setup");

		KeyNumType key = KN_NONE;
		p.cpp.Peer_To_Peer(4, key, *p.cpp.PlusGadget);
		cnc_slider_peer_to_peer(p.rust, 4, 1);
		check_eq(51, p.cpp.CurValue, "the plus button steps up");
		check_slider_state(p, "peer plus");

		p.cpp.Peer_To_Peer(4, key, *p.cpp.MinusGadget);
		cnc_slider_peer_to_peer(p.rust, 4, 2);
		check_eq(50, p.cpp.CurValue, "the minus button steps down");
		check_slider_state(p, "peer minus");

		p.cpp.Peer_To_Peer(1, key, *p.cpp.PlusGadget);
		cnc_slider_peer_to_peer(p.rust, 1, 1);
		check_eq(50, p.cpp.CurValue, "only a release steps");
		check_slider_state(p, "peer press");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
