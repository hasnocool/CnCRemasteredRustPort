// Differential harness for the Red Alert `EditClass`.
//
// The C++ side is the shipped `EDIT.CPP` over the de-virtualised
// `ControlClass`/`GadgetClass` closure; the Rust side is `rust/cnc_edit`.
// Both are driven with the same inputs, and both record what the drawing,
// font and keyboard seams were asked to do. Every observable is checked
// against the shipped behaviour and against the other side: the constructor's
// exact sizing arithmetic and flag mask, `Set_Text`, `Handle_Key`'s character
// filter, `Action`'s focus/pseudo-key/ASCII routing, and the paint sequence.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/edit/editstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] CNC_Edit_Record` in that crate.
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
	int HideCalls;
	int HideX1;
	int HideY1;
	int HideX2;
	int HideY2;
	int ShowCalls;
	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;
	int BoxStyle;
	int BoxFilled;
	int PrintCalls;
	unsigned PrintX;
	unsigned PrintY;
	int PrintForeNull;
	int PrintForeIsScheme;
	unsigned PrintBack;
	unsigned short PrintFlag;
	int PrintWidth;
	const char *PrintText;
	int PixelCalls;
	unsigned PixelWidth;
	const char *PixelText;
	int CharPixelCalls;
	int CharPixelWidth;
	int CharPixelChar;
	int KeyboardCalls;
	int KeyboardKey;
	int KeyboardAscii;
	int RectCalls;
	int RectX1;
	int RectY1;
	int RectX2;
	int RectY2;
	int RectColor;
};

extern "C" const CNC_Edit_Record *CNC_Edit_Record_Get(void);
extern "C" void CNC_Edit_Record_Reset(void);
extern "C" void CNC_Edit_Set_Logic_Page(int on_seen);
extern "C" void CNC_Edit_Set_Color_Scheme(RemapControlType *scheme);
extern "C" void CNC_Edit_Set_Font(int height, int x_spacing);
extern "C" void CNC_Edit_Set_Keyboard_Ascii(int ascii);
extern "C" void CNC_Edit_Reset_Focus(void);
extern "C" void *CNC_Edit_Get_Focused(void);

// --- the Rust recorder (`CNC_Edit_Record`) --------------------------------

struct RustEditRecord {
	int32_t HideCalls;
	int32_t HideX1;
	int32_t HideY1;
	int32_t HideX2;
	int32_t HideY2;
	int32_t ShowCalls;
	int32_t BoxCalls;
	int32_t BoxX;
	int32_t BoxY;
	int32_t BoxW;
	int32_t BoxH;
	int32_t BoxStyle;
	int32_t BoxFilled;
	int32_t PrintCalls;
	uint32_t PrintX;
	uint32_t PrintY;
	int32_t PrintForeNull;
	int32_t PrintForeIsScheme;
	uint32_t PrintBack;
	uint16_t PrintFlag;
	int32_t PrintWidth;
	const char *PrintText;
	int32_t PixelCalls;
	uint32_t PixelWidth;
	const char *PixelText;
	int32_t CharPixelCalls;
	int32_t CharPixelWidth;
	int32_t CharPixelChar;
	int32_t KeyboardCalls;
	int32_t KeyboardKey;
	int32_t KeyboardAscii;
	int32_t RectCalls;
	int32_t RectX1;
	int32_t RectY1;
	int32_t RectX2;
	int32_t RectY2;
	int32_t RectColor;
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
char *cnc_edit_get_text(const void *edit);
void cnc_edit_set_read_only(void *edit, int rdonly);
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
}

void check_record_same(const char *where)
{
	const CNC_Edit_Record *c = CNC_Edit_Record_Get();
	const RustEditRecord *r = cnc_edit_record();
	checks++;
	if (c->HideCalls != r->HideCalls || c->ShowCalls != r->ShowCalls ||
		c->BoxCalls != r->BoxCalls || c->PrintCalls != r->PrintCalls ||
		c->PixelCalls != r->PixelCalls ||
		c->CharPixelCalls != r->CharPixelCalls ||
		c->KeyboardCalls != r->KeyboardCalls ||
		c->RectCalls != r->RectCalls) {
		failures++;
		std::printf("FAIL case %d: %s recorder counts "
			"(cpp %d/%d/%d/%d, rust %d/%d/%d/%d)\n", case_index, where,
			c->HideCalls, c->BoxCalls, c->PrintCalls, c->KeyboardCalls,
			r->HideCalls, r->BoxCalls, r->PrintCalls, r->KeyboardCalls);
	}
	check_eq(c->HideX1, r->HideX1, "hide x1 agrees");
	check_eq(c->HideY1, r->HideY1, "hide y1 agrees");
	check_eq(c->HideX2, r->HideX2, "hide x2 agrees");
	check_eq(c->HideY2, r->HideY2, "hide y2 agrees");
	check_eq(c->BoxX, r->BoxX, "box x agrees");
	check_eq(c->BoxY, r->BoxY, "box y agrees");
	check_eq(c->BoxW, r->BoxW, "box width agrees");
	check_eq(c->BoxH, r->BoxH, "box height agrees");
	check_eq(c->BoxStyle, r->BoxStyle, "box style agrees");
	check_eq(c->BoxFilled, r->BoxFilled, "box fill agrees");
	check_u32(c->PrintX, r->PrintX, "print x agrees");
	check_u32(c->PrintY, r->PrintY, "print y agrees");
	check_eq(c->PrintForeNull, r->PrintForeNull, "print fore agrees");
	check_eq(c->PrintForeIsScheme, r->PrintForeIsScheme,
		"print fore is the scheme");
	check_u32(c->PrintBack, r->PrintBack, "print back agrees");
	check_u32(c->PrintFlag, r->PrintFlag, "print flag agrees");
	check_eq(c->PrintWidth, r->PrintWidth, "print width agrees");
	check_ptr(c->PrintText, r->PrintText, "print text agrees");
	check_u32(c->PixelWidth, r->PixelWidth, "pixel width agrees");
	check_ptr(c->PixelText, r->PixelText, "pixel text agrees");
	check_eq(c->CharPixelWidth, r->CharPixelWidth, "char pixel width agrees");
	check_eq(c->CharPixelChar, r->CharPixelChar, "char pixel char agrees");
	check_eq(c->KeyboardKey, r->KeyboardKey, "keyboard key agrees");
	check_eq(c->KeyboardAscii, r->KeyboardAscii, "keyboard ascii agrees");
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
		check_u32(0x0002u, cpp.text_flags, "TPF_CENTER is cleared, 0x0002 kept");
		check_eq(7, cpp.maxlen, "MaxLength is max_len-1");
		check_eq(2, cpp.len, "Length is the string length");
		check_eq(0, cpp.read_only, "IsReadOnly starts 0");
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
		check_eq(13, cpp.h, "FontHeight+1");
		check_eq((6 + 1) * (4 + 1) + 2, cpp.w, "(CharPixel+FontXSpacing)*(MaxLength+1)+2");
		check_state_same(cpp, rust);

		char buf2[8];
		std::strcpy(buf2, "abcd");
		Pair q(1, buf2, 5, 0, 0, 0, -1, 5, EditClass::ALPHANUMERIC);
		State cq = cpp_state(q.cpp);
		State rq = rust_state(q.rust);
		check_eq(4 * 6 + 6, cq.w, "String_Pixel_Width + 6");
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
		check_eq(1, CNC_Edit_Get_Focused() == &p.cpp, "the C++ focus is the gadget");
		check_eq(1, cnc_edit_get_focused() == p.rust, "the Rust focus is the gadget");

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

	std::printf("==> Action: read-only, focus, ESC and ASCII routing\n");
	{
		case_index++;
		reset_all();
		char buf[8];
		std::strcpy(buf, "ab");
		Pair p(7, buf, 8, 0, 0, 0, 40, 10, EditClass::ALPHANUMERIC);
		p.cpp.Set_Read_Only(1);
		cnc_edit_set_read_only(p.rust, 1);
		int ck = 0, rk = 0;
		p.action(EditClass::LEFTPRESS, 1234, &ck, &rk);
		check_eq(1234, ck, "a read-only box leaves the key alone");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));

		p.cpp.Set_Read_Only(0);
		cnc_edit_set_read_only(p.rust, 0);
		p.action(EditClass::LEFTPRESS, 0, &ck, &rk);
		check_eq(0, ck, "LEFTPRESS is consumed, so the key is untouched");
		check_eq(1, CNC_Edit_Get_Focused() == &p.cpp, "the C++ focus moved");
		check_eq(1, cnc_edit_get_focused() == p.rust, "the Rust focus moved");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));

		p.action(EditClass::KEYBOARD, KN_ESC, &ck, &rk);
		check_eq(KN_ESC, ck, "Esc leaves the key alone");
		check_eq(1, CNC_Edit_Get_Focused() == 0, "Esc cleared the C++ focus");
		check_eq(1, cnc_edit_get_focused() == 0, "Esc cleared the Rust focus");

		Pair q(7, buf, 8, 0, 0, 0, 60, 10, EditClass::ALPHANUMERIC);
		q.cpp.Set_Focus();
		cnc_edit_set_focus(q.rust);
		CNC_Edit_Set_Keyboard_Ascii('z');
		cnc_edit_set_keyboard_ascii('z');
		reset_all();
		// `reset_all` clears the focus; take it again.
		q.cpp.Set_Focus();
		cnc_edit_set_focus(q.rust);
		q.action(EditClass::KEYBOARD, 'z', &ck, &rk);
		check_eq(0, ck, "the consumed key is KN_NONE");
		check_eq(3, q.cpp.Length, "the ASCII reached Handle_Key");
		check_state_same(cpp_state(q.cpp), rust_state(q.rust));
	}

	std::printf("==> Draw_Me records the shipped paint sequence\n");
	{
		case_index++;
		reset_all();
		CNC_Edit_Set_Logic_Page(1);
		cnc_edit_set_logic_page(1);
		CNC_Edit_Set_Color_Scheme(0);
		cnc_edit_set_color_scheme(0);
		char buf[8];
		std::strcpy(buf, "hi");
		Pair p(1, buf, 8, 0, 5, 6, 50, 20, EditClass::ALPHANUMERIC);

		// The constructor's Set_Text flags the gadget, so the first draw renders.
		p.draw_me(0);
		check_record_same("after the flagged draw");
		check_eq(1, CNC_Edit_Record_Get()->HideCalls, "nothing more to paint");

		p.draw_me(1);
		const CNC_Edit_Record *c = CNC_Edit_Record_Get();
		check_eq(2, c->HideCalls, "the mouse was hidden again");
		check_eq(2, c->ShowCalls, "the mouse was shown again");
		check_eq(2, c->BoxCalls, "the background was drawn again");
		check_eq(2, c->PrintCalls, "the text was printed again");
		check_eq(48, c->PrintWidth, "Width-2");
		check_eq((int)BOXSTYLE_BOX, c->BoxStyle, "BOXSTYLE_BOX");
		check_record_same("after a forced draw");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
