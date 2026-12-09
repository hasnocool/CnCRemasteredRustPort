// Differential harness for the Tiberian Dawn `ColorListClass`.
//
// The C++ side is the shipped `ColorListClass` over the closure stub; the Rust
// side is `rust/cnc_colrlist_td`. Both are driven with the same inputs, and
// both record what they asked the display layer to paint. Every recorded value
// is checked against the shipped arithmetic and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/colrlist_td/colrliststub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#define protected public
#include "colrlist.h"
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in colrliststub.cpp) -----------------------

struct CNC_ColorList_Record {
	int PrintCalls;
	int PrintX[8];
	int PrintY[8];
	int PrintText[8];
	int PrintLength[8];
	int PrintFore[8];
	int PrintBack[8];
	int PrintFlags[8];
	int PrintWidth[8];

	int DrawRectCalls;
	int DrawRectX1[4];
	int DrawRectY1[4];
	int DrawRectX2[4];
	int DrawRectY2[4];
	int DrawRectColor[4];

	int FillRectCalls;
	int FillRectX1[4];
	int FillRectY1[4];
	int FillRectX2[4];
	int FillRectY2[4];
	int FillRectColor[4];

	int TextStringCalls;
	int TextStringArg[8];
	int TextStringFirst[8];
	int TextStringLength[8];
};

extern "C" const CNC_ColorList_Record *CNC_ColorList_Record_Get(void);
extern "C" void CNC_ColorList_Record_Reset(void);

// --- the Rust recorder (`DrawRecord`) -------------------------------------

struct RustDrawRecord {
	int32_t PrintCalls;
	int32_t PrintX[8];
	int32_t PrintY[8];
	int32_t PrintText[8];
	int32_t PrintLength[8];
	int32_t PrintFore[8];
	int32_t PrintBack[8];
	int32_t PrintFlags[8];
	int32_t PrintWidth[8];

	int32_t DrawRectCalls;
	int32_t DrawRectX1[4];
	int32_t DrawRectY1[4];
	int32_t DrawRectX2[4];
	int32_t DrawRectY2[4];
	int32_t DrawRectColor[4];

	int32_t FillRectCalls;
	int32_t FillRectX1[4];
	int32_t FillRectY1[4];
	int32_t FillRectX2[4];
	int32_t FillRectY2[4];
	int32_t FillRectColor[4];

	int32_t TextStringCalls;
	int32_t TextStringArg[8];
	int32_t TextStringFirst[8];
	int32_t TextStringLength[8];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_colrlist_td_create(int id, int x, int y, int w, int h, uint16_t flags);
void cnc_colrlist_td_destroy(void *list);
int cnc_colrlist_td_add_item(void *list, const char *text, int8_t color);
int cnc_colrlist_td_add_item_int(void *list, int text, int8_t color);
void cnc_colrlist_td_remove_item(void *list, const char *text);
void cnc_colrlist_td_set_selected_style(void *list, uint32_t style, int color);
void cnc_colrlist_td_draw_entry(void *list, int index, int x, int y, int width, int selected);
int cnc_colrlist_td_get_x(const void *list);
int cnc_colrlist_td_get_y(const void *list);
int cnc_colrlist_td_get_width(const void *list);
int cnc_colrlist_td_get_height(const void *list);
uint32_t cnc_colrlist_td_get_flags(const void *list);
uint32_t cnc_colrlist_td_get_id(const void *list);
int cnc_colrlist_td_get_to_repaint(const void *list);
uint16_t cnc_colrlist_td_get_text_flags(const void *list);
int cnc_colrlist_td_get_line_height(const void *list);
int cnc_colrlist_td_get_line_count(const void *list);
int cnc_colrlist_td_get_selected_index(const void *list);
int cnc_colrlist_td_get_current_top_index(const void *list);
uint32_t cnc_colrlist_td_get_style(const void *list);
int cnc_colrlist_td_get_select_color(const void *list);
int cnc_colrlist_td_count(const void *list);
int cnc_colrlist_td_colors_count(const void *list);
const char *cnc_colrlist_td_get_item(const void *list, int index);
int cnc_colrlist_td_get_color(const void *list, int index);
void cnc_colrlist_td_set_line_height(int height);
void cnc_colrlist_td_record_reset(void);
const RustDrawRecord *cnc_colrlist_td_record(void);
}

// --- harness state --------------------------------------------------------

int CNC_ColorList_LineHeight = 10;

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct DrawSnapshot {
	int print_calls;
	int print_x[8], print_y[8], print_text[8], print_length[8];
	int print_fore[8], print_back[8], print_flags[8], print_width[8];

	int draw_calls;
	int draw_x1[4], draw_y1[4], draw_x2[4], draw_y2[4], draw_color[4];

	int fill_calls;
	int fill_x1[4], fill_y1[4], fill_x2[4], fill_y2[4], fill_color[4];

	int text_calls;
	int text_arg[8], text_first[8], text_length[8];
};

DrawSnapshot from_cpp(void)
{
	const CNC_ColorList_Record *r = CNC_ColorList_Record_Get();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.print_calls = r->PrintCalls;
	for (int i = 0; i < 8; i++) {
		s.print_x[i] = r->PrintX[i];
		s.print_y[i] = r->PrintY[i];
		s.print_text[i] = r->PrintText[i];
		s.print_length[i] = r->PrintLength[i];
		s.print_fore[i] = r->PrintFore[i];
		s.print_back[i] = r->PrintBack[i];
		s.print_flags[i] = r->PrintFlags[i];
		s.print_width[i] = r->PrintWidth[i];
		s.text_arg[i] = r->TextStringArg[i];
		s.text_first[i] = r->TextStringFirst[i];
		s.text_length[i] = r->TextStringLength[i];
	}
	s.draw_calls = r->DrawRectCalls;
	for (int i = 0; i < 4; i++) {
		s.draw_x1[i] = r->DrawRectX1[i];
		s.draw_y1[i] = r->DrawRectY1[i];
		s.draw_x2[i] = r->DrawRectX2[i];
		s.draw_y2[i] = r->DrawRectY2[i];
		s.draw_color[i] = r->DrawRectColor[i];
	}
	s.fill_calls = r->FillRectCalls;
	for (int i = 0; i < 4; i++) {
		s.fill_x1[i] = r->FillRectX1[i];
		s.fill_y1[i] = r->FillRectY1[i];
		s.fill_x2[i] = r->FillRectX2[i];
		s.fill_y2[i] = r->FillRectY2[i];
		s.fill_color[i] = r->FillRectColor[i];
	}
	s.text_calls = r->TextStringCalls;
	return s;
}

DrawSnapshot from_rust(void)
{
	const RustDrawRecord *r = cnc_colrlist_td_record();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.print_calls = r->PrintCalls;
	for (int i = 0; i < 8; i++) {
		s.print_x[i] = r->PrintX[i];
		s.print_y[i] = r->PrintY[i];
		s.print_text[i] = r->PrintText[i];
		s.print_length[i] = r->PrintLength[i];
		s.print_fore[i] = r->PrintFore[i];
		s.print_back[i] = r->PrintBack[i];
		s.print_flags[i] = r->PrintFlags[i];
		s.print_width[i] = r->PrintWidth[i];
		s.text_arg[i] = r->TextStringArg[i];
		s.text_first[i] = r->TextStringFirst[i];
		s.text_length[i] = r->TextStringLength[i];
	}
	s.draw_calls = r->DrawRectCalls;
	for (int i = 0; i < 4; i++) {
		s.draw_x1[i] = r->DrawRectX1[i];
		s.draw_y1[i] = r->DrawRectY1[i];
		s.draw_x2[i] = r->DrawRectX2[i];
		s.draw_y2[i] = r->DrawRectY2[i];
		s.draw_color[i] = r->DrawRectColor[i];
	}
	s.fill_calls = r->FillRectCalls;
	for (int i = 0; i < 4; i++) {
		s.fill_x1[i] = r->FillRectX1[i];
		s.fill_y1[i] = r->FillRectY1[i];
		s.fill_x2[i] = r->FillRectX2[i];
		s.fill_y2[i] = r->FillRectY2[i];
		s.fill_color[i] = r->FillRectColor[i];
	}
	s.text_calls = r->TextStringCalls;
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
	check_eq(cpp.print_calls, rust.print_calls, "print calls agree");
	check_eq(cpp.draw_calls, rust.draw_calls, "Draw_Rect calls agree");
	check_eq(cpp.fill_calls, rust.fill_calls, "Fill_Rect calls agree");
	check_eq(cpp.text_calls, rust.text_calls, "Text_String calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(cpp.print_x[i], rust.print_x[i], "print x agrees");
		check_eq(cpp.print_y[i], rust.print_y[i], "print y agrees");
		check_eq(cpp.print_text[i], rust.print_text[i], "print first byte agrees");
		check_eq(cpp.print_length[i], rust.print_length[i], "print length agrees");
		check_eq(cpp.print_fore[i], rust.print_fore[i], "print fore colour agrees");
		check_eq(cpp.print_back[i], rust.print_back[i], "print back colour agrees");
		check_eq(cpp.print_flags[i], rust.print_flags[i], "print flags agree");
		check_eq(cpp.print_width[i], rust.print_width[i], "print width agrees");
		check_eq(cpp.text_arg[i], rust.text_arg[i], "Text_String argument agrees");
		check_eq(cpp.text_first[i], rust.text_first[i], "Text_String first byte agrees");
		check_eq(cpp.text_length[i], rust.text_length[i], "Text_String length agrees");
	}
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.draw_x1[i], rust.draw_x1[i], "Draw_Rect x1 agrees");
		check_eq(cpp.draw_y1[i], rust.draw_y1[i], "Draw_Rect y1 agrees");
		check_eq(cpp.draw_x2[i], rust.draw_x2[i], "Draw_Rect x2 agrees");
		check_eq(cpp.draw_y2[i], rust.draw_y2[i], "Draw_Rect y2 agrees");
		check_eq(cpp.draw_color[i], rust.draw_color[i], "Draw_Rect colour agrees");
		check_eq(cpp.fill_x1[i], rust.fill_x1[i], "Fill_Rect x1 agrees");
		check_eq(cpp.fill_y1[i], rust.fill_y1[i], "Fill_Rect y1 agrees");
		check_eq(cpp.fill_x2[i], rust.fill_x2[i], "Fill_Rect x2 agrees");
		check_eq(cpp.fill_y2[i], rust.fill_y2[i], "Fill_Rect y2 agrees");
		check_eq(cpp.fill_color[i], rust.fill_color[i], "Fill_Rect colour agrees");
	}
}

struct Pair {
	ColorListClass cpp;
	void *rust;
	Pair(int id, int x, int y, int w, int h, unsigned flags)
		: cpp(id, x, y, w, h, (TextPrintType)flags, 0, 0),
		  rust(cnc_colrlist_td_create(id, x, y, w, h, (uint16_t)flags)) {}
	~Pair() { cnc_colrlist_td_destroy(rust); }
};

void check_state(Pair &p, bool compare_items = true)
{
	check_eq(p.cpp.X, cnc_colrlist_td_get_x(p.rust), "x agrees");
	check_eq(p.cpp.Y, cnc_colrlist_td_get_y(p.rust), "y agrees");
	check_eq(p.cpp.Width, cnc_colrlist_td_get_width(p.rust), "width agrees");
	check_eq(p.cpp.Height, cnc_colrlist_td_get_height(p.rust), "height agrees");
	check_eq((int)p.cpp.Flags, (int)cnc_colrlist_td_get_flags(p.rust), "flags agree");
	check_eq((int)p.cpp.ID, (int)cnc_colrlist_td_get_id(p.rust), "id agrees");
	check_eq((int)p.cpp.IsToRepaint, cnc_colrlist_td_get_to_repaint(p.rust), "repaint agrees");
	check_eq((int)p.cpp.TextFlags, (int)cnc_colrlist_td_get_text_flags(p.rust), "TextFlags agrees");
	check_eq(p.cpp.LineHeight, cnc_colrlist_td_get_line_height(p.rust), "LineHeight agrees");
	check_eq(p.cpp.LineCount, cnc_colrlist_td_get_line_count(p.rust), "LineCount agrees");
	check_eq(p.cpp.SelectedIndex, cnc_colrlist_td_get_selected_index(p.rust), "SelectedIndex agrees");
	check_eq(p.cpp.CurrentTopIndex, cnc_colrlist_td_get_current_top_index(p.rust), "CurrentTopIndex agrees");
	check_eq((int)p.cpp.Style, (int)cnc_colrlist_td_get_style(p.rust), "Style agrees");
	check_eq(p.cpp.SelectColor, cnc_colrlist_td_get_select_color(p.rust), "SelectColor agrees");
	check_eq(p.cpp.List.Count(), cnc_colrlist_td_count(p.rust), "List count agrees");
	check_eq(p.cpp.Colors.Count(), cnc_colrlist_td_colors_count(p.rust), "colour count agrees");
	for (int i = 0; i < p.cpp.Colors.Count(); i++) {
		check_eq((int)p.cpp.Colors[i], cnc_colrlist_td_get_color(p.rust, i), "entry colour agrees");
	}
	if (compare_items) {
		for (int i = 0; i < p.cpp.List.Count(); i++) {
			checks++;
			if (p.cpp.List[i] != cnc_colrlist_td_get_item(p.rust, i)) {
				failures++;
				std::printf("FAIL case %d: item pointer %d disagrees\n", case_index, i);
			}
		}
	}
}

void add(Pair &p, const char *text, int color, const char *what)
{
	int cpp = p.cpp.Add_Item(text, (char)color);
	int rust = cnc_colrlist_td_add_item(p.rust, text, (int8_t)color);
	check_eq(cpp, rust, what);
}

void draw(Pair &p, int index, int x, int y, int width, bool selected, const char *what)
{
	(void)what;
	CNC_ColorList_Record_Reset();
	cnc_colrlist_td_record_reset();
	p.cpp.Draw_Entry(index, x, y, width, selected ? 1 : 0);
	cnc_colrlist_td_draw_entry(p.rust, index, x, y, width, selected ? 1 : 0);
	DrawSnapshot cpp = from_cpp();
	DrawSnapshot rust = from_rust();
	check_snapshot_same(cpp, rust);
	check_state(p);
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor state\n");
	{
		case_index++;
		CNC_ColorList_LineHeight = 12;
		cnc_colrlist_td_set_line_height(12);
		Pair p(7, 10, 20, 100, 60, 0x0022);
		check_state(p);
		check_eq(7, p.cpp.ID, "C++ id");
		check_eq(0x0105, (int)p.cpp.Flags, "C++ flags are LEFTPRESS|LEFTRELEASE|KEYBOARD");
		check_eq(0x0022, (int)p.cpp.TextFlags, "C++ TextFlags");
		check_eq(12, p.cpp.LineHeight, "C++ LineHeight");
		check_eq(4, p.cpp.LineCount, "C++ LineCount is (h-1)/LineHeight");
		check_eq(0, p.cpp.List.Count(), "C++ list starts empty");
		check_eq(0, p.cpp.Colors.Count(), "C++ colours start empty");
		check_eq(1, (int)p.cpp.Style, "C++ Style is ColorListClass::SELECT_HIGHLIGHT");
		check_eq(-1, p.cpp.SelectColor, "C++ SelectColor is the shipped -1 sentinel");
	}

	std::printf("==> two string items keep a parallel colour vector\n");
	{
		case_index++;
		CNC_ColorList_LineHeight = 10;
		cnc_colrlist_td_set_line_height(10);
		Pair p(1, 0, 0, 100, 100, 0);
		add(p, "alpha", 4, "first Add_Item");
		add(p, "beta", 11, "second Add_Item");
		check_state(p);
		check_eq(2, p.cpp.List.Count(), "C++ list has two items");
		check_eq(2, p.cpp.Colors.Count(), "C++ colour vector has two items");
		check_eq(4, (int)p.cpp.Colors[0], "first colour");
		check_eq(11, (int)p.cpp.Colors[1], "second colour");
		check_eq(1, (int)p.cpp.IsToRepaint, "the add raises the redraw flag");
	}

	std::printf("==> the integer Add_Item goes through Text_String\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 100, 0);
		CNC_ColorList_Record_Reset();
		cnc_colrlist_td_record_reset();
		int cpp = p.cpp.Add_Item(42, (char)3);
		int rust = cnc_colrlist_td_add_item_int(p.rust, 42, 3);
		check_eq(cpp, rust, "integer Add_Item return");
		// `Text_String` owns one static buffer per side, so the stored pointers
		// differ by design; the contents and counts still agree.
		check_state(p, false);
		DrawSnapshot c = from_cpp();
		DrawSnapshot r = from_rust();
		check_snapshot_same(c, r);
		check_eq(1, c.text_calls, "one Text_String call");
		check_eq(42, c.text_arg[0], "Text_String receives 42");
		check_eq('i', c.text_first[0], "Text_String starts with i");
		check_eq(6, c.text_length[0], "Text_String is item42");
		check_eq(1, p.cpp.List.Count(), "one list item");
		check_eq('i', (unsigned char)p.cpp.List[0][0], "the stored string starts with i");
	}

	std::printf("==> TXT_NONE still grows the colour vector\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 100, 0);
		int cpp = p.cpp.Add_Item(0, (char)3);
		int rust = cnc_colrlist_td_add_item_int(p.rust, 0, 3);
		check_eq(cpp, rust, "TXT_NONE return");
		check_state(p);
		check_eq(0, p.cpp.List.Count(), "TXT_NONE adds no text");
		check_eq(1, p.cpp.Colors.Count(), "but the module appended the colour first");
	}

	std::printf("==> Remove_Item deletes the parallel colour\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 50, 0);
		add(p, "alpha", 4, "add alpha");
		add(p, "beta", 3, "add beta");
		add(p, "gamma", 11, "add gamma");
		p.cpp.Remove_Item("beta");
		cnc_colrlist_td_remove_item(p.rust, "beta");
		check_state(p);
		check_eq(2, p.cpp.List.Count(), "beta removed");
		check_eq(2, p.cpp.Colors.Count(), "beta's colour removed");
		check_eq(4, (int)p.cpp.Colors[0], "alpha colour survives");
		check_eq(11, (int)p.cpp.Colors[1], "gamma colour shifted down");

		p.cpp.Remove_Item("missing");
		cnc_colrlist_td_remove_item(p.rust, "missing");
		check_state(p);
		check_eq(2, p.cpp.List.Count(), "a missing text is a no-op");
	}

	std::printf("==> Set_Selected_Style stores both fields\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 50, 0);
		p.cpp.Set_Selected_Style(ColorListClass::SELECT_BAR, 99);
		cnc_colrlist_td_set_selected_style(p.rust, 3, 99);
		check_state(p);
		check_eq(3, (int)p.cpp.Style, "C++ style");
		check_eq(99, p.cpp.SelectColor, "C++ select colour");
		p.cpp.Set_Selected_Style(ColorListClass::SELECT_BOX, -1);
		cnc_colrlist_td_set_selected_style(p.rust, 2, -1);
		check_state(p);
		check_eq(-1, p.cpp.SelectColor, "the -1 sentinel is stored");
	}

	std::printf("==> unselected entries print in their own colour\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 50, 0x0022);
		add(p, "zeta", 4, "add zeta");
		CNC_ColorList_Record_Reset();
		cnc_colrlist_td_record_reset();
		p.cpp.Draw_Entry(0, 30, 40, 70, 0);
		cnc_colrlist_td_draw_entry(p.rust, 0, 30, 40, 70, 0);
		DrawSnapshot c = from_cpp();
		DrawSnapshot r = from_rust();
		check_snapshot_same(c, r);
		check_eq(1, c.print_calls, "one print");
		check_eq(30, c.print_x[0], "print x");
		check_eq(40, c.print_y[0], "print y");
		check_eq('z', c.print_text[0], "print text");
		check_eq(4, c.print_length[0], "print length");
		check_eq(4, c.print_fore[0], "entry colour");
		check_eq(0, c.print_back[0], "TBLACK background");
		check_eq(0x0022, c.print_flags[0], "TextFlags");
		check_eq(70, c.print_width[0], "clip width");
		check_eq(0, c.draw_calls, "no box");
		check_eq(0, c.fill_calls, "no fill");
	}

	std::printf("==> ColorListClass::SELECT_HIGHLIGHT promotes the gradient flag\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 50, 0x0006);
		add(p, "alpha", 4, "add alpha");
		draw(p, 0, 1, 2, 50, true, "default highlight draw");
		DrawSnapshot c = from_cpp();
		check_eq(1, c.print_calls, "one print");
		check_eq(4, c.print_fore[0], "the -1 sentinel selects the entry colour");
		check_eq(0x0006 | 0x2000, c.print_flags[0], "bright gradient flag");
		check_eq(0, c.draw_calls, "highlight draws no box");
		check_eq(0, c.fill_calls, "highlight fills nothing");

		p.cpp.Set_Selected_Style(ColorListClass::SELECT_HIGHLIGHT, 99);
		cnc_colrlist_td_set_selected_style(p.rust, 1, 99);
		draw(p, 0, 1, 2, 50, true, "explicit highlight draw");
		c = from_cpp();
		check_eq(99, c.print_fore[0], "explicit select colour");
		check_eq(0x0006 | 0x2000, c.print_flags[0], "bright gradient flag");

		CNC_ColorList_LineHeight = 9;
		cnc_colrlist_td_set_line_height(9);
		Pair plain(1, 0, 0, 100, 50, 0x0010);
		add(plain, "alpha", 4, "add plain alpha");
		plain.cpp.Set_Selected_Style(ColorListClass::SELECT_HIGHLIGHT, 99);
		cnc_colrlist_td_set_selected_style(plain.rust, 1, 99);
		draw(plain, 0, 1, 2, 50, true, "plain highlight draw");
		c = from_cpp();
		check_eq(99, c.print_fore[0], "explicit select colour");
		check_eq(0x0010, c.print_flags[0], "no gradient bit, no promotion");
	}

	std::printf("==> ColorListClass::SELECT_BOX draws width-2 by LineHeight-2\n");
	{
		case_index++;
		CNC_ColorList_LineHeight = 11;
		cnc_colrlist_td_set_line_height(11);
		Pair p(1, 0, 0, 100, 50, 0);
		add(p, "alpha", 4, "add alpha");
		p.cpp.Set_Selected_Style(ColorListClass::SELECT_BOX, 99);
		cnc_colrlist_td_set_selected_style(p.rust, 2, 99);
		draw(p, 0, 3, 4, 40, true, "box draw");
		DrawSnapshot c = from_cpp();
		check_eq(1, c.draw_calls, "one box");
		check_eq(3, c.draw_x1[0], "box x1");
		check_eq(4, c.draw_y1[0], "box y1");
		check_eq(3 + 40 - 2, c.draw_x2[0], "box x2");
		check_eq(4 + 11 - 2, c.draw_y2[0], "box y2");
		check_eq(99, c.draw_color[0], "box colour is the select colour");
		check_eq(1, c.print_calls, "the text still prints");
		check_eq(4, c.print_fore[0], "the text keeps the entry colour");
		check_eq(0, c.print_flags[0], "plain text flags");
	}

	std::printf("==> ColorListClass::SELECT_BAR gradient and plain extents\n");
	{
		case_index++;
		Pair graded(1, 0, 0, 100, 50, 0x0006);
		add(graded, "alpha", 4, "add alpha");
		graded.cpp.Set_Selected_Style(ColorListClass::SELECT_BAR, 99);
		cnc_colrlist_td_set_selected_style(graded.rust, 3, 99);
		draw(graded, 0, 5, 6, 30, true, "gradient bar draw");
		DrawSnapshot c = from_cpp();
		check_eq(1, c.fill_calls, "one fill");
		check_eq(5, c.fill_x1[0], "fill x1");
		check_eq(6, c.fill_y1[0], "fill y1");
		check_eq(5 + 30 - 1, c.fill_x2[0], "gradient fill x2 is width-1");
		check_eq(6 + 11 - 1, c.fill_y2[0], "gradient fill y2 is LineHeight-1");
		check_eq(99, c.fill_color[0], "bar uses the select colour");
		check_eq(4, c.print_fore[0], "the text keeps the entry colour");
		check_eq(0x0006 | 0x2000, c.print_flags[0], "bright gradient flag");

		CNC_ColorList_LineHeight = 11;
		cnc_colrlist_td_set_line_height(11);
		Pair plain(1, 0, 0, 100, 50, 0);
		add(plain, "alpha", 4, "add plain alpha");
		plain.cpp.Set_Selected_Style(ColorListClass::SELECT_BAR, 99);
		cnc_colrlist_td_set_selected_style(plain.rust, 3, 99);
		draw(plain, 0, 5, 6, 30, true, "plain bar draw");
		c = from_cpp();
		check_eq(1, c.fill_calls, "one fill");
		check_eq(5 + 30 - 2, c.fill_x2[0], "plain fill x2 is width-2");
		check_eq(6 + 11 - 2, c.fill_y2[0], "plain fill y2 is LineHeight-2");
		check_eq(99, c.fill_color[0], "bar uses the select colour");
		check_eq(4, c.print_fore[0], "the text keeps the entry colour");
		check_eq(0, c.print_flags[0], "plain text flags");
	}

	std::printf("==> ColorListClass::SELECT_INVERT fills the entry colour and flips the text\n");
	{
		case_index++;
		Pair graded(1, 0, 0, 100, 50, 0x0006);
		add(graded, "alpha", 4, "add alpha");
		graded.cpp.Set_Selected_Style(ColorListClass::SELECT_INVERT, 99);
		cnc_colrlist_td_set_selected_style(graded.rust, 4, 99);
		draw(graded, 0, 5, 6, 30, true, "gradient invert draw");
		DrawSnapshot c = from_cpp();
		check_eq(1, c.fill_calls, "one fill");
		check_eq(5 + 30 - 1, c.fill_x2[0], "gradient invert x2 is width-1");
		check_eq(6 + 11 - 1, c.fill_y2[0], "gradient invert y2 is LineHeight-1");
		check_eq(4, c.fill_color[0], "the fill uses the entry colour");
		check_eq(1, c.print_calls, "the text prints");
		check_eq(12, c.print_fore[0], "BLACK is 12");
		check_eq(0x0006, c.print_flags[0], "the invert flag set is unchanged");

		CNC_ColorList_LineHeight = 11;
		cnc_colrlist_td_set_line_height(11);
		Pair plain(1, 0, 0, 100, 50, 0);
		add(plain, "alpha", 4, "add plain alpha");
		plain.cpp.Set_Selected_Style(ColorListClass::SELECT_INVERT, 99);
		cnc_colrlist_td_set_selected_style(plain.rust, 4, 99);
		draw(plain, 0, 5, 6, 30, true, "plain invert draw");
		c = from_cpp();
		check_eq(5 + 30 - 2, c.fill_x2[0], "plain invert x2 is width-2");
		check_eq(6 + 11 - 2, c.fill_y2[0], "plain invert y2 is LineHeight-2");
		check_eq(4, c.fill_color[0], "the fill uses the entry colour");
		check_eq(14, c.print_fore[0], "LTGREY is 14");
		check_eq(0, c.print_flags[0], "plain text flags");
	}

	std::printf("==> ColorListClass::SELECT_NONE prints the entry colour when selected\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 50, 0);
		add(p, "alpha", 4, "add alpha");
		p.cpp.Set_Selected_Style(ColorListClass::SELECT_NONE, 99);
		cnc_colrlist_td_set_selected_style(p.rust, 0, 99);
		draw(p, 0, 5, 6, 30, true, "none draw");
		DrawSnapshot c = from_cpp();
		check_eq(1, c.print_calls, "one print");
		check_eq(4, c.print_fore[0], "the entry colour, not the select colour");
		check_eq(0, c.draw_calls, "no box");
		check_eq(0, c.fill_calls, "no fill");
	}

	std::printf("==> the destructor clears the colours\n");
	{
		case_index++;
		CNC_ColorList_LineHeight = 10;
		cnc_colrlist_td_set_line_height(10);
		ColorListClass cpp(1, 0, 0, 100, 50, 0, 0, 0);
		void *rust = cnc_colrlist_td_create(1, 0, 0, 100, 50, 0);
		int cpp_ret = cpp.Add_Item("alpha", (char)4);
		int rust_ret = cnc_colrlist_td_add_item(rust, "alpha", 4);
		check_eq(cpp_ret, rust_ret, "add return agrees");
		cpp.Set_Selected_Style(ColorListClass::SELECT_BOX, 99);
		cnc_colrlist_td_set_selected_style(rust, 2, 99);
		check_eq(1, cpp.Colors.Count(), "C++ colour added");
		check_eq(1, cnc_colrlist_td_colors_count(rust), "Rust colour added");

		cpp.~ColorListClass();
		cnc_colrlist_td_destroy(rust);
		check_eq(0, cpp.Colors.Count(), "C++ destructor clears the colours");
		check_eq(99, cpp.SelectColor, "TD destructor does not reset SelectColor");
	}

	std::printf("==> the text flags follow the caller\n");
	{
		case_index++;
		Pair p(1, 0, 0, 100, 50, 0x1234);
		add(p, "alpha", 7, "add alpha");
		draw(p, 0, 0, 0, 10, false, "custom flags draw");
		DrawSnapshot c = from_cpp();
		check_eq(0x1234, c.print_flags[0], "the caller's TextFlags are stored");
		check_eq(7, c.print_fore[0], "the entry colour");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
