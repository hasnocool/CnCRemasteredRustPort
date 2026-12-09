// Differential harness for the Tiberian Dawn `SliderClass`.
//
// The C++ side is the shipped `SliderClass` over the closure stub
// (`sliderstub.h` bodies verbatim from `GAUGE.CPP`/`CONTROL.CPP`/`GADGET.CPP`,
// `sliderstub.cpp` translated with the module); the Rust side is
// `rust/cnc_slider_td`. Both are driven with the same inputs, and both record
// what they asked the gadget/display closure to do. Every recorded value is
// checked against the shipped arithmetic and against the other side.

#define protected public
#define private public
#include "slider.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in sliderstub.cpp) --------------------------

struct CNC_Slider_Record {
	int RetrieveCalls;
	int RetrieveName[4];

	int GadgetCalls;
	int GadgetID[4];
	int GadgetX[4];
	int GadgetY[4];
	int GadgetHasShape[4];

	int AddCalls;
	int AddX[4];
	int AddFromID[4];

	int MakePeerCalls;
	int MakePeerID[4];
	int MakePeerX[4];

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
	int FillX1[4];
	int FillY1[4];
	int FillX2[4];
	int FillY2[4];
	int FillColor[4];
};

extern "C" const CNC_Slider_Record *CNC_Slider_Record_Get(void);
extern "C" void CNC_Slider_Record_Reset(void);
extern "C" void CNC_Slider_Mouse_Set(int x, int y);
extern "C" void CNC_Slider_Logic_Page_Set(int seen);

// --- the Rust recorder (`SliderRecord`) ------------------------------------

struct RustSliderRecord {
	int32_t RetrieveCalls;
	int32_t RetrieveName[4];

	int32_t GadgetCalls;
	int32_t GadgetID[4];
	int32_t GadgetX[4];
	int32_t GadgetY[4];
	int32_t GadgetHasShape[4];

	int32_t AddCalls;
	int32_t AddX[4];
	int32_t AddFromID[4];

	int32_t MakePeerCalls;
	int32_t MakePeerID[4];
	int32_t MakePeerX[4];

	int32_t HideCalls;
	int32_t ShowCalls;

	int32_t BoxCalls;
	int32_t BoxX[8];
	int32_t BoxY[8];
	int32_t BoxW[8];
	int32_t BoxH[8];
	int32_t BoxStyle[8];
	int32_t BoxFilled[8];

	int32_t FillCalls;
	int32_t FillX1[4];
	int32_t FillY1[4];
	int32_t FillX2[4];
	int32_t FillY2[4];
	int32_t FillColor[4];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_slider_td_create(uint32_t id, int x, int y, int w, int h, int belong);
void cnc_slider_td_destroy(void *slider);
int cnc_slider_td_set_maximum(void *slider, int value);
int cnc_slider_td_set_value(void *slider, int value);
void cnc_slider_td_set_thumb_size(void *slider, int value);
int cnc_slider_td_bump(void *slider, int up);
int cnc_slider_td_step(void *slider, int up);
int cnc_slider_td_action(void *slider, unsigned flags, int *key);
int cnc_slider_td_draw_me(void *slider, int forced);
int cnc_slider_td_peer_to_peer(void *slider, unsigned flags, int *key, void *whom);
int cnc_slider_td_get_value(void *slider);
int cnc_slider_td_get_maximum(void *slider);
int cnc_slider_td_get_thumb(void *slider);
int cnc_slider_td_get_thumb_size(void *slider);
int cnc_slider_td_get_thumb_start(void *slider);
int cnc_slider_td_get_horizontal(void *slider);
int cnc_slider_td_get_colorized(void *slider);
void cnc_slider_td_set_colorized(void *slider, int on);
int cnc_slider_td_get_has_thumb(void *slider);
int cnc_slider_td_get_belong(void *slider);
int cnc_slider_td_get_to_repaint(void *slider);
uint32_t cnc_slider_td_get_id(void *slider);
int cnc_slider_td_get_x(void *slider);
int cnc_slider_td_get_y(void *slider);
int cnc_slider_td_get_width(void *slider);
int cnc_slider_td_get_height(void *slider);
void *cnc_slider_td_plus_gadget(void *slider);
void *cnc_slider_td_minus_gadget(void *slider);
int cnc_slider_td_gadget_x(void *gadget);
int cnc_slider_td_gadget_to_repaint(void *gadget);
int cnc_slider_td_plus_peer_ok(void *slider);
int cnc_slider_td_minus_peer_ok(void *slider);
const RustSliderRecord *cnc_slider_td_record(void);
void cnc_slider_td_record_reset(void);
void cnc_slider_td_set_mouse(int x, int y);
void cnc_slider_td_set_seen_page(int on);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct Snapshot {
	int retrieve_calls;
	int retrieve_name[4];

	int gadget_calls;
	int gadget_id[4];
	int gadget_x[4];
	int gadget_y[4];
	int gadget_has_shape[4];

	int add_calls;
	int add_x[4];
	int add_from_id[4];

	int make_peer_calls;
	int make_peer_id[4];
	int make_peer_x[4];

	int hide, show;

	int box_calls;
	int box_x[8], box_y[8], box_w[8], box_h[8], box_style[8], box_filled[8];

	int fill_calls;
	int fill_x1[4], fill_y1[4], fill_x2[4], fill_y2[4], fill_color[4];
};

Snapshot from_cpp(void)
{
	const CNC_Slider_Record *r = CNC_Slider_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.retrieve_calls = r->RetrieveCalls;
	s.gadget_calls = r->GadgetCalls;
	s.add_calls = r->AddCalls;
	s.make_peer_calls = r->MakePeerCalls;
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	s.box_calls = r->BoxCalls;
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 4; i++) {
		s.retrieve_name[i] = r->RetrieveName[i];
		s.gadget_id[i] = r->GadgetID[i];
		s.gadget_x[i] = r->GadgetX[i];
		s.gadget_y[i] = r->GadgetY[i];
		s.gadget_has_shape[i] = r->GadgetHasShape[i];
		s.add_x[i] = r->AddX[i];
		s.add_from_id[i] = r->AddFromID[i];
		s.make_peer_id[i] = r->MakePeerID[i];
		s.make_peer_x[i] = r->MakePeerX[i];
		s.fill_x1[i] = r->FillX1[i];
		s.fill_y1[i] = r->FillY1[i];
		s.fill_x2[i] = r->FillX2[i];
		s.fill_y2[i] = r->FillY2[i];
		s.fill_color[i] = r->FillColor[i];
	}
	for (int i = 0; i < 8; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
	}
	return s;
}

Snapshot from_rust(void)
{
	const RustSliderRecord *r = cnc_slider_td_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.retrieve_calls = r->RetrieveCalls;
	s.gadget_calls = r->GadgetCalls;
	s.add_calls = r->AddCalls;
	s.make_peer_calls = r->MakePeerCalls;
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	s.box_calls = r->BoxCalls;
	s.fill_calls = r->FillCalls;
	for (int i = 0; i < 4; i++) {
		s.retrieve_name[i] = r->RetrieveName[i];
		s.gadget_id[i] = r->GadgetID[i];
		s.gadget_x[i] = r->GadgetX[i];
		s.gadget_y[i] = r->GadgetY[i];
		s.gadget_has_shape[i] = r->GadgetHasShape[i];
		s.add_x[i] = r->AddX[i];
		s.add_from_id[i] = r->AddFromID[i];
		s.make_peer_id[i] = r->MakePeerID[i];
		s.make_peer_x[i] = r->MakePeerX[i];
		s.fill_x1[i] = r->FillX1[i];
		s.fill_y1[i] = r->FillY1[i];
		s.fill_x2[i] = r->FillX2[i];
		s.fill_y2[i] = r->FillY2[i];
		s.fill_color[i] = r->FillColor[i];
	}
	for (int i = 0; i < 8; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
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

void check_snapshot_same(const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.retrieve_calls, rust.retrieve_calls, "retrieve calls agree");
	check_eq(cpp.gadget_calls, rust.gadget_calls, "gadget-built calls agree");
	check_eq(cpp.add_calls, rust.add_calls, "gadget-list additions agree");
	check_eq(cpp.make_peer_calls, rust.make_peer_calls, "peer assignments agree");
	check_eq(cpp.hide, rust.hide, "Conditional_Hide_Mouse calls agree");
	check_eq(cpp.show, rust.show, "Conditional_Show_Mouse calls agree");
	check_eq(cpp.box_calls, rust.box_calls, "Draw_Box calls agree");
	check_eq(cpp.fill_calls, rust.fill_calls, "Fill_Rect calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.retrieve_name[i], rust.retrieve_name[i], "retrieved shape name agrees");
		check_eq(cpp.gadget_id[i], rust.gadget_id[i], "gadget id agrees");
		check_eq(cpp.gadget_x[i], rust.gadget_x[i], "gadget x agrees");
		check_eq(cpp.gadget_y[i], rust.gadget_y[i], "gadget y agrees");
		check_eq(cpp.gadget_has_shape[i], rust.gadget_has_shape[i], "gadget shape agrees");
		check_eq(cpp.add_x[i], rust.add_x[i], "added gadget x agrees");
		check_eq(cpp.add_from_id[i], rust.add_from_id[i], "list owner id agrees");
		check_eq(cpp.make_peer_id[i], rust.make_peer_id[i], "peer id agrees");
		check_eq(cpp.make_peer_x[i], rust.make_peer_x[i], "peer x agrees");
		check_eq(cpp.fill_x1[i], rust.fill_x1[i], "Fill_Rect x1 agrees");
		check_eq(cpp.fill_y1[i], rust.fill_y1[i], "Fill_Rect y1 agrees");
		check_eq(cpp.fill_x2[i], rust.fill_x2[i], "Fill_Rect x2 agrees");
		check_eq(cpp.fill_y2[i], rust.fill_y2[i], "Fill_Rect y2 agrees");
		check_eq(cpp.fill_color[i], rust.fill_color[i], "Fill_Rect color agrees");
	}
	for (int i = 0; i < 8; i++) {
		check_eq(cpp.box_x[i], rust.box_x[i], "Draw_Box x agrees");
		check_eq(cpp.box_y[i], rust.box_y[i], "Draw_Box y agrees");
		check_eq(cpp.box_w[i], rust.box_w[i], "Draw_Box width agrees");
		check_eq(cpp.box_h[i], rust.box_h[i], "Draw_Box height agrees");
		check_eq(cpp.box_style[i], rust.box_style[i], "Draw_Box style agrees");
		check_eq(cpp.box_filled[i], rust.box_filled[i], "Draw_Box filled agrees");
	}
}

struct Pair {
	SliderClass cpp;
	void *rust;

	Pair(uint32_t id, int x, int y, int w, int h, bool belong)
		: cpp(id, x, y, w, h, belong ? 1 : 0),
		  rust(cnc_slider_td_create(id, x, y, w, h, belong ? 1 : 0)) {}

	~Pair() { cnc_slider_td_destroy(rust); }

	private:
	Pair(const Pair &);
	Pair &operator=(const Pair &);
};

void compare_state(Pair &p, const char *stage)
{
	(void)stage;
	check_eq((int)p.cpp.ID, (int)cnc_slider_td_get_id(p.rust), "id agrees");
	check_eq(p.cpp.X, cnc_slider_td_get_x(p.rust), "x agrees");
	check_eq(p.cpp.Y, cnc_slider_td_get_y(p.rust), "y agrees");
	check_eq(p.cpp.Width, cnc_slider_td_get_width(p.rust), "width agrees");
	check_eq(p.cpp.Height, cnc_slider_td_get_height(p.rust), "height agrees");
	check_eq(p.cpp.MaxValue, cnc_slider_td_get_maximum(p.rust), "maximum agrees");
	check_eq(p.cpp.CurValue, cnc_slider_td_get_value(p.rust), "value agrees");
	check_eq(p.cpp.Thumb, cnc_slider_td_get_thumb(p.rust), "thumb units agree");
	check_eq(p.cpp.ThumbSize, cnc_slider_td_get_thumb_size(p.rust), "thumb pixels agree");
	check_eq(p.cpp.ThumbStart, cnc_slider_td_get_thumb_start(p.rust), "thumb start agrees");
	check_eq((int)p.cpp.IsHorizontal, cnc_slider_td_get_horizontal(p.rust), "orientation agrees");
	check_eq((int)p.cpp.IsColorized, cnc_slider_td_get_colorized(p.rust), "colorized agrees");
	check_eq((int)p.cpp.HasThumb, cnc_slider_td_get_has_thumb(p.rust), "has-thumb agrees");
	check_eq((int)p.cpp.BelongToList, cnc_slider_td_get_belong(p.rust), "list membership agrees");
	check_eq((int)p.cpp.IsToRepaint, cnc_slider_td_get_to_repaint(p.rust), "repaint flag agrees");
}

void compare_gadgets(Pair &p)
{
	bool cpp_plus = p.cpp.PlusGadget != 0;
	bool cpp_minus = p.cpp.MinusGadget != 0;
	void *rust_plus = cnc_slider_td_plus_gadget(p.rust);
	void *rust_minus = cnc_slider_td_minus_gadget(p.rust);
	check_eq(cpp_plus ? 1 : 0, rust_plus ? 1 : 0, "plus gadget presence agrees");
	check_eq(cpp_minus ? 1 : 0, rust_minus ? 1 : 0, "minus gadget presence agrees");
	if (cpp_plus && rust_plus) {
		check_eq(p.cpp.PlusGadget->X, cnc_slider_td_gadget_x(rust_plus), "plus gadget x agrees");
		check_eq((int)p.cpp.PlusGadget->IsToRepaint,
			cnc_slider_td_gadget_to_repaint(rust_plus), "plus gadget repaint agrees");
		int cpp_peer = p.cpp.PlusGadget->Peer == (GadgetClass *)&p.cpp;
		check_eq(cpp_peer ? 1 : 0, cnc_slider_td_plus_peer_ok(p.rust),
			"plus gadget peer points at the slider");
	}
	if (cpp_minus && rust_minus) {
		check_eq(p.cpp.MinusGadget->X, cnc_slider_td_gadget_x(rust_minus), "minus gadget x agrees");
		check_eq((int)p.cpp.MinusGadget->IsToRepaint,
			cnc_slider_td_gadget_to_repaint(rust_minus), "minus gadget repaint agrees");
		int cpp_peer = p.cpp.MinusGadget->Peer == (GadgetClass *)&p.cpp;
		check_eq(cpp_peer ? 1 : 0, cnc_slider_td_minus_peer_ok(p.rust),
			"minus gadget peer points at the slider");
	}
}

void reset_records(void)
{
	CNC_Slider_Record_Reset();
	cnc_slider_td_record_reset();
}

void set_seen(bool seen)
{
	CNC_Slider_Logic_Page_Set(seen ? 1 : 0);
	cnc_slider_td_set_seen_page(seen ? 1 : 0);
}

void set_mouse(int x, int y)
{
	CNC_Slider_Mouse_Set(x, y);
	cnc_slider_td_set_mouse(x, y);
}

struct Outcome {
	int cpp_ret, rust_ret;
	Snapshot cpp, rust;
};

Outcome draw(Pair &p, bool forced)
{
	reset_records();
	Outcome o;
	o.cpp_ret = p.cpp.Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_slider_td_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(o.cpp, o.rust);
	return o;
}

int set_maximum(Pair &p, int value)
{
	int cpp_ret = p.cpp.Set_Maximum(value);
	int rust_ret = cnc_slider_td_set_maximum(p.rust, value);
	check_eq(cpp_ret, rust_ret, "Set_Maximum return agrees");
	compare_state(p, "after Set_Maximum");
	return cpp_ret;
}

int set_value(Pair &p, int value)
{
	int cpp_ret = p.cpp.Set_Value(value);
	int rust_ret = cnc_slider_td_set_value(p.rust, value);
	check_eq(cpp_ret, rust_ret, "Set_Value return agrees");
	compare_state(p, "after Set_Value");
	return cpp_ret;
}

void set_thumb_size(Pair &p, int value)
{
	p.cpp.Set_Thumb_Size(value);
	cnc_slider_td_set_thumb_size(p.rust, value);
	compare_state(p, "after Set_Thumb_Size");
}

int step(Pair &p, bool up)
{
	int cpp_ret = p.cpp.Step(up ? 1 : 0);
	int rust_ret = cnc_slider_td_step(p.rust, up ? 1 : 0);
	check_eq(cpp_ret, rust_ret, "Step return agrees");
	compare_state(p, "after Step");
	return cpp_ret;
}

int bump(Pair &p, bool up)
{
	int cpp_ret = p.cpp.Bump(up ? 1 : 0);
	int rust_ret = cnc_slider_td_bump(p.rust, up ? 1 : 0);
	check_eq(cpp_ret, rust_ret, "Bump return agrees");
	compare_state(p, "after Bump");
	return cpp_ret;
}

Outcome action(Pair &p, unsigned flags, int &cpp_key, int &rust_key)
{
	reset_records();
	cpp_key = 0x1234;
	rust_key = 0x1234;
	Outcome o;
	o.cpp_ret = p.cpp.Action(flags, cpp_key);
	o.rust_ret = cnc_slider_td_action(p.rust, flags, &rust_key);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Action return agrees");
	check_eq(cpp_key, rust_key, "Action key agrees");
	check_snapshot_same(o.cpp, o.rust);
	compare_state(p, "after Action");
	return o;
}

void peer_to_peer(Pair &p, unsigned flags, bool plus)
{
	int cpp_key = 0x77;
	int rust_key = 0x77;
	SliderClass *cpp = &p.cpp;
	GadgetClass *cpp_whom = plus ? (GadgetClass *)cpp->PlusGadget
		: (GadgetClass *)cpp->MinusGadget;
	void *rust_whom = plus ? cnc_slider_td_plus_gadget(p.rust)
		: cnc_slider_td_minus_gadget(p.rust);
	cpp->Peer_To_Peer(flags, cpp_key, *(ControlClass *)cpp_whom);
	cnc_slider_td_peer_to_peer(p.rust, flags, &rust_key, rust_whom);
	check_eq(cpp_key, rust_key, "Peer_To_Peer key agrees");
	compare_state(p, "after Peer_To_Peer");
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor, a non-list slider\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 10, 20, 100, 20, false);
		compare_state(p, "constructor");
		check_eq(255, p.cpp.MaxValue, "the gauge maximum is the shipped 255");
		check_eq(0, p.cpp.CurValue, "the gauge starts at 0");
		check_eq(1, p.cpp.Thumb, "Set_Thumb_Size(1) is the shipped thumb");
		check_eq(4, p.cpp.ThumbSize, "the thumb floor is 4 pixels");
		check_eq(0, p.cpp.ThumbStart, "the thumb starts at 0");
		check_eq(1, (int)p.cpp.IsHorizontal, "w > h is horizontal");
		check_eq(0, (int)p.cpp.IsColorized, "the slider clears IsColorized");
		check_eq(1, (int)p.cpp.HasThumb, "the gauge has a thumb");
		check_eq(0, (int)p.cpp.BelongToList, "the list flag is false");
		compare_gadgets(p);

		Snapshot cpp = from_cpp();
		check_eq(2, cpp.retrieve_calls, "two shape lookups");
		check_eq(1, cpp.retrieve_name[0], "BTN-PLUS.SHP is looked up first");
		check_eq(2, cpp.retrieve_name[1], "BTN-MINS.SHP is looked up second");
		check_eq(2, cpp.gadget_calls, "two shape buttons built");
		check_eq(7, cpp.gadget_id[0], "the plus button carries the slider id");
		check_eq(7, cpp.gadget_id[1], "the minus button carries the slider id");
		check_eq(112, cpp.gadget_x[0], "plus is X+Width+2");
		check_eq(4, cpp.gadget_x[1], "minus is X-6");
		check_eq(20, cpp.gadget_y[0], "plus is at Y");
		check_eq(20, cpp.gadget_y[1], "minus is at Y");
		check_eq(1, cpp.gadget_has_shape[0], "plus got a shape");
		check_eq(1, cpp.gadget_has_shape[1], "minus got a shape");
		check_eq(2, cpp.make_peer_calls, "two peer assignments");
		check_eq(2, cpp.add_calls, "two gadget-list additions");
		check_eq(7, cpp.add_from_id[0], "the plus button is added by the slider");
		check_eq(7, cpp.add_from_id[1], "the minus button is added by the slider");
	}

	std::printf("==> a list slider builds no peers\n");
	{
		case_index++;
		reset_records();
		Pair p(3, 5, 6, 100, 20, true);
		compare_state(p, "list constructor");
		compare_gadgets(p);
		Snapshot cpp = from_cpp();
		check_eq(0, cpp.retrieve_calls, "no shape lookup");
		check_eq(0, cpp.gadget_calls, "no shape button built");
		check_eq(0, cpp.make_peer_calls, "no peer assignment");
		check_eq(0, cpp.add_calls, "no list addition");
		check_eq(1, (int)p.cpp.BelongToList, "the list flag is set");
	}

	std::printf("==> the maximum drives the thumb recalc\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 100, 20, true);
		check_eq(0, set_maximum(p, 255), "the same maximum is not a change");
		check_eq(255, p.cpp.MaxValue, "the maximum is still 255");
		set_maximum(p, 100);
		check_eq(100, p.cpp.MaxValue, "the maximum is stored");
		check_eq(4, p.cpp.ThumbSize, "a thumb unit of 1 still floors at 4 pixels");
		set_value(p, 50);
		check_eq(50, p.cpp.CurValue, "the value is stored");
		check_eq(50, p.cpp.ThumbStart, "value 50 of 100 is pixel 50");
		set_value(p, 250);
		check_eq(99, p.cpp.CurValue, "the value clips to MaxValue-Thumb");
		check_eq(96, p.cpp.ThumbStart, "the clipped value is capped by length-ThumbSize");
	}

	std::printf("==> thumb units clamp to the shipped range\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 100, 20, true);
		set_maximum(p, 5);
		set_thumb_size(p, 10);
		check_eq(5, p.cpp.Thumb, "the thumb clamps to the maximum");
		set_thumb_size(p, 0);
		check_eq(1, p.cpp.Thumb, "the thumb floors at 1");
		set_thumb_size(p, 2);
		check_eq(2, p.cpp.Thumb, "a legal thumb is stored");
		check_eq(40, p.cpp.ThumbSize, "2 of 5 across 100 pixels is 40");
	}

	std::printf("==> Bump and Step move by the shipped units\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 100, 20, true);
		set_maximum(p, 100);
		set_thumb_size(p, 10);
		set_value(p, 50);
		check_eq(1, bump(p, true), "bump up changes the value");
		check_eq(40, p.cpp.CurValue, "bump up subtracts one thumb");
		check_eq(1, bump(p, false), "bump down changes the value");
		check_eq(50, p.cpp.CurValue, "bump down adds one thumb");
		check_eq(1, step(p, true), "step up changes the value");
		check_eq(49, p.cpp.CurValue, "step up subtracts one");
		check_eq(1, step(p, false), "step down changes the value");
		check_eq(50, p.cpp.CurValue, "step down adds one");
		set_value(p, 0);
		check_eq(0, bump(p, true), "bumping below zero does not change");
		check_eq(0, p.cpp.CurValue, "the value stays clipped");
	}

	std::printf("==> a forced list-slider draw paints the body and thumb\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, true);
		set_seen(true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "a forced draw renders");
		check_eq(1, o.cpp.hide, "one Conditional_Hide_Mouse");
		check_eq(1, o.cpp.show, "one Conditional_Show_Mouse");
		check_eq(2, o.cpp.box_calls, "the body and the slider thumb");
		check_eq(10, o.cpp.box_x[0], "body x is X");
		check_eq(20, o.cpp.box_y[0], "body y is Y");
		check_eq(100, o.cpp.box_w[0], "body width is Width");
		check_eq(20, o.cpp.box_h[0], "body height is Height");
		check_eq(6, o.cpp.box_style[0], "the body is BOXSTYLE_GREEN_DOWN 6");
		check_eq(1, o.cpp.box_filled[0], "the body box is filled");
		check_eq(10, o.cpp.box_x[1], "the thumb starts at X+ThumbStart");
		check_eq(4, o.cpp.box_w[1], "the thumb is ThumbSize pixels");
		check_eq(7, o.cpp.box_style[1], "the thumb is BOXSTYLE_GREEN_RAISED 7");
		check_eq(0, o.cpp.fill_calls, "the list slider does not colorize");
	}

	std::printf("==> the unforced list-slider draw follows the flag gate\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, true);
		set_seen(true);
		Outcome first = draw(p, true);
		check_eq(1, first.cpp_ret, "the constructor left a repaint flag");
		Outcome o = draw(p, false);
		check_eq(0, o.cpp_ret, "nothing is rendered");
		check_eq(0, o.cpp.box_calls, "no body box");
		check_eq(0, o.cpp.hide, "no mouse hide");
		check_eq(0, o.cpp.show, "no mouse show");
	}

	std::printf("==> a non-list slider draws through the gauge base\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, false);
		set_seen(true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "a forced draw renders");
		check_eq(1, o.cpp.hide, "one Conditional_Hide_Mouse");
		check_eq(1, o.cpp.show, "one Conditional_Show_Mouse");
		check_eq(2, o.cpp.box_calls, "the body and the gauge thumb");
		check_eq(6, o.cpp.box_style[0], "the body is BOXSTYLE_GREEN_DOWN 6");
		check_eq(7, o.cpp.box_style[1], "the gauge thumb is BOXSTYLE_GREEN_RAISED 7");
		check_eq(4, o.cpp.box_w[1], "the gauge thumb is 4 pixels wide");
		check_eq(0, o.cpp.fill_calls, "the slider cleared IsColorized");
	}

	std::printf("==> the colorized gauge path uses CC_BRIGHT_GREEN\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, false);
		set_value(p, 100);
		p.cpp.IsColorized = 1;
		cnc_slider_td_set_colorized(p.rust, 1);
		set_seen(true);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp.fill_calls, "one Fill_Rect");
		check_eq(11, o.cpp.fill_x1[0], "fill x1 is X+1");
		check_eq(21, o.cpp.fill_y1[0], "fill y1 is Y+1");
		check_eq(48, o.cpp.fill_x2[0], "value 100 of 255 across 98 pixels maps to 48");
		check_eq(38, o.cpp.fill_y2[0], "fill y2 is Y+Height-2");
		check_eq(167, o.cpp.fill_color[0], "CC_BRIGHT_GREEN is 167");
	}

	std::printf("==> a hidden page skips the mouse bracket but still draws\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, true);
		set_seen(false);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "the draw still renders");
		check_eq(0, o.cpp.hide, "no mouse hide off SeenBuff");
		check_eq(0, o.cpp.show, "no mouse show off SeenBuff");
		check_eq(2, o.cpp.box_calls, "the body and thumb are still drawn");
	}

	std::printf("==> a vertical slider uses the height for the thumb\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 20, 100, true);
		check_eq(0, (int)p.cpp.IsHorizontal, "w <= h is vertical");
		set_maximum(p, 100);
		set_value(p, 50);
		check_eq(50, p.cpp.ThumbStart, "the vertical thumb start uses Height");
		set_seen(true);
		Outcome o = draw(p, true);
		check_eq(10, o.cpp.box_x[0], "body x is X");
		check_eq(20, o.cpp.box_y[0], "body y is Y");
		check_eq(20, o.cpp.box_w[0], "body width is Width");
		check_eq(100, o.cpp.box_h[0], "body height is Height");
	}

	std::printf("==> Action bumps when the click is outside the thumb\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, true);
		int cpp_key = 0, rust_key = 0;
		set_maximum(p, 100);
		set_value(p, 50);
		set_mouse(5, 25);
		Outcome low = action(p, LEFTPRESS, cpp_key, rust_key);
		check_eq(1, low.cpp_ret, "the low click is consumed");
		check_eq(0, cpp_key, "the key is cleared to KN_NONE");
		check_eq(49, p.cpp.CurValue, "a click below the thumb bumps up by Thumb=1");

		int cpp_key2 = 0, rust_key2 = 0;
		set_mouse(90, 25);
		Outcome high = action(p, LEFTPRESS, cpp_key2, rust_key2);
		check_eq(1, high.cpp_ret, "the high click is consumed");
		check_eq(0, cpp_key2, "the key is cleared to KN_NONE");
		check_eq(50, p.cpp.CurValue, "a click above the thumb bumps down by Thumb=1");
	}

	std::printf("==> Action on the thumb sticks and follows the mouse\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, true);
		int cpp_key = 0, rust_key = 0;
		set_maximum(p, 100);
		set_value(p, 50);
		set_mouse(62, 25);
		Outcome press = action(p, LEFTPRESS, cpp_key, rust_key);
		check_eq(1, press.cpp_ret, "the press is consumed");
		check_eq(0, cpp_key, "the press key is KN_NONE");
		int pressed_value = p.cpp.CurValue;
		set_mouse(70, 25);
		int cpp_key2 = 0, rust_key2 = 0;
		Outcome held = action(p, LEFTHELD, cpp_key2, rust_key2);
		check_eq(1, held.cpp_ret, "the held event is consumed");
		check_eq(1 | 0x8000, cpp_key2, "the held key is ID | KN_BUTTON");
		check_eq(1, pressed_value == 50 ? 1 : 0, "the press did not move the thumb");
		check_eq(58, p.cpp.CurValue, "the held drag follows the cursor");
	}

	std::printf("==> a left release returns the gadget pseudo-key\n");
	{
		case_index++;
		reset_records();
		Pair p(9, 10, 20, 100, 20, true);
		int cpp_key = 0, rust_key = 0;
		Outcome release = action(p, LEFTRELEASE, cpp_key, rust_key);
		check_eq(1, release.cpp_ret, "the release is consumed");
		check_eq(9 | 0x8000, cpp_key, "the key is ID | KN_BUTTON");
		check_eq(1, (int)p.cpp.IsToRepaint, "the gadget flags a repaint");
	}

	std::printf("==> Peer_To_Peer steps for the plus and minus buttons\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 10, 20, 100, 20, false);
		set_maximum(p, 100);
		set_thumb_size(p, 10);
		set_value(p, 50);
		peer_to_peer(p, LEFTRELEASE, true);
		check_eq(51, p.cpp.CurValue, "the plus button steps up");
		peer_to_peer(p, LEFTRELEASE, false);
		check_eq(50, p.cpp.CurValue, "the minus button steps down");
		int cpp_key = 0x55, rust_key = 0x55;
		p.cpp.Peer_To_Peer(LEFTPRESS, cpp_key, *(ControlClass *)p.cpp.PlusGadget);
		cnc_slider_td_peer_to_peer(p.rust, LEFTPRESS, &rust_key,
			cnc_slider_td_plus_gadget(p.rust));
		check_eq(50, p.cpp.CurValue, "a non-release event does not step");
		check_eq(cpp_key, rust_key, "the non-release key is unchanged");
	}

	std::printf("==> the non-list draw still pairs the peers with the slider\n");
	{
		case_index++;
		reset_records();
		Pair p(2, 0, 0, 50, 10, false);
		compare_gadgets(p);
		Snapshot cpp = from_cpp();
		check_eq(52, cpp.gadget_x[0], "plus is X+Width+2");
		check_eq(-6, cpp.gadget_x[1], "minus is X-6");
		check_eq(52, cpp.make_peer_x[0], "the plus peer records its own x");
		check_eq(-6, cpp.make_peer_x[1], "the minus peer records its own x");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
