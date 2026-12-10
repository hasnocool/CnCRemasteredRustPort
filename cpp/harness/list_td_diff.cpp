// Differential harness for `ListClass` (`TIBERIANDAWN/LIST.CPP`).
//
// The C++ side is the shipped `ListClass` over the closure stub in
// `cpp/extracted/list_td`; the Rust side is `rust/cnc_list_td_td`. Both are driven
// with the same ids, geometry, text items, keys, mouse positions, font
// globals, frame sizes, colour scheme and logic-page states, and both
// record every text print, fill, box draw and mouse hide/show. The harness
// checks the two records and full state snapshots against each other, then
// pins the shipped arithmetic on the C++ side:
//
//   `LineHeight = FontHeight + FontYSpacing - 1`, `LineCount = (h-1)/
//   LineHeight` (`LIST.CPP:107-108`); the up/down arrows sit at
//   `(x+w-FrameWidth, y)` / `(x+w-FrameWidth, y+h-FrameHeight)` and the
//   slider between them (`LIST.CPP:89-95`);
//   `Add_Item` returns `Count-1`, activates the scroll bar past
//   `LineCount` items and narrows `Width` by the slider width
//   (`LIST.CPP:173-195,605-655`);
//   `Remove_Item(char const *)` deletes by pointer and steps
//   `SelectedIndex`/`CurrentTopIndex` back when they fall off the end;
//   `Set_Selected_Index(int)` keeps the old selection out of range and
//   scrolls the view to keep the selection visible;
//   `Step_Selected_Index` returns the old index (`LIST.CPP:939-945`);
//   `Set_View_Index` bounds to `[0, Count-LineCount]` with no `max(0,
//   ...)` clamp (a short list yields a negative top);
//   `Action`: LEFTRELEASE consumes and returns true, KN_UP/KN_DOWN step
//   the selection, other keys fall through to the control action
//   (`LIST.CPP:299-337`);
//   `Draw_Me` draws `BOXSTYLE_BOX` (4) and one entry per visible line
//   (`LIST.CPP`); `Draw_Entry` under `TPF_6PT_GRAD` fills the selected
//   line with `CC_GREEN_SHADOW` and prints `CC_GREEN` (ORing
//   `TPF_BRIGHT_COLOR`/`TPF_MEDIUM_COLOR`), else prints `BLUE`/`WHITE`
//   with `TextFlags` unchanged. The constructor's live
//   `Fancy_Text_Print(TXT_NONE, ...)` call is recorded too.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH \
//     -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS \
//     -Icpp/extracted/list_td -isystem cpp/win32shim \
//     -DTIBERIANDAWN_EXPORTS cpp/harness/list_td_diff.cpp \
//     cpp/extracted/list_td/list.cpp cpp/extracted/list_td/liststub.cpp \
//     rust/target/release/libcnc_list_td_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_list_td_td_diff && /tmp/cnc_list_td_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#define protected public
#include "list.h"
#undef protected

extern "C" {
void *cnc_list_td_create(int id, int x, int y, int w, int h, unsigned short flags,
	const void *up, const void *down);
void cnc_list_td_destroy(void *list);
int cnc_list_td_add_item_text(void *list, const char *text);
int cnc_list_td_add_item_int(void *list, int text);
void cnc_list_td_remove_item_text(void *list, const char *text);
int cnc_list_td_count(void *list);
int cnc_list_td_current_index(void *list);
const char *cnc_list_td_current_item(void *list);
const char *cnc_list_td_get_item(void *list, int index);
const char *cnc_list_td_raw_item(void *list, int index);
void cnc_list_td_set_selected_index_int(void *list, int index);
int cnc_list_td_step_selected_index(void *list, int step);
int cnc_list_td_set_view_index(void *list, int index);
void cnc_list_td_bump(void *list, int up);
void cnc_list_td_step(void *list, int up);
int cnc_list_td_action(void *list, unsigned flags, unsigned *key);
int cnc_list_td_draw_me(void *list, int forced);
void cnc_list_td_draw_entry(void *list, int index, int x, int y, int width, int selected);
void cnc_list_td_peer_to_peer(void *list, unsigned flags, unsigned *key, int peer_kind);
int cnc_list_td_add_scroll_bar(void *list);
int cnc_list_td_remove_scroll_bar(void *list);
void cnc_list_td_set_tabs(void *list, const int *tabs);
void cnc_list_td_flag_to_redraw(void *list);
void *cnc_list_td_add(void *list, void *other);
void *cnc_list_td_add_head(void *list, void *other);
void *cnc_list_td_add_tail(void *list, void *other);
void *cnc_list_td_remove(void *list);
int cnc_list_td_get_x(void *list);
int cnc_list_td_get_y(void *list);
int cnc_list_td_get_width(void *list);
int cnc_list_td_get_height(void *list);
unsigned cnc_list_td_get_id(void *list);
unsigned cnc_list_td_get_flags(void *list);
unsigned cnc_list_td_get_is_to_repaint(void *list);
unsigned cnc_list_td_get_is_sticky(void *list);
unsigned cnc_list_td_get_is_disabled(void *list);
unsigned cnc_list_td_get_text_flags(void *list);
int cnc_list_td_get_tabs_is_null(void *list);
int cnc_list_td_get_line_height(void *list);
int cnc_list_td_get_line_count(void *list);
unsigned cnc_list_td_get_is_scroll_active(void *list);
int cnc_list_td_get_selected_index(void *list);
int cnc_list_td_get_current_top_index(void *list);
int cnc_list_td_get_up_x(void *list);
int cnc_list_td_get_up_y(void *list);
int cnc_list_td_get_up_width(void *list);
int cnc_list_td_get_up_height(void *list);
unsigned cnc_list_td_get_up_is_to_repaint(void *list);
int cnc_list_td_get_down_x(void *list);
int cnc_list_td_get_down_y(void *list);
int cnc_list_td_get_down_width(void *list);
int cnc_list_td_get_down_height(void *list);
unsigned cnc_list_td_get_down_is_to_repaint(void *list);
int cnc_list_td_get_scroll_x(void *list);
int cnc_list_td_get_scroll_y(void *list);
int cnc_list_td_get_scroll_width(void *list);
int cnc_list_td_get_scroll_height(void *list);
unsigned cnc_list_td_get_scroll_is_to_repaint(void *list);
int cnc_list_td_get_scroll_value(void *list);
int cnc_list_td_get_scroll_maximum(void *list);
int cnc_list_td_get_scroll_thumb(void *list);
int cnc_list_td_get_scroll_thumb_size(void *list);
int cnc_list_td_get_scroll_thumb_start(void *list);
unsigned cnc_list_td_get_scroll_is_horizontal(void *list);
int cnc_list_td_get_up_peer_is_list(void *list);
int cnc_list_td_get_down_peer_is_list(void *list);
int cnc_list_td_get_scroll_peer_is_list(void *list);
void *cnc_list_td_link_next(void *link);
void *cnc_list_td_link_prev(void *link);
int cnc_list_td_link_x(void *link);
int cnc_list_td_link_y(void *link);
int cnc_list_td_link_width(void *link);
int cnc_list_td_link_height(void *link);
const CNC_List_Record *cnc_list_td_record_get(void);
void cnc_list_td_record_reset(void);
void cnc_list_td_mouse_y_set(int y);
void cnc_list_td_font_set(int height, int spacing);
void cnc_list_td_frame_set(unsigned short width, unsigned short height);
void cnc_list_td_scheme_set(unsigned char shadow);
void cnc_list_td_logic_seen_set(int seen);
}

static int Checks;
static int Failures;

static void check_eq(const char *what, long long got, long long want)
{
	Checks++;
	if (got != want) {
		Failures++;
		printf("FAIL %s: got %lld want %lld\n", what, got, want);
	}
}

static void check_str(const char *what, const char *got, const char *want)
{
	Checks++;
	int same = (got == 0 && want == 0) ||
		(got && want && strcmp(got, want) == 0);
	if (!same) {
		Failures++;
		printf("FAIL %s: got %s want %s\n", what, got ? got : "(null)",
			want ? want : "(null)");
	}
}

static void compare_records(const char *where)
{
	const CNC_List_Record *a = CNC_List_Record_Get();
	const CNC_List_Record *b = cnc_list_td_record_get();
	char what[128];
#define FIELD(f) do { snprintf(what, sizeof(what), "%s record.%s", where, #f); \
	check_eq(what, (long long)a->f, (long long)b->f); } while (0)
	FIELD(PrintCalls); FIELD(PrintX); FIELD(PrintY);
	FIELD(PrintForeShadow); FIELD(PrintForeIsScheme); FIELD(PrintBack);
	FIELD(PrintFlag); FIELD(PrintWidth); FIELD(PrintTabsIsNull);
	FIELD(FillCalls); FIELD(FillX0); FIELD(FillY0); FIELD(FillX1);
	FIELD(FillY1); FIELD(FillColor);
	FIELD(DrawBoxCalls); FIELD(DrawBoxX); FIELD(DrawBoxY); FIELD(DrawBoxW);
	FIELD(DrawBoxH); FIELD(DrawBoxStyle); FIELD(DrawBoxFilled);
	FIELD(HideCalls); FIELD(HideX0); FIELD(HideY0); FIELD(HideX1);
	FIELD(HideY1); FIELD(ShowCalls);
	FIELD(FrameWidthCalls); FIELD(FrameHeightCalls);
	FIELD(TextStringCalls); FIELD(LastTextStringArg);
	FIELD(FancyCalls); FIELD(FancyTextArg); FIELD(FancyX);
	FIELD(FancyY); FIELD(FancyFore); FIELD(FancyBack); FIELD(FancyFlag);
#undef FIELD
	snprintf(what, sizeof(what), "%s record.PrintText", where);
	check_str(what, a->PrintText, b->PrintText);
}

static void compare_state(const char *where, ListClass *c, void *r)
{
	char what[128];
#define FIELD(name, cexpr, rexpr) do { snprintf(what, sizeof(what), "%s %s", where, name); \
	check_eq(what, (long long)(cexpr), (long long)(rexpr)); } while (0)
	FIELD("x", c->X, cnc_list_td_get_x(r));
	FIELD("y", c->Y, cnc_list_td_get_y(r));
	FIELD("width", c->Width, cnc_list_td_get_width(r));
	FIELD("height", c->Height, cnc_list_td_get_height(r));
	FIELD("id", c->ID, cnc_list_td_get_id(r));
	FIELD("flags", c->Flags, cnc_list_td_get_flags(r));
	FIELD("repaint", c->IsToRepaint, cnc_list_td_get_is_to_repaint(r));
	FIELD("sticky", c->IsSticky, cnc_list_td_get_is_sticky(r));
	FIELD("disabled", c->IsDisabled, cnc_list_td_get_is_disabled(r));
	FIELD("textflags", c->TextFlags, cnc_list_td_get_text_flags(r));
	FIELD("tabsnull", c->Tabs == 0, cnc_list_td_get_tabs_is_null(r));
	FIELD("lineheight", c->LineHeight, cnc_list_td_get_line_height(r));
	FIELD("linecount", c->LineCount, cnc_list_td_get_line_count(r));
	FIELD("scrollactive", c->IsScrollActive, cnc_list_td_get_is_scroll_active(r));
	FIELD("selected", c->SelectedIndex, cnc_list_td_get_selected_index(r));
	FIELD("top", c->CurrentTopIndex, cnc_list_td_get_current_top_index(r));
	FIELD("count", c->Count(), cnc_list_td_count(r));
	FIELD("up.x", c->UpGadget.X, cnc_list_td_get_up_x(r));
	FIELD("up.y", c->UpGadget.Y, cnc_list_td_get_up_y(r));
	FIELD("up.w", c->UpGadget.Width, cnc_list_td_get_up_width(r));
	FIELD("up.h", c->UpGadget.Height, cnc_list_td_get_up_height(r));
	FIELD("up.repaint", c->UpGadget.IsToRepaint, cnc_list_td_get_up_is_to_repaint(r));
	FIELD("down.x", c->DownGadget.X, cnc_list_td_get_down_x(r));
	FIELD("down.y", c->DownGadget.Y, cnc_list_td_get_down_y(r));
	FIELD("down.w", c->DownGadget.Width, cnc_list_td_get_down_width(r));
	FIELD("down.h", c->DownGadget.Height, cnc_list_td_get_down_height(r));
	FIELD("down.repaint", c->DownGadget.IsToRepaint, cnc_list_td_get_down_is_to_repaint(r));
	FIELD("scroll.x", c->ScrollGadget.X, cnc_list_td_get_scroll_x(r));
	FIELD("scroll.y", c->ScrollGadget.Y, cnc_list_td_get_scroll_y(r));
	FIELD("scroll.w", c->ScrollGadget.Width, cnc_list_td_get_scroll_width(r));
	FIELD("scroll.h", c->ScrollGadget.Height, cnc_list_td_get_scroll_height(r));
	FIELD("scroll.repaint", c->ScrollGadget.IsToRepaint, cnc_list_td_get_scroll_is_to_repaint(r));
	FIELD("scroll.value", c->ScrollGadget.CurValue, cnc_list_td_get_scroll_value(r));
	FIELD("scroll.max", c->ScrollGadget.MaxValue, cnc_list_td_get_scroll_maximum(r));
	FIELD("scroll.thumb", c->ScrollGadget.Thumb, cnc_list_td_get_scroll_thumb(r));
	FIELD("scroll.thumbsize", c->ScrollGadget.ThumbSize, cnc_list_td_get_scroll_thumb_size(r));
	FIELD("scroll.thumbstart", c->ScrollGadget.ThumbStart, cnc_list_td_get_scroll_thumb_start(r));
	FIELD("scroll.horiz", c->ScrollGadget.IsHorizontal, cnc_list_td_get_scroll_is_horizontal(r));
	FIELD("up.peer", c->UpGadget.Peer == (GadgetClass*)c, cnc_list_td_get_up_peer_is_list(r));
	FIELD("down.peer", c->DownGadget.Peer == (GadgetClass*)c, cnc_list_td_get_down_peer_is_list(r));
	FIELD("scroll.peer", c->ScrollGadget.Peer == (GadgetClass*)c, cnc_list_td_get_scroll_peer_is_list(r));
#undef FIELD
	for (int i = 0; i < c->Count(); i++) {
		snprintf(what, sizeof(what), "%s item[%d]", where, i);
		check_str(what, c->Get_Item(i), cnc_list_td_get_item(r, i));
	}
	/* Shipped `Current_Item` indexes `List[SelectedIndex]` unguarded for a
	** negative selection (reachable via `Step_Selected_Index(-9)`); only
	** compare it when the selection is a valid index. */
	if (c->SelectedIndex >= 0)
		check_str("current_item", c->Current_Item(), cnc_list_td_current_item(r));
	compare_records(where);
}

static void reset_both(void)
{
	CNC_List_Record_Reset();
	cnc_list_td_record_reset();
}

static const char * const Items[] = {
	"alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf",
};

int main(void)
{
	static char upshape[8];
	static char downshape[8];
	static const int tabs[3] = { 8, 24, 48 };

	/* Font 11 + spacing 2 - 1 = line height 12. */
	CNC_List_Font_Set(11, 2);
	cnc_list_td_font_set(11, 2);
	CNC_List_Frame_Set(12, 9);
	cnc_list_td_frame_set(12, 9);
	CNC_List_Scheme_Set(77);
	cnc_list_td_scheme_set(77);
	CNC_List_Mouse_Y_Set(0);
	cnc_list_td_mouse_y_set(0);
	reset_both();

	ListClass clist(7, 10, 20, 100, 49, 0x0123, upshape, downshape);
	void *rlist = cnc_list_td_create(7, 10, 20, 100, 49, 0x0123, upshape, downshape);

	/* Constructor pins: line height 12, line count (49-1)/12 = 4. */
	check_eq("pin lineheight", clist.LineHeight, 12);
	check_eq("pin linecount", clist.LineCount, 4);
	check_eq("pin up.x", clist.UpGadget.X, 10 + 100 - 12);
	check_eq("pin up.y", clist.UpGadget.Y, 20);
	check_eq("pin down.x", clist.DownGadget.X, 98);
	check_eq("pin down.y", clist.DownGadget.Y, 20 + 49 - 9);
	check_eq("pin scroll.x", clist.ScrollGadget.X, 98);
	check_eq("pin scroll.y", clist.ScrollGadget.Y, 29);
	check_eq("pin scroll.w", clist.ScrollGadget.Width, 12);
	check_eq("pin scroll.h", clist.ScrollGadget.Height, 49 - 18);
	check_eq("pin flags", clist.Flags, LEFTPRESS | LEFTRELEASE | KEYBOARD);
	check_eq("pin id", clist.ID, 7);
	/* The TD constructor calls Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK,
	** TBLACK, TextFlags) live. */
	check_eq("pin fancy calls", CNC_List_Record_Get()->FancyCalls, 1);
	check_eq("pin fancy text arg", CNC_List_Record_Get()->FancyTextArg, 0);
	check_eq("pin fancy fore", CNC_List_Record_Get()->FancyFore, 0);
	check_eq("pin fancy flag", CNC_List_Record_Get()->FancyFlag, 0x0123);
	compare_state("ctor", &clist, rlist);

	/* Add items; the fifth (count 5 > linecount 4) activates the bar. */
	for (int i = 0; i < 5; i++) {
		int a = clist.Add_Item(Items[i]);
		int b = cnc_list_td_add_item_text(rlist, Items[i]);
		check_eq("add return", a, b);
		check_eq("add return pin", a, i);
		compare_state("add", &clist, rlist);
	}
	check_eq("pin scroll active", clist.IsScrollActive, 1);
	check_eq("pin narrowed width", clist.Width, 100 - 12);
	check_eq("pin scroll max", clist.ScrollGadget.MaxValue, 5);
	check_eq("pin scroll thumb", clist.ScrollGadget.Thumb, 4);

	/* Integer adds route through Text_String; TXT_NONE and null no-op. */
	check_eq("add int ret", clist.Add_Item(42), cnc_list_td_add_item_int(rlist, 42));
	compare_state("add-int", &clist, rlist);
	check_eq("add none ret", clist.Add_Item(0), cnc_list_td_add_item_int(rlist, 0));
	check_eq("add null ret", clist.Add_Item((char const *)0),
		cnc_list_td_add_item_text(rlist, 0));
	compare_state("add-none", &clist, rlist);

	/* Selection: by index and stepping. The TD copy has no text overload
	** and its int overload keeps the old selection out of range. */
	clist.Set_Selected_Index(3);
	cnc_list_td_set_selected_index_int(rlist, 3);
	compare_state("sel3", &clist, rlist);
	clist.Set_Selected_Index(99);
	cnc_list_td_set_selected_index_int(rlist, 99);
	check_eq("pin sel keep out-of-range", clist.SelectedIndex, 3);
	compare_state("sel-keep", &clist, rlist);
	clist.Set_Selected_Index(4);
	cnc_list_td_set_selected_index_int(rlist, 4);
	check_eq("pin sel echo", clist.SelectedIndex, 4);
	compare_state("sel-echo", &clist, rlist);
	check_eq("step ret", clist.Step_Selected_Index(1),
		cnc_list_td_step_selected_index(rlist, 1));
	check_eq("step ret pin", clist.SelectedIndex, 5);
	check_eq("step ret2", clist.Step_Selected_Index(-9),
		cnc_list_td_step_selected_index(rlist, -9));
	/* `Set_Selected_Index(-4)`: -4 < Count, so the shipped body keeps -4
	** (only `index >= Count` forces 0). */
	check_eq("pin sel negative", clist.SelectedIndex, -4);
	compare_state("stepped", &clist, rlist);
	clist.Set_Selected_Index(0);
	cnc_list_td_set_selected_index_int(rlist, 0);
	compare_state("sel-reset", &clist, rlist);

	/* View index bounds: max(0, 6-4) = 2. */
	check_eq("view ret", clist.Set_View_Index(99), cnc_list_td_set_view_index(rlist, 99));
	check_eq("pin view", clist.CurrentTopIndex, 2);
	check_eq("view ret2", clist.Set_View_Index(-5), cnc_list_td_set_view_index(rlist, -5));
	check_eq("pin view0", clist.CurrentTopIndex, 0);
	compare_state("view", &clist, rlist);

	/* Bump/Step move the view through the slider. */
	clist.Bump(0);
	cnc_list_td_bump(rlist, 0);
	check_eq("pin bump top", clist.CurrentTopIndex, 1);
	clist.Step(1);
	cnc_list_td_step(rlist, 1);
	check_eq("pin step top", clist.CurrentTopIndex, 0);
	compare_state("bumpstep", &clist, rlist);

	/* Peer notifications: arrows step, slider sets the view. */
	{
		KeyNumType kc = KN_NONE; unsigned kr = KN_NONE;
		clist.Peer_To_Peer(LEFTRELEASE, kc, clist.DownGadget);
		cnc_list_td_peer_to_peer(rlist, LEFTRELEASE, &kr, 2);
		check_eq("pin peer-down top", clist.CurrentTopIndex, 1);
		clist.Peer_To_Peer(LEFTRELEASE, kc, clist.UpGadget);
		cnc_list_td_peer_to_peer(rlist, LEFTRELEASE, &kr, 1);
		check_eq("pin peer-up top", clist.CurrentTopIndex, 0);
		clist.Peer_To_Peer(0, kc, clist.ScrollGadget);
		cnc_list_td_peer_to_peer(rlist, 0, &kr, 3);
		compare_state("peer", &clist, rlist);
	}

	/* Action: keyboard up/down, other keys, release, mouse click. */
	{
		KeyNumType kc = KN_DOWN; unsigned kr = KN_DOWN;
		int a = clist.Action(KEYBOARD, kc);
		int b = cnc_list_td_action(rlist, KEYBOARD, &kr);
		check_eq("action down ret", a, b);
		check_eq("action down key", kc, (long long)kr);
		check_eq("action down sel", clist.SelectedIndex, 1);
		kc = KN_UP; kr = KN_UP;
		a = clist.Action(KEYBOARD, kc);
		b = cnc_list_td_action(rlist, KEYBOARD, &kr);
		check_eq("action up ret", a, b);
		check_eq("action up sel", clist.SelectedIndex, 0);
		kc = (KeyNumType)0x41; kr = 0x41;
		a = clist.Action(KEYBOARD, kc);
		b = cnc_list_td_action(rlist, KEYBOARD, &kr);
		check_eq("action other ret", a, b);
		check_eq("action other key", kc, (long long)kr);
		kc = KN_NONE; kr = KN_NONE;
		a = clist.Action(LEFTRELEASE, kc);
		b = cnc_list_td_action(rlist, LEFTRELEASE, &kr);
		check_eq("action release ret", a, b);
		check_eq("action release pin", a, 1);
		CNC_List_Mouse_Y_Set(20 + 1 + 12 * 2);
		cnc_list_td_mouse_y_set(20 + 1 + 12 * 2);
		kc = KN_NONE; kr = KN_NONE;
		a = clist.Action(0, kc);
		b = cnc_list_td_action(rlist, 0, &kr);
		check_eq("action mouse ret", a, b);
		check_eq("pin mouse sel", clist.SelectedIndex, 2);
		compare_state("action", &clist, rlist);
	}

	/* Draw_Me / Draw_Entry through the recorders. */
	reset_both();
	clist.Flag_To_Redraw();
	cnc_list_td_flag_to_redraw(rlist);
	{
		int a = clist.Draw_Me(0);
		int b = cnc_list_td_draw_me(rlist, 0);
		check_eq("draw ret", a, b);
		check_eq("pin draw box style", CNC_List_Record_Get()->DrawBoxStyle, 10);
		check_eq("pin draw box calls", CNC_List_Record_Get()->DrawBoxCalls, 1);
		check_eq("pin draw prints", CNC_List_Record_Get()->PrintCalls, 4);
	}
	compare_state("draw", &clist, rlist);
	clist.Draw_Entry(1, 11, 33, 86, 1);
	cnc_list_td_draw_entry(rlist, 1, 11, 33, 86, 1);
	check_eq("pin entry fill color", CNC_List_Record_Get()->FillColor, 140);
	check_eq("pin entry fore grad", CNC_List_Record_Get()->PrintForeShadow, 3);
	check_eq("pin entry bright flag",
		CNC_List_Record_Get()->PrintFlag & TPF_BRIGHT_COLOR, TPF_BRIGHT_COLOR);
	clist.Draw_Entry(0, 11, 21, 86, 0);
	cnc_list_td_draw_entry(rlist, 0, 11, 21, 86, 0);
	check_eq("pin entry medium flag",
		CNC_List_Record_Get()->PrintFlag & TPF_MEDIUM_COLOR, TPF_MEDIUM_COLOR);
	compare_state("draw-entry", &clist, rlist);

	/* Logic page == seen buff: mouse hide/show bracket the draw. */
	CNC_List_LogicSeen_Set(1);
	cnc_list_td_logic_seen_set(1);
	reset_both();
	clist.Flag_To_Redraw();
	cnc_list_td_flag_to_redraw(rlist);
	clist.Draw_Me(0);
	cnc_list_td_draw_me(rlist, 0);
	check_eq("pin hide calls", CNC_List_Record_Get()->HideCalls, 1);
	check_eq("pin show calls", CNC_List_Record_Get()->ShowCalls, 1);
	compare_state("draw-seen", &clist, rlist);
	CNC_List_LogicSeen_Set(0);
	cnc_list_td_logic_seen_set(0);

	/* Tabs. (The TD copy has no Set_Position.) */
	clist.Set_Tabs(tabs);
	cnc_list_td_set_tabs(rlist, tabs);
	compare_state("tabs", &clist, rlist);

	/* Non-gradient Draw_Entry on a flags-0 list: BLUE/WHITE fore, no fill,
	** TextFlags printed unchanged. */
	{
		ListClass cplain(5, 0, 0, 100, 41, 0, upshape, downshape);
		void *rplain = cnc_list_td_create(5, 0, 0, 100, 41, 0, upshape, downshape);
		cplain.Add_Item("alpha");
		cnc_list_td_add_item_text(rplain, "alpha");
		reset_both();
		cplain.Draw_Entry(0, 11, 21, 86, 1);
		cnc_list_td_draw_entry(rplain, 0, 11, 21, 86, 1);
		check_eq("pin plain sel fore", CNC_List_Record_Get()->PrintForeShadow, 11);
		check_eq("pin plain sel fillcalls", CNC_List_Record_Get()->FillCalls, 0);
		check_eq("pin plain sel flag", CNC_List_Record_Get()->PrintFlag, 0);
		cplain.Draw_Entry(0, 11, 21, 86, 0);
		cnc_list_td_draw_entry(rplain, 0, 11, 21, 86, 0);
		check_eq("pin plain unsel fore", CNC_List_Record_Get()->PrintForeShadow, 15);
		compare_state("plain-entry", &cplain, rplain);
		cnc_list_td_destroy(rplain);
	}

	/* Removal: selected/top step back, bar drops at linecount. */
	clist.Set_Selected_Index(5);
	cnc_list_td_set_selected_index_int(rlist, 5);
	/* TD Remove_Item deletes by the stored pointer itself. */
	clist.Remove_Item(clist.Get_Item(5));
	cnc_list_td_remove_item_text(rlist, cnc_list_td_raw_item(rlist, 5));
	check_eq("pin sel after remove", clist.SelectedIndex, 4);
	clist.Remove_Item("alpha");
	cnc_list_td_remove_item_text(rlist, "alpha");
	check_eq("pin count after text remove", clist.Count(), 4);
	check_eq("pin bar dropped", clist.IsScrollActive, 0);
	check_eq("pin width restored", clist.Width, 100);
	compare_state("removed", &clist, rlist);
	clist.Remove_Item("not-present");
	cnc_list_td_remove_item_text(rlist, "not-present");
	compare_state("removed-noop", &clist, rlist);

	/* Scroll bar add/remove returns. */
	check_eq("addbar ret", clist.Add_Scroll_Bar(), cnc_list_td_add_scroll_bar(rlist));
	check_eq("addbar ret2", clist.Add_Scroll_Bar(), cnc_list_td_add_scroll_bar(rlist));
	check_eq("pin addbar2", clist.IsScrollActive, 1);
	check_eq("rmbar ret", clist.Remove_Scroll_Bar(), cnc_list_td_remove_scroll_bar(rlist));
	check_eq("rmbar ret2", clist.Remove_Scroll_Bar(), cnc_list_td_remove_scroll_bar(rlist));
	compare_state("scrollbar", &clist, rlist);

	/* Small-list Set_View_Index: Bound against Count-LineCount with no
	** max(0, ...) clamp drives the top negative (count 4 == linecount
	** here, so drop one more first via a fresh small list). */
	{
		ListClass csmall(4, 0, 0, 80, 25, 0, upshape, downshape);
		void *rsmall = cnc_list_td_create(4, 0, 0, 80, 25, 0, upshape, downshape);
		csmall.Add_Item("one");
		cnc_list_td_add_item_text(rsmall, "one");
		csmall.Add_Item("two");
		cnc_list_td_add_item_text(rsmall, "two");
		/* LineCount = (25-1)/12 = 2, Count = 2: Bound(0, 0, 0) = 0. */
		check_eq("small view ret", csmall.Set_View_Index(0),
			cnc_list_td_set_view_index(rsmall, 0));
		check_eq("pin small view0", csmall.CurrentTopIndex, 0);
		/* Count 1 < LineCount 2: Bound(0, 0, -1) = -1 (orig > max). */
		csmall.Remove_Item("one");
		cnc_list_td_remove_item_text(rsmall, "one");
		check_eq("small view ret2", csmall.Set_View_Index(0),
			cnc_list_td_set_view_index(rsmall, 0));
		check_eq("pin small view negative", csmall.CurrentTopIndex, -1);
		compare_state("small-view", &csmall, rsmall);
		cnc_list_td_destroy(rsmall);
	}

	/* Chain forwards against a second list as head. */
	{
		ListClass chead(9, 0, 0, 50, 25, 0, upshape, downshape);
		void *rhead = cnc_list_td_create(9, 0, 0, 50, 25, 0, upshape, downshape);
		clist.Add_Scroll_Bar();
		cnc_list_td_add_scroll_bar(rlist);
		LinkClass &retc = clist.Add(chead);
		void *retr = cnc_list_td_add(rlist, rhead);
		check_eq("chain add head is chead", &retc == &chead.Head_Of_List(), 1);
		(void)retr;
		/* Walk both chains from the head: same geometry sequence. */
		LinkClass *lc = &chead;
		void *lr = rhead;
		for (int i = 0; i < 8 && lc; i++) {
			check_eq("chain x", ((GadgetClass*)lc)->X, cnc_list_td_link_x(lr));
			check_eq("chain y", ((GadgetClass*)lc)->Y, cnc_list_td_link_y(lr));
			check_eq("chain w", ((GadgetClass*)lc)->Width, cnc_list_td_link_width(lr));
			check_eq("chain h", ((GadgetClass*)lc)->Height, cnc_list_td_link_height(lr));
			lc = lc->Next;
			lr = cnc_list_td_link_next(lr);
			check_eq("chain end sync", lc == 0, lr == 0);
		}
		GadgetClass *rmc = clist.Remove();
		void *rmr = cnc_list_td_remove(rlist);
		check_eq("chain remove null-head", rmc == 0, rmr == 0);
		check_eq("chain remove c++ null", rmc == 0, 0);
		compare_state("chain", &clist, rlist);
		cnc_list_td_destroy(rhead);
	}

	/* Empty-list edges. */
	{
		ListClass cempty(3, 0, 0, 80, 25, 0, upshape, downshape);
		void *rempty = cnc_list_td_create(3, 0, 0, 80, 25, 0, upshape, downshape);
		check_eq("empty get", cempty.Get_Item(0) == 0, cnc_list_td_get_item(rempty, 0) == 0);
		check_eq("empty current", cempty.Current_Item() == 0,
			cnc_list_td_current_item(rempty) == 0);
		{
			KeyNumType ke = KN_DOWN;
			unsigned kre = KN_DOWN;
			int ea = cempty.Action(KEYBOARD, ke);
			int eb = cnc_list_td_action(rempty, KEYBOARD, &kre);
			check_eq("empty action ret", ea, eb);
			check_eq("empty action key", ke, (long long)kre);
		}
		compare_state("empty", &cempty, rempty);
		cnc_list_td_destroy(rempty);
	}

	cnc_list_td_destroy(rlist);
	printf("list_td_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
