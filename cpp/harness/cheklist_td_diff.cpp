// Differential harness for the Tiberian Dawn `CheckListClass`.
//
// The C++ side is the shipped `CHEKLIST.CPP` over the closure stub; the Rust
// side is `rust/cnc_cheklist_td`. Both are driven with the same constructor
// arguments, the same mouse/keyboard inputs and the same list entries. Every
// observed field is checked against the shipped arithmetic and against the
// other side: the constructor state, the checked bytes, the selected index, the
// redraw flag and the returned key.
//
// The closure inputs (`LineHeight`, `Get_Mouse_Y`) are set on both sides before
// each construction/action; they are display/input state, not this unit's
// arithmetic.

#define protected public
#define private public
#include "cheklist.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the closure inputs (defined in chekliststub.cpp) ---------------------

extern "C" void CNC_ChekList_Mouse_Y_Set(int y);
extern "C" void CNC_ChekList_LineHeight_Set(int height);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_cheklist_td_create(int id, int x, int y, int w, int h, uint32_t flags);
void cnc_cheklist_td_destroy(void *list);
void cnc_cheklist_td_set_line_height(int height);
int cnc_cheklist_td_get_line_height(void);
void cnc_cheklist_td_set_mouse_y(int y);
int cnc_cheklist_td_get_mouse_y(void);
int cnc_cheklist_td_add_item(void *list, const char *text);
const char *cnc_cheklist_td_get_item(const void *list, int index);
int cnc_cheklist_td_count(const void *list);
int cnc_cheklist_td_action(void *list, uint32_t flags, uint32_t *key);
void cnc_cheklist_td_check_item(void *list, int index, int checked);
int cnc_cheklist_td_is_checked(const void *list, int index);
void cnc_cheklist_td_set_read_only(void *list, int read_only);
int cnc_cheklist_td_get_read_only(const void *list);
int cnc_cheklist_td_get_selected_index(const void *list);
void cnc_cheklist_td_set_selected_index(void *list, int index);
int cnc_cheklist_td_get_to_repaint(const void *list);
int cnc_cheklist_td_get_x(const void *list);
int cnc_cheklist_td_get_y(const void *list);
int cnc_cheklist_td_get_width(const void *list);
int cnc_cheklist_td_get_height(const void *list);
uint32_t cnc_cheklist_td_get_flags(const void *list);
uint32_t cnc_cheklist_td_get_id(const void *list);
uint32_t cnc_cheklist_td_get_text_flags(const void *list);
int cnc_cheklist_td_get_current_top_index(const void *list);
int cnc_cheklist_td_get_line_height_field(const void *list);
int cnc_cheklist_td_get_line_count(const void *list);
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

struct State {
	long x, y, w, h;
	long flags, id;
	long repaint;
	long selected, top;
	long line_height, line_count, text_flags;
	long read_only;
	long count;
	long first[4];
};

State from_cpp(CheckListClass &list)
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
	s.selected = list.SelectedIndex;
	s.top = list.CurrentTopIndex;
	s.line_height = list.LineHeight;
	s.line_count = list.LineCount;
	s.text_flags = list.TextFlags;
	s.read_only = list.IsReadOnly;
	s.count = list.List.Count();
	for (int i = 0; i < 4; i++) {
		char const *text = (i < s.count) ? list.List[i] : 0;
		s.first[i] = text ? (unsigned char)text[0] : -1;
	}
	return s;
}

State from_rust(void *list)
{
	State s;
	std::memset(&s, 0, sizeof(s));
	s.x = cnc_cheklist_td_get_x(list);
	s.y = cnc_cheklist_td_get_y(list);
	s.w = cnc_cheklist_td_get_width(list);
	s.h = cnc_cheklist_td_get_height(list);
	s.flags = cnc_cheklist_td_get_flags(list);
	s.id = cnc_cheklist_td_get_id(list);
	s.repaint = cnc_cheklist_td_get_to_repaint(list);
	s.selected = cnc_cheklist_td_get_selected_index(list);
	s.top = cnc_cheklist_td_get_current_top_index(list);
	s.line_height = cnc_cheklist_td_get_line_height_field(list);
	s.line_count = cnc_cheklist_td_get_line_count(list);
	s.text_flags = cnc_cheklist_td_get_text_flags(list);
	s.read_only = cnc_cheklist_td_get_read_only(list);
	s.count = cnc_cheklist_td_count(list);
	for (int i = 0; i < 4; i++) {
		char const *text = (i < s.count) ? cnc_cheklist_td_get_item(list, i) : 0;
		s.first[i] = text ? (unsigned char)text[0] : -1;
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
	check_eq(cpp.selected, rust.selected, "SelectedIndex agrees");
	check_eq(cpp.top, rust.top, "CurrentTopIndex agrees");
	check_eq(cpp.line_height, rust.line_height, "LineHeight agrees");
	check_eq(cpp.line_count, rust.line_count, "LineCount agrees");
	check_eq(cpp.text_flags, rust.text_flags, "TextFlags agree");
	check_eq(cpp.read_only, rust.read_only, "IsReadOnly agrees");
	check_eq(cpp.count, rust.count, "List.Count agrees");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.first[i], rust.first[i], "entry first byte agrees");
	}
}

struct Pair {
	CheckListClass cpp;
	void *rust;
	Pair(int id, int x, int y, int w, int h, unsigned flags)
		: cpp(id, x, y, w, h, (TextPrintType)flags, 0, 0),
		  rust(cnc_cheklist_td_create(id, x, y, w, h, flags)) {}
	~Pair() { cnc_cheklist_td_destroy(rust); }
};

void set_line_height(int height)
{
	CNC_ChekList_LineHeight_Set(height);
	cnc_cheklist_td_set_line_height(height);
}

void set_mouse_y(int y)
{
	CNC_ChekList_Mouse_Y_Set(y);
	cnc_cheklist_td_set_mouse_y(y);
}

// The shipped `Check_Item` writes into the caller's entry buffer, so the
// harness hands it mutable storage, never a string literal.
char *entry_text(const char *text)
{
	static char storage[128][16];
	static int next = 0;
	char *buffer = storage[next++ % 64];
	std::strncpy(buffer, text, 15);
	buffer[15] = 0;
	return buffer;
}

void add_item(Pair &p, char const *text)
{
	if (text == 0) {
		p.cpp.List.Add(0);
		cnc_cheklist_td_add_item(p.rust, 0);
		return;
	}
	// The two sides must not share an entry buffer: `Check_Item` writes into
	// it, and a shared buffer would let one side's toggle change the other's
	// input.
	p.cpp.List.Add(entry_text(text));
	cnc_cheklist_td_add_item(p.rust, entry_text(text));
}

void set_read_only(Pair &p, bool read_only)
{
	p.cpp.Set_Read_Only(read_only ? 1 : 0);
	cnc_cheklist_td_set_read_only(p.rust, read_only ? 1 : 0);
}

void check_item(Pair &p, int index, int checked)
{
	p.cpp.Check_Item(index, checked);
	cnc_cheklist_td_check_item(p.rust, index, checked);
}

int is_checked(Pair &p, int index)
{
	int cpp = p.cpp.Is_Checked(index);
	int rust = cnc_cheklist_td_is_checked(p.rust, index);
	check_eq(cpp, rust, "Is_Checked agrees");
	return cpp;
}

struct ActionResult {
	int cpp_rc, rust_rc;
	unsigned cpp_key, rust_key;
	State cpp, rust;
};

ActionResult act(Pair &p, unsigned flags, unsigned key, int mouse_y)
{
	set_mouse_y(mouse_y);
	KeyNumType ck = (KeyNumType)key;
	unsigned rk = key;
	ActionResult r;
	r.cpp_rc = p.cpp.Action(flags, ck);
	r.rust_rc = cnc_cheklist_td_action(p.rust, flags, &rk);
	r.cpp_key = (unsigned)ck;
	r.rust_key = rk;
	r.cpp = from_cpp(p.cpp);
	r.rust = from_rust(p.rust);
	check_eq(r.cpp_rc, r.rust_rc, "Action return value agrees");
	check_eq(r.cpp_key, r.rust_key, "Action key agrees");
	check_state(r.cpp, r.rust);
	return r;
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor at line height 10\n");
	set_line_height(10);
	{
		case_index++;
		Pair p(7, 30, 40, 300, 100, 0x0022);
		State cpp = from_cpp(p.cpp);
		State rust = from_rust(p.rust);
		check_state(cpp, rust);

		check_eq(30, cpp.x, "X is the argument");
		check_eq(40, cpp.y, "Y is the argument");
		check_eq(300, cpp.w, "Width is the argument");
		check_eq(100, cpp.h, "Height is the argument");
		check_eq(0x105, cpp.flags, "the base flags are LEFTPRESS|LEFTRELEASE|KEYBOARD");
		check_eq(7, cpp.id, "ID is the argument");
		check_eq(0, cpp.repaint, "a fresh list is not flagged for redraw");
		check_eq(0, cpp.selected, "SelectedIndex starts at 0");
		check_eq(0, cpp.top, "CurrentTopIndex starts at 0");
		check_eq(10, cpp.line_height, "LineHeight is the closure input");
		check_eq(9, cpp.line_count, "(100-1)/10 is 9");
		check_eq(0x0022, cpp.text_flags, "TextFlags is the flags argument");
		check_eq(0, cpp.read_only, "IsReadOnly starts false");
	}

	std::printf("==> Check_Item and Is_Checked use '\\3' and ' '\n");
	set_line_height(10);
	{
		case_index++;
		Pair p(1, 0, 0, 100, 50, 0);
		add_item(p, entry_text("aaa"));
		add_item(p, entry_text("bbb"));
		add_item(p, entry_text("ccc"));
		add_item(p, 0);
		check_state(from_cpp(p.cpp), from_rust(p.rust));
		check_eq(4, from_cpp(p.cpp).count, "four entries were added");

		check_item(p, 1, 1);
		check_eq(3, (unsigned char)p.cpp.List[1][0], "checked entry holds '\\3'");
		check_eq(1, is_checked(p, 1), "entry 1 is checked");
		check_eq(0, is_checked(p, 0), "entry 0 is unchecked");
		check_item(p, 0, 1);
		check_item(p, 0, 0);
		check_eq(' ', (unsigned char)p.cpp.List[0][0], "unchecked entry holds ' '");
		check_eq(0, is_checked(p, 0), "entry 0 is unchecked again");
		check_item(p, 3, 1);
		check_eq(0, is_checked(p, 3), "a null entry is never checked");
		check_item(p, 1, 2);
		check_eq(3, (unsigned char)p.cpp.List[1][0], "any non-zero checked value checks");
		check_state(from_cpp(p.cpp), from_rust(p.rust));
	}

	std::printf("==> a read-only list is display-only\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		set_read_only(p, true);
		ActionResult r = act(p, 0x0001, 0x1234, 21);
		check_eq(0, r.cpp_rc, "read-only Action returns false");
		check_eq(0x1234, r.cpp_key, "read-only Action leaves the key alone");
		check_eq(0, r.cpp.repaint, "read-only Action does not flag a redraw");
		check_eq(0, r.cpp.selected, "read-only Action does not select");
		check_eq('o', r.cpp.first[0], "read-only Action does not toggle");
		set_read_only(p, false);
		check_state(from_cpp(p.cpp), from_rust(p.rust));
	}

	std::printf("==> a left press selects and toggles the entry under the mouse\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		add_item(p, entry_text("three"));
		ActionResult r = act(p, 0x0001, 0, 21);
		check_eq(1, r.cpp_rc, "the left press is processed");
		check_eq(0, r.cpp.selected, "mouse y 21 selects index 0");
		check_eq(3, r.cpp.first[0], "the selected entry is checked");
		check_eq('t', r.cpp.first[1], "the other entries are untouched");

		ActionResult again = act(p, 0x0001, 0, 21);
		check_eq(' ', again.cpp.first[0], "a second left press unchecks to the space");
	}

	std::printf("==> the mouse row follows LineHeight and the gadget origin\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		add_item(p, entry_text("three"));
		ActionResult r = act(p, 0x0001, 0, 41);
		check_eq(2, r.cpp.selected, "mouse y 41 is row (41-21)/10 = 2");
		check_eq(3, r.cpp.first[2], "the third entry is checked");
		check_eq('o', r.cpp.first[0], "the first entry is untouched");

		ActionResult clamped = act(p, 0x0001, 0, 200);
		check_eq(2, clamped.cpp.selected, "a mouse below the list clamps to the last entry");
	}

	std::printf("==> KN_DOWN and KN_UP step the selection\n");
	{
		case_index++;
		Pair p(3, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		add_item(p, entry_text("three"));
		ActionResult down = act(p, 0x0100, 0x1028, 0);
		check_eq(1, down.cpp_rc, "the keyboard event is processed");
		check_eq(1, down.cpp.selected, "KN_DOWN steps to index 1");
		check_eq(0x8003, down.cpp_key, "the key becomes ID | KN_BUTTON");
		check_eq('t', down.cpp.first[1], "a keyboard step does not toggle");
		check_eq(1, down.cpp.repaint, "the base flags a redraw");

		ActionResult up = act(p, 0x0100, 0x1026, 0);
		check_eq(0, up.cpp.selected, "KN_UP steps back to index 0");
		check_eq(0x8003, up.cpp_key, "the key is still ID | KN_BUTTON");
		check_eq(1, up.cpp_rc, "the keyboard event is processed");
	}

	std::printf("==> an unrelated keyboard key is not consumed\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		ActionResult r = act(p, 0x0100, 0, 0);
		check_eq(0, r.cpp_rc, "the KEYBOARD flag is cleared and no action runs");
		check_eq(0, r.cpp_key, "the key stays KN_NONE");
		check_eq(0, r.cpp.repaint, "no redraw is flagged");
	}

	std::printf("==> a left release is consumed without a toggle\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		ActionResult r = act(p, 0x0004, 0x1026, 21);
		check_eq(1, r.cpp_rc, "LEFTRELEASE returns true");
		check_eq(0, r.cpp_key, "LEFTRELEASE clears the key");
		check_eq(0, r.cpp.selected, "LEFTRELEASE does not reselect");
		check_eq('o', r.cpp.first[0], "LEFTRELEASE does not toggle");
		check_eq(0, r.cpp.repaint, "the cleared flags do not flag a redraw");
	}

	std::printf("==> a zero ID returns KN_NONE but still toggles\n");
	{
		case_index++;
		Pair p(0, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		ActionResult r = act(p, 0x0001, 0x7777, 21);
		check_eq(1, r.cpp_rc, "the left press is processed");
		check_eq(0, r.cpp_key, "ID 0 produces KN_NONE");
		check_eq(3, r.cpp.first[0], "the entry is still toggled");
	}

	std::printf("==> flags with no event still update the selection\n");
	{
		case_index++;
		Pair p(1, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		ActionResult r = act(p, 0, 0, 31);
		check_eq(0, r.cpp_rc, "a zero flag event returns false");
		check_eq(1, r.cpp.selected, "the mouse row is still computed");
		check_eq('t', r.cpp.first[1], "nothing is toggled");
		check_eq(0, r.cpp.repaint, "nothing is flagged");
	}

	std::printf("==> a non-standard line height changes the row count\n");
	{
		case_index++;
		set_line_height(7);
		Pair p(1, 10, 20, 100, 50, 0);
		add_item(p, entry_text("one"));
		add_item(p, entry_text("two"));
		add_item(p, entry_text("three"));
		State cpp = from_cpp(p.cpp);
		State rust = from_rust(p.rust);
		check_state(cpp, rust);
		check_eq(7, cpp.line_height, "LineHeight is the new input on both sides");
		check_eq(7, cpp.line_count, "(50-1)/7 is 7");
		ActionResult r = act(p, 0x0001, 0, 35);
		check_eq(2, r.cpp.selected, "row (35-21)/7 = 2");
		set_line_height(10);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
