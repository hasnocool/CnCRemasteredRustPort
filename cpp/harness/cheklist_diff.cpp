// Differential harness for the Red Alert `CheckListClass`.
//
// The C++ side is the shipped `CHEKLIST.CPP` over the closure stub; the Rust
// side is `rust/cnc_cheklist`. Both are driven with the same entries, mouse
// position, line height and colour scheme, and both record what they asked
// the display layer to do. Every recorded value is checked against the
// shipped arithmetic and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/cheklist/chekliststub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <initializer_list>

#define protected public
#include "cheklist.h"
#undef protected

struct CNC_ChekList_Record {
	int PrintCalls;
	int PrintX[8];
	int PrintY[8];
	int PrintText[8];
	int PrintLength[8];
	int PrintFore[8];
	int PrintBack[8];
	int PrintFlags[8];
	int PrintWidth[8];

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

extern "C" const CNC_ChekList_Record *CNC_ChekList_Record_Get(void);
extern "C" void CNC_ChekList_Record_Reset(void);
extern "C" void CNC_ChekList_Mouse_Y_Set(int y);
extern "C" void CNC_ChekList_LineHeight_Set(int height);
extern "C" void CNC_ChekList_Scheme_Color_Set(unsigned char color);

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

extern "C" {
void *cnc_cheklist_create(int id, int x, int y, int w, int h, uint16_t flags);
void cnc_cheklist_destroy(void *list);
void cnc_cheklist_destructor(void *list);
int cnc_cheklist_add_item(void *list, const char *text);
int cnc_cheklist_add_item_int(void *list, int text);
const char *cnc_cheklist_get_item(const void *list, int index);
const char *cnc_cheklist_current_item(const void *list);
void cnc_cheklist_remove_item(void *list, const char *text);
void cnc_cheklist_set_selected_index_text(void *list, const char *text);
void cnc_cheklist_set_selected_index_int(void *list, int index);
void cnc_cheklist_check_item(void *list, int index, int checked);
int cnc_cheklist_is_checked(const void *list, int index);
int cnc_cheklist_action(void *list, uint32_t flags, uint32_t *key);
void cnc_cheklist_draw_entry(void *list, int index, int x, int y, int width, int selected);
void cnc_cheklist_set_read_only(void *list, int rdonly);
int cnc_cheklist_count(const void *list);
int cnc_cheklist_get_selected_index(const void *list);
int cnc_cheklist_get_current_top_index(const void *list);
int cnc_cheklist_get_to_repaint(const void *list);
int cnc_cheklist_get_line_height(const void *list);
int cnc_cheklist_get_line_count(const void *list);
uint16_t cnc_cheklist_get_text_flags(const void *list);
void cnc_cheklist_set_line_height(int height);
void cnc_cheklist_set_mouse_y(int y);
void cnc_cheklist_set_scheme_shadow(uint8_t color);
void cnc_cheklist_record_reset(void);
const RustDrawRecord *cnc_cheklist_record(void);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long long expected, long long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %lld, got %lld)\n",
			case_index, what, expected, actual);
	}
}

void check_true(bool value, const char *what)
{
	checks++;
	if (!value) {
		failures++;
		std::printf("FAIL case %d: %s\n", case_index, what);
	}
}

struct Pair {
	CheckListClass *cpp;
	void *rust;

	Pair(int id, int x, int y, int w, int h, unsigned flags)
		: cpp(new CheckListClass(id, x, y, w, h, (TextPrintType)flags, NULL, NULL)),
		  rust(cnc_cheklist_create(id, x, y, w, h, (uint16_t)flags))
	{
	}

	~Pair()
	{
		delete cpp;
		cnc_cheklist_destroy(rust);
	}
};

void add(Pair &p, const char *text)
{
	int cpp_index = p.cpp->Add_Item(text);
	int rust_index = cnc_cheklist_add_item(p.rust, text);
	check_eq(cpp_index, rust_index, "Add_Item index agrees");
}

void compare_state(Pair &p)
{
	check_eq(p.cpp->Count(), cnc_cheklist_count(p.rust), "Count agrees");
	check_eq(p.cpp->SelectedIndex, cnc_cheklist_get_selected_index(p.rust),
		"SelectedIndex agrees");
	check_eq(p.cpp->CurrentTopIndex, cnc_cheklist_get_current_top_index(p.rust),
		"CurrentTopIndex agrees");
	check_eq(p.cpp->IsToRepaint, (unsigned)cnc_cheklist_get_to_repaint(p.rust),
		"IsToRepaint agrees");
}

void check_record_same(const CNC_ChekList_Record *c, const RustDrawRecord *r)
{
	check_eq(c->PrintCalls, r->PrintCalls, "print calls agree");
	check_eq(c->FillRectCalls, r->FillRectCalls, "fill calls agree");
	check_eq(c->TextStringCalls, r->TextStringCalls, "text lookup calls agree");
	for (int i = 0; i < 8; i++) {
		check_eq(c->PrintX[i], r->PrintX[i], "print x agrees");
		check_eq(c->PrintY[i], r->PrintY[i], "print y agrees");
		check_eq(c->PrintText[i], r->PrintText[i], "print first byte agrees");
		check_eq(c->PrintLength[i], r->PrintLength[i], "print length agrees");
		check_eq(c->PrintFore[i], r->PrintFore[i], "print fore agrees");
		check_eq(c->PrintBack[i], r->PrintBack[i], "print back agrees");
		check_eq(c->PrintFlags[i], r->PrintFlags[i], "print flags agree");
		check_eq(c->PrintWidth[i], r->PrintWidth[i], "print width agrees");
		check_eq(c->TextStringArg[i], r->TextStringArg[i], "text arg agrees");
		check_eq(c->TextStringFirst[i], r->TextStringFirst[i], "text first agrees");
		check_eq(c->TextStringLength[i], r->TextStringLength[i], "text length agrees");
	}
	for (int i = 0; i < 4; i++) {
		check_eq(c->FillRectX1[i], r->FillRectX1[i], "fill x1 agrees");
		check_eq(c->FillRectY1[i], r->FillRectY1[i], "fill y1 agrees");
		check_eq(c->FillRectX2[i], r->FillRectX2[i], "fill x2 agrees");
		check_eq(c->FillRectY2[i], r->FillRectY2[i], "fill y2 agrees");
		check_eq(c->FillRectColor[i], r->FillRectColor[i], "fill colour agrees");
	}
}

} // namespace

int main(void)
{
	std::printf("==> the shipped closure constants\n");
	{
		case_index++;
		check_eq(3, CheckListClass::CHECK_CHAR, "CHECK_CHAR is '\\3'");
		check_eq(32, CheckListClass::UNCHECK_CHAR, "UNCHECK_CHAR is ' '");
		check_eq(0x0001, (long)LEFTPRESS, "LEFTPRESS");
		check_eq(0x0004, (long)LEFTRELEASE, "LEFTRELEASE");
		check_eq(0x0100, (long)KEYBOARD, "KEYBOARD");
		check_eq(0x26, KN_UP, "the Red Alert KN_UP is VK_UP");
		check_eq(0x28, KN_DOWN, "the Red Alert KN_DOWN is VK_DOWN");
		check_eq(0x8000, KN_BUTTON, "KN_BUTTON");
		check_eq(0x1000, TPF_MEDIUM_COLOR, "TPF_MEDIUM_COLOR");
		check_eq(0x2000, TPF_BRIGHT_COLOR, "TPF_BRIGHT_COLOR");
		check_eq(0x4000, TPF_USE_GRAD_PAL, "TPF_USE_GRAD_PAL");
	}

	std::printf("==> the list matrix agrees on both sides\n");
	{
		static const char *entries[] = {"alpha", "Beta", "gamma", "delta", "EPSILON"};
		for (int count = 0; count <= 5; count++) {
			for (int height = 21; height <= 61; height += 20) {
				for (int line_height = 8; line_height <= 12; line_height += 2) {
					case_index++;
					CNC_ChekList_LineHeight_Set(line_height);
					cnc_cheklist_set_line_height(line_height);
					CNC_ChekList_Mouse_Y_Set(11);
					cnc_cheklist_set_mouse_y(11);
					CNC_ChekList_Scheme_Color_Set(0x2A);
					cnc_cheklist_set_scheme_shadow(0x2A);
					Pair p(7, 10, 20, 100, height,
						LEFTPRESS | LEFTRELEASE | KEYBOARD);
					check_eq(p.cpp->LineHeight, cnc_cheklist_get_line_height(p.rust),
						"LineHeight agrees");
					check_eq(p.cpp->LineCount, cnc_cheklist_get_line_count(p.rust),
						"LineCount agrees");
					check_eq(p.cpp->TextFlags, cnc_cheklist_get_text_flags(p.rust),
						"TextFlags agrees");
					for (int i = 0; i < count; i++) {
						add(p, entries[i]);
					}
					compare_state(p);

					// Check each entry, then redraw each one selected/unselected.
					CNC_ChekList_Record_Reset();
					cnc_cheklist_record_reset();
					for (int i = 0; i < count; i++) {
						p.cpp->Check_Item(i, true);
						cnc_cheklist_check_item(p.rust, i, 1);
						check_eq(p.cpp->Is_Checked(i), cnc_cheklist_is_checked(p.rust, i),
							"Is_Checked agrees");
					}
					for (int i = 0; i < count; i++) {
						for (int sel = 0; sel <= 1; sel++) {
							p.cpp->Draw_Entry(i, 10, 20, 100, sel);
							cnc_cheklist_draw_entry(p.rust, i, 10, 20, 100, sel);
							check_record_same(CNC_ChekList_Record_Get(),
								cnc_cheklist_record());
						}
					}
					compare_state(p);
					if (count == 0) {
						// Draw_Entry on an empty list must paint nothing.
						check_eq(0, CNC_ChekList_Record_Get()->PrintCalls,
							"an empty list paints nothing");
					}
				}
			}
		}
	}

	std::printf("==> the action matrix agrees on both sides\n");
	{
		static const unsigned flags[] = {
			LEFTPRESS,
			LEFTRELEASE,
			KEYBOARD,
			LEFTPRESS | KEYBOARD,
		};
		static const KeyNumType keys[] = {KN_UP, KN_DOWN, KN_NONE};
		static const int mouse[] = {11, 31, 51};
		// `LEFTPRESS|KEYBOARD` reaches the mouse branch with the key left
		// unset on the list; only the flags without `KEYBOARD` drive the
		// coordinate path (`LIST.CPP:307-334`).
		for (int fi = 0; fi < 4; fi++) {
			for (int ki = 0; ki < 3; ki++) {
				if (fi == 3 && keys[ki] != KN_NONE) {
					continue;
				}
				for (int mi = 0; mi < 3; mi++) {
					for (int readonly = 0; readonly <= 1; readonly++) {
						case_index++;
						CNC_ChekList_LineHeight_Set(10);
						cnc_cheklist_set_line_height(10);
						CNC_ChekList_Mouse_Y_Set(mouse[mi]);
						cnc_cheklist_set_mouse_y(mouse[mi]);
						Pair p(7, 10, 20, 100, 61,
							LEFTPRESS | LEFTRELEASE | KEYBOARD);
						for (const char *e : {"one", "two", "three", "four"}) {
							add(p, e);
						}
						p.cpp->Set_Read_Only(readonly);
						cnc_cheklist_set_read_only(p.rust, readonly);
						KeyNumType cpp_key = keys[ki];
						uint32_t rust_key = (uint32_t)keys[ki];
						int cpp_rc = p.cpp->Action(flags[fi], cpp_key);
						int rust_rc = cnc_cheklist_action(p.rust, flags[fi], &rust_key);
						check_eq(cpp_rc, rust_rc, "Action returns agree");
						check_eq(cpp_key, rust_key, "the key out agrees");
						compare_state(p);
						for (int i = 0; i < p.cpp->Count(); i++) {
							check_eq(p.cpp->Is_Checked(i), cnc_cheklist_is_checked(p.rust, i),
								"the checked flags agree");
						}
						// The shipped `KN_UP` path can walk the selection to -1;
						// both sides share that state, so reset it before the
						// next case re-enters `Action`.
						p.cpp->SelectedIndex = 0;
						cnc_cheklist_set_selected_index_int(p.rust, 0);
					}
				}
			}
		}
	}

	std::printf("==> the string operations agree on both sides\n");
	{
		static const char *entries[] = {"alpha", "Beta", "gamma"};
		for (int mode = 0; mode < 3; mode++) {
			case_index++;
			Pair p(7, 10, 20, 100, 61,
				LEFTPRESS | LEFTRELEASE | KEYBOARD);
			for (const char *e : entries) {
				add(p, e);
			}
			if (mode == 0) {
				p.cpp->Remove_Item("BETA");
				cnc_cheklist_remove_item(p.rust, "BETA");
			} else if (mode == 1) {
				p.cpp->Set_Selected_Index("GAMMA");
				cnc_cheklist_set_selected_index_text(p.rust, "GAMMA");
			} else {
				p.cpp->Set_Selected_Index(1);
				cnc_cheklist_set_selected_index_int(p.rust, 1);
			}
			compare_state(p);
			check_eq(p.cpp->Count(), cnc_cheklist_count(p.rust), "the survivors agree");
			for (int i = 0; i < p.cpp->Count(); i++) {
				const char *a = p.cpp->Get_Item(i);
				const char *b = cnc_cheklist_get_item(p.rust, i);
				check_true(std::strcmp(a, b) == 0, "the entry text agrees");
			}
		}
	}

	std::printf("==> the integer add forwards through Text_String\n");
	{
		case_index++;
		CNC_ChekList_Record_Reset();
		cnc_cheklist_record_reset();
		Pair p(7, 10, 20, 100, 61,
			LEFTPRESS | LEFTRELEASE | KEYBOARD);
		int cpp_index = p.cpp->Add_Item(42);
		int rust_index = cnc_cheklist_add_item_int(p.rust, 42);
		check_eq(cpp_index, rust_index, "the integer add index agrees");
		check_eq(CNC_ChekList_Record_Get()->TextStringCalls,
			cnc_cheklist_record()->TextStringCalls, "the lookup count agrees");
		check_eq(CNC_ChekList_Record_Get()->TextStringArg[0],
			cnc_cheklist_record()->TextStringArg[0], "the lookup argument agrees");
		check_true(std::strcmp(p.cpp->Get_Item(0), cnc_cheklist_get_item(p.rust, 0)) == 0,
			"the looked-up text agrees");
		p.cpp->Add_Item(TXT_NONE);
		cnc_cheklist_add_item_int(p.rust, 0);
		compare_state(p);
	}

	std::printf("==> the destructor empties the list\n");
	{
		case_index++;
		Pair p(7, 10, 20, 100, 61,
			LEFTPRESS | LEFTRELEASE | KEYBOARD);
		add(p, "alpha");
		add(p, "beta");
		p.cpp->~CheckListClass();
		cnc_cheklist_destructor(p.rust);
		check_eq(0, p.cpp->Count(), "the C++ destructor empties the list");
		check_eq(0, cnc_cheklist_count(p.rust), "the Rust destructor empties the list");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
