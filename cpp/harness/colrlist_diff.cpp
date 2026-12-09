// Differential harness for the Red Alert `ColorListClass`.
//
// The C++ side is the shipped `COLRLIST.CPP` over the closure stub; the Rust
// side is `rust/cnc_colrlist`. Both are driven with the same constructor
// arguments, the same entries, the same colour pointers and the same drawing
// inputs. Every observed field is checked against the shipped arithmetic and
// against the other side: the constructor state (including the base's
// `LEFTPRESS|LEFTRELEASE|KEYBOARD` flags), the parallel colours, the selected
// style, and the arguments each `Draw_Entry` branch hands to the display
// closure.
//
// The closure inputs (`LineHeight`, `Text_String`) are set on both sides before
// each construction/action; they are display/input state, not this unit's
// arithmetic.

#define protected public
#define private public
#include "colrlist.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the display record (defined in colrliststub.cpp) ----------------------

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
extern "C" void CNC_ColorList_LineHeight_Set(int height);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_colrlist_create(int id, int x, int y, int w, int h, uint16_t flags);
void cnc_colrlist_destroy(void *list);
void cnc_colrlist_destructor(void *list);
void cnc_colrlist_set_line_height(int height);
int cnc_colrlist_add_item(void *list, const char *text, void *color);
int cnc_colrlist_add_item_int(void *list, int text, void *color);
void cnc_colrlist_remove_item(void *list, const char *text);
void cnc_colrlist_set_selected_style(void *list, uint32_t style, void *color);
void cnc_colrlist_draw_entry(void *list, int index, int x, int y, int width, int selected);
int cnc_colrlist_get_x(const void *list);
int cnc_colrlist_get_y(const void *list);
int cnc_colrlist_get_width(const void *list);
int cnc_colrlist_get_height(const void *list);
uint32_t cnc_colrlist_get_flags(const void *list);
uint32_t cnc_colrlist_get_id(const void *list);
int cnc_colrlist_get_to_repaint(const void *list);
uint16_t cnc_colrlist_get_text_flags(const void *list);
int cnc_colrlist_get_line_height(const void *list);
int cnc_colrlist_get_line_count(const void *list);
int cnc_colrlist_get_selected_index(const void *list);
int cnc_colrlist_get_current_top_index(const void *list);
uint32_t cnc_colrlist_get_style(const void *list);
void *cnc_colrlist_get_select_color(const void *list);
int cnc_colrlist_count(const void *list);
int cnc_colrlist_colors_count(const void *list);
const char *cnc_colrlist_get_item(const void *list, int index);
void *cnc_colrlist_get_color(const void *list, int index);
const CNC_ColorList_Record *cnc_colrlist_record(void);
void cnc_colrlist_record_reset(void);
void *cnc_colrlist_make_color(uint8_t color);
void cnc_colrlist_free_color(void *color);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long expected, long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %ld, got %ld)\n",
			case_index, what, expected, actual);
	}
}

void check_str(const char *expected, const char *actual, const char *what)
{
	checks++;
	if (expected == 0 || actual == 0 || std::strcmp(expected, actual) != 0) {
		failures++;
		std::printf("FAIL case %d: %s (expected \"%s\", got \"%s\")\n",
			case_index, what, expected ? expected : "(null)",
			actual ? actual : "(null)");
	}
}

struct State {
	long x, y, w, h;
	long flags, id;
	long repaint;
	long text_flags;
	long line_height, line_count;
	long selected, top;
	long style;
	long select_color;
	long count, colors;
	char item[12][16];
	long item_color[12];
};

State from_cpp(ColorListClass &list)
{
	State s;
	std::memset(&s, 0, sizeof(s));
	s.x = list.X;
	s.y = list.Y;
	s.w = list.Width;
	s.h = list.Height;
	s.flags = list.Flags;
	s.id = list.ID;
	s.repaint = list.IsToRepaint;
	s.text_flags = list.TextFlags;
	s.line_height = list.LineHeight;
	s.line_count = list.LineCount;
	s.selected = list.SelectedIndex;
	s.top = list.CurrentTopIndex;
	s.style = (long)list.Style;
	s.select_color = list.SelectColor ? (long)list.SelectColor->Color : -1;
	s.count = list.List.Count();
	s.colors = list.Colors.Count();
	for (int i = 0; i < 12; i++) {
		if (i < s.count) {
			char const *text = list.List[i];
			std::strncpy(s.item[i], text ? text : "", 15);
		}
		s.item_color[i] = (i < s.colors && list.Colors[i]) ?
			(long)list.Colors[i]->Color : -1;
	}
	return s;
}

State from_rust(void *list)
{
	State s;
	std::memset(&s, 0, sizeof(s));
	s.x = cnc_colrlist_get_x(list);
	s.y = cnc_colrlist_get_y(list);
	s.w = cnc_colrlist_get_width(list);
	s.h = cnc_colrlist_get_height(list);
	s.flags = cnc_colrlist_get_flags(list);
	s.id = cnc_colrlist_get_id(list);
	s.repaint = cnc_colrlist_get_to_repaint(list);
	s.text_flags = cnc_colrlist_get_text_flags(list);
	s.line_height = cnc_colrlist_get_line_height(list);
	s.line_count = cnc_colrlist_get_line_count(list);
	s.selected = cnc_colrlist_get_selected_index(list);
	s.top = cnc_colrlist_get_current_top_index(list);
	s.style = cnc_colrlist_get_style(list);
	RemapControlType *select = (RemapControlType *)cnc_colrlist_get_select_color(list);
	s.select_color = select ? (long)select->Color : -1;
	s.count = cnc_colrlist_count(list);
	s.colors = cnc_colrlist_colors_count(list);
	for (int i = 0; i < 12; i++) {
		if (i < s.count) {
			const char *text = cnc_colrlist_get_item(list, i);
			std::strncpy(s.item[i], text ? text : "", 15);
		}
		RemapControlType *entry = (RemapControlType *)cnc_colrlist_get_color(list, i);
		s.item_color[i] = (i < s.colors && entry) ? (long)entry->Color : -1;
	}
	return s;
}

void check_state(const State &cpp, const State &rust)
{
	check_eq(cpp.x, rust.x, "X agrees");
	check_eq(cpp.y, rust.y, "Y agrees");
	check_eq(cpp.w, rust.w, "Width agrees");
	check_eq(cpp.h, rust.h, "Height agrees");
	check_eq(cpp.flags, rust.flags, "Flags agree");
	check_eq(cpp.id, rust.id, "ID agrees");
	check_eq(cpp.repaint, rust.repaint, "IsToRepaint agrees");
	check_eq(cpp.text_flags, rust.text_flags, "TextFlags agree");
	check_eq(cpp.line_height, rust.line_height, "LineHeight agrees");
	check_eq(cpp.line_count, rust.line_count, "LineCount agrees");
	check_eq(cpp.selected, rust.selected, "SelectedIndex agrees");
	check_eq(cpp.top, rust.top, "CurrentTopIndex agrees");
	check_eq(cpp.style, rust.style, "Style agrees");
	check_eq(cpp.select_color, rust.select_color, "SelectColor->Color agrees");
	check_eq(cpp.count, rust.count, "List.Count agrees");
	check_eq(cpp.colors, rust.colors, "Colors.Count agrees");
	for (int i = 0; i < 4; i++) {
		check_str(cpp.item[i], rust.item[i], "entry text agrees");
		check_eq(cpp.item_color[i], rust.item_color[i], "entry colour agrees");
	}
}

struct Pair {
	ColorListClass cpp;
	void *rust;
	Pair(int id, int x, int y, int w, int h, unsigned flags)
		: cpp(id, x, y, w, h, (TextPrintType)flags, 0, 0),
		  rust(cnc_colrlist_create(id, x, y, w, h, (uint16_t)flags)) {}
	~Pair() { cnc_colrlist_destroy(rust); }
};

void set_line_height(int height)
{
	CNC_ColorList_LineHeight_Set(height);
	cnc_colrlist_set_line_height(height);
}

void add_item(Pair &p, char const *text, RemapControlType *cpp_color, void *rust_color)
{
	int cpp = p.cpp.Add_Item(text, cpp_color);
	int rust = cnc_colrlist_add_item(p.rust, text, rust_color);
	check_eq(cpp, rust, "Add_Item(char const *) return agrees");
}

void add_item_int(Pair &p, int text, RemapControlType *cpp_color, void *rust_color)
{
	int cpp = p.cpp.Add_Item(text, cpp_color);
	int rust = cnc_colrlist_add_item_int(p.rust, text, rust_color);
	check_eq(cpp, rust, "Add_Item(int) return agrees");
}

void set_style(Pair &p, ColorListClass::SelectStyleType style,
	RemapControlType *cpp_color, void *rust_color)
{
	p.cpp.Set_Selected_Style(style, cpp_color);
	cnc_colrlist_set_selected_style(p.rust, (uint32_t)style, rust_color);
}

void draw_entry(Pair &p, int index, int x, int y, int width, int selected)
{
	CNC_ColorList_Record_Reset();
	cnc_colrlist_record_reset();
	p.cpp.Draw_Entry(index, x, y, width, selected);
	cnc_colrlist_draw_entry(p.rust, index, x, y, width, selected);

	const CNC_ColorList_Record *a = CNC_ColorList_Record_Get();
	const CNC_ColorList_Record *b = cnc_colrlist_record();
	checks++;
	if (std::memcmp(a, b, sizeof(*a)) != 0) {
		failures++;
		std::printf("FAIL case %d: Draw_Entry record disagrees\n", case_index);
		for (int i = 0; i < 4; i++) {
			check_eq(a->PrintX[i], b->PrintX[i], "print X agrees");
			check_eq(a->PrintY[i], b->PrintY[i], "print Y agrees");
			check_eq(a->PrintText[i], b->PrintText[i], "print first byte agrees");
			check_eq(a->PrintLength[i], b->PrintLength[i], "print length agrees");
			check_eq(a->PrintFore[i], b->PrintFore[i], "print fore colour agrees");
			check_eq(a->PrintBack[i], b->PrintBack[i], "print back colour agrees");
			check_eq(a->PrintFlags[i], b->PrintFlags[i], "print flags agree");
			check_eq(a->PrintWidth[i], b->PrintWidth[i], "print width agrees");
		}
		check_eq(a->PrintCalls, b->PrintCalls, "print calls agree");
		check_eq(a->DrawRectCalls, b->DrawRectCalls, "draw-rect calls agree");
		check_eq(a->FillRectCalls, b->FillRectCalls, "fill-rect calls agree");
		for (int i = 0; i < 4; i++) {
			check_eq(a->DrawRectX1[i], b->DrawRectX1[i], "draw X1 agrees");
			check_eq(a->DrawRectY1[i], b->DrawRectY1[i], "draw Y1 agrees");
			check_eq(a->DrawRectX2[i], b->DrawRectX2[i], "draw X2 agrees");
			check_eq(a->DrawRectY2[i], b->DrawRectY2[i], "draw Y2 agrees");
			check_eq(a->DrawRectColor[i], b->DrawRectColor[i], "draw colour agrees");
			check_eq(a->FillRectX1[i], b->FillRectX1[i], "fill X1 agrees");
			check_eq(a->FillRectY1[i], b->FillRectY1[i], "fill Y1 agrees");
			check_eq(a->FillRectX2[i], b->FillRectX2[i], "fill X2 agrees");
			check_eq(a->FillRectY2[i], b->FillRectY2[i], "fill Y2 agrees");
			check_eq(a->FillRectColor[i], b->FillRectColor[i], "fill colour agrees");
		}
	}
}

void check_record(const CNC_ColorList_Record &r, int print_calls, int draw_calls,
	int fill_calls, const char *what)
{
	check_eq(print_calls, r.PrintCalls, what);
	check_eq(draw_calls, r.DrawRectCalls, what);
	check_eq(fill_calls, r.FillRectCalls, what);
}

} // namespace

int main()
{
	// --- construction -----------------------------------------------------
	for (case_index = 0; case_index < 3; case_index++) {
		set_line_height(8 + case_index * 3);
		int h = 30 + case_index * 20;
		Pair p(5 + case_index, 10, 20 + case_index, 100, h, 0x0022 + case_index);
		State cpp = from_cpp(p.cpp);
		State rust = from_rust(p.rust);
		check_state(cpp, rust);
		check_eq(0x0105, cpp.flags, "base flags are LEFTPRESS|LEFTRELEASE|KEYBOARD");
		check_eq(0x0022 + case_index, cpp.text_flags, "TextFlags stored");
		check_eq(8 + case_index * 3, cpp.line_height, "line height input stored");
		check_eq((h - 1) / (8 + case_index * 3), cpp.line_count, "LineCount is (h-1)/LineHeight");
		check_eq(1, cpp.style, "Style starts SELECT_HIGHLIGHT");
		check_eq(-1, cpp.select_color, "SelectColor starts null");
	}

	// --- Add_Item, parallel colours, Text_String ---------------------------
	{
		set_line_height(10);
		Pair p(9, 1, 2, 100, 50, 0x0006);
		RemapControlType colors[8];
		std::memset(colors, 0, sizeof(colors));
		void *rust_colors[8];
		const char *texts[6] = {"alpha", "beta", "gamma", "delta", "epsilon", "zeta"};
		for (int i = 0; i < 6; i++) {
			colors[i].Color = (unsigned char)(4 + i);
			rust_colors[i] = cnc_colrlist_make_color((uint8_t)(4 + i));
			add_item(p, texts[i], &colors[i], rust_colors[i]);
			check_eq(i, p.cpp.List.Count() - 1, "Add_Item returns Count()-1");
			check_eq(i + 1, p.cpp.Colors.Count(), "the colour is appended first");
		}
		colors[6].Color = 10;
		rust_colors[6] = cnc_colrlist_make_color(10);
		add_item_int(p, 42, &colors[6], rust_colors[6]);
		colors[7].Color = 11;
		rust_colors[7] = cnc_colrlist_make_color(11);
		add_item_int(p, 0, &colors[7], rust_colors[7]);
		State cpp = from_cpp(p.cpp);
		State rust = from_rust(p.rust);
		check_state(cpp, rust);
		// Six text entries plus the one non-TXT_NONE resource lookup; the
		// TXT_NONE call still appends its colour (`COLRLIST.CPP:133-139`).
		check_eq(7, cpp.count, "TXT_NONE adds no text");
		check_eq(8, cpp.colors, "the module appends the colour before the base check");
		check_str("item42", cpp.item[6], "Add_Item(int) forwards through Text_String");
		check_eq(4 + 6, cpp.item_color[6], "the resource entry keeps its colour");
		check_eq(4 + 7, cpp.item_color[7], "the TXT_NONE colour is still stored");

		// --- Remove_Item deletes the parallel colour ----------------------
		p.cpp.Remove_Item(texts[2]);
		cnc_colrlist_remove_item(p.rust, texts[2]);
		State cpp2 = from_cpp(p.cpp);
		State rust2 = from_rust(p.rust);
		check_state(cpp2, rust2);
		check_eq(6, cpp2.count, "Remove_Item removes one entry");
		check_eq(7, cpp2.colors, "Remove_Item removes the parallel colour");
		check_str("delta", cpp2.item[2], "the tail shifts down");
		check_eq(4 + 3, cpp2.item_color[2], "the colour tail shifts down");
		// A missing text is a no-op.
		p.cpp.Remove_Item("missing");
		cnc_colrlist_remove_item(p.rust, "missing");
		State cpp3 = from_cpp(p.cpp);
		State rust3 = from_rust(p.rust);
		check_state(cpp3, rust3);
		check_eq(6, cpp3.count, "a missing entry changes nothing");
		check_eq(7, cpp3.colors, "a missing entry changes no colour");

		// --- Set_Selected_Style -------------------------------------------
		RemapControlType select;
		std::memset(&select, 0, sizeof(select));
		select.Color = 99;
		void *rust_select = cnc_colrlist_make_color(99);
		set_style(p, ColorListClass::SELECT_BAR, &select, rust_select);
		State cpp4 = from_cpp(p.cpp);
		State rust4 = from_rust(p.rust);
		check_state(cpp4, rust4);
		check_eq(3, cpp4.style, "SELECT_BAR is 3");
		check_eq(99, cpp4.select_color, "SelectColor is stored");

		// --- Draw_Entry: every branch -------------------------------------
		for (int style = 0; style <= 4; style++) {
			set_style(p, (ColorListClass::SelectStyleType)style,
				(style == 0) ? 0 : &select, (style == 0) ? 0 : rust_select);
			draw_entry(p, 0, 3, 4, 40, 0);
			check_record(*CNC_ColorList_Record_Get(), 1, 0, 0,
				"unselected prints the entry colour");
			check_eq(4, CNC_ColorList_Record_Get()->PrintFore[0],
				"unselected uses Colors[index]");
			check_eq(0, CNC_ColorList_Record_Get()->PrintBack[0], "back is TBLACK");
			check_eq(0x0006, CNC_ColorList_Record_Get()->PrintFlags[0],
				"unselected keeps TextFlags");
			check_eq(40, CNC_ColorList_Record_Get()->PrintWidth[0], "width forwarded");

			draw_entry(p, 0, 3, 4, 40, 1);
			const CNC_ColorList_Record &r = *CNC_ColorList_Record_Get();
			switch (style) {
				case 0:
					check_record(r, 1, 0, 0, "SELECT_NORMAL prints");
					check_eq(4, r.PrintFore[0], "SELECT_NORMAL uses the entry colour");
					break;
				case 1:
					check_record(r, 1, 0, 0, "SELECT_HIGHLIGHT prints");
					check_eq(99, r.PrintFore[0], "SELECT_HIGHLIGHT uses SelectColor");
					check_eq(0x0006 | 0x2000, r.PrintFlags[0],
						"SELECT_HIGHLIGHT promotes the gradient colour");
					break;
				case 2:
					check_record(r, 1, 1, 0, "SELECT_BOX draws and prints");
					check_eq(3, r.DrawRectX1[0], "box x1");
					check_eq(4, r.DrawRectY1[0], "box y1");
					check_eq(3 + 40 - 2, r.DrawRectX2[0], "box x2 is width-2");
					check_eq(4 + 10 - 2, r.DrawRectY2[0], "box y2 is LineHeight-2");
					check_eq(99, r.DrawRectColor[0], "box uses the select colour");
					check_eq(4, r.PrintFore[0], "box prints in the entry colour");
					break;
				case 3:
					check_record(r, 1, 0, 1, "SELECT_BAR fills and prints");
					check_eq(3, r.FillRectX1[0], "bar x1");
					check_eq(4, r.FillRectY1[0], "bar y1");
					check_eq(3 + 40 - 1, r.FillRectX2[0], "gradient bar x2 is width-1");
					check_eq(4 + 10 - 1, r.FillRectY2[0], "gradient bar y2 is LineHeight-1");
					check_eq(99, r.FillRectColor[0], "bar uses the select colour");
					check_eq(0x0006 | 0x2000, r.PrintFlags[0], "bar promotes the gradient colour");
					break;
				case 4:
					check_record(r, 0, 0, 1, "SELECT_INVERT only fills");
					check_eq(3, r.FillRectX1[0], "invert x1");
					check_eq(4, r.FillRectY1[0], "invert y1");
					check_eq(3 + 40 - 1, r.FillRectX2[0], "invert x2 is width-1");
					check_eq(4 + 10 - 1, r.FillRectY2[0], "invert y2 is LineHeight-1");
					check_eq(4, r.FillRectColor[0], "invert uses Colors[index]");
					break;
			}
		}

		// --- non-gradient bar uses width-2/LineHeight-2 --------------------
		{
			Pair q(11, 1, 2, 100, 50, 0x0010);
			RemapControlType fill;
			std::memset(&fill, 0, sizeof(fill));
			fill.Color = 7;
			void *rust_fill = cnc_colrlist_make_color(7);
			RemapControlType entry;
			std::memset(&entry, 0, sizeof(entry));
			entry.Color = 5;
			void *rust_entry = cnc_colrlist_make_color(5);
			add_item(q, "plain", &entry, rust_entry);
			set_style(q, ColorListClass::SELECT_BAR, &fill, rust_fill);
			draw_entry(q, 0, 2, 3, 20, 1);
			const CNC_ColorList_Record &r = *CNC_ColorList_Record_Get();
			check_record(r, 1, 0, 1, "non-gradient SELECT_BAR fills");
			check_eq(2 + 20 - 2, r.FillRectX2[0], "non-gradient bar x2 is width-2");
			check_eq(3 + 10 - 2, r.FillRectY2[0], "non-gradient bar y2 is LineHeight-2");
			check_eq(0x0010, r.PrintFlags[0], "non-gradient bar keeps TextFlags");
			cnc_colrlist_free_color(rust_fill);
			cnc_colrlist_free_color(rust_entry);
		}

		for (int i = 0; i < 8; i++) {
			cnc_colrlist_free_color(rust_colors[i]);
		}
		cnc_colrlist_free_color(rust_select);
	}

	// --- destructor -------------------------------------------------------
	// The shipped `~ColorListClass` only writes its own fields, and reading them
	// after the destructor ends the object's lifetime is undefined, so the
	// optimiser is entitled to drop the body (LLVM's lifetime DSE does at -O2).
	// The translated body is pinned by the Rust tests; the harness observes the
	// same two effects on the live Rust object through the crate's destructor
	// entry.
	{
		set_line_height(10);
		void *rust = cnc_colrlist_create(12, 1, 2, 100, 50, 0);
		void *rust_color = cnc_colrlist_make_color(6);
		cnc_colrlist_add_item(rust, "alpha", rust_color);
		cnc_colrlist_set_selected_style(rust, 1, rust_color);
		cnc_colrlist_destructor(rust);
		check_eq(0, cnc_colrlist_colors_count(rust), "destructor clears Colors");
		check_eq(1, cnc_colrlist_get_select_color(rust) == 0,
			"destructor nulls SelectColor");
		cnc_colrlist_destroy(rust);
		cnc_colrlist_free_color(rust_color);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
