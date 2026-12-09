// Differential harness for `MessageListClass` (`REDALERT/MSGLIST.CPP`).
//
// The C++ side is the shipped `MessageListClass` over the closure stub in
// `cpp/extracted/msglist`; the Rust side is `rust/cnc_msglist`. Both are
// driven with the same messages, ids, colours, styles, timeouts, edit
// buffers, cursor characters, keys, widths, ticks and logic-page states, and
// both record every renderer call, string-width probe, mouse hide/show and
// `On_Message` hook. The harness checks the two records against each other
// word by word, compares every returned integer and the edit buffers, then
// pins the shipped arithmetic on the C++ side:
//
//   `MAX_MESSAGE_LENGTH` 120, `MAX_NUM_MESSAGES` 14 (`MSGLIST.H:41,48`);
//   `TICKS_PER_MINUTE` 900 (`DEFINES.H:3123`);
//   the live `Add_Message` formats `"Name:text"` and forwards
//   `timeout * 60 / TICKS_PER_MINUTE` to `On_Message` (`:429-445`);
//   `Init` caps `MaxMessages` at 14 and `MaxChars` at 120 and places the edit
//   line at the list origin when `edit_x`/`edit_y` is -1 (`:132-250`);
//   `AdjustEdit` makes the edit line count in `Num_Messages` (`:1164-1192`);
//   the edit line starts at `strlen(to)`, accepts a printable character,
//   backspaces, and RETURN returns 3 (`:969-1112`);
//   ESC returns 2 and removes the edit line;
//   the width check probes `String_Pixel_Width` and the overflow path trims
//   and returns 4 (`:1050-1110`);
//   `Set_Width` switches to the clipped renderer (`:1194-1223`);
//   `CursorChar` draws at `X + String_Pixel_Width(Text)` (`:1128-1148`);
//   `Reset` clears the edit line without touching the buffers (`:252-297`).
#include "msglist.h"

#include <cmath>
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
	int OnMessageCalls;
	float OnMessageTimeout;
	long long OnMessageId;
	char OnMessageText[256];
};

extern "C" {
void *cnc_msglist_create(void);
void cnc_msglist_destroy(void *list);
void cnc_msglist_init(void *list, int x, int y, int max_msg, int maxchars,
	int height, int edit_x, int edit_y, int overflow_on, int over_start,
	int over_end, int width);
void cnc_msglist_reset(void *list);
int cnc_msglist_add_message(void *list, const char *name, int id,
	const char *txt, int color, int style, int timeout);
char *cnc_msglist_get_message(void *list, int id);
int cnc_msglist_concat_message(void *list, const char *name, int id,
	const char *txt, int timeout);
int cnc_msglist_add_edit(void *list, int color, int style, char *buffer,
	int cursor, int width);
void cnc_msglist_remove_edit(void *list);
char *cnc_msglist_get_edit_buf(void *list);
char *cnc_msglist_get_overflow_buf(void *list);
int cnc_msglist_is_edit(void *list);
void cnc_msglist_set_edit_color(void *list, int color);
void cnc_msglist_set_edit_focus(void *list);
int cnc_msglist_has_edit_focus(void *list);
int cnc_msglist_manage(void *list);
int cnc_msglist_input(void *list, int *key);
void cnc_msglist_draw(void *list);
int cnc_msglist_num_messages(void *list);
void cnc_msglist_set_width(void *list, int width);
const RustMsgRecord *cnc_msglist_record(void);
void cnc_msglist_record_reset(void);
void cnc_msglist_set_tick(unsigned value);
void cnc_msglist_set_logic_page(int visible);
}

// --- harness state --------------------------------------------------------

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
	if (std::strcmp(expected, actual) != 0) {
		failures++;
		std::printf("FAIL case %d: %s (expected \"%s\", got \"%s\")\n",
			case_index, what, expected, actual);
	}
}

void check_float(float expected, float actual, const char *what)
{
	checks++;
	if (!(std::fabs(expected - actual) <= 1e-6f)) {
		failures++;
		std::printf("FAIL case %d: %s (expected %f, got %f)\n",
			case_index, what, (double)expected, (double)actual);
	}
}

struct Snapshot {
	int print_calls, print_kind;
	unsigned print_x, print_y, print_fore, print_back;
	unsigned short print_flag;
	unsigned print_width;
	char print_text[128];
	int string_width_calls, hide, show;
	int on_message_calls;
	float on_message_timeout;
	long long on_message_id;
	char on_message_text[256];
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
	s.on_message_calls = r->OnMessageCalls;
	s.on_message_timeout = r->OnMessageTimeout;
	s.on_message_id = r->OnMessageId;
	std::memcpy(s.on_message_text, r->OnMessageText, sizeof(s.on_message_text));
	return s;
}

Snapshot from_rust(void)
{
	const RustMsgRecord *r = cnc_msglist_record();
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
	s.on_message_calls = r->OnMessageCalls;
	s.on_message_timeout = r->OnMessageTimeout;
	s.on_message_id = r->OnMessageId;
	std::memcpy(s.on_message_text, r->OnMessageText, sizeof(s.on_message_text));
	return s;
}

void compare_records(void)
{
	Snapshot c = from_cpp();
	Snapshot r = from_rust();
	check_eq(c.print_calls, r.print_calls, "print calls agree");
	check_eq(c.print_kind, r.print_kind, "print kind agrees");
	check_eq((long)c.print_x, (long)r.print_x, "print x agrees");
	check_eq((long)c.print_y, (long)r.print_y, "print y agrees");
	check_eq((long)c.print_fore, (long)r.print_fore, "print fore agrees");
	check_eq((long)c.print_back, (long)r.print_back, "print back agrees");
	check_eq((long)c.print_flag, (long)r.print_flag, "print flag agrees");
	check_eq((long)c.print_width, (long)r.print_width, "print width agrees");
	check_str(c.print_text, r.print_text, "printed text agrees");
	check_eq(c.string_width_calls, r.string_width_calls,
		"string width calls agree");
	check_eq(c.hide, r.hide, "mouse hides agree");
	check_eq(c.show, r.show, "mouse shows agree");
	check_eq(c.on_message_calls, r.on_message_calls,
		"On_Message calls agree");
	check_float(c.on_message_timeout, r.on_message_timeout,
		"On_Message timeout agrees");
	check_eq((long)c.on_message_id, (long)r.on_message_id,
		"On_Message id agrees");
	check_str(c.on_message_text, r.on_message_text, "On_Message text agrees");
}

void reset_records(void)
{
	CNC_Msg_Record_Reset();
	cnc_msglist_record_reset();
	LogicPage = &SeenBuff;
	cnc_msglist_set_logic_page(1);
}

void set_tick(unsigned value)
{
	TickCount = value;
	cnc_msglist_set_tick(value);
}

struct Pair {
	MessageListClass cpp;
	void *rust;
	char cpp_edit[160];
	char rust_edit[160];

	Pair() : cpp(), rust(cnc_msglist_create())
	{
		reset_records();
		std::memset(cpp_edit, 0, sizeof(cpp_edit));
		std::memset(rust_edit, 0, sizeof(rust_edit));
	}

	~Pair() { cnc_msglist_destroy(rust); }

	void init(int x, int y, int max_msg, int maxchars, int height, int edit_x,
		int edit_y, int overflow_on, int over_start, int over_end, int width)
	{
		cpp.Init(x, y, max_msg, maxchars, height, edit_x, edit_y, overflow_on,
			over_start, over_end, width);
		cnc_msglist_init(rust, x, y, max_msg, maxchars, height, edit_x, edit_y,
			overflow_on, over_start, over_end, width);
	}

	int add(const char *name, int id, const char *txt, int color, int style,
		int timeout)
	{
		int a = cpp.Add_Message(name, id, txt, (PlayerColorType)color,
			(TextPrintType)style, timeout) != 0;
		int b = cnc_msglist_add_message(rust, name, id, txt, color, style,
			timeout);
		check_eq(a, b, "Add_Message result agrees");
		return a;
	}

	int add_edit(int color, int style, const char *initial, int cursor,
		int width)
	{
		std::memset(cpp_edit, 0, sizeof(cpp_edit));
		std::memset(rust_edit, 0, sizeof(rust_edit));
		std::strcpy(cpp_edit, initial);
		std::strcpy(rust_edit, initial);
		int a = cpp.Add_Edit((PlayerColorType)color, (TextPrintType)style,
			cpp_edit, (char)cursor, width) != 0;
		int b = cnc_msglist_add_edit(rust, color, style, rust_edit, cursor,
			width);
		check_eq(a, b, "Add_Edit result agrees");
		check_str(cpp_edit, rust_edit, "the edit buffers agree");
		return a;
	}

	void edit_state(void)
	{
		const char *a = cpp.Get_Edit_Buf();
		const char *b = cnc_msglist_get_edit_buf(rust);
		check_str(a ? a : "", b ? b : "", "Get_Edit_Buf agrees");
	}

	void overflow_state(void)
	{
		const char *a = cpp.Get_Overflow_Buf();
		const char *b = cnc_msglist_get_overflow_buf(rust);
		check_str(a ? a : "", b ? b : "", "Get_Overflow_Buf agrees");
	}

	const char *edit_buf(void)
	{
		const char *a = cpp.Get_Edit_Buf();
		const char *b = cnc_msglist_get_edit_buf(rust);
		check_str(a ? a : "", b ? b : "", "the edit buffer agrees");
		return a ? a : "";
	}

	const char *overflow_buf(void)
	{
		const char *a = cpp.Get_Overflow_Buf();
		const char *b = cnc_msglist_get_overflow_buf(rust);
		check_str(a ? a : "", b ? b : "", "the overflow buffer agrees");
		return a ? a : "";
	}

	void reset(void)
	{
		cpp.Reset();
		cnc_msglist_reset(rust);
	}

	void remove_edit(void)
	{
		cpp.Remove_Edit();
		cnc_msglist_remove_edit(rust);
	}

	int is_edit(void)
	{
		int a = cpp.Is_Edit();
		int b = cnc_msglist_is_edit(rust);
		check_eq(a, b, "Is_Edit agrees");
		return a;
	}

	void set_edit_color(int color)
	{
		cpp.Set_Edit_Color((PlayerColorType)color);
		cnc_msglist_set_edit_color(rust, color);
	}

	void set_edit_focus(void)
	{
		cpp.Set_Edit_Focus();
		cnc_msglist_set_edit_focus(rust);
	}

	int has_edit_focus(void)
	{
		int a = cpp.Has_Edit_Focus() ? 1 : 0;
		int b = cnc_msglist_has_edit_focus(rust);
		check_eq(a, b, "Has_Edit_Focus agrees");
		return a;
	}

	void draw(void)
	{
		cpp.Draw();
		cnc_msglist_draw(rust);
	}

	int num(void)
	{
		int a = cpp.Num_Messages();
		int b = cnc_msglist_num_messages(rust);
		check_eq(a, b, "Num_Messages agrees");
		return a;
	}

	int manage(void)
	{
		int a = cpp.Manage();
		int b = cnc_msglist_manage(rust);
		check_eq(a, b, "Manage agrees");
		return a;
	}

	int input(int key)
	{
		int ka = key;
		int kb = key;
		int a = cpp.Input(ka);
		int b = cnc_msglist_input(rust, &kb);
		check_eq(a, b, "Input return agrees");
		check_eq(ka, kb, "Input key mutation agrees");
		return a;
	}

	void set_width(int width)
	{
		cpp.Set_Width(width);
		cnc_msglist_set_width(rust, width);
	}

	void set_logic_page(bool visible)
	{
		LogicPage = visible ? &SeenBuff : 0;
		cnc_msglist_set_logic_page(visible ? 1 : 0);
	}

	int concat(const char *name, int id, const char *txt, int timeout)
	{
		int a = cpp.Concat_Message(name, id, txt, timeout);
		int b = cnc_msglist_concat_message(rust, name, id, txt, timeout);
		check_eq(a, b, "Concat_Message result agrees");
		return a;
	}

	void get_message(int id)
	{
		const char *a = cpp.Get_Message(id);
		const char *b = cnc_msglist_get_message(rust, id);
		check_str(a ? a : "", b ? b : "", "Get_Message agrees");
	}

	private:
	Pair(const Pair &);
	Pair &operator=(const Pair &);
};

} // namespace

int main(void)
{
	// ---- the shipped limits (`MSGLIST.H:41,48`, `DEFINES.H:3123`) ---------
	case_index = 1;
	check_eq(MAX_MESSAGE_LENGTH, 120, "MAX_MESSAGE_LENGTH is 120");
	check_eq(MAX_NUM_MESSAGES, 14, "MAX_NUM_MESSAGES is 14");
	check_eq(TICKS_PER_MINUTE, 900, "TICKS_PER_MINUTE is 900");
	check_eq(PCOLOR_COUNT, 11, "PCOLOR_COUNT is 11");

	// ---- the live Add_Message forwards to On_Message (`:429-445`) --------
	case_index = 2;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);

		reset_records();
		check_eq(pair.add("Player", 7, "hello", PCOLOR_RED, 0, 15), 0,
			"the live Add_Message returns null");
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.on_message_calls, 1, "one On_Message call");
		check_str("Player:hello", s.on_message_text, "the name is prefixed");
		check_eq((long)s.on_message_id, -1, "a name forces id -1");
		check_float(1.0f, s.on_message_timeout, "15 ticks is one second");

		reset_records();
		check_eq(pair.add(0, 9, "plain", PCOLOR_GREEN, 0, -1), 0,
			"a nameless message returns null");
		compare_records();
		s = from_cpp();
		check_str("plain", s.on_message_text, "no name means no prefix");
		check_eq((long)s.on_message_id, 9, "the id survives without a name");
		check_float(-1.0f / 15.0f, s.on_message_timeout,
			"a negative timeout divides by 15");

		reset_records();
		pair.add("X", 5, "y", PCOLOR_GOLD, 0, 0);
		compare_records();
		s = from_cpp();
		check_str("X:y", s.on_message_text, "a one-character prefix");
		check_eq((long)s.on_message_id, -1, "the name still forces id -1");
		check_float(0.0f, s.on_message_timeout, "zero ticks is zero seconds");
	}

	// ---- Init caps and edit placement (`:132-250`) -----------------------
	case_index = 3;
	{
		Pair pair;
		pair.init(10, 20, 99, 999, 12, -1, -1, 0, 0, 0, 640);
		check_eq(pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100), 1,
			"the edit label is added");
		check_eq(pair.num(), 1, "AdjustEdit makes the edit count");
		reset_records();
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq((long)s.print_x, 10, "the edit line starts at the list x");
		check_eq((long)s.print_y, 20, "the edit line starts at the list y");
		check_eq(s.print_kind, 1, "the edit line uses the unclipped renderer");
		check_eq((long)s.print_fore, PCOLOR_GREEN,
			"the edit colour is the remap index");
		check_str("AB", s.print_text, "the edit line prints the buffer");
		check_eq(s.hide, 1, "the draw hides the mouse");
		check_eq(s.show, 1, "the draw shows the mouse");

		// An explicit edit position turns AdjustEdit off.
		Pair explicit_pair;
		explicit_pair.init(10, 20, 99, 999, 12, 5, 6, 0, 0, 0, 640);
		check_eq(explicit_pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100), 1,
			"the explicit edit label is added");
		check_eq(explicit_pair.num(), 0, "AdjustEdit off does not count");
		reset_records();
		explicit_pair.draw();
		compare_records();
		s = from_cpp();
		check_eq((long)s.print_x, 5, "the explicit edit x");
		check_eq((long)s.print_y, 6, "the explicit edit y");
	}

	// ---- Reset clears the edit line (`:252-297`) -------------------------
	case_index = 4;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
		check_eq(pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100), 1,
			"the edit label is added");
		check_eq(pair.is_edit(), 1, "the edit line is live");
		pair.reset();
		check_eq(pair.is_edit(), 0, "Reset clears the edit flag");
		check_eq(pair.num(), 0, "Reset leaves an empty list");
		reset_records();
		pair.draw();
		compare_records();
		check_eq(from_cpp().print_calls, 0, "Reset draws nothing");
	}

	// ---- typing, backspace and RETURN (`:969-1112`) ----------------------
	case_index = 5;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
		check_eq(pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100), 1,
			"the edit label is added");
		pair.edit_state();
		check_str("", pair.edit_buf(), "the buffer starts at the prefix");

		reset_records();
		check_eq(pair.input('C'), 1, "a printable character is accepted");
		pair.edit_state();
		check_str("C", pair.edit_buf(),
			"the typed character is past the prefix");
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_calls, 1, "the edit redraw is recorded");
		check_eq(s.print_kind, 1, "the edit redraw is unclipped");
		check_eq((long)s.print_width, 0, "the edit redraw has no clip width");
		check_str("", s.print_text, "the edit redraw passes no text");
		check_eq(s.string_width_calls, 1, "the width probe is recorded");

		reset_records();
		pair.draw();
		compare_records();
		check_str("ABC", from_cpp().print_text,
			"the character is inserted into the label");

		check_eq(pair.input(KN_BACKSPACE), 2, "backspace returns 2");
		pair.edit_state();
		check_str("", pair.edit_buf(),
			"backspace returns to the prefix");
		reset_records();
		pair.draw();
		compare_records();
		check_str("AB", from_cpp().print_text,
			"backspace removes the character");

		check_eq(pair.input('D'), 1, "the return payload is accepted");
		check_eq(pair.input(KN_RETURN), 3, "RETURN returns 3");
		check_eq(pair.is_edit(), 0, "RETURN removes the edit line");
		check_eq(pair.manage(), 0, "the edit line is not in the list");
	}

	// ---- ESC removes the edit line (`:995-1001`) -------------------------
	case_index = 6;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
		pair.add_edit(PCOLOR_GREEN, 0, "", 0, 100);
		check_eq(pair.input(KN_ESC), 2, "ESC returns 2");
		check_eq(pair.is_edit(), 0, "ESC removes the edit line");
	}

	// ---- the width check and the overflow path (`:1050-1110`) ------------
	case_index = 7;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 24);
		pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 24);
		reset_records();
		int code = pair.input('C');
		compare_records();
		pair.edit_state();
		check_str("C", pair.edit_buf(),
			"the width rejection re-inserts through the overflow path");
		check_eq(code, 4, "the width rejection returns the overflow code");
		check_eq(from_cpp().string_width_calls, 1, "the width was probed");
	}

	// ---- the overflow trim (`:1064-1108`) --------------------------------
	case_index = 8;
	{
		Pair pair;
		pair.init(0, 0, 10, 6, 12, 0, 0, 1, 1, 4, 640);
		pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 640);
		check_eq(pair.input('A'), 1, "the first overflowable character");
		check_eq(pair.input('B'), 1, "the second overflowable character");
		check_eq(pair.input('C'), 1, "the third overflowable character");
		check_eq(pair.input('D'), 1, "the fourth overflowable character");
		check_eq(pair.input('E'), 1, "the fifth overflowable character");
		reset_records();
		check_eq(pair.input('F'), 4, "the sixth character overflows");
		compare_records();
		pair.edit_state();
		pair.overflow_state();
		check_str("BCDEF", pair.edit_buf(),
			"the overflow trims one character from the left");
		check_str("A", pair.overflow_buf(),
			"the trimmed character lands in the overflow buffer");
	}

	// ---- the WIN32 key filter and the numeric keypad (`:1017-1046`) ------
	case_index = 9;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
		pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100);

		check_eq(pair.input(KN_NONE), 0, "KN_NONE is ignored");
		check_eq(pair.input(KN_LMOUSE), 0, "a mouse press is ignored");
		check_eq(pair.input(0x1010), 0, "a filtered special key is ignored");
		check_eq(pair.input(WWKEY_VK_BIT | '5'), 1,
			"a numeric keypad press is accepted");
		pair.edit_state();
		check_str("5", pair.edit_buf(),
			"the keypad digit is inserted");
	}

	// ---- Set_Width switches renderers (`:1194-1223`) ---------------------
	case_index = 10;
	{
		Pair pair;
		pair.init(10, 20, 10, MAX_MESSAGE_LENGTH, 12, -1, -1, 0, 0, 0, 640);
		pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100);
		pair.set_width(40);
		reset_records();
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_kind, 2, "Set_Width uses the clipped renderer");
		check_eq((long)s.print_width, 40, "the clip width is the set width");
		check_eq((long)s.print_x, 10, "the clipped draw keeps x");
		check_eq((long)s.print_y, 20, "the clipped draw keeps y");
		check_str("AB", s.print_text, "the clipped draw keeps the text");
	}

	// ---- the cursor character (`:1128-1148`) -----------------------------
	case_index = 11;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
		pair.add_edit(PCOLOR_GREEN, 0, "AB", '_', 100);
		reset_records();
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.print_calls, 2, "the text and the cursor print");
		check_eq(s.print_kind, 1, "the cursor uses the unclipped renderer");
		check_eq((long)s.print_x, 16, "the cursor follows the text width");
		check_eq((long)s.print_y, 0, "the cursor keeps y");
		check_str("_", s.print_text, "the cursor character is printed");
		check_eq(s.string_width_calls, 1, "the cursor probes the text width");
	}

	// ---- the logic-page gate (`:1118-1158`) ------------------------------
	case_index = 12;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
		pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100);

		pair.set_logic_page(false);
		reset_records();
		pair.set_logic_page(false);
		pair.draw();
		compare_records();
		Snapshot s = from_cpp();
		check_eq(s.hide, 0, "a hidden logic page skips the hide");
		check_eq(s.show, 0, "a hidden logic page skips the show");

		pair.set_logic_page(true);
		reset_records();
		pair.set_logic_page(true);
		pair.draw();
		compare_records();
		s = from_cpp();
		check_eq(s.hide, 1, "the seen buffer hides the mouse");
		check_eq(s.show, 1, "the seen buffer shows the mouse");
	}

	// ---- focus, the second edit line, concat and manage ------------------
	case_index = 13;
	{
		Pair pair;
		pair.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
		check_eq(pair.add_edit(PCOLOR_GREEN, 0, "AB", 0, 100), 1,
			"the edit label is added");
		check_eq(pair.has_edit_focus(), 1, "the edit label takes focus");
		check_eq(pair.add_edit(PCOLOR_RED, 0, "CD", 0, 100), 0,
			"a second edit line is refused");
		pair.set_edit_focus();
		check_eq(pair.has_edit_focus(), 1, "focus can be re-asserted");
		pair.set_edit_color(PCOLOR_RED);
		reset_records();
		pair.draw();
		compare_records();
		check_eq((long)from_cpp().print_fore, PCOLOR_RED,
			"Set_Edit_Color changes the printed colour");
		pair.remove_edit();
		check_eq(pair.has_edit_focus(), 0, "removing the edit line clears focus");
		check_eq(pair.concat("Player", 1, "tail", 10), 0,
			"Concat_Message finds no label");
		check_eq(pair.manage(), 0, "Manage finds no label");
		pair.get_message(1);
	}

	if (failures != 0) {
		std::printf("%d failures\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
