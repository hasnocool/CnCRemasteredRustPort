// Differential harness for `MessageListClass` (`TIBERIANDAWN/MSGLIST.CPP`).
//
// The C++ side is the shipped `MessageListClass` over the closure stub in
// `cpp/extracted/msglist_td`; the Rust side is `rust/cnc_msglist_td`. Both are
// driven with the same messages, colours, styles, timeouts, magic numbers,
// CRCs, ticks, edit buffers and keys, and both record every renderer call,
// string-width probe and mouse hide/show. The harness checks the two records
// against each other word by word, compares every returned integer and the
// edit buffers, then pins the shipped arithmetic on the C++ side:
//
//   `COMPAT_MESSAGE_LENGTH` 28, `MAX_MESSAGE_SEGMENTS` 3,
//   `MAX_MESSAGE_LENGTH` 84, `MESSAGE_HEAD_MAGIC_NUMBER` 0xFACE,
//   `MAX_NUM_MESSAGES` 10 (`DEFINES.H:2555-2568`);
//   `Init(10,20,3,84,12)` stacks labels at x 10, y 20/32/44
//   (`MSGLIST.CPP:132-172,349`);
//   a fourth message removes the top one (`:312-367`);
//   `UserData` is `TickCount.Time() + timeout` and `Manage` is strict
//   (`:374,551`);
//   a message tail merges on CRC/colour/style and the 24-byte segment stride
//   (`:240-300,397-401`);
//   the edit line starts at `strlen(to)`, accepts a printable character,
//   backspaces, and RETURN returns 3 (`:461-499,612-735`);
//   the width check rejects at eight pixels per character (`:701-711`);
//   `Set_Width` switches to the clipped renderer (`:798-810`).
//
// The record layout is repeated verbatim from `msgliststub.cpp` and the
// crate's `#[repr(C)] MsgRecord`.
#include "msglist.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in msgliststub.cpp) -------------------------
// `msgliststub.h` already declares `CNC_Msg_Record` and the two accessors.

// --- the Rust ABI ---------------------------------------------------------

struct RustMsgRecord {
	int PrintCalls;
	int PrintKind;
	unsigned PrintX;
	unsigned PrintY;
	unsigned PrintFore;
	unsigned PrintBack;
	unsigned short PrintFlag;
	unsigned PrintWidth;
	char PrintText[128];
	int StringWidthCalls;
	int HideCalls;
	int ShowCalls;
};

extern "C" {
void *cnc_msglist_td_create(void);
void cnc_msglist_td_destroy(void *list);
void cnc_msglist_td_init(void *list, int x, int y, int max_msg, int maxchars,
	int height);
int cnc_msglist_td_add_message(void *list, char *txt, int color, int style,
	int timeout, int magic_number, int crc);
int cnc_msglist_td_add_edit(void *list, int color, int style, char *buffer,
	int width);
char *cnc_msglist_td_get_edit_buf(void *list);
int cnc_msglist_td_manage(void *list);
int cnc_msglist_td_input(void *list, int *key);
void cnc_msglist_td_draw(void *list);
int cnc_msglist_td_num_messages(void *list);
void cnc_msglist_td_set_width(void *list, int width);
const RustMsgRecord *cnc_msglist_td_record(void);
void cnc_msglist_td_record_reset(void);
void cnc_msglist_td_set_tick(int value);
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

void check_str(const char *expected, const char *actual, const char *what)
{
	checks++;
	if (std::strcmp(expected, actual) != 0) {
		failures++;
		std::printf("FAIL case %d: %s (expected \"%s\", got \"%s\")\n",
			case_index, what, expected, actual);
	}
}

struct Snapshot {
	int print_calls, print_kind;
	unsigned print_x, print_y, print_fore, print_back;
	unsigned short print_flag;
	unsigned print_width;
	char print_text[128];
	int string_width_calls, hide, show;
};

Snapshot from_cpp(void)
{
	const CNC_Msg_Record *r = CNC_Msg_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.print_calls = r->PrintCalls;
	s.print_kind = r->PrintKind;
	s.print_x = r->PrintX;
	s.print_y = r->PrintY;
	s.print_fore = r->PrintFore;
	s.print_back = r->PrintBack;
	s.print_flag = r->PrintFlag;
	s.print_width = r->PrintWidth;
	std::memcpy(s.print_text, r->PrintText, sizeof(s.print_text));
	s.string_width_calls = r->StringWidthCalls;
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	return s;
}

Snapshot from_rust(void)
{
	const RustMsgRecord *r = cnc_msglist_td_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.print_calls = r->PrintCalls;
	s.print_kind = r->PrintKind;
	s.print_x = r->PrintX;
	s.print_y = r->PrintY;
	s.print_fore = r->PrintFore;
	s.print_back = r->PrintBack;
	s.print_flag = r->PrintFlag;
	s.print_width = r->PrintWidth;
	std::memcpy(s.print_text, r->PrintText, sizeof(s.print_text));
	s.string_width_calls = r->StringWidthCalls;
	s.hide = r->HideCalls;
	s.show = r->ShowCalls;
	return s;
}

void compare_records(void)
{
	Snapshot c = from_cpp();
	Snapshot r = from_rust();
	check_eq(c.print_calls, r.print_calls, "print calls agree");
	check_eq(c.print_kind, r.print_kind, "print kind agrees");
	check_eq((int)c.print_x, (int)r.print_x, "print x agrees");
	check_eq((int)c.print_y, (int)r.print_y, "print y agrees");
	check_eq((int)c.print_fore, (int)r.print_fore, "print fore agrees");
	check_eq((int)c.print_back, (int)r.print_back, "print back agrees");
	check_eq((int)c.print_flag, (int)r.print_flag, "print flag agrees");
	check_eq((int)c.print_width, (int)r.print_width, "print width agrees");
	check_str(c.print_text, r.print_text, "printed text agrees");
	check_eq(c.string_width_calls, r.string_width_calls,
		"string width calls agree");
	check_eq(c.hide, r.hide, "mouse hides agree");
	check_eq(c.show, r.show, "mouse shows agree");
}

void reset_records(void)
{
	CNC_Msg_Record_Reset();
	cnc_msglist_td_record_reset();
}

void set_tick(int value)
{
	TickCount.Value = value;
	cnc_msglist_td_set_tick(value);
}

struct Pair {
	MessageListClass cpp;
	void *rust;
	// Each side owns its edit storage: both implementations write through the
	// caller's buffer, so sharing one would let the second edit see the first.
	char cpp_edit[64];
	char rust_edit[64];

	Pair() : cpp(), rust(cnc_msglist_td_create())
	{
		reset_records();
		std::memset(cpp_edit, 0, sizeof(cpp_edit));
		std::memset(rust_edit, 0, sizeof(rust_edit));
	}

	~Pair() { cnc_msglist_td_destroy(rust); }

	void init(int x, int y, int max_msg, int maxchars, int height)
	{
		cpp.Init(x, y, max_msg, maxchars, height);
		cnc_msglist_td_init(rust, x, y, max_msg, maxchars, height);
	}

	int add(const char *text, int color, int style, int timeout,
		int magic_number, int crc)
	{
		char buffer[128];
		std::memset(buffer, 0, sizeof(buffer));
		std::strcpy(buffer, text);
		int a = cpp.Add_Message(buffer, color, (TextPrintType)style, timeout,
			(unsigned short)magic_number, (unsigned short)crc) != 0;
		int b = cnc_msglist_td_add_message(rust, buffer, color, style, timeout,
			magic_number, crc);
		check_eq(a, b, "Add_Message result agrees");
		return a;
	}

	int add_edit(int color, int style, const char *initial, int width)
	{
		std::memset(cpp_edit, 0, sizeof(cpp_edit));
		std::memset(rust_edit, 0, sizeof(rust_edit));
		std::strcpy(cpp_edit, initial);
		std::strcpy(rust_edit, initial);
		int a = cpp.Add_Edit(color, (TextPrintType)style, cpp_edit, width) != 0;
		int b = cnc_msglist_td_add_edit(rust, color, style, rust_edit, width);
		check_eq(a, b, "Add_Edit result agrees");
		check_str(cpp_edit, rust_edit, "the edit buffers agree");
		return a;
	}

	const char *edit_buf_cpp(void) { return cpp.Get_Edit_Buf(); }

	void edit_state(void)
	{
		// `Get_Edit_Buf` returns the label's static buffer at `EditInitPos`
		// (`MSGLIST.CPP:504-511`); the full text is observed through `Draw`.
		const char *a = cpp.Get_Edit_Buf();
		const char *b = cnc_msglist_td_get_edit_buf(rust);
		check_str(a ? a : "", b ? b : "", "Get_Edit_Buf agrees");
	}

	void draw(void)
	{
		cpp.Draw();
		cnc_msglist_td_draw(rust);
	}

	int num(void)
	{
		int a = cpp.Num_Messages();
		int b = cnc_msglist_td_num_messages(rust);
		check_eq(a, b, "Num_Messages agrees");
		return a;
	}

	int manage(void)
	{
		int a = cpp.Manage();
		int b = cnc_msglist_td_manage(rust);
		check_eq(a, b, "Manage agrees");
		return a;
	}

	int input(int key)
	{
		int ka = key;
		int kb = key;
		int a = cpp.Input(ka);
		int b = cnc_msglist_td_input(rust, &kb);
		check_eq(a, b, "Input return agrees");
		check_eq(ka, kb, "Input key mutation agrees");
		return a;
	}

	void set_width(int width)
	{
		cpp.Set_Width(width);
		cnc_msglist_td_set_width(rust, width);
	}

	private:
	Pair(const Pair &);
	Pair &operator=(const Pair &);
};

} // namespace

int main(void)
{
	// ---- the shipped limits (`DEFINES.H:2555-2568`) -----------------------
	case_index = 1;
	check_eq(COMPAT_MESSAGE_LENGTH, 28, "COMPAT_MESSAGE_LENGTH is 28");
	check_eq(MAX_MESSAGE_SEGMENTS, 3, "MAX_MESSAGE_SEGMENTS is 3");
	check_eq(MAX_MESSAGE_LENGTH, 84, "MAX_MESSAGE_LENGTH is 84");
	check_eq(MESSAGE_HEAD_MAGIC_NUMBER, 0xFACE,
		"MESSAGE_HEAD_MAGIC_NUMBER is 0xFACE");
	check_eq(MAX_NUM_MESSAGES, 10, "MAX_NUM_MESSAGES is 10");

	// ---- stacking, duplicates and the origin ------------------------------
	case_index = 2;
	{
		Pair pair;
		pair.init(10, 20, 3, MAX_MESSAGE_LENGTH, 12);

		pair.add("one", 3, 0, -1, 0, 0);
		reset_records();
		pair.draw();
		compare_records();
		check_eq(from_cpp().print_calls, 1, "one label printed");
		check_eq((int)from_cpp().print_y, 20, "first label y is 20");

		pair.add("two", 3, 0, -1, 0, 0);
		reset_records();
		pair.draw();
		compare_records();
		check_eq((int)from_cpp().print_y, 32, "second label y is 32");

		pair.add("three", 3, 0, -1, 0, 0);
		reset_records();
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_calls, 3, "three labels printed");
		check_eq((int)s.print_x, 10, "labels start at x 10");
		check_eq((int)s.print_y, 44, "third label y is 44");
		check_eq(s.print_kind, 1, "unclipped renderer");
		check_eq((int)s.print_fore, 3, "fore colour is the label colour");
		check_eq((int)s.print_back, 0, "back colour is TBLACK");
		check_eq((int)s.print_width, 0, "unclipped width is 0");
		check_str("three", s.print_text, "last printed text is three");
		check_eq(s.hide, 1, "draw hides the mouse");
		check_eq(s.show, 1, "draw shows the mouse");

		check_eq(pair.add("one", 3, 0, -1, 0, 0), 1,
			"duplicate returns the existing label");
		check_eq(pair.num(), 3, "duplicate does not grow the list");
	}

	// ---- overflow removes the top message (`:312-367`) --------------------
	case_index = 3;
	{
		Pair pair;
		pair.init(10, 20, 3, MAX_MESSAGE_LENGTH, 12);
		pair.add("one", 3, 0, -1, 0, 0);
		pair.add("two", 3, 0, -1, 0, 0);
		pair.add("three", 3, 0, -1, 0, 0);
		pair.add("four", 3, 0, -1, 0, 0);
		check_eq(pair.num(), 3, "overflow keeps MaxMessages labels");
		reset_records();
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_calls, 3, "three labels after overflow");
		check_eq((int)s.print_y, 44, "respace ends at y 44");
		check_str("four", s.print_text, "the new message is last");
	}

	// ---- the timeout sweep (`:374,551`) ----------------------------------
	case_index = 4;
	{
		Pair pair;
		set_tick(100);
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
		pair.add("timed", 3, 0, 5, 0, 0);
		set_tick(105);
		check_eq(pair.manage(), 0, "Time == UserData is not expired");
		check_eq(pair.num(), 1, "label survives the equal tick");
		set_tick(106);
		check_eq(pair.manage(), 1, "one tick past expires");
		check_eq(pair.num(), 0, "expired label is removed");
		set_tick(0);
	}

	// ---- the segment merge (`:240-300,397-401`) --------------------------
	case_index = 5;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
		check_eq(pair.add("Player:hello", 3, 0, -1,
			MESSAGE_HEAD_MAGIC_NUMBER, 0x1234), 1,
			"the head segment creates the label");
		check_eq(pair.num(), 1, "one label after the head");
		check_eq(pair.add("Player:world", 3, 0, -1,
			MESSAGE_HEAD_MAGIC_NUMBER + 1, 0x1234), 1,
			"a matching tail merges");
		check_eq(pair.num(), 1, "the tail does not add a label");
		check_eq(pair.add("Other:world", 3, 0, -1,
			MESSAGE_HEAD_MAGIC_NUMBER + 1, 0x1234), 1,
			"a different prefix is a new message");
		check_eq(pair.num(), 2, "the new message is added");
		reset_records();
		pair.draw();
		compare_records();
		// The new label lays the segment at the 24-byte stride: "Other:" then
		// 24 spaces then "world".
		char expected[64];
		std::memset(expected, 0, sizeof(expected));
		std::strcpy(expected, "Other:");
		std::memset(expected + 6, ' ', COMPAT_MESSAGE_LENGTH - 4);
		std::strcpy(expected + 6 + (COMPAT_MESSAGE_LENGTH - 4), "world");
		check_str(expected, from_cpp().print_text,
			"the segment stride is 24");
	}

	// ---- the edit line (`:461-499,612-735`) ------------------------------
	case_index = 6;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
		check_eq(pair.add_edit(3, 0, "AB", 100), 1, "the edit label is added");
		check_eq(pair.num(), 1, "the edit label counts");
		pair.edit_state();
		check_str("", pair.edit_buf_cpp(),
			"the edit buffer starts at the initial position");

		check_eq(pair.input('C'), 1, "a printable character is accepted");
		pair.edit_state();
		check_str("C", pair.edit_buf_cpp(),
			"the typed character is past the initial position");
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_calls, 1, "the edit redraw is recorded");
		check_eq(s.print_kind, 1, "the edit redraw is unclipped");
		check_eq((int)s.print_width, 0, "the edit redraw has no clip width");
		check_str("", s.print_text, "the edit redraw passes no text");
		check_eq(s.string_width_calls, 1, "the width probe is recorded");
		reset_records();
		pair.draw();
		compare_records();
		check_str("ABC", from_cpp().print_text,
			"the character is inserted into the label");

		check_eq(pair.input(KN_BACKSPACE), 2, "backspace returns 2");
		pair.edit_state();
		check_str("", pair.edit_buf_cpp(),
			"backspace returns to the initial position");
		reset_records();
		pair.draw();
		compare_records();
		check_str("AB", from_cpp().print_text,
			"backspace removes the character");

		check_eq(pair.input(KN_RETURN), 3, "RETURN returns 3");
		set_tick(2);
		check_eq(pair.manage(), 1, "RETURN marks the label with timeout 1");
		check_eq(pair.num(), 0, "the returned edit label is swept");
	}

	// ---- ESC ends the edit (`:665-672`) ----------------------------------
	case_index = 7;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
		pair.add_edit(3, 0, "", 100);
		check_eq(pair.input(KN_ESC), 0, "ESC returns 0");
		set_tick(2);
		check_eq(pair.manage(), 1, "ESC marks the label with timeout 1");
		check_eq(pair.num(), 0, "the escaped edit label is swept");
	}

	// ---- the width check (`:701-711`) ------------------------------------
	case_index = 8;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
		pair.add_edit(3, 0, "AB", 24);
		check_eq(pair.input('C'), 0, "the overrunning character is rejected");
		pair.edit_state();
		check_str("C", pair.edit_buf_cpp(),
			"the edit position is back at the initial position");
		compare_records();
		check_eq(from_cpp().string_width_calls, 1, "the width was probed");
		reset_records();
		pair.draw();
		compare_records();
		check_str("ABC", from_cpp().print_text,
			"the rejected character stays in the label");
	}

	// ---- Set_Width switches renderers (`:798-810`) -----------------------
	case_index = 9;
	{
		Pair pair;
		pair.init(10, 20, 10, MAX_MESSAGE_LENGTH, 12);
		pair.add("one", 3, 0, -1, 0, 0);
		pair.add("two", 3, 0, -1, 0, 0);
		pair.set_width(40);
		reset_records();
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_calls, 2, "both labels draw");
		check_eq(s.print_kind, 2, "Set_Width uses the clipped renderer");
		check_eq((int)s.print_width, 40, "the clip width is the set width");
		check_eq((int)s.print_x, 10, "the clipped draw keeps x");
		check_eq((int)s.print_y, 32, "the clipped draw keeps the last y");
		check_str("two", s.print_text, "the clipped draw keeps the text");
	}

	// ---- an empty list draws nothing -------------------------------------
	case_index = 10;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
		reset_records();
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_calls, 0, "an empty list prints nothing");
		check_eq(s.hide, 0, "an empty list does not hide the mouse");
		check_eq(s.show, 0, "an empty list does not show the mouse");
		check_eq(pair.num(), 0, "an empty list counts zero");
	}

	if (failures != 0) {
		std::printf("%d failures\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
