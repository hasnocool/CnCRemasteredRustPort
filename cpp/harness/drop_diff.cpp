// Differential harness for the Red Alert `DropListClass`.
//
// The C++ side is the shipped `DROP.CPP` over the closure stub; the Rust side
// is `rust/cnc_drop`. Both are driven with the same constructor arguments, the
// same font/shape closure inputs and the same item/peer operations. Every
// observed field is checked against the shipped arithmetic and against the
// other side: the inherited edit/control/gadget state, the two child controls'
// geometry, the list's derived line metrics, the peers, the intrusive link
// splices, the returned pseudo-key and the recorded `Fancy_Text_Print` call.
//
// The closure inputs (`FontHeight`, `FontYSpacing`, the shape headers) are set
// on both sides before each construction; they are display/input state, not
// this unit's arithmetic.

#define protected public
#define private public
#include "drop.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the closure inputs (defined in dropstub.cpp) -------------------------

extern "C" void CNC_Drop_Font_Set(int height, int yspacing);
extern "C" void CNC_Drop_Print_Reset(void);
extern "C" unsigned CNC_Drop_Print_Calls(void);
extern "C" unsigned CNC_Drop_Print_X(void);
extern "C" unsigned CNC_Drop_Print_Y(void);
extern "C" unsigned CNC_Drop_Print_Back(void);
extern "C" unsigned CNC_Drop_Print_Flag(void);
extern "C" unsigned CNC_Drop_Print_ForeIsNull(void);
extern "C" int CNC_Drop_Print_Text0(void);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_drop_set_font(int height, int y_spacing);
void cnc_drop_print_reset(void);
unsigned cnc_drop_print_calls(void);
unsigned cnc_drop_print_x(void);
unsigned cnc_drop_print_y(void);
unsigned cnc_drop_print_back(void);
unsigned cnc_drop_print_flag(void);
unsigned cnc_drop_print_fore_is_null(void);
int cnc_drop_print_text0(void);

void *cnc_drop_create(int id, const char *text, int max_len, uint16_t flags,
                      int x, int y, int w, int h, const void *up,
                      const void *down);
void cnc_drop_destroy(void *drop);
void *cnc_drop_copy_of(const void *src);
void cnc_drop_assign(void *dst, const void *src);

int cnc_drop_get_x(const void *d);
int cnc_drop_get_y(const void *d);
int cnc_drop_get_width(const void *d);
int cnc_drop_get_height(const void *d);
uint32_t cnc_drop_get_flags(const void *d);
uint32_t cnc_drop_get_id(const void *d);
int cnc_drop_get_to_repaint(const void *d);
uint16_t cnc_drop_get_text_flags(const void *d);
int cnc_drop_get_max_length(const void *d);
int cnc_drop_get_length(const void *d);
const char *cnc_drop_get_text(const void *d);
int cnc_drop_get_is_dropped(const void *d);
int cnc_drop_get_list_height(const void *d);
int cnc_drop_get_button_x(const void *d);
int cnc_drop_get_button_y(const void *d);
int cnc_drop_get_button_width(const void *d);
int cnc_drop_get_button_height(const void *d);
uint32_t cnc_drop_get_button_flags(const void *d);
int cnc_drop_get_list_x(const void *d);
int cnc_drop_get_list_y(const void *d);
int cnc_drop_get_list_width(const void *d);
int cnc_drop_get_list_height_field(const void *d);
int cnc_drop_get_list_line_height(const void *d);
int cnc_drop_get_list_line_count(const void *d);
int cnc_drop_get_scroll_active(const void *d);
int cnc_drop_get_list_selected(const void *d);
int cnc_drop_get_list_top(const void *d);
int cnc_drop_get_list_count(const void *d);
const char *cnc_drop_get_item(const void *d, int index);
const char *cnc_drop_current_item(void *d);
int cnc_drop_current_index(void *d);
int cnc_drop_add_item(void *d, const char *text);
void cnc_drop_set_selected(void *d, int index);
void cnc_drop_set_selected_text(void *d, const char *text);
void cnc_drop_clear_focus(void *d);
void cnc_drop_expand(void *d);
void cnc_drop_collapse(void *d);
void cnc_drop_set_position(void *d, int x, int y);
void cnc_drop_zap(void *d);
void cnc_drop_peer_to_peer(void *d, int which, uint32_t flags, uint32_t *key);
uint32_t cnc_drop_peer_flags(const void *d);
uint32_t cnc_drop_link_flags(const void *d);
void *cnc_drop_node_new(void);
void cnc_drop_node_free(void *node);
void cnc_drop_add(void *d, void *node);
void cnc_drop_add_tail(void *d, void *node);
void cnc_drop_add_head(void *d, void *node);
void cnc_drop_remove(void *d);
uint32_t cnc_drop_node_flags(const void *node, const void *drop);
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
	bool same = (expected == 0 && actual == 0)
		|| (expected != 0 && actual != 0 && std::strcmp(expected, actual) == 0);
	if (!same) {
		failures++;
		std::printf("FAIL case %d: %s (expected \"%s\", got \"%s\")\n",
			case_index, what,
			expected ? expected : "(null)",
			actual ? actual : "(null)");
	}
}

// The shipped shape header (`2KEYFRAM.CPP:45-54`); both sides read the same
// bytes through their own identical `KeyFrameHeaderType`.
struct Shape {
	unsigned short frames;
	unsigned short x;
	unsigned short y;
	unsigned short width;
	unsigned short height;
	unsigned short largest_frame_size;
	short flags;

	Shape(unsigned short w, unsigned short h)
		: frames(1), x(0), y(0), width(w), height(h),
		  largest_frame_size(0), flags(0) {}
};

struct TextBuf {
	char data[64];
	explicit TextBuf(const char *text)
	{
		std::memset(data, 0, sizeof(data));
		std::strncpy(data, text, sizeof(data) - 1);
	}
};

// Sets the closure font inputs on both sides and clears both print recorders
// before either constructor runs.
struct Fonts {
	Fonts(int height, int y_spacing)
	{
		CNC_Drop_Font_Set(height, y_spacing);
		CNC_Drop_Print_Reset();
		cnc_drop_set_font(height, y_spacing);
		cnc_drop_print_reset();
	}
};

struct State {
	long x, y, w, h;
	long flags, id, repaint, text_flags, max_length, length;
	char text[64];
	long is_dropped, list_height;
	long bx, by, bw, bh, bflags;
	long lx, ly, lw, lh, line_height, line_count, scroll_active;
	long selected, top, count;
	long item0, item1, item2;
	char current[64];
	long current_index;
	long peer_flags, link_flags;
	long print_calls, print_x, print_y, print_back, print_flag, print_fore, print_text0;
};

unsigned link_flags_cpp(DropListClass &d)
{
	LinkClass *dl = (LinkClass *)(void *)&d;
	LinkClass *ll = (LinkClass *)(void *)&d.List;
	LinkClass *bl = (LinkClass *)(void *)&d.DropButton;
	unsigned bits = 0;
	if (dl->Get_Next() == 0) bits |= 1;
	if (dl->Get_Prev() == 0) bits |= 2;
	if (dl->Get_Next() == ll) bits |= 4;
	if (dl->Get_Prev() == ll) bits |= 8;
	if (dl->Get_Next() == bl) bits |= 16;
	if (dl->Get_Prev() == bl) bits |= 32;
	if (ll->Get_Next() == 0) bits |= 64;
	if (ll->Get_Prev() == 0) bits |= 128;
	if (ll->Get_Prev() == dl) bits |= 256;
	if (ll->Get_Next() == dl) bits |= 512;
	return bits;
}

unsigned peer_flags_cpp(DropListClass &d)
{
	GadgetClass *self = (GadgetClass *)(void *)&d;
	GadgetClass *list = (GadgetClass *)(void *)&d.List;
	unsigned bits = 0;
	if (d.List.Peer == self) bits |= 1;
	if (d.DropButton.Peer == self) bits |= 2;
	if (d.List.IsScrollActive) {
		if (d.List.UpGadget.Peer == list) bits |= 4;
		if (d.List.DownGadget.Peer == list) bits |= 8;
		if (d.List.ScrollGadget.Peer == list) bits |= 16;
	}
	return bits;
}

State capture_cpp(DropListClass &d)
{
	State s;
	std::memset(&s, 0, sizeof(s));
	s.x = d.X;
	s.y = d.Y;
	s.w = d.Width;
	s.h = d.Height;
	s.flags = d.Flags;
	s.id = d.ID;
	s.repaint = d.IsToRepaint;
	s.text_flags = d.TextFlags;
	s.max_length = d.MaxLength;
	s.length = d.Length;
	if (d.String) {
		std::strncpy(s.text, d.String, sizeof(s.text) - 1);
	}
	s.is_dropped = d.IsDropped;
	s.list_height = d.ListHeight;
	s.bx = d.DropButton.X;
	s.by = d.DropButton.Y;
	s.bw = d.DropButton.Width;
	s.bh = d.DropButton.Height;
	s.bflags = d.DropButton.Flags;
	s.lx = d.List.X;
	s.ly = d.List.Y;
	s.lw = d.List.Width;
	s.lh = d.List.Height;
	s.line_height = d.List.LineHeight;
	s.line_count = d.List.LineCount;
	s.scroll_active = d.List.IsScrollActive;
	s.selected = d.List.SelectedIndex;
	s.top = d.List.CurrentTopIndex;
	s.count = d.List.Count();
	for (int i = 0; i < 3; i++) {
		char const *item = (i < s.count) ? d.List.Get_Item(i) : 0;
		long first = item ? (unsigned char)item[0] : -1;
		if (i == 0) s.item0 = first;
		if (i == 1) s.item1 = first;
		if (i == 2) s.item2 = first;
	}
	char const *current = d.List.Current_Item();
	if (current) {
		std::strncpy(s.current, current, sizeof(s.current) - 1);
	} else {
		std::strcpy(s.current, "(null)");
	}
	s.current_index = d.List.Current_Index();
	s.peer_flags = peer_flags_cpp(d);
	s.link_flags = link_flags_cpp(d);
	s.print_calls = CNC_Drop_Print_Calls();
	s.print_x = CNC_Drop_Print_X();
	s.print_y = CNC_Drop_Print_Y();
	s.print_back = CNC_Drop_Print_Back();
	s.print_flag = CNC_Drop_Print_Flag();
	s.print_fore = CNC_Drop_Print_ForeIsNull();
	s.print_text0 = CNC_Drop_Print_Text0();
	return s;
}

State capture_rust(void *d)
{
	State s;
	std::memset(&s, 0, sizeof(s));
	s.x = cnc_drop_get_x(d);
	s.y = cnc_drop_get_y(d);
	s.w = cnc_drop_get_width(d);
	s.h = cnc_drop_get_height(d);
	s.flags = cnc_drop_get_flags(d);
	s.id = cnc_drop_get_id(d);
	s.repaint = cnc_drop_get_to_repaint(d);
	s.text_flags = cnc_drop_get_text_flags(d);
	s.max_length = cnc_drop_get_max_length(d);
	s.length = cnc_drop_get_length(d);
	const char *text = cnc_drop_get_text(d);
	if (text) {
		std::strncpy(s.text, text, sizeof(s.text) - 1);
	}
	s.is_dropped = cnc_drop_get_is_dropped(d);
	s.list_height = cnc_drop_get_list_height(d);
	s.bx = cnc_drop_get_button_x(d);
	s.by = cnc_drop_get_button_y(d);
	s.bw = cnc_drop_get_button_width(d);
	s.bh = cnc_drop_get_button_height(d);
	s.bflags = cnc_drop_get_button_flags(d);
	s.lx = cnc_drop_get_list_x(d);
	s.ly = cnc_drop_get_list_y(d);
	s.lw = cnc_drop_get_list_width(d);
	s.lh = cnc_drop_get_list_height_field(d);
	s.line_height = cnc_drop_get_list_line_height(d);
	s.line_count = cnc_drop_get_list_line_count(d);
	s.scroll_active = cnc_drop_get_scroll_active(d);
	s.selected = cnc_drop_get_list_selected(d);
	s.top = cnc_drop_get_list_top(d);
	s.count = cnc_drop_get_list_count(d);
	for (int i = 0; i < 3; i++) {
		const char *item = (i < s.count) ? cnc_drop_get_item(d, i) : 0;
		long first = item ? (unsigned char)item[0] : -1;
		if (i == 0) s.item0 = first;
		if (i == 1) s.item1 = first;
		if (i == 2) s.item2 = first;
	}
	const char *current = cnc_drop_current_item(d);
	if (current) {
		std::strncpy(s.current, current, sizeof(s.current) - 1);
	} else {
		std::strcpy(s.current, "(null)");
	}
	s.current_index = cnc_drop_current_index(d);
	s.peer_flags = cnc_drop_peer_flags(d);
	s.link_flags = cnc_drop_link_flags(d);
	s.print_calls = cnc_drop_print_calls();
	s.print_x = cnc_drop_print_x();
	s.print_y = cnc_drop_print_y();
	s.print_back = cnc_drop_print_back();
	s.print_flag = cnc_drop_print_flag();
	s.print_fore = cnc_drop_print_fore_is_null();
	s.print_text0 = cnc_drop_print_text0();
	return s;
}

void check_state(const State &a, const State &b)
{
	check_eq(a.x, b.x, "X agrees");
	check_eq(a.y, b.y, "Y agrees");
	check_eq(a.w, b.w, "Width agrees");
	check_eq(a.h, b.h, "Height agrees");
	check_eq(a.flags, b.flags, "Flags agree");
	check_eq(a.id, b.id, "ID agrees");
	check_eq(a.repaint, b.repaint, "IsToRepaint agrees");
	check_eq(a.text_flags, b.text_flags, "TextFlags agree");
	check_eq(a.max_length, b.max_length, "MaxLength agrees");
	check_eq(a.length, b.length, "Length agrees");
	check_str(a.text, b.text, "String agrees");
	check_eq(a.is_dropped, b.is_dropped, "IsDropped agrees");
	check_eq(a.list_height, b.list_height, "ListHeight agrees");
	check_eq(a.bx, b.bx, "DropButton.X agrees");
	check_eq(a.by, b.by, "DropButton.Y agrees");
	check_eq(a.bw, b.bw, "DropButton.Width agrees");
	check_eq(a.bh, b.bh, "DropButton.Height agrees");
	check_eq(a.bflags, b.bflags, "DropButton.Flags agree");
	check_eq(a.lx, b.lx, "List.X agrees");
	check_eq(a.ly, b.ly, "List.Y agrees");
	check_eq(a.lw, b.lw, "List.Width agrees");
	check_eq(a.lh, b.lh, "List.Height agrees");
	check_eq(a.line_height, b.line_height, "LineHeight agrees");
	check_eq(a.line_count, b.line_count, "LineCount agrees");
	check_eq(a.scroll_active, b.scroll_active, "IsScrollActive agrees");
	check_eq(a.selected, b.selected, "SelectedIndex agrees");
	check_eq(a.top, b.top, "CurrentTopIndex agrees");
	check_eq(a.count, b.count, "List.Count agrees");
	check_eq(a.item0, b.item0, "entry 0 first byte agrees");
	check_eq(a.item1, b.item1, "entry 1 first byte agrees");
	check_eq(a.item2, b.item2, "entry 2 first byte agrees");
	check_str(a.current, b.current, "Current_Item agrees");
	check_eq(a.current_index, b.current_index, "Current_Index agrees");
	check_eq(a.peer_flags, b.peer_flags, "peer flags agree");
	check_eq(a.link_flags, b.link_flags, "link flags agree");
	check_eq(a.print_calls, b.print_calls, "print calls agree");
	check_eq(a.print_x, b.print_x, "print X agrees");
	check_eq(a.print_y, b.print_y, "print Y agrees");
	check_eq(a.print_back, b.print_back, "print back agrees");
	check_eq(a.print_flag, b.print_flag, "print flag agrees");
	check_eq(a.print_fore, b.print_fore, "print fore agrees");
	check_eq(a.print_text0, b.print_text0, "print text agrees");
}

struct Fixture {
	Fonts fonts;
	TextBuf cpp_text;
	TextBuf rust_text;
	DropListClass cpp;
	void *rust;

	Fixture(int id, const char *text, int max_len, uint16_t flags,
	        int x, int y, int w, int h,
	        const void *up_shape, const void *down_shape,
	        int font_h, int font_ys)
		: fonts(font_h, font_ys),
		  cpp_text(text),
		  rust_text(text),
		  cpp(id, cpp_text.data, max_len, flags, x, y, w, h,
		      up_shape, down_shape),
		  rust(0)
	{
		rust = cnc_drop_create(id, rust_text.data, max_len, flags, x, y, w, h,
		                       up_shape, down_shape);
	}

	~Fixture()
	{
		cnc_drop_destroy(rust);
	}

	void compare(const char *title)
	{
		case_index++;
		check_state(capture_cpp(cpp), capture_rust(rust));
		std::printf("==> %s\n", title);
	}
};

} // namespace

int main()
{
	// --- 1. the shipped constructor, with both shape headers -------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(7, "abc", 32, 0x0134, 10, 20, 100, 60, &up, &down, 5, 3);
		f.compare("the shipped constructor with up/down shapes");
		State s = capture_cpp(f.cpp);
		check_eq(s.x, 10, "X pinned");
		check_eq(s.y, 20, "Y pinned");
		check_eq(s.w, 100, "Width pinned");
		check_eq(s.h, 6, "Height is FontHeight+1");
		check_eq(s.flags, 1, "edit base flags are LEFTPRESS only");
		check_eq(s.id, 7, "ID pinned");
		check_eq(s.max_length, 31, "MaxLength is max_len-1");
		check_eq(s.length, 3, "Length is strlen(text)");
		check_str(s.text, "abc", "String points at the caller buffer");
		check_eq(s.is_dropped, 0, "collapsed at construction");
		check_eq(s.list_height, 60, "ListHeight is h");
		check_eq(s.bx, 110, "button at x+w");
		check_eq(s.by, 20, "button at y");
		check_eq(s.bw, 11, "button width is the down shape width");
		check_eq(s.bh, 7, "button height is the down shape height");
		check_eq(s.bflags, 5, "toggle flags are LEFTPRESS|LEFTRELEASE");
		check_eq(s.lx, 10, "list at x");
		check_eq(s.ly, 20 + 7, "list at y+down shape height");
		check_eq(s.lw, 100 + 11, "list width is w+down shape width");
		check_eq(s.lh, 60, "list height is h");
		check_eq(s.line_height, 7, "LineHeight is FontHeight+FontYSpacing-1");
		check_eq(s.line_count, 8, "LineCount is (h-1)/LineHeight");
		check_eq(s.text_flags, 0x34, "TPF_CENTER is cleared");
		check_eq(s.peer_flags, 3, "both children peer back to the drop");
		check_eq(s.print_calls, 1, "exactly one Fancy_Text_Print");
		check_eq(s.print_x, 0, "print x");
		check_eq(s.print_y, 0, "print y");
		check_eq(s.print_back, 0, "print back");
		check_eq(s.print_flag, 0x134, "print flag is the constructor flag");
		check_eq(s.print_fore, 1, "print fore is null");
		check_eq(s.print_text0, 0, "print text is the empty string");
	}

	// --- 2. Add_Item and the item accessors ------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(3, "abc", 8, 0x0000, 1, 2, 50, 60, &up, &down, 5, 3);
		long r0 = f.cpp.Add_Item("alpha");
		long r1 = f.cpp.Add_Item("beta");
		long rr0 = cnc_drop_add_item(f.rust, "alpha");
		long rr1 = cnc_drop_add_item(f.rust, "beta");
		check_eq(r0, rr0, "Add_Item return 0 agrees");
		check_eq(r1, rr1, "Add_Item return 1 agrees");
		f.compare("Add_Item copies into String and appends");
		State s = capture_cpp(f.cpp);
		check_eq(s.count, 2, "two entries");
		check_str(s.text, "beta", "the last Add_Item overwrites String");
		check_eq(s.repaint, 1, "Add_Item flags the redraw");
		check_str(s.current, "alpha", "Current_Item is the selected entry");
		check_eq(s.selected, 0, "selection stays at zero");
	}

	// --- 3. Set_Selected_Index(int), including the invalid index ---------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(4, "x", 16, 0, 0, 0, 40, 40, &up, &down, 5, 3);
		f.cpp.Add_Item("alpha");
		f.cpp.Add_Item("beta");
		f.cpp.Add_Item("gamma");
		cnc_drop_add_item(f.rust, "alpha");
		cnc_drop_add_item(f.rust, "beta");
		cnc_drop_add_item(f.rust, "gamma");
		f.cpp.Set_Selected_Index(1);
		cnc_drop_set_selected(f.rust, 1);
		f.compare("Set_Selected_Index(1) selects beta and copies it to String");
		check_str(capture_cpp(f.cpp).text, "beta", "the selected entry is copied");
		check_eq(capture_cpp(f.cpp).selected, 1, "selection pinned");
		f.cpp.Set_Selected_Index(9);
		cnc_drop_set_selected(f.rust, 9);
		f.compare("an out-of-range index clears String");
		check_str(capture_cpp(f.cpp).text, "", "String is emptied");
		check_eq(capture_cpp(f.cpp).selected, 1, "the list selection is untouched (shipped body)");
	}

	// --- 4. Set_Selected_Index(char const *), the stricmp match ----------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(5, "x", 16, 0, 0, 0, 40, 40, &up, &down, 5, 3);
		f.cpp.Add_Item("Alpha");
		f.cpp.Add_Item("BETA");
		f.cpp.Add_Item("gamma");
		cnc_drop_add_item(f.rust, "Alpha");
		cnc_drop_add_item(f.rust, "BETA");
		cnc_drop_add_item(f.rust, "gamma");
		f.cpp.Set_Selected_Index("beta");
		cnc_drop_set_selected_text(f.rust, "beta");
		f.compare("Set_Selected_Index(text) matches case-insensitively");
		check_eq(capture_cpp(f.cpp).selected, 1, "BETA matched by beta");
		check_str(capture_cpp(f.cpp).text, "BETA", "the stored spelling is copied");
	}

	// --- 5. the button peer expands and collapses ------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(7, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		KeyNumType ckey = (KeyNumType)0x1111;
		uint32_t rkey = 0x1111;
		f.cpp.Peer_To_Peer(LEFTRELEASE, ckey, f.cpp.DropButton);
		cnc_drop_peer_to_peer(f.rust, 1, LEFTRELEASE, &rkey);
		check_eq((long)(unsigned)ckey, (long)rkey, "expand leaves the key alone");
		f.compare("a button LEFTRELEASE expands the list");
		State s = capture_cpp(f.cpp);
		check_eq(s.is_dropped, 1, "expanded");
		check_eq(s.lx, 10, "Expanded list takes the drop X");
		check_eq(s.ly, 20 + 18, "Expanded list takes Y+9*RESFACTOR");
		check_eq(s.lw, 100, "Expanded list takes the drop Width");
		check_eq(s.lh, 60, "Expanded list takes ListHeight");
		check_eq(s.link_flags, 2 | 4 | 64 | 256,
			"the list is spliced right after the drop");

		ckey = (KeyNumType)0;
		rkey = 0;
		f.cpp.Peer_To_Peer(LEFTRELEASE, ckey, f.cpp.DropButton);
		cnc_drop_peer_to_peer(f.rust, 1, LEFTRELEASE, &rkey);
		check_eq((long)(unsigned)ckey, (long)rkey, "collapse key agrees");
		check_eq((long)(unsigned)ckey, 7 | 0x8000, "collapse answers ID|KN_BUTTON");
		f.compare("a second button LEFTRELEASE collapses and answers the ID");
		check_eq(capture_cpp(f.cpp).is_dropped, 0, "collapsed");
		check_eq(capture_cpp(f.cpp).link_flags, 1 | 2 | 64 | 128,
			"the list is unlinked");
	}

	// --- 6. the list peer copies the current item ------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(9, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		f.cpp.Add_Item("one");
		f.cpp.Add_Item("two");
		cnc_drop_add_item(f.rust, "one");
		cnc_drop_add_item(f.rust, "two");
		f.cpp.Set_Selected_Index(1);
		cnc_drop_set_selected(f.rust, 1);
		KeyNumType ckey = (KeyNumType)0;
		uint32_t rkey = 0;
		f.cpp.Peer_To_Peer(LEFTPRESS, ckey, f.cpp.List);
		cnc_drop_peer_to_peer(f.rust, 0, LEFTPRESS, &rkey);
		check_eq((long)(unsigned)ckey, 9 | 0x8000, "list peer answers ID|KN_BUTTON");
		check_eq((long)rkey, (long)(unsigned)ckey, "list peer key agrees");
		f.compare("the list peer copies the current item into String");
		check_str(capture_cpp(f.cpp).text, "two", "the current item is copied");
	}

	// --- 7. Clear_Focus collapses ---------------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(7, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		f.cpp.Expand();
		cnc_drop_expand(f.rust);
		f.cpp.Clear_Focus();
		cnc_drop_clear_focus(f.rust);
		f.compare("Clear_Focus collapses the list");
		check_eq(capture_cpp(f.cpp).is_dropped, 0, "collapsed");
	}

	// --- 8. Set_Position moves the drop and the button -------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(7, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		f.cpp.Set_Position(50, 60);
		cnc_drop_set_position(f.rust, 50, 60);
		f.compare("Set_Position moves the drop and the button");
		State s = capture_cpp(f.cpp);
		check_eq(s.x, 50, "X moved");
		check_eq(s.y, 60, "Y moved");
		check_eq(s.bx, 150, "button at x+Width");
		check_eq(s.by, 60, "button at y");
		check_eq(s.lx, 10, "the list keeps its construction X (shipped body)");
		check_eq(s.ly, 27, "the list keeps its construction Y (shipped body)");
	}

	// --- 9. Zap clears the links ----------------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(7, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		f.cpp.Expand();
		cnc_drop_expand(f.rust);
		f.cpp.Zap();
		cnc_drop_zap(f.rust);
		f.compare("Zap collapses and zeroes every link");
		check_eq(capture_cpp(f.cpp).link_flags, 1 | 2 | 64 | 128, "links zeroed");
	}

	// --- 10. copy construction --------------------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(11, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		f.cpp.Add_Item("one");
		cnc_drop_add_item(f.rust, "one");
		f.cpp.Set_Selected_Index(0);
		cnc_drop_set_selected(f.rust, 0);
		DropListClass cpy(f.cpp);
		void *rcpy = cnc_drop_copy_of(f.rust);
		case_index++;
		check_state(capture_cpp(cpy), capture_rust(rcpy));
		std::printf("==> the copy constructor copies the state and rebinds peers\n");
		State a = capture_cpp(cpy);
		check_eq(a.peer_flags, 3, "copy peers back to the copy");
		check_eq(a.link_flags, 1 | 2 | 64 | 128, "copy links are zeroed");
		check_eq(a.is_dropped, 0, "copy collapsed");
		cnc_drop_destroy(rcpy);
	}

	// --- 11. assignment ---------------------------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture dst(1, "dst", 16, 0, 0, 0, 10, 10, &up, &down, 5, 3);
		Fixture src(12, "src", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		src.cpp.Add_Item("item");
		cnc_drop_add_item(src.rust, "item");
		src.cpp.Set_Selected_Index(0);
		cnc_drop_set_selected(src.rust, 0);
		dst.cpp = src.cpp;
		cnc_drop_assign(dst.rust, src.rust);
		dst.compare("operator= copies the state and rebinds peers");
		check_eq(capture_cpp(dst.cpp).peer_flags, 3, "assignment peers back to dst");
	}

	// --- 12. the scrollbar path ------------------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(2, "x", 16, 0, 10, 20, 100, 8, &up, &down, 5, 3);
		f.cpp.Add_Item("a");
		f.cpp.Add_Item("b");
		cnc_drop_add_item(f.rust, "a");
		cnc_drop_add_item(f.rust, "b");
		f.compare("a too-long list installs the scroll bar");
		State s = capture_cpp(f.cpp);
		check_eq(s.line_height, 7, "line height");
		check_eq(s.line_count, 1, "one line fits in eight pixels");
		check_eq(s.scroll_active, 1, "the scroll bar is active");
		check_eq(s.lw, 100, "the list narrows by the slider width");
		check_eq(s.peer_flags, 1 | 2 | 4 | 8 | 16,
			"all three scroll gadgets peer back to the list");
	}

	// --- 13. the intrusive add verbs --------------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(7, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		void *node = cnc_drop_node_new();
		LinkClass cnode;
		f.cpp.Add(cnode);
		cnc_drop_add(f.rust, node);
		check_eq((long)cnc_drop_node_flags(node, f.rust),
			(long)((cnode.Get_Next() == 0 ? 1 : 0)
				| (cnode.Get_Prev() == 0 ? 2 : 0)
				| ((cnode.Get_Next() == (LinkClass *)(void *)&f.cpp) ? 4 : 0)
				| ((cnode.Get_Prev() == (LinkClass *)(void *)&f.cpp) ? 8 : 0)),
			"Add splices the node after the given head");
		f.compare("Add");
		f.cpp.Remove();
		cnc_drop_remove(f.rust);
		f.compare("Remove after Add");

		f.cpp.Add_Tail(cnode);
		cnc_drop_add_tail(f.rust, node);
		f.compare("Add_Tail");
		f.cpp.Remove();
		cnc_drop_remove(f.rust);

		f.cpp.Add_Head(cnode);
		cnc_drop_add_head(f.rust, node);
		f.compare("Add_Head");
		cnc_drop_node_free(node);
	}

	// --- 14. null shapes ---------------------------------------------------
	{
		Fixture f(7, "abc", 16, 0, 10, 20, 100, 60, 0, 0, 5, 3);
		f.compare("null up/down shapes leave the gadgets at zero size");
		State s = capture_cpp(f.cpp);
		check_eq(s.bw, 0, "null shape width is zero");
		check_eq(s.bh, 0, "null shape height is zero");
		check_eq(s.ly, 20, "list y is y+0");
		check_eq(s.lw, 100, "list width is w+0");
	}

	// --- 15. a nonzero ID in the pseudo-key -------------------------------
	{
		Shape up(9, 5);
		Shape down(11, 7);
		Fixture f(300, "abc", 16, 0, 10, 20, 100, 60, &up, &down, 5, 3);
		f.cpp.Expand();
		cnc_drop_expand(f.rust);
		KeyNumType ckey = (KeyNumType)0;
		uint32_t rkey = 0;
		f.cpp.Peer_To_Peer(LEFTRELEASE, ckey, f.cpp.DropButton);
		cnc_drop_peer_to_peer(f.rust, 1, LEFTRELEASE, &rkey);
		check_eq((long)(unsigned)ckey, 300 | 0x8000, "ID 300 | KN_BUTTON");
		check_eq((long)rkey, (long)(unsigned)ckey, "ID 300 key agrees");
		f.compare("the pseudo-key is ID|KN_BUTTON");
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d checks, %d failures\n", checks, failures);
	return 1;
}
