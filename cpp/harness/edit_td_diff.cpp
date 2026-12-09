// Differential harness for the TiberianDawn `EditClass`.
//
// The C++ side is the shipped `EDIT.CPP` over the de-virtualised
// `ControlClass`/`GadgetClass` closure; the Rust side is `rust/cnc_edit_td`.
// Both are driven with the same inputs, and both record what the drawing,
// font and keyboard seams were asked to do. Every observable is checked
// against the shipped behaviour and against the other side: the constructor's
// exact sizing arithmetic and flag mask, `Set_Text`, `Handle_Key`'s character
// filter, `Action`'s focus/pseudo-key/ASCII routing, and the paint sequence.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/edit_td/editstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] CNC_Edit_Record` in that crate. Unlike Red Alert, TiberianDawn's
// `Color` is an `int` (`EDIT.H:88`), the constructor keeps the print flags
// verbatim (`EDIT.CPP:83`), sets `Color = CC_GREEN` (`EDIT.CPP:85`) and derives
// the height as `FontHeight+2` (`EDIT.CPP:96`).
//
// The base and own fields are implicitly private, so the harness is compiled
// with `-fno-access-control`; the differential reads the shipped state
// directly.

#include "edit.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in editstub.cpp) ---------------------------

struct CNC_Edit_Record {
	int DrawMeForced;
	int DrawMeResult;
	int DrawBgCalls;
	int DrawTextCalls;
	int DrawTextLen;
	int DrawTextX;
	int DrawTextY;
	int DrawTextColor;
	int DrawTextFlags;
	int DrawTextWidth;
	int HideMouseCalls;
	int HideMouseX1;
	int HideMouseY1;
	int HideMouseX2;
	int HideMouseY2;
	int ShowCalls;
	int DrawBoxCalls;
	int DrawBoxX;
	int DrawBoxY;
	int DrawBoxW;
	int DrawBoxH;
	int DrawBoxStyle;
	int DrawBoxFilled;
	int StringWidthCalls;
	int StringWidthLast;
	int StringWidthResult;
	int CharWidthCalls;
	int CharWidthLast;
	int CharWidthResult;
	int FontHeight;
	int FontXSpacing;
};

extern "C" const CNC_Edit_Record *CNC_Edit_Record_Get(void);
extern "C" void CNC_Edit_Record_Reset(void);
extern "C" void CNC_Edit_Set_Logic_Page(int on_seen);
extern "C" void CNC_Edit_Set_Color_Scheme(RemapControlType *scheme);
extern "C" void CNC_Edit_Set_Font(int height, int x_spacing);
extern "C" void CNC_Edit_Set_Keyboard_Ascii(int ascii);
extern "C" void CNC_Edit_Reset_Focus(void);
extern "C" void *CNC_Edit_Get_Focused(void);

// --- the Rust recorder ---------------------------------------------------

struct RustEditRecord {
	int32_t DrawMeForced;
	int32_t DrawMeResult;
	int32_t DrawBgCalls;
	int32_t DrawTextCalls;
	int32_t DrawTextLen;
	int32_t DrawTextX;
	int32_t DrawTextY;
	int32_t DrawTextColor;
	int32_t DrawTextFlags;
	int32_t DrawTextWidth;
	int32_t HideMouseCalls;
	int32_t HideMouseX1;
	int32_t HideMouseY1;
	int32_t HideMouseX2;
	int32_t HideMouseY2;
	int32_t ShowCalls;
	int32_t DrawBoxCalls;
	int32_t DrawBoxX;
	int32_t DrawBoxY;
	int32_t DrawBoxW;
	int32_t DrawBoxH;
	int32_t DrawBoxStyle;
	int32_t DrawBoxFilled;
	int32_t StringWidthCalls;
	int32_t StringWidthLast;
	int32_t StringWidthResult;
	int32_t CharWidthCalls;
	int32_t CharWidthLast;
	int32_t CharWidthResult;
	int32_t FontHeight;
	int32_t FontXSpacing;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_edit_create(int id, char *text, int max_len, uint16_t flags,
                      int x, int y, int w, int h, uint32_t style);
void cnc_edit_destroy(void *edit);
int cnc_edit_get_x(const void *edit);
int cnc_edit_get_y(const void *edit);
int cnc_edit_get_width(const void *edit);
int cnc_edit_get_height(const void *edit);
uint32_t cnc_edit_get_flags(const void *edit);
uint32_t cnc_edit_get_id(const void *edit);
int cnc_edit_get_to_repaint(const void *edit);
int cnc_edit_get_max_length(const void *edit);
int cnc_edit_get_length(const void *edit);
uint32_t cnc_edit_get_edit_flags(const void *edit);
uint16_t cnc_edit_get_text_flags(const void *edit);
int cnc_edit_get_read_only(const void *edit);
int cnc_edit_get_color(const void *edit);
char *cnc_edit_get_text(const void *edit);
void cnc_edit_set_read_only(void *edit, int rdonly);
void cnc_edit_set_color(void *edit, int color);
void cnc_edit_set_edit_flags(void *edit, uint32_t flags);
void cnc_edit_set_text(void *edit, char *text, int max_len);
int cnc_edit_draw_me(void *edit, int forced);
int cnc_edit_action(void *edit, uint32_t flags, int key_in, int *key_out);
int cnc_edit_handle_key(void *edit, uint32_t ascii);
void cnc_edit_set_focus(void *edit);
void cnc_edit_draw_background(void *edit);
void cnc_edit_draw_text(void *edit, const char *text);
const RustEditRecord *cnc_edit_record(void);
void cnc_edit_record_reset(void);
void cnc_edit_set_logic_page(int on_seen);
void cnc_edit_set_color_scheme(char *scheme);
void cnc_edit_set_font(int height, int x_spacing);
void cnc_edit_set_keyboard_ascii(int ascii);
void cnc_edit_reset_focus(void);
void *cnc_edit_get_focused(void);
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

void check_u32(unsigned expected, unsigned actual, const char *what)
{
	check_eq((int)expected, (int)actual, what);
}

void check_ptr(const void *used, const void *expected, const char *what)
{
	checks++;
	if (used != expected) {
		failures++;
		std::printf("FAIL case %d: %s\n", case_index, what);
	}
}

struct State {
	int x, y, w, h;
	unsigned flags;
	unsigned id;
	int repaint;
	int maxlen;
	int len;
	unsigned edit_flags;
	unsigned text_flags;
	int read_only;
	int color;
	const void *text;
};

State cpp_state(const EditClass &e)
{
	State s;
	std::memset(&s, 0, sizeof(s));
	s.x = e.X;
	s.y = e.Y;
	s.w = e.Width;
	s.h = e.Height;
	s.flags = e.Flags;
	s.id = e.ID;
	s.repaint = e.IsToRepaint ? 1 : 0;
	s.maxlen = e.MaxLength;
	s.len = e.Length;
	s.edit_flags = (unsigned)e.EditFlags;
	s.text_flags = (unsigned)e.TextFlags;
	s.read_only = e.IsReadOnly;
	s.color = e.Color;
	s.text = e.String;
	return s;
}

State rust_state(void *e)
{
	State s;
	std::memset(&s, 0, sizeof(s));
	s.x = cnc_edit_get_x(e);
	s.y = cnc_edit_get_y(e);
	s.w = cnc_edit_get_width(e);
	s.h = cnc_edit_get_height(e);
	s.flags = cnc_edit_get_flags(e);
	s.id = cnc_edit_get_id(e);
	s.repaint = cnc_edit_get_to_repaint(e);
	s.maxlen = cnc_edit_get_max_length(e);
	s.len = cnc_edit_get_length(e);
	s.edit_flags = cnc_edit_get_edit_flags(e);
	s.text_flags = cnc_edit_get_text_flags(e);
	s.read_only = cnc_edit_get_read_only(e);
	s.color = cnc_edit_get_color(e);
	s.text = cnc_edit_get_text(e);
	return s;
}

void check_state_same(const State &cpp, const State &rust)
{
	check_eq(cpp.x, rust.x, "x agrees");
	check_eq(cpp.y, rust.y, "y agrees");
	check_eq(cpp.w, rust.w, "width agrees");
	check_eq(cpp.h, rust.h, "height agrees");
	check_u32(cpp.flags, rust.flags, "flags agree");
	check_u32(cpp.id, rust.id, "ID agrees");
	check_eq(cpp.repaint, rust.repaint, "the repaint flag agrees");
	check_eq(cpp.maxlen, rust.maxlen, "MaxLength agrees");
	check_eq(cpp.len, rust.len, "Length agrees");
	check_u32(cpp.edit_flags, rust.edit_flags, "EditFlags agree");
	check_u32(cpp.text_flags, rust.text_flags, "TextFlags agree");
	check_eq(cpp.read_only, rust.read_only, "IsReadOnly agrees");
	check_eq(cpp.color, rust.color, "Color agrees");
}

void check_record_same(const char *where)
{
	const CNC_Edit_Record *c = CNC_Edit_Record_Get();
	const RustEditRecord *r = cnc_edit_record();
	checks++;
	if (c->DrawBgCalls != r->DrawBgCalls ||
		c->DrawTextCalls != r->DrawTextCalls ||
		c->HideMouseCalls != r->HideMouseCalls ||
		c->ShowCalls != r->ShowCalls ||
		c->DrawBoxCalls != r->DrawBoxCalls ||
		c->StringWidthCalls != r->StringWidthCalls ||
		c->CharWidthCalls != r->CharWidthCalls) {
		failures++;
		std::printf("FAIL case %d: %s recorder counts "
			"(cpp bg %d text %d hide %d show %d box %d sw %d cw %d, "
			"rust bg %d text %d hide %d show %d box %d sw %d cw %d)\n",
			case_index, where,
			c->DrawBgCalls, c->DrawTextCalls, c->HideMouseCalls, c->ShowCalls, c->DrawBoxCalls, c->StringWidthCalls, c->CharWidthCalls,
			r->DrawBgCalls, r->DrawTextCalls, r->HideMouseCalls, r->ShowCalls, r->DrawBoxCalls, r->StringWidthCalls, r->CharWidthCalls);
	}
	check_eq(c->HideMouseX1, r->HideMouseX1, "hide x1 agrees");
	check_eq(c->HideMouseY1, r->HideMouseY1, "hide y1 agrees");
	check_eq(c->HideMouseX2, r->HideMouseX2, "hide x2 agrees");
	check_eq(c->HideMouseY2, r->HideMouseY2, "hide y2 agrees");
	check_eq(c->DrawBoxX, r->DrawBoxX, "box x agrees");
	check_eq(c->DrawBoxY, r->DrawBoxY, "box y agrees");
	check_eq(c->DrawBoxW, r->DrawBoxW, "box width agrees");
	check_eq(c->DrawBoxH, r->DrawBoxH, "box height agrees");
	check_eq(c->DrawBoxStyle, r->DrawBoxStyle, "box style agrees");
	check_eq(c->DrawBoxFilled, r->DrawBoxFilled, "box fill agrees");
	check_eq(c->DrawTextLen, r->DrawTextLen, "text length agrees");
	check_eq(c->DrawTextX, r->DrawTextX, "text x agrees");
	check_eq(c->DrawTextY, r->DrawTextY, "text y agrees");
	check_eq(c->DrawTextColor, r->DrawTextColor, "text color agrees");
	check_eq(c->DrawTextFlags, r->DrawTextFlags, "text flags agree");
	check_eq(c->DrawTextWidth, r->DrawTextWidth, "text width agrees");
	check_eq(c->StringWidthResult, r->StringWidthResult,
		"pixel width agrees");
	check_eq(c->CharWidthResult, r->CharWidthResult,
		"char pixel width agrees");
	check_eq(c->CharWidthLast, r->CharWidthLast, "char pixel char agrees");
}

void reset_all(void)
{
	CNC_Edit_Record_Reset();
	cnc_edit_record_reset();
	CNC_Edit_Reset_Focus();
	cnc_edit_reset_focus();
}

struct Pair {
	EditClass cpp;
	void *rust;

	Pair(int id, char *text, int maxlen, unsigned short flags, int x, int y,
		int w, int h, EditClass::EditStyle style)
		: cpp(id, text, maxlen, (TextPrintType)flags, x, y, w, h, style),
		  rust(cnc_edit_create(id, text, maxlen, flags, x, y, w, h, (uint32_t)style))
	{
	}

	~Pair()
	{
		cnc_edit_destroy(rust);
	}

	int action(unsigned flags, int key_in, int *cpp_key, int *rust_key)
	{
		KeyNumType key = (KeyNumType)key_in;
		int cpp_ret = cpp.Action(flags, key);
		int rust_out = key_in;
		int rust_ret = cnc_edit_action(rust, flags, key_in, &rust_out);
		*cpp_key = (int)key;
		*rust_key = rust_out;
		check_eq(cpp_ret, rust_ret, "Action return agrees");
		check_eq(*cpp_key, *rust_key, "Action key agrees");
		return cpp_ret;
	}

	int handle_key(int ascii)
	{
		int cpp_ret = cpp.Handle_Key((KeyASCIIType)ascii);
		int rust_ret = cnc_edit_handle_key(rust, (uint32_t)ascii);
		check_eq(cpp_ret, rust_ret, "Handle_Key return agrees");
		return cpp_ret;
	}

	int draw_me(int forced)
	{
		int cpp_ret = cpp.Draw_Me(forced);
		int rust_ret = cnc_edit_draw_me(rust, forced);
		check_eq(cpp_ret, rust_ret, "Draw_Me return agrees");
		return cpp_ret;
	}

	// `EDIT.CPP:166-198`: the hide/show pair, the background and the text.
	void full_draw_pair(int forced, bool hide)
	{
		CNC_Edit_Set_Logic_Page(hide ? 1 : 0);
		cnc_edit_set_logic_page(hide ? 1 : 0);
		CNC_Edit_Record_Reset();
		cnc_edit_record_reset();
		draw_me(forced);
		check_record_same("Draw_Me");
	}
};

} // namespace

int main()
{
	std::printf("==> the shipped constructor state\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "ab");
		Pair p(7, buf, 8, (unsigned short)(TPF_CENTER | 0x0002), 10, 20, 30, 40,
			EditClass::ALPHANUMERIC);
		State cpp = cpp_state(p.cpp);
		State rust = rust_state(p.rust);
		// TiberianDawn keeps the flags verbatim (`EDIT.CPP:83`).
		check_u32(0x0002u | (unsigned)TPF_CENTER, cpp.text_flags, "TPF_CENTER survives");
		check_u32(0x0002u | (unsigned)TPF_CENTER, rust.text_flags, "TPF_CENTER survives (Rust)");
		check_u32((unsigned)EditClass::ALPHANUMERIC, cpp.edit_flags, "style stored");
		check_eq(3, cpp.color, "Color is CC_GREEN");
		check_eq(3, rust.color, "Color is CC_GREEN (Rust)");
		check_eq(7, cpp.maxlen, "MaxLength is max_len-1");
		check_eq(2, cpp.len, "Length is the string length");
		check_eq(0, cpp.read_only, "IsReadOnly starts 0");
		check_eq(7, (int)cpp.id, "the ID is stored");
		check_eq(GadgetClass::LEFTPRESS, (int)(cpp.flags & GadgetClass::LEFTPRESS), "LEFTPRESS is set");
		check_state_same(cpp, rust);
		check_ptr(cpp.text, rust.text, "the text pointer is the caller's buffer");
	}

	std::printf("==> the derived size arithmetic\n");
	{
		case_index++;
		reset_all();
		CNC_Edit_Set_Font(12, 1);
		cnc_edit_set_font(12, 1);
		char buf[8];
		buf[0] = '\0';
		Pair p(1, buf, 5, 0, 0, 0, -1, -1, EditClass::ALPHANUMERIC);
		State cpp = cpp_state(p.cpp);
		State rust = rust_state(p.rust);
		// TiberianDawn uses FontHeight+2 (`EDIT.CPP:96`).
		check_eq(14, cpp.h, "FontHeight+2");
		check_eq(14, rust.h, "FontHeight+2 (Rust)");
		// (CharPixel('X') + FontXSpacing) * (MaxLength+1) + 2, at 7 pixels.
		check_eq((7 + 1) * (4 + 1) + 2, cpp.w,
			"(CharPixel+FontXSpacing)*(MaxLength+1)+2");
		check_state_same(cpp, rust);

		char buf2[8];
		std::strcpy(buf2, "abcd");
		Pair q(1, buf2, 5, 0, 0, 0, -1, 5, EditClass::ALPHANUMERIC);
		State cq = cpp_state(q.cpp);
		State rq = rust_state(q.rust);
		check_eq(4 * 7 + 6, cq.w, "String_Pixel_Width + 6");
		check_eq(4 * 7 + 6, rq.w, "String_Pixel_Width + 6 (Rust)");
		check_eq(5, cq.h, "an explicit height is kept");
		check_state_same(cq, rq);
	}

	std::printf("==> Set_Text recomputes the length\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "ab");
		Pair p(1, buf, 8, 0, 0, 0, 10, 10, EditClass::ALPHANUMERIC);
		char other[8];
		std::strcpy(other, "hello");
		p.cpp.Set_Text(other, 6);
		cnc_edit_set_text(p.rust, other, 6);
		State cpp = cpp_state(p.cpp);
		State rust = rust_state(p.rust);
		check_eq(5, cpp.maxlen, "MaxLength is max_len-1");
		check_eq(5, cpp.len, "Length follows the new string");
		check_eq(1, cpp.repaint, "Set_Text flags the redraw");
		check_state_same(cpp, rust);
	}

	std::printf("==> Handle_Key: backspace, return and rejection\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "abc");
		Pair p(3, buf, 8, 0, 0, 0, 40, 10, EditClass::ALPHANUMERIC);
		p.cpp.Set_Focus();
		cnc_edit_set_focus(p.rust);
		check_eq(1, CNC_Edit_Get_Focused() == (void *)&p.cpp,
			"the C++ focus is the gadget");
		check_eq(1, cnc_edit_get_focused() == p.rust,
			"the Rust focus is the gadget");

		p.handle_key(KA_BACKSPACE);
		check_eq(2, cpp_state(p.cpp).len, "backspace deleted one character");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));

		p.handle_key(KA_RETURN);
		check_eq(1, CNC_Edit_Get_Focused() == 0, "return cleared the C++ focus");
		check_eq(1, cnc_edit_get_focused() == 0, "return cleared the Rust focus");

		char empty[8];
		empty[0] = '\0';
		Pair q(1, empty, 8, 0, 0, 0, 60, 10, EditClass::ALPHANUMERIC);
		q.handle_key(0x01);
		check_eq(0, cpp_state(q.cpp).len, "an invisible character is rejected");
		check_state_same(cpp_state(q.cpp), rust_state(q.rust));

		char sp[8];
		sp[0] = '\0';
		Pair r(1, sp, 8, 0, 0, 0, 60, 10, EditClass::ALPHANUMERIC);
		r.handle_key(' ');
		check_eq(0, cpp_state(r.cpp).len, "a leading space is rejected");
		check_state_same(cpp_state(r.cpp), rust_state(r.rust));
	}

	std::printf("==> Handle_Key admits and upper-cases a legal character\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		buf[0] = '\0';
		Pair p(1, buf, 8, 0, 0, 0, 60, 10,
			(EditClass::EditStyle)(EditClass::UPPERCASE | EditClass::ALPHA |
				EditClass::NUMERIC | EditClass::MISC));
		p.handle_key('q');
		check_eq(1, cpp_state(p.cpp).len, "the character was admitted");
		check_eq('Q', buf[0], "UPPERCASE forces the upper case");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("==> Handle_Key enforces MaxLength\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "ab");
		Pair p(1, buf, 3, 0, 0, 0, 100, 10, EditClass::ALPHANUMERIC);
		check_eq(2, cpp_state(p.cpp).maxlen, "MaxLength is 2");
		p.handle_key('c');
		check_eq(2, cpp_state(p.cpp).len, "the string is full");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("==> Handle_Key enforces the pixel width\n");
	{
		case_index++;
		reset_all();
		CNC_Edit_Set_Font(12, 1);
		cnc_edit_set_font(12, 1);
		char buf[8];
		std::strcpy(buf, "abcdefg");
		Pair p(1, buf, 8, 0, 0, 0, 9, 5, EditClass::ALPHANUMERIC);
		p.handle_key('x');
		check_eq(7, cpp_state(p.cpp).len, "the width check rejects the char");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("==> Handle_Key filters on the edit style\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		buf[0] = '\0';
		Pair n(1, buf, 8, 0, 0, 0, 60, 10, EditClass::NUMERIC);
		n.handle_key('x');
		check_eq(0, cpp_state(n.cpp).len, "alpha is rejected under NUMERIC");
		n.handle_key('5');
		check_eq(1, cpp_state(n.cpp).len, "a digit is accepted under NUMERIC");
		check_state_same(cpp_state(n.cpp), rust_state(n.rust));
	}

	std::printf("==> Action: read-only, focus, ESC and ASCII routing\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "ab");
		Pair ro(1, buf, 8, 0, 0, 0, 60, 10, EditClass::ALPHANUMERIC);
		ro.cpp.Set_Read_Only(1);
		cnc_edit_set_read_only(ro.rust, 1);
		int ck, rk;
		int cpp_ret = ro.action(GadgetClass::LEFTPRESS, KN_NONE, &ck, &rk);
		check_eq(0, cpp_ret, "a read-only box returns false");
		check_eq(1, CNC_Edit_Get_Focused() == 0, "no C++ focus was taken");

		Pair p(2, buf, 8, 0, 0, 0, 60, 10, EditClass::ALPHANUMERIC);
		p.action(GadgetClass::LEFTPRESS, KN_NONE, &ck, &rk);
		check_eq(1, CNC_Edit_Get_Focused() == (void *)&p.cpp,
			"LEFTPRESS sets the C++ focus");
		check_eq(1, cnc_edit_get_focused() == p.rust,
			"LEFTPRESS sets the Rust focus");
		check_eq(KN_NONE, rk, "no pseudo-key was returned");
		check_eq(1, cpp_state(p.cpp).repaint, "Flag_To_Redraw ran");

		// ESC consumes the keyboard event.
		int esc_cpp, esc_rust;
		p.cpp.Set_Focus();
		cnc_edit_set_focus(p.rust);
		int ret = p.action(GadgetClass::KEYBOARD, KN_ESC, &esc_cpp, &esc_rust);
		check_eq(1, CNC_Edit_Get_Focused() == 0, "ESC cleared the C++ focus");
		check_eq(1, cnc_edit_get_focused() == 0, "ESC cleared the Rust focus");
		check_eq(KN_ESC, esc_rust, "the ESC key is passed on");
	}

	std::printf("==> Action routes a printable key through Handle_Key\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		buf[0] = '\0';
		Pair p(1, buf, 8, 0, 0, 0, 60, 10, EditClass::ALPHANUMERIC);
		p.cpp.Set_Focus();
		cnc_edit_set_focus(p.rust);
		CNC_Edit_Set_Keyboard_Ascii('A');
		cnc_edit_set_keyboard_ascii('A');
		int ck, rk;
		int ret = p.action(GadgetClass::KEYBOARD, 'A', &ck, &rk);
		// The character was handled, so the key is cleared to KN_NONE.
		check_eq(1, cpp_state(p.cpp).len, "the character was added");
		check_eq(KN_NONE, rk, "the consumed key becomes KN_NONE");
		check_eq(1, cpp_state(p.cpp).repaint, "Handle_Key flagged the redraw");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("==> the paint sequence\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "abc");
		Pair p(1, buf, 8, 0, 10, 20, 30, 5, EditClass::ALPHANUMERIC);
		p.cpp.Set_Focus();
		cnc_edit_set_focus(p.rust);
		p.full_draw_pair(1, false);
		State cpp = cpp_state(p.cpp);
		State rust = rust_state(p.rust);
		check_eq(0, cpp.repaint, "the flag was consumed");
		check_eq(0, rust.repaint, "the flag was consumed (Rust)");
		check_state_same(cpp, rust);

		// A second, unflagged draw does nothing.
		p.full_draw_pair(0, false);
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("==> Draw_Background draws the green box\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "abc");
		Pair p(1, buf, 8, 0, 10, 20, 30, 40, EditClass::ALPHANUMERIC);
		CNC_Edit_Record_Reset();
		cnc_edit_record_reset();
		p.cpp.Draw_Background();
		cnc_edit_draw_background(p.rust);
		const CNC_Edit_Record *c = CNC_Edit_Record_Get();
		const RustEditRecord *r = cnc_edit_record();
		check_eq(1, c->DrawBoxCalls, "one box was drawn");
		check_eq(1, r->DrawBoxCalls, "one box was drawn (Rust)");
		check_eq(c->DrawBoxX, r->DrawBoxX, "box x agrees");
		check_eq(c->DrawBoxY, r->DrawBoxY, "box y agrees");
		check_eq(c->DrawBoxW, r->DrawBoxW, "box w agrees");
		check_eq(c->DrawBoxH, r->DrawBoxH, "box h agrees");
		check_eq(BOXSTYLE_GREEN_BOX, c->DrawBoxStyle, "BOXSTYLE_GREEN_BOX == 4");
		check_eq(4, c->DrawBoxStyle, "the style is the same 4 as BOX");
		check_eq(1, c->DrawBoxFilled, "the box is filled");
		check_record_same("Draw_Background");
	}

	std::printf("==> Draw_Text mirrors the paint call\n");
	{
		case_index++;
		reset_all();
		CNC_Edit_Set_Font(12, 1);
		cnc_edit_set_font(12, 1);
		char buf[8];
		std::strcpy(buf, "abc");
		Pair p(1, buf, 8, 0, 10, 20, 200, 5, EditClass::ALPHANUMERIC);
		p.cpp.Set_Focus();
		cnc_edit_set_focus(p.rust);
		CNC_Edit_Record_Reset();
		cnc_edit_record_reset();
		p.cpp.Draw_Text(buf);
		cnc_edit_draw_text(p.rust, buf);
		check_record_same("Draw_Text");
		// The focus is held, so the last recorded call is the cursor underline
		// (`EDIT.CPP:353-357`): x = X+1+String_Pixel_Width(text), width = -1.
		// String_Pixel_Width("abc") is 3*7 = 21 under the stub.
		const CNC_Edit_Record *c = CNC_Edit_Record_Get();
		check_eq(2, c->DrawTextCalls, "the text and the cursor underscore");
		check_eq(11 + 21, c->DrawTextX, "X+1+String_Pixel_Width");
		check_eq(21, c->DrawTextY, "Y+1");
		check_eq(-1, c->DrawTextWidth, "the underline carries no width");
		check_eq(3, c->DrawTextColor, "the CC_GREEN the constructor set");
	}

	std::printf("==> Set_Color changes the text colour\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "abc");
		Pair p(1, buf, 8, 0, 10, 20, 200, 5, EditClass::ALPHANUMERIC);
		p.cpp.Set_Color(9);
		cnc_edit_set_color(p.rust, 9);
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("\nall ok: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}