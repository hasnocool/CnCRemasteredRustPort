// Differential harness for the Tiberian Dawn `TextButtonClass`.
//
// The C++ side is the shipped `TIBERIANDAWN/TEXTBTN.CPP` over the closure
// stub; the Rust side is `rust/cnc_textbtn_td`. Both are driven with the same
// inputs, and both record what they asked the display, font and string layers
// for. Every recorded value is checked against the shipped arithmetic and
// against the other side.
//
// This is not the Red Alert unit and the values are not carried over: this
// game's `BoxStyleEnum` has twelve entries (`BOXSTYLE_DIS_RAISED` 4, not 3),
// its `Draw_Background` has the `TPF_6PT_GRAD` green triplet, its
// `Draw_Text` has the gradient branch and the six-way plain colour selection,
// and its `Fancy_Text_Print` takes the shipped colour index.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/textbtn_td/textbtnstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] TextbtnRecord` in that crate.

#define private public
#define protected public
#include "textbtn.h"
#undef protected
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in textbtnstub.cpp) ------------------------

struct CNC_TextButton_Record {
	int HideCalls;
	int HideX1;
	int HideY1;
	int HideX2;
	int HideY2;
	int ShowCalls;

	int RectCalls;
	int RectX1;
	int RectY1;
	int RectX2;
	int RectY2;
	int RectColor;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;
	int BoxStyle;
	int BoxFilled;

	int FancyCalls;
	unsigned FancyX;
	unsigned FancyY;
	unsigned FancyFore;
	unsigned FancyBack;
	unsigned short FancyFlag;
	const char *FancyText;

	int PixelCalls;
	unsigned PixelWidth;
	const char *PixelText;

	int TextStringCalls;
	int TextStringId;
	const char *TextStringResult;
};

extern "C" const CNC_TextButton_Record *CNC_TextButton_Record_Get(void);
extern "C" void CNC_TextButton_Record_Reset(void);
extern "C" void CNC_TextButton_Set_Logic_Page(int on_seen);
extern "C" void CNC_TextButton_Set_Font(int height, int y_spacing);

// --- the Rust recorder (`TextbtnRecord`) ----------------------------------

struct RustRecord {
	int32_t hide_calls;
	int32_t hide_x1;
	int32_t hide_y1;
	int32_t hide_x2;
	int32_t hide_y2;
	int32_t show_calls;

	int32_t rect_calls;
	int32_t rect_x1;
	int32_t rect_y1;
	int32_t rect_x2;
	int32_t rect_y2;
	int32_t rect_color;

	int32_t box_calls;
	int32_t box_x;
	int32_t box_y;
	int32_t box_w;
	int32_t box_h;
	int32_t box_style;
	int32_t box_filled;

	int32_t fancy_calls;
	uint32_t fancy_x;
	uint32_t fancy_y;
	uint32_t fancy_fore;
	uint32_t fancy_back;
	uint16_t fancy_flag;
	const char *fancy_text;

	int32_t pixel_calls;
	uint32_t pixel_width;
	const char *pixel_text;

	int32_t text_string_calls;
	int32_t text_string_id;
	const char *text_string_result;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_textbtn_td_make(uint32_t id, const char *text, uint16_t style, int x,
	int y, int w, int h, int blackborder);
void *cnc_textbtn_td_make_default(void);
void *cnc_textbtn_td_make_id(uint32_t id, int text_id, uint16_t style, int x,
	int y, int w, int h, int blackborder);
void cnc_textbtn_td_free(void *button);
int cnc_textbtn_td_x(const void *button);
int cnc_textbtn_td_y(const void *button);
int cnc_textbtn_td_width(const void *button);
int cnc_textbtn_td_height(const void *button);
uint32_t cnc_textbtn_td_id(const void *button);
uint32_t cnc_textbtn_td_flags(const void *button);
int cnc_textbtn_td_is_sticky(const void *button);
int cnc_textbtn_td_is_pressed(const void *button);
int cnc_textbtn_td_is_on(const void *button);
int cnc_textbtn_td_is_disabled(const void *button);
int cnc_textbtn_td_is_to_repaint(const void *button);
int cnc_textbtn_td_is_black_border(const void *button);
uint16_t cnc_textbtn_td_print_flags(const void *button);
const char *cnc_textbtn_td_string(const void *button);
void cnc_textbtn_td_set_pressed(void *button, int pressed);
void cnc_textbtn_td_set_on(void *button, int on);
void cnc_textbtn_td_set_disabled(void *button, int disabled);
void cnc_textbtn_td_set_to_repaint(void *button, int repaint);
void cnc_textbtn_td_set_style(void *button, uint16_t style);
void cnc_textbtn_td_set_text(void *button, const char *text, int resize);
void cnc_textbtn_td_set_text_id(void *button, int text_id, int resize);
int cnc_textbtn_td_draw_me(void *button, int forced);
void cnc_textbtn_td_draw_background(void *button);
void cnc_textbtn_td_draw_text(void *button, const char *text);
void cnc_textbtn_td_set_font(int8_t height, int y_spacing);
void cnc_textbtn_td_set_logic_page(int on_seen);
void cnc_textbtn_td_reset_record(void);
const RustRecord *cnc_textbtn_td_record(void);
uint32_t cnc_textbtn_td_pixel_width_of(const char *text);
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

void check_unsigned(unsigned expected, unsigned actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %u, got %u)\n",
			case_index, what, expected, actual);
	}
}

void check_text(const char *expected, const char *actual, const char *what)
{
	checks++;
	const char *e = expected ? expected : "(null)";
	const char *a = actual ? actual : "(null)";
	if (std::strcmp(e, a) != 0) {
		failures++;
		std::printf("FAIL case %d: %s (expected %s, got %s)\n",
			case_index, what, e, a);
	}
}

struct Snapshot {
	int hide_calls, hide_x1, hide_y1, hide_x2, hide_y2, show_calls;
	int rect_calls, rect_x1, rect_y1, rect_x2, rect_y2, rect_color;
	int box_calls, box_x, box_y, box_w, box_h, box_style, box_filled;
	int fancy_calls;
	unsigned fancy_x, fancy_y, fancy_fore, fancy_back;
	unsigned short fancy_flag;
	const char *fancy_text;
	int pixel_calls;
	unsigned pixel_width;
	int text_string_calls, text_string_id;
	const char *text_string_result;
};

Snapshot from_cpp(void)
{
	const CNC_TextButton_Record *r = CNC_TextButton_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide_calls = r->HideCalls;
	s.hide_x1 = r->HideX1;
	s.hide_y1 = r->HideY1;
	s.hide_x2 = r->HideX2;
	s.hide_y2 = r->HideY2;
	s.show_calls = r->ShowCalls;
	s.rect_calls = r->RectCalls;
	s.rect_x1 = r->RectX1;
	s.rect_y1 = r->RectY1;
	s.rect_x2 = r->RectX2;
	s.rect_y2 = r->RectY2;
	s.rect_color = r->RectColor;
	s.box_calls = r->BoxCalls;
	s.box_x = r->BoxX;
	s.box_y = r->BoxY;
	s.box_w = r->BoxW;
	s.box_h = r->BoxH;
	s.box_style = r->BoxStyle;
	s.box_filled = r->BoxFilled;
	s.fancy_calls = r->FancyCalls;
	s.fancy_x = r->FancyX;
	s.fancy_y = r->FancyY;
	s.fancy_fore = r->FancyFore;
	s.fancy_back = r->FancyBack;
	s.fancy_flag = r->FancyFlag;
	s.fancy_text = r->FancyText;
	s.pixel_calls = r->PixelCalls;
	s.pixel_width = r->PixelWidth;
	s.text_string_calls = r->TextStringCalls;
	s.text_string_id = r->TextStringId;
	s.text_string_result = r->TextStringResult;
	return s;
}

Snapshot from_rust(void)
{
	const RustRecord *r = cnc_textbtn_td_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide_calls = r->hide_calls;
	s.hide_x1 = r->hide_x1;
	s.hide_y1 = r->hide_y1;
	s.hide_x2 = r->hide_x2;
	s.hide_y2 = r->hide_y2;
	s.show_calls = r->show_calls;
	s.rect_calls = r->rect_calls;
	s.rect_x1 = r->rect_x1;
	s.rect_y1 = r->rect_y1;
	s.rect_x2 = r->rect_x2;
	s.rect_y2 = r->rect_y2;
	s.rect_color = r->rect_color;
	s.box_calls = r->box_calls;
	s.box_x = r->box_x;
	s.box_y = r->box_y;
	s.box_w = r->box_w;
	s.box_h = r->box_h;
	s.box_style = r->box_style;
	s.box_filled = r->box_filled;
	s.fancy_calls = r->fancy_calls;
	s.fancy_x = r->fancy_x;
	s.fancy_y = r->fancy_y;
	s.fancy_fore = r->fancy_fore;
	s.fancy_back = r->fancy_back;
	s.fancy_flag = r->fancy_flag;
	s.fancy_text = r->fancy_text;
	s.pixel_calls = r->pixel_calls;
	s.pixel_width = r->pixel_width;
	s.text_string_calls = r->text_string_calls;
	s.text_string_id = r->text_string_id;
	s.text_string_result = r->text_string_result;
	return s;
}

void compare_records(void)
{
	Snapshot c = from_cpp();
	Snapshot r = from_rust();
	check_eq(c.hide_calls, r.hide_calls, "Hide calls agree");
	check_eq(c.hide_x1, r.hide_x1, "Hide x1 agrees");
	check_eq(c.hide_y1, r.hide_y1, "Hide y1 agrees");
	check_eq(c.hide_x2, r.hide_x2, "Hide x2 agrees");
	check_eq(c.hide_y2, r.hide_y2, "Hide y2 agrees");
	check_eq(c.show_calls, r.show_calls, "Show calls agree");
	check_eq(c.rect_calls, r.rect_calls, "Draw_Rect calls agree");
	check_eq(c.rect_x1, r.rect_x1, "Draw_Rect x1 agrees");
	check_eq(c.rect_y1, r.rect_y1, "Draw_Rect y1 agrees");
	check_eq(c.rect_x2, r.rect_x2, "Draw_Rect x2 agrees");
	check_eq(c.rect_y2, r.rect_y2, "Draw_Rect y2 agrees");
	check_eq(c.rect_color, r.rect_color, "Draw_Rect colour agrees");
	check_eq(c.box_calls, r.box_calls, "Draw_Box calls agree");
	check_eq(c.box_x, r.box_x, "Draw_Box x agrees");
	check_eq(c.box_y, r.box_y, "Draw_Box y agrees");
	check_eq(c.box_w, r.box_w, "Draw_Box width agrees");
	check_eq(c.box_h, r.box_h, "Draw_Box height agrees");
	check_eq(c.box_style, r.box_style, "Draw_Box style agrees");
	check_eq(c.box_filled, r.box_filled, "Draw_Box filled agrees");
	check_eq(c.fancy_calls, r.fancy_calls, "Fancy calls agree");
	check_eq((int)c.fancy_x, (int)r.fancy_x, "Fancy x agrees");
	check_eq((int)c.fancy_y, (int)r.fancy_y, "Fancy y agrees");
	check_unsigned(c.fancy_fore, r.fancy_fore, "Fancy fore agrees");
	check_unsigned(c.fancy_back, r.fancy_back, "Fancy back agrees");
	check_eq((int)c.fancy_flag, (int)r.fancy_flag, "Fancy flag agrees");
	if (c.fancy_calls && r.fancy_calls) {
		check_text(c.fancy_text, r.fancy_text, "Fancy text agrees");
	}
	check_eq(c.pixel_calls, r.pixel_calls, "String_Pixel_Width calls agree");
	check_eq((int)c.pixel_width, (int)r.pixel_width, "Pixel width agrees");
	check_eq(c.text_string_calls, r.text_string_calls,
		"Text_String calls agree");
	check_eq(c.text_string_id, r.text_string_id, "Text_String id agrees");
	if (c.text_string_calls && r.text_string_calls) {
		check_text(c.text_string_result, r.text_string_result,
			"Text_String result agrees");
	}
}

void reset_both(void)
{
	CNC_TextButton_Record_Reset();
	cnc_textbtn_td_reset_record();
}

struct Pair {
	TextButtonClass *cpp;
	void *rust;
};

Pair make_pair(unsigned id, const char *text, unsigned short style, int x,
	int y, int w, int h, int blackborder)
{
	Pair p;
	p.cpp = new TextButtonClass(id, text, (TextPrintType)style, x, y, w, h,
		blackborder);
	p.rust = cnc_textbtn_td_make(id, text, style, x, y, w, h, blackborder);
	return p;
}

Pair make_default_pair(void)
{
	Pair p;
	p.cpp = new TextButtonClass();
	p.rust = cnc_textbtn_td_make_default();
	return p;
}

Pair make_id_pair(unsigned id, int text_id, unsigned short style, int x,
	int y, int w, int h, int blackborder)
{
	Pair p;
	p.cpp = new TextButtonClass(id, text_id, (TextPrintType)style, x, y, w, h,
		blackborder);
	p.rust = cnc_textbtn_td_make_id(id, text_id, style, x, y, w, h,
		blackborder);
	return p;
}

void free_pair(Pair &p)
{
	delete p.cpp;
	cnc_textbtn_td_free(p.rust);
}

void compare_state(Pair &p)
{
	check_eq(p.cpp->X, cnc_textbtn_td_x(p.rust), "x agrees");
	check_eq(p.cpp->Y, cnc_textbtn_td_y(p.rust), "y agrees");
	check_eq(p.cpp->Width, cnc_textbtn_td_width(p.rust), "width agrees");
	check_eq(p.cpp->Height, cnc_textbtn_td_height(p.rust), "height agrees");
	check_eq((int)p.cpp->ID, (int)cnc_textbtn_td_id(p.rust), "id agrees");
	check_eq((int)p.cpp->Flags, (int)cnc_textbtn_td_flags(p.rust),
		"flags agree");
	check_eq((int)p.cpp->IsSticky, cnc_textbtn_td_is_sticky(p.rust),
		"IsSticky agrees");
	check_eq((int)p.cpp->IsPressed, cnc_textbtn_td_is_pressed(p.rust),
		"IsPressed agrees");
	check_eq((int)p.cpp->IsOn, cnc_textbtn_td_is_on(p.rust), "IsOn agrees");
	check_eq((int)p.cpp->IsDisabled, cnc_textbtn_td_is_disabled(p.rust),
		"IsDisabled agrees");
	check_eq((int)p.cpp->IsToRepaint, cnc_textbtn_td_is_to_repaint(p.rust),
		"IsToRepaint agrees");
	check_eq((int)p.cpp->IsBlackBorder, cnc_textbtn_td_is_black_border(p.rust),
		"IsBlackBorder agrees");
	check_eq((int)p.cpp->PrintFlags, (int)cnc_textbtn_td_print_flags(p.rust),
		"PrintFlags agrees");
	check_text(p.cpp->String, cnc_textbtn_td_string(p.rust), "String agrees");
}

void set_pressed(Pair &p, bool on)
{
	p.cpp->IsPressed = on ? 1u : 0u;
	cnc_textbtn_td_set_pressed(p.rust, on ? 1 : 0);
}

void set_on(Pair &p, bool on)
{
	p.cpp->IsOn = on ? 1u : 0u;
	cnc_textbtn_td_set_on(p.rust, on ? 1 : 0);
}

void set_disabled(Pair &p, bool on)
{
	p.cpp->IsDisabled = on ? 1u : 0u;
	cnc_textbtn_td_set_disabled(p.rust, on ? 1 : 0);
}

} // namespace

int main(void)
{
	std::printf("==> the char-pointer constructor\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(9, text, 0x0102, 10, 20, -1, -1, 1);
		compare_state(p);
		check_eq(20, p.cpp->Width, "fitted width is strlen*6 + 8");
		check_eq(17, p.cpp->Height, "fitted height is 12 + 3 + 2");
		check_eq(5, (int)p.cpp->Flags, "ToggleClass flags are press|release");
		check_eq(1, (int)p.cpp->IsSticky, "ToggleClass is sticky");
		check_eq(0, (int)p.cpp->IsToRepaint,
			"the char-pointer constructor is not flagged");
		free_pair(p);
	}

	std::printf("==> the default constructor\n");
	{
		case_index++;
		Pair p = make_default_pair();
		compare_state(p);
		check_eq(0, p.cpp->X, "default x is 0");
		check_eq(0, p.cpp->Y, "default y is 0");
		check_eq(0, p.cpp->Width, "default width is 0");
		check_eq(0, p.cpp->Height, "default height is 0");
		check_eq(2, (int)p.cpp->PrintFlags, "TPF_8POINT is 2");
		check_eq(5, (int)p.cpp->Flags, "ToggleClass flags are press|release");
		check_eq(1, (int)p.cpp->IsSticky, "ToggleClass is sticky");
		check_eq(0, (int)p.cpp->IsBlackBorder, "default has no border");
		free_pair(p);
	}

	std::printf("==> the text-id constructor\n");
	{
		case_index++;
		Pair p = make_id_pair(3, 77, 2, 0, 0, -1, -1, 0);
		compare_state(p);
		check_text("T77", p.cpp->String, "Text_String(77) is T77");
		check_eq(26, p.cpp->Width, "three bytes, six pixels each, + 8");
		check_eq(1, (int)p.cpp->IsToRepaint,
			"Set_Text(char) flags the redraw");
		free_pair(p);
	}

	std::printf("==> the text-id constructor ignores TXT_NONE\n");
	{
		case_index++;
		Pair p = make_id_pair(4, 0, 2, 0, 0, -1, -1, 0);
		compare_state(p);
		check_eq(0, p.cpp->String != 0, "TXT_NONE leaves a null string");
		check_eq(0, (int)p.cpp->IsToRepaint, "TXT_NONE never calls Set_Text");
		free_pair(p);
	}

	std::printf("==> unforced draw, unflagged char-pointer constructor\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 2, 10, 20, 30, 12, 0);
		reset_both();
		int cpp_ret = p.cpp->Draw_Me(0);
		int rust_ret = cnc_textbtn_td_draw_me(p.rust, 0);
		check_eq(cpp_ret, rust_ret, "Draw_Me return agrees");
		check_eq(0, cpp_ret, "nothing is drawn");
		check_eq(0, from_cpp().box_calls, "no Draw_Box");
		compare_records();
		free_pair(p);
	}

	std::printf("==> the text-id constructor's flag forces one draw\n");
	{
		case_index++;
		Pair p = make_id_pair(1, 55, 2, 0, 0, 30, 12, 0);
		reset_both();
		int cpp_ret = p.cpp->Draw_Me(0);
		int rust_ret = cnc_textbtn_td_draw_me(p.rust, 0);
		check_eq(cpp_ret, rust_ret, "Draw_Me return agrees");
		check_eq(1, cpp_ret, "the flag renders once");
		check_eq(0, (int)p.cpp->IsToRepaint, "the flag is consumed");
		compare_records();
		compare_state(p);

		reset_both();
		cpp_ret = p.cpp->Draw_Me(0);
		rust_ret = cnc_textbtn_td_draw_me(p.rust, 0);
		check_eq(cpp_ret, rust_ret, "the second unforced draw agrees");
		check_eq(0, cpp_ret, "the consumed flag renders nothing");
		compare_records();
		free_pair(p);
	}

	std::printf("==> forced draw, plain raised button\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0001, 10, 20, 30, 12, 0);
		reset_both();
		int cpp_ret = p.cpp->Draw_Me(1);
		int rust_ret = cnc_textbtn_td_draw_me(p.rust, 1);
		Snapshot c = from_cpp();
		check_eq(cpp_ret, rust_ret, "Draw_Me return agrees");
		check_eq(1, cpp_ret, "the forced draw renders");
		check_eq(1, c.hide_calls, "one Conditional_Hide_Mouse");
		check_eq(10, c.hide_x1, "hide x1 is X");
		check_eq(20, c.hide_y1, "hide y1 is Y");
		check_eq(40, c.hide_x2, "hide x2 is X+Width (this game does not -1)");
		check_eq(32, c.hide_y2, "hide y2 is Y+Height");
		check_eq(1, c.show_calls, "one Conditional_Show_Mouse");
		check_eq(0, c.rect_calls, "no border unless IsBlackBorder");
		check_eq(1, c.box_calls, "one Draw_Box");
		check_eq(10, c.box_x, "box x");
		check_eq(20, c.box_y, "box y");
		check_eq(30, c.box_w, "box w");
		check_eq(12, c.box_h, "box h");
		check_eq(1, c.box_style, "BOXSTYLE_RAISED is 1");
		check_eq(1, c.box_filled, "Draw_Background passes filled=true");
		check_eq(1, c.fancy_calls, "one Fancy_Text_Print");
		check_eq(24, (int)c.fancy_x, "x is X + (Width>>1) - 1");
		check_eq(21, (int)c.fancy_y, "y is Y + 1");
		check_eq(15, (int)c.fancy_fore, "plain off is WHITE, 15");
		check_eq(0, (int)c.fancy_back, "TBLACK is 0");
		check_eq(0x0001 | 0x0100, (int)c.fancy_flag,
			"style | center, no gradient bits in the plain branch");
		compare_records();
		free_pair(p);
	}

	std::printf("==> forced draw, gradient raised button\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0006, 10, 20, 30, 12, 0);
		reset_both();
		int cpp_ret = p.cpp->Draw_Me(1);
		int rust_ret = cnc_textbtn_td_draw_me(p.rust, 1);
		Snapshot c = from_cpp();
		check_eq(cpp_ret, rust_ret, "Draw_Me return agrees");
		check_eq(1, c.box_calls, "one Draw_Box");
		check_eq(7, c.box_style, "BOXSTYLE_GREEN_RAISED is 7");
		check_eq(1, c.fancy_calls, "one Fancy_Text_Print");
		check_eq(3, (int)c.fancy_fore, "CC_GREEN is GREEN, 3");
		check_eq(0x0006 | 0x4000 | 0x1000 | 0x0100, (int)c.fancy_flag,
			"style | grad palette | medium colour | center");
		compare_records();
		free_pair(p);
	}

	std::printf("==> TPF_8POINT shares a bit with the gradient selector\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0002, 10, 20, 30, 12, 0);
		reset_both();
		int cpp_ret = p.cpp->Draw_Me(1);
		int rust_ret = cnc_textbtn_td_draw_me(p.rust, 1);
		Snapshot c = from_cpp();
		check_eq(cpp_ret, rust_ret, "Draw_Me return agrees");
		check_eq(7, c.box_style,
			"0x0002 & 0x0006 selects BOXSTYLE_GREEN_RAISED");
		check_eq(3, (int)c.fancy_fore,
			"0x0002 & 0x0006 selects the CC_GREEN text");
		check_eq(0x0002 | 0x4000 | 0x1000 | 0x0100, (int)c.fancy_flag,
			"the 8-point style carries the gradient palette bits");
		compare_records();
		free_pair(p);
	}

	std::printf("==> the black border\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 2, 10, 20, 30, 12, 1);
		reset_both();
		p.cpp->Draw_Background();
		cnc_textbtn_td_draw_background(p.rust);
		Snapshot c = from_cpp();
		check_eq(1, c.rect_calls, "one Draw_Rect");
		check_eq(9, c.rect_x1, "rect x1 is X-1");
		check_eq(19, c.rect_y1, "rect y1 is Y-1");
		check_eq(42, c.rect_x2, "rect x2 is X+Width+2");
		check_eq(34, c.rect_y2, "rect y2 is Y+Height+2");
		check_eq(12, c.rect_color, "BLACK is 12");
		compare_records();
		free_pair(p);
	}

	std::printf("==> plain pressed and disabled styles\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 1, 0, 0, 30, 12, 0);
		set_pressed(p, true);
		reset_both();
		p.cpp->Draw_Background();
		cnc_textbtn_td_draw_background(p.rust);
		check_eq(0, from_cpp().box_style, "BOXSTYLE_DOWN is 0");
		compare_records();

		set_disabled(p, true);
		reset_both();
		p.cpp->Draw_Background();
		cnc_textbtn_td_draw_background(p.rust);
		check_eq(4, from_cpp().box_style, "BOXSTYLE_DIS_RAISED is 4");
		compare_records();
		free_pair(p);
	}

	std::printf("==> gradient pressed and disabled styles\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0006, 0, 0, 30, 12, 0);
		set_pressed(p, true);
		reset_both();
		p.cpp->Draw_Background();
		cnc_textbtn_td_draw_background(p.rust);
		check_eq(6, from_cpp().box_style, "BOXSTYLE_GREEN_DOWN is 6");
		compare_records();

		set_disabled(p, true);
		reset_both();
		p.cpp->Draw_Background();
		cnc_textbtn_td_draw_background(p.rust);
		check_eq(9, from_cpp().box_style,
			"BOXSTYLE_GREEN_DIS_RAISED is 9");
		compare_records();
		free_pair(p);
	}

	std::printf("==> Draw_Text plain colour selection\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0001, 10, 20, 30, 12, 0);

		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(15, (int)from_cpp().fancy_fore, "off is WHITE, 15");
		check_eq(0x0001 | 0x0100, (int)from_cpp().fancy_flag,
			"plain branch adds only center");
		compare_records();

		set_on(p, true);
		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(8, (int)from_cpp().fancy_fore, "IsOn is RED, 8");
		compare_records();

		set_on(p, false);
		set_pressed(p, true);
		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(14, (int)from_cpp().fancy_fore,
			"pressed without NOSHADOW is LTGREY, 14");
		compare_records();

		set_disabled(p, true);
		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(14, (int)from_cpp().fancy_fore,
			"disabled is LTGREY, 14");
		compare_records();
		free_pair(p);
	}

	std::printf("==> Draw_Text pressed with TPF_NOSHADOW is DKGREY\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0001 | 0x0010, 10, 20, 30, 12, 0);
		set_pressed(p, true);
		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(13, (int)from_cpp().fancy_fore,
			"NOshadow pressed is DKGREY = GREY, 13");
		compare_records();
		free_pair(p);
	}

	std::printf("==> Draw_Text gradient colour selection\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0006, 10, 20, 30, 12, 0);

		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(3, (int)from_cpp().fancy_fore, "CC_GREEN is GREEN, 3");
		check_eq(0x0006 | 0x4000 | 0x1000 | 0x0100,
			(int)from_cpp().fancy_flag,
			"off selects USE_GRAD_PAL | MEDIUM_COLOR");
		compare_records();

		set_on(p, true);
		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(0x0006 | 0x4000 | 0x2000 | 0x0100,
			(int)from_cpp().fancy_flag,
			"on selects USE_GRAD_PAL | BRIGHT_COLOR");
		compare_records();

		set_disabled(p, true);
		reset_both();
		p.cpp->Draw_Text(text);
		cnc_textbtn_td_draw_text(p.rust, text);
		check_eq(0x0006 | 0x0100, (int)from_cpp().fancy_flag,
			"disabled adds no colour bits");
		check_eq(3, (int)from_cpp().fancy_fore,
			"the gradient fore stays CC_GREEN");
		compare_records();
		free_pair(p);
	}

	std::printf("==> Draw_Text gates on the stored string\n");
	{
		case_index++;
		char other[] = "Other";
		Pair p = make_default_pair();
		reset_both();
		p.cpp->Draw_Text(other);
		cnc_textbtn_td_draw_text(p.rust, other);
		check_eq(0, from_cpp().fancy_calls,
			"a null stored string prints nothing");
		compare_records();

		char stored[] = "Stored";
		Pair q = make_pair(1, stored, 2, 0, 0, 30, 12, 0);
		reset_both();
		q.cpp->Draw_Text(other);
		cnc_textbtn_td_draw_text(q.rust, other);
		check_text(other, from_cpp().fancy_text,
			"the argument is what gets printed");
		compare_records();
		free_pair(p);
		free_pair(q);
	}

	std::printf("==> Set_Text(char const *)\n");
	{
		case_index++;
		char first[] = "abcdef";
		char second[] = "x";
		Pair p = make_pair(1, first, 2, 0, 0, 30, 12, 0);

		reset_both();
		p.cpp->Set_Text(first, true);
		cnc_textbtn_td_set_text(p.rust, first, 1);
		check_eq(44, p.cpp->Width, "six bytes, six pixels each, + 8");
		check_eq(17, p.cpp->Height, "FontHeight + FontYSpacing + 2");
		check_eq(1, (int)p.cpp->IsToRepaint, "Set_Text flags the redraw");
		compare_records();
		compare_state(p);

		reset_both();
		p.cpp->Set_Text(second, true);
		cnc_textbtn_td_set_text(p.rust, second, 1);
		check_eq(14, p.cpp->Width, "one byte, six pixels, + 8");
		check_eq(17, p.cpp->Height, "the height formula is unchanged");
		compare_records();
		compare_state(p);

		reset_both();
		p.cpp->Set_Text((char const *)0, true);
		cnc_textbtn_td_set_text(p.rust, 0, 1);
		check_eq(14, p.cpp->Width,
			"resize is gated on the stored string, not the argument");
		compare_records();
		compare_state(p);
		free_pair(p);
	}

	std::printf("==> Set_Text(int)\n");
	{
		case_index++;
		Pair p = make_default_pair();
		reset_both();
		p.cpp->Set_Text(0, false);
		cnc_textbtn_td_set_text_id(p.rust, 0, 0);
		check_eq(0, from_cpp().fancy_calls, "TXT_NONE does nothing");
		check_eq(0, from_cpp().text_string_calls, "TXT_NONE skips Text_String");
		compare_records();

		reset_both();
		p.cpp->Set_Text(123, false);
		cnc_textbtn_td_set_text_id(p.rust, 123, 0);
		check_text("T123", p.cpp->String, "Text_String(123) is T123");
		check_eq(0, p.cpp->Width, "resize was false");
		compare_records();
		compare_state(p);
		free_pair(p);
	}

	std::printf("==> the LogicPage != &SeenBuff gate\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 2, 10, 20, 30, 12, 0);
		CNC_TextButton_Set_Logic_Page(0);
		cnc_textbtn_td_set_logic_page(0);
		reset_both();
		int cpp_ret = p.cpp->Draw_Me(1);
		int rust_ret = cnc_textbtn_td_draw_me(p.rust, 1);
		check_eq(cpp_ret, rust_ret, "Draw_Me return agrees");
		check_eq(0, from_cpp().hide_calls, "no hide away from SeenBuff");
		check_eq(0, from_cpp().show_calls, "no show away from SeenBuff");
		check_eq(1, from_cpp().box_calls, "the body still paints");
		compare_records();

		CNC_TextButton_Set_Logic_Page(1);
		cnc_textbtn_td_set_logic_page(1);
		free_pair(p);
	}

	std::printf("==> FontHeight and FontYSpacing drive the fitted height\n");
	{
		case_index++;
		char text[] = "Go";
		CNC_TextButton_Set_Font(9, 4);
		cnc_textbtn_td_set_font(9, 4);
		Pair p = make_pair(1, text, 2, 0, 0, -1, -1, 0);
		compare_state(p);
		check_eq(15, p.cpp->Height, "9 + 4 + 2");
		free_pair(p);
		CNC_TextButton_Set_Font(12, 3);
		cnc_textbtn_td_set_font(12, 3);
	}

	std::printf("==> the style is stored verbatim\n");
	{
		case_index++;
		char text[] = "Go";
		Pair p = make_pair(1, text, 0x0102, 0, 0, 30, 12, 0);
		p.cpp->Set_Style((TextPrintType)0x0201);
		cnc_textbtn_td_set_style(p.rust, 0x0201);
		compare_state(p);
		check_eq(0x0201, (int)p.cpp->PrintFlags,
			"Set_Style stores the argument");
		free_pair(p);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
