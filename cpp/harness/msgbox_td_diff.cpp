// Differential harness for `CCMessageBox` (`TIBERIANDAWN/MSGBOX.CPP`).
//
// The C++ side is the shipped `CCMessageBox::Process` over the closure stub in
// `cpp/extracted/msgbox_td`; the Rust side is `rust/cnc_msgbox_td`. Both are
// driven with the same strings, the same button set, the same scripted key
// sequence and the same `preserve`/surface flags, and both record every window
// call, button construction, list link, redraw visit, key and saved-screen
// operation. The harness checks the two records against each other word by
// word and compares the returned integer, then pins the shipped arithmetic on
// the C++ side:
//
//   `TXT_NONE` 0, `TXT_OK` 37 (`CONQUER.H:16,53`);
//   `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010, `TPF_USE_GRAD_PAL` 0x4000;
//   `CC_GREEN` 3; `TICKS_PER_SECOND` 15 (`DEFINES.H:2146`);
//   with the 320x200 `SeenBuff` `factor` is 1, the "Hello" window is 90x71 at
//   (115,64), and the "OK" button is 30x12 at (145,118) (`MSGBOX.CPP:87-181`);
//   three buttons link in the order 1, 2, 3 (`MSGBOX.CPP:157-170`);
//   `KN_ESC` with three buttons selects `realval[1]` = 3 (`MSGBOX.CPP:255-267`);
//   the no-button path waits 60 ticks and flushes the keyboard
//   (`MSGBOX.CPP:348-368`).
//
// The record layout is repeated verbatim from `msgboxstub.cpp` and the crate's
// `#[repr(C)] MsgBoxRecord`.
#include "msgbox.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in msgboxstub.cpp) -------------------------

struct CNC_MsgBox_Record {
	int LogicPageSets;
	int CallBacks;
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int TextPrintCalls;
	int TextPrintWhich[4];
	int TextPrintX[4];
	int TextPrintY[4];

	int FormatCalls;
	int FormatMaxW;

	int InputCalls;
	int InputKeys[8];

	int AddCalls;
	int AddThisID[8];
	int AddListID[8];

	int DrawAllCalls;
	int VisitCalls;
	int VisitID[8];
	int VisitX[8];
	int VisitY[8];
	int VisitW[8];
	int VisitH[8];
	int VisitRedrew[8];

	int TurnOnCalls;
	int TurnOffCalls;
	int KeyboardClearCalls;

	int BlitCalls;
	int BlitFrom[4];
	int BlitTo[4];

	int BufferSaveCalls;
	int BufferSaveX, BufferSaveY, BufferSaveW, BufferSaveH;

	int BufferRestoreCalls;
	int BufferRestoreX, BufferRestoreY, BufferRestoreW, BufferRestoreH;
};

extern "C" const CNC_MsgBox_Record *CNC_MsgBox_Record_Get(void);
extern "C" void CNC_MsgBox_Record_Reset(void);
extern "C" void CNC_MsgBox_Push_Input(int key);
extern "C" void CNC_MsgBox_Surfaces_Restored(int on);

// --- the Rust ABI ---------------------------------------------------------

struct RustMsgBoxRecord {
	int LogicPageSets;
	int CallBacks;
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int TextPrintCalls;
	int TextPrintWhich[4];
	int TextPrintX[4];
	int TextPrintY[4];

	int FormatCalls;
	int FormatMaxW;

	int InputCalls;
	int InputKeys[8];

	int AddCalls;
	int AddThisID[8];
	int AddListID[8];

	int DrawAllCalls;
	int VisitCalls;
	int VisitID[8];
	int VisitX[8];
	int VisitY[8];
	int VisitW[8];
	int VisitH[8];
	int VisitRedrew[8];

	int TurnOnCalls;
	int TurnOffCalls;
	int KeyboardClearCalls;

	int BlitCalls;
	int BlitFrom[4];
	int BlitTo[4];

	int BufferSaveCalls;
	int BufferSaveX, BufferSaveY, BufferSaveW, BufferSaveH;

	int BufferRestoreCalls;
	int BufferRestoreX, BufferRestoreY, BufferRestoreW, BufferRestoreH;
};

extern "C" {
void *cnc_msgbox_td_create(int caption);
void cnc_msgbox_td_destroy(void *dialog);
int cnc_msgbox_td_process_string(void *dialog, const char *msg,
	const char *b1txt, const char *b2txt, const char *b3txt, int preserve);
int cnc_msgbox_td_process_int(void *dialog, int msg, int b1txt, int b2txt,
	int b3txt, int preserve);
int cnc_msgbox_td_process_string_int(void *dialog, const char *msg, int b1txt,
	int b2txt, int b3txt, int preserve);
int cnc_msgbox_td_get_caption(void *dialog);
const RustMsgBoxRecord *cnc_msgbox_td_record(void);
void cnc_msgbox_td_record_reset(void);
void cnc_msgbox_td_push_input(int key);
void cnc_msgbox_td_set_surfaces_restored(int on);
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

struct Snapshot {
	int logic_page_sets, call_backs, hide, show;
	int box_calls, box_x, box_y, box_w, box_h;
	int caption_calls, caption_id, caption_x, caption_y, caption_w;
	int text_calls, text_which[4], text_x[4], text_y[4];
	int format_calls, format_maxw;
	int input_calls, input_keys[8];
	int add_calls, add_this[8], add_list[8];
	int draw_all_calls, visit_calls;
	int visit_id[8], visit_x[8], visit_y[8], visit_w[8], visit_h[8],
		visit_redrew[8];
	int turn_on, turn_off, keyboard_clear;
	int blit_calls, blit_from[4], blit_to[4];
	int save_calls, save_x, save_y, save_w, save_h;
	int restore_calls, restore_x, restore_y, restore_w, restore_h;
};

Snapshot from_cpp(void)
{
	const CNC_MsgBox_Record *r = CNC_MsgBox_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.logic_page_sets = r->LogicPageSets;
	s.call_backs = r->CallBacks;
	s.hide = r->HideMouse;
	s.show = r->ShowMouse;
	s.box_calls = r->BoxCalls;
	s.box_x = r->BoxX;
	s.box_y = r->BoxY;
	s.box_w = r->BoxW;
	s.box_h = r->BoxH;
	s.caption_calls = r->CaptionCalls;
	s.caption_id = r->CaptionID;
	s.caption_x = r->CaptionX;
	s.caption_y = r->CaptionY;
	s.caption_w = r->CaptionW;
	s.text_calls = r->TextPrintCalls;
	for (int i = 0; i < 4; i++) {
		s.text_which[i] = r->TextPrintWhich[i];
		s.text_x[i] = r->TextPrintX[i];
		s.text_y[i] = r->TextPrintY[i];
		s.blit_from[i] = r->BlitFrom[i];
		s.blit_to[i] = r->BlitTo[i];
	}
	s.format_calls = r->FormatCalls;
	s.format_maxw = r->FormatMaxW;
	s.input_calls = r->InputCalls;
	for (int i = 0; i < 8; i++) {
		s.input_keys[i] = r->InputKeys[i];
		s.add_this[i] = r->AddThisID[i];
		s.add_list[i] = r->AddListID[i];
		s.visit_id[i] = r->VisitID[i];
		s.visit_x[i] = r->VisitX[i];
		s.visit_y[i] = r->VisitY[i];
		s.visit_w[i] = r->VisitW[i];
		s.visit_h[i] = r->VisitH[i];
		s.visit_redrew[i] = r->VisitRedrew[i];
	}
	s.add_calls = r->AddCalls;
	s.draw_all_calls = r->DrawAllCalls;
	s.visit_calls = r->VisitCalls;
	s.turn_on = r->TurnOnCalls;
	s.turn_off = r->TurnOffCalls;
	s.keyboard_clear = r->KeyboardClearCalls;
	s.blit_calls = r->BlitCalls;
	s.save_calls = r->BufferSaveCalls;
	s.save_x = r->BufferSaveX;
	s.save_y = r->BufferSaveY;
	s.save_w = r->BufferSaveW;
	s.save_h = r->BufferSaveH;
	s.restore_calls = r->BufferRestoreCalls;
	s.restore_x = r->BufferRestoreX;
	s.restore_y = r->BufferRestoreY;
	s.restore_w = r->BufferRestoreW;
	s.restore_h = r->BufferRestoreH;
	return s;
}

Snapshot from_rust(void)
{
	const RustMsgBoxRecord *r = cnc_msgbox_td_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.logic_page_sets = r->LogicPageSets;
	s.call_backs = r->CallBacks;
	s.hide = r->HideMouse;
	s.show = r->ShowMouse;
	s.box_calls = r->BoxCalls;
	s.box_x = r->BoxX;
	s.box_y = r->BoxY;
	s.box_w = r->BoxW;
	s.box_h = r->BoxH;
	s.caption_calls = r->CaptionCalls;
	s.caption_id = r->CaptionID;
	s.caption_x = r->CaptionX;
	s.caption_y = r->CaptionY;
	s.caption_w = r->CaptionW;
	s.text_calls = r->TextPrintCalls;
	for (int i = 0; i < 4; i++) {
		s.text_which[i] = r->TextPrintWhich[i];
		s.text_x[i] = r->TextPrintX[i];
		s.text_y[i] = r->TextPrintY[i];
		s.blit_from[i] = r->BlitFrom[i];
		s.blit_to[i] = r->BlitTo[i];
	}
	s.format_calls = r->FormatCalls;
	s.format_maxw = r->FormatMaxW;
	s.input_calls = r->InputCalls;
	for (int i = 0; i < 8; i++) {
		s.input_keys[i] = r->InputKeys[i];
		s.add_this[i] = r->AddThisID[i];
		s.add_list[i] = r->AddListID[i];
		s.visit_id[i] = r->VisitID[i];
		s.visit_x[i] = r->VisitX[i];
		s.visit_y[i] = r->VisitY[i];
		s.visit_w[i] = r->VisitW[i];
		s.visit_h[i] = r->VisitH[i];
		s.visit_redrew[i] = r->VisitRedrew[i];
	}
	s.add_calls = r->AddCalls;
	s.draw_all_calls = r->DrawAllCalls;
	s.visit_calls = r->VisitCalls;
	s.turn_on = r->TurnOnCalls;
	s.turn_off = r->TurnOffCalls;
	s.keyboard_clear = r->KeyboardClearCalls;
	s.blit_calls = r->BlitCalls;
	s.save_calls = r->BufferSaveCalls;
	s.save_x = r->BufferSaveX;
	s.save_y = r->BufferSaveY;
	s.save_w = r->BufferSaveW;
	s.save_h = r->BufferSaveH;
	s.restore_calls = r->BufferRestoreCalls;
	s.restore_x = r->BufferRestoreX;
	s.restore_y = r->BufferRestoreY;
	s.restore_w = r->BufferRestoreW;
	s.restore_h = r->BufferRestoreH;
	return s;
}

void compare_records(void)
{
	Snapshot cpp = from_cpp();
	Snapshot rust = from_rust();
	check_eq(cpp.logic_page_sets, rust.logic_page_sets, "logic page sets agree");
	check_eq(cpp.call_backs, rust.call_backs, "call backs agree");
	check_eq(cpp.hide, rust.hide, "mouse hides agree");
	check_eq(cpp.show, rust.show, "mouse shows agree");
	check_eq(cpp.box_calls, rust.box_calls, "dialog boxes agree");
	check_eq(cpp.box_x, rust.box_x, "dialog x agrees");
	check_eq(cpp.box_y, rust.box_y, "dialog y agrees");
	check_eq(cpp.box_w, rust.box_w, "dialog width agrees");
	check_eq(cpp.box_h, rust.box_h, "dialog height agrees");
	check_eq(cpp.caption_calls, rust.caption_calls, "captions agree");
	check_eq(cpp.caption_id, rust.caption_id, "caption id agrees");
	check_eq(cpp.caption_x, rust.caption_x, "caption x agrees");
	check_eq(cpp.caption_y, rust.caption_y, "caption y agrees");
	check_eq(cpp.caption_w, rust.caption_w, "caption width agrees");
	check_eq(cpp.text_calls, rust.text_calls, "text prints agree");
	check_eq(cpp.format_calls, rust.format_calls, "format calls agree");
	check_eq(cpp.format_maxw, rust.format_maxw, "format width agrees");
	check_eq(cpp.input_calls, rust.input_calls, "input calls agree");
	check_eq(cpp.add_calls, rust.add_calls, "list additions agree");
	check_eq(cpp.draw_all_calls, rust.draw_all_calls, "draw-all calls agree");
	check_eq(cpp.visit_calls, rust.visit_calls, "draw visits agree");
	check_eq(cpp.turn_on, rust.turn_on, "turn-on calls agree");
	check_eq(cpp.turn_off, rust.turn_off, "turn-off calls agree");
	check_eq(cpp.keyboard_clear, rust.keyboard_clear, "keyboard clears agree");
	check_eq(cpp.blit_calls, rust.blit_calls, "blits agree");
	check_eq(cpp.save_calls, rust.save_calls, "buffer saves agree");
	check_eq(cpp.save_x, rust.save_x, "save x agrees");
	check_eq(cpp.save_y, rust.save_y, "save y agrees");
	check_eq(cpp.save_w, rust.save_w, "save width agrees");
	check_eq(cpp.save_h, rust.save_h, "save height agrees");
	check_eq(cpp.restore_calls, rust.restore_calls, "buffer restores agree");
	check_eq(cpp.restore_x, rust.restore_x, "restore x agrees");
	check_eq(cpp.restore_y, rust.restore_y, "restore y agrees");
	check_eq(cpp.restore_w, rust.restore_w, "restore width agrees");
	check_eq(cpp.restore_h, rust.restore_h, "restore height agrees");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.text_which[i], rust.text_which[i], "text kind agrees");
		check_eq(cpp.text_x[i], rust.text_x[i], "text x agrees");
		check_eq(cpp.text_y[i], rust.text_y[i], "text y agrees");
		check_eq(cpp.blit_from[i], rust.blit_from[i], "blit source agrees");
		check_eq(cpp.blit_to[i], rust.blit_to[i], "blit dest agrees");
	}
	for (int i = 0; i < 8; i++) {
		check_eq(cpp.input_keys[i], rust.input_keys[i], "input key agrees");
		check_eq(cpp.add_this[i], rust.add_this[i], "added id agrees");
		check_eq(cpp.add_list[i], rust.add_list[i], "list id agrees");
		check_eq(cpp.visit_id[i], rust.visit_id[i], "visited id agrees");
		check_eq(cpp.visit_x[i], rust.visit_x[i], "visited x agrees");
		check_eq(cpp.visit_y[i], rust.visit_y[i], "visited y agrees");
		check_eq(cpp.visit_w[i], rust.visit_w[i], "visited width agrees");
		check_eq(cpp.visit_h[i], rust.visit_h[i], "visited height agrees");
		check_eq(cpp.visit_redrew[i], rust.visit_redrew[i],
			"visited redrew agrees");
	}
}

void reset_records(void)
{
	CNC_MsgBox_Record_Reset();
	cnc_msgbox_td_record_reset();
}

void push_input(int key)
{
	CNC_MsgBox_Push_Input(key);
	cnc_msgbox_td_push_input(key);
}

void set_surfaces(bool on)
{
	CNC_MsgBox_Surfaces_Restored(on ? 1 : 0);
	cnc_msgbox_td_set_surfaces_restored(on ? 1 : 0);
}

struct Pair {
	CCMessageBox cpp;
	void *rust;

	Pair(int caption) : cpp(caption), rust(cnc_msgbox_td_create(caption))
	{
		// Reset before the caller queues the scripted keys: the reset also
		// empties the queue on both sides.
		reset_records();
	}

	~Pair() { cnc_msgbox_td_destroy(rust); }

	private:
	Pair(const Pair &);
	Pair &operator=(const Pair &);
};

int process_string(Pair &p, const char *msg, const char *b1, const char *b2,
	const char *b3, bool preserve)
{
	int cpp_ret = p.cpp.Process(msg, b1, b2, b3, preserve);
	int rust_ret = cnc_msgbox_td_process_string(p.rust, msg, b1, b2, b3,
		preserve ? 1 : 0);
	check_eq(cpp_ret, rust_ret, "Process return agrees");
	compare_records();
	return cpp_ret;
}

int process_int(Pair &p, int msg, int b1, int b2, int b3, bool preserve)
{
	int cpp_ret = p.cpp.Process(msg, b1, b2, b3, preserve);
	int rust_ret = cnc_msgbox_td_process_int(p.rust, msg, b1, b2, b3,
		preserve ? 1 : 0);
	check_eq(cpp_ret, rust_ret, "Process(int) return agrees");
	compare_records();
	return cpp_ret;
}

int process_string_int(Pair &p, const char *msg, int b1, int b2, int b3,
	bool preserve)
{
	int cpp_ret = p.cpp.Process(msg, b1, b2, b3, preserve);
	int rust_ret = cnc_msgbox_td_process_string_int(p.rust, msg, b1, b2, b3,
		preserve ? 1 : 0);
	check_eq(cpp_ret, rust_ret, "Process(char*, int) return agrees");
	compare_records();
	return cpp_ret;
}

Snapshot snapshot(void)
{
	return from_cpp();
}

} // namespace

int main(void)
{
	std::printf("==> the one-button dialog geometry\n");
	{
		case_index++;
		Pair p(7);
		push_input(0x100D); // KN_RETURN
		int ret = process_string(p, "Hello", "OK", 0, 0, false);
		Snapshot s = snapshot();
		check_eq(0, ret, "KN_RETURN returns 0");
		check_eq(1, s.box_calls, "one dialog box");
		check_eq(115, s.box_x, "the box x is (320 - 90) / 2");
		check_eq(64, s.box_y, "the box y is (200 - 71) / 2");
		check_eq(90, s.box_w, "the width is max(30, 50) + 40");
		check_eq(71, s.box_h, "the height is 11 + 60");
		check_eq(7, s.caption_id, "the caption id is the constructor's");
		check_eq(255, s.format_maxw, "the wrap width is 255 * factor");
		check_eq(1, s.visit_calls, "one button is drawn");
		check_eq(1, s.visit_id[0], "button 1");
		check_eq(145, s.visit_x[0], "the button is centred: x + (90 - 30) / 2");
		check_eq(118, s.visit_y[0], "the button sits at y + 71 - 17");
		check_eq(30, s.visit_w[0], "the button is 30 wide");
		check_eq(12, s.visit_h[0], "the button is 8 + 2 + 2 tall");
		check_eq(5, s.text_calls, "the prologue, three buttons and the body");
		check_eq(1, s.hide, "one mouse hide");
		check_eq(1, s.show, "one mouse show");
		check_eq(1, s.call_backs, "one callback per pass");
		check_eq(0x100D, s.input_keys[0], "the scripted key");
	}

	std::printf("==> the second button returns 1\n");
	{
		case_index++;
		Pair p(1);
		push_input(2 | 0x8000);
		int ret = process_string(p, "Hi", "OK", "Cancel", 0, false);
		Snapshot s = snapshot();
		check_eq(1, ret, "BUTTON_2|BUTTON_FLAG returns 1");
		check_eq(2, s.visit_calls, "two buttons are drawn");
		check_eq(1, s.visit_id[0], "button 1 is first");
		check_eq(2, s.visit_id[1], "button 2 is second");
		check_eq(1, s.add_calls, "one ListClass link");
	}

	std::printf("==> three buttons link in id order and KN_ESC picks BUTTON_3\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x101B); // KN_ESC
		int ret = process_string(p, "Hello", "OK", "Cancel", "Three", false);
		Snapshot s = snapshot();
		check_eq(2, ret, "KN_ESC with three buttons returns 2");
		check_eq(2, s.add_calls, "two ListClass links");
		check_eq(3, s.add_this[0], "button 3 is linked first");
		check_eq(1, s.add_list[0], "both links are after button 1");
		check_eq(2, s.add_this[1], "button 2 is linked second");
		check_eq(3, s.visit_calls, "three buttons are drawn");
		check_eq(1, s.visit_id[0], "visit order 1");
		check_eq(2, s.visit_id[1], "visit order 2");
		check_eq(3, s.visit_id[2], "visit order 3");
		check_eq(44, s.visit_w[0], "the shared width grows to Cancel's 44");
		check_eq(44, s.visit_w[1], "button 2 is 44 wide");
		check_eq(38, s.visit_w[2], "button 3 is sized to its own text");
		check_eq(141, s.visit_x[2], "button 3 is centred");
		check_eq(1, s.turn_on, "the first button starts on");
	}

	std::printf("==> the arrow keys walk the list\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x1004); // KN_LEFT
		push_input(0x1006); // KN_RIGHT
		push_input(0x100D); // KN_RETURN
		int ret = process_string(p, "Hi", "OK", "Cancel", 0, false);
		Snapshot s = snapshot();
		check_eq(0, ret, "the left then right leaves button 1 current");
		check_eq(3, s.turn_on, "one construction turn-on plus two arrows");
		check_eq(2, s.turn_off, "each arrow turns the old button off");
		check_eq(3, s.input_calls, "three input calls");
	}

	std::printf("==> the no-button countdown\n");
	{
		case_index++;
		Pair p(1);
		int ret = process_string(p, "Hello", 0, 0, 0, false);
		Snapshot s = snapshot();
		check_eq(0, ret, "the unassigned retval is zero on both sides");
		check_eq(60, s.call_backs, "TICKS_PER_SECOND * 4 is 60");
		check_eq(1, s.keyboard_clear, "the keyboard is flushed");
		check_eq(0, s.visit_calls, "nothing is drawn in the list");
		check_eq(79, s.box_y, "the 41-pixel box is centred at y 79");
	}

	std::printf("==> preserve saves and restores the screen\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x100D);
		int ret = process_string(p, "Hello", "OK", 0, 0, true);
		Snapshot s = snapshot();
		check_eq(0, ret, "the dialog returns 0");
		check_eq(1, s.save_calls, "one To_Buffer");
		check_eq(115, s.save_x, "the saved x");
		check_eq(64, s.save_y, "the saved y");
		check_eq(90, s.save_w, "the saved width");
		check_eq(71, s.save_h, "the saved height");
		check_eq(1, s.restore_calls, "one Buffer_To_Page");
		check_eq(115, s.restore_x, "the restored x");
		check_eq(64, s.restore_y, "the restored y");
		check_eq(2, s.hide, "the dialog and the restore both hide");
		check_eq(2, s.show, "the dialog and the restore both show");
	}

	std::printf("==> a restored surface forces one redraw\n");
	{
		case_index++;
		Pair p(1);
		set_surfaces(true);
		push_input(0x100D);
		int ret = process_string(p, "Hello", "OK", 0, 0, false);
		Snapshot s = snapshot();
		check_eq(0, ret, "the dialog returns 0");
		check_eq(2, s.blit_calls, "the initial save blit plus the restore blit");
		check_eq(2, s.box_calls, "the redraw pass paints a second box");
		check_eq(2, s.caption_calls, "and a second caption");
		check_eq(2, s.hide, "two hides");
		check_eq(2, s.show, "two shows");
	}

	std::printf("==> the delegating overloads\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x100D);
		int ret = process_int(p, 37, 37, 0, 0, false);
		Snapshot s = snapshot();
		check_eq(0, ret, "Process(int) returns 0");
		check_eq(1, s.box_calls, "Process(int) runs the dialog");
		check_eq(37, TXT_OK, "TXT_OK is the shipped 37");

		reset_records();
		push_input(0x100D);
		ret = process_string_int(p, "Hello", 37, 0, 0, false);
		s = snapshot();
		check_eq(0, ret, "Process(char*, int) returns 0");
		check_eq(1, s.box_calls, "Process(char*, int) runs the dialog");
		check_eq(1, cnc_msgbox_td_get_caption(p.rust), "the caption agrees");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
