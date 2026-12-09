// Differential harness for `WWMessageBox` (`REDALERT/MSGBOX.CPP`).
//
// The C++ side is the shipped `WWMessageBox::Process` over the closure stub in
// `cpp/extracted/msgbox` (compiled with the shipped `WIN32` branch); the Rust
// side is `rust/cnc_msgbox`. Both get the same strings, button set, scripted
// keys, `preserve` and surface flags, and both fill an identical `int` record.
// The harness compares the two records word by word, then pins the shipped
// arithmetic on the C++ side:
//
//   `RESFACTOR` 2 (`DEFINES.H:220-225`); `TXT_NONE` 0, `TXT_OK` 23
//   (`CONQUER.H:16,39`); `TPF_TEXT` 0x0016, `TPF_BUTTON` 0x0116
//   (`DEFINES.H:2893,2895`);
//   with the 640x400 `SeenBuff` the "Hello" window is 260x131 at (190,134) and
//   the "OK" button is 60x12 at (290,221) (`MSGBOX.CPP:120-210`);
//   three buttons link in the order 1, 2, 3 (`MSGBOX.CPP:190-210`);
//   `KN_ESC` with three buttons selects `realval[2]` = 2 -> 1
//   (`MSGBOX.CPP:228-240`);
//   the pressed path extracts BUTTON_1/2/3 and then the selection
//   (`MSGBOX.CPP:430-465`);
//   the no-button path only flushes `Keyboard` (`MSGBOX.CPP:520-530`).
#include "msgbox.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// The record layout is repeated verbatim from `msgboxstub.cpp` and the crate's
// `#[repr(C)] MsgBoxRecord`.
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
	int FormatLines;
	int FormatW;
	int FormatH;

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
	int VisitPressed[8];

	int TurnOnCalls;
	int TurnOffCalls;

	int ExtractCalls;
	int ExtractID[8];
	int ExtractFound[8];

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

extern "C" {
void *cnc_msgbox_create(int caption);
void cnc_msgbox_destroy(void *dialog);
int cnc_msgbox_process_string(void *dialog, const char *msg, const char *b1,
	const char *b2, const char *b3, int preserve);
int cnc_msgbox_process_int(void *dialog, int msg, int b1, int b2, int b3,
	int preserve);
int cnc_msgbox_process_string_int(void *dialog, const char *msg, int b1,
	int b2, int b3, int preserve);
int cnc_msgbox_get_caption(void *dialog);
const CNC_MsgBox_Record *cnc_msgbox_record(void);
void cnc_msgbox_record_reset(void);
void cnc_msgbox_push_input(int key);
void cnc_msgbox_set_surfaces_restored(int on);
}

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

const CNC_MsgBox_Record &cpp_record(void)
{
	return *CNC_MsgBox_Record_Get();
}

const CNC_MsgBox_Record &rust_record(void)
{
	return *cnc_msgbox_record();
}

void reset_records(void)
{
	CNC_MsgBox_Record_Reset();
	cnc_msgbox_record_reset();
}

void push_input(int key)
{
	CNC_MsgBox_Push_Input(key);
	cnc_msgbox_push_input(key);
}

void set_surfaces(bool on)
{
	CNC_MsgBox_Surfaces_Restored(on ? 1 : 0);
	cnc_msgbox_set_surfaces_restored(on ? 1 : 0);
}

/* The records are plain `int` fields, so word-by-word identity is exact. */
void compare_records(void)
{
	const int *a = (const int *)CNC_MsgBox_Record_Get();
	const int *b = (const int *)cnc_msgbox_record();
	int words = (int)(sizeof(CNC_MsgBox_Record) / sizeof(int));
	for (int i = 0; i < words; i++) {
		check_eq(a[i], b[i], "record word agrees");
	}
}

struct Pair {
	WWMessageBox cpp;
	void *rust;

	Pair(int caption) : cpp(caption), rust(cnc_msgbox_create(caption))
	{
		reset_records();
	}

	~Pair() { cnc_msgbox_destroy(rust); }

	private:
	Pair(const Pair &);
	Pair &operator=(const Pair &);
};

int process_string(Pair &p, const char *msg, const char *b1, const char *b2,
	const char *b3, bool preserve)
{
	int cpp_ret = p.cpp.Process(msg, b1, b2, b3, preserve);
	int rust_ret = cnc_msgbox_process_string(p.rust, msg, b1, b2, b3,
		preserve ? 1 : 0);
	check_eq(cpp_ret, rust_ret, "Process return agrees");
	compare_records();
	return cpp_ret;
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
		const CNC_MsgBox_Record &r = cpp_record();
		check_eq(0, ret, "KN_RETURN returns 0");
		check_eq(1, r.BoxCalls, "one dialog box");
		check_eq(190, r.BoxX, "the box x is (640 - 260) / 2");
		check_eq(134, r.BoxY, "the box y is (400 - 131) / 2");
		check_eq(260, r.BoxW, "the width is max(30, 180) + 80");
		check_eq(131, r.BoxH, "the height is 11 + 120");
		check_eq(7, r.CaptionID, "the caption id");
		check_eq(510, r.FormatMaxW, "the wrap width is 255 * RESFACTOR");
		check_eq(1, r.FormatLines, "a one-line message");
		check_eq(2, r.VisitCalls, "the initial draw and the pressed draw");
		check_eq(1, r.VisitID[0], "button 1");
		check_eq(290, r.VisitX[0], "the button is centred: 190 + (260 - 60)/2");
		check_eq(221, r.VisitY[0], "the button sits at 134 + 131 - 44");
		check_eq(60, r.VisitW[0], "the button is 60 wide");
		check_eq(12, r.VisitH[0], "the button is 8 + 2 + 2 tall");
		check_eq(1, r.TextPrintCalls, "the body print");
		check_eq(320, r.TextPrintX[0], "the one-line body is centred");
		check_eq(174, r.TextPrintY[0], "the body sits at y + 20*RESFACTOR");
		check_eq(2, r.HideMouse, "the draw and the pressed pass hide");
		check_eq(2, r.ShowMouse, "the draw and the pressed pass show");
		check_eq(4, r.ExtractCalls, "the three buttons and the selection");
		check_eq(1, r.ExtractID[0], "extract BUTTON_1");
		check_eq(2, r.ExtractID[1], "extract BUTTON_2");
		check_eq(3, r.ExtractID[2], "extract BUTTON_3");
		check_eq(1, r.ExtractID[3], "extract the selection");
		check_eq(1, r.TurnOffCalls, "only button 1 exists to turn off");
		check_eq(1, r.TurnOnCalls, "the pressed selection turns on");
		check_eq(2, r.DrawAllCalls, "the initial draw and the pressed draw");
		check_eq(0x100D, r.InputKeys[0], "the scripted key");
		check_eq(2, RESFACTOR, "RESFACTOR is the shipped 2");
		check_eq(0x0016, TPF_TEXT, "TPF_TEXT is 6PT_GRAD|NOSHADOW");
		check_eq(0x0116, TPF_BUTTON, "TPF_BUTTON adds TPF_CENTER");
	}

	std::printf("==> three buttons link in id order and KN_ESC picks BUTTON_2\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x101B); // KN_ESC
		int ret = process_string(p, "Hello", "OK", "Cancel", "Three", false);
		const CNC_MsgBox_Record &r = cpp_record();
		check_eq(1, ret, "KN_ESC with three buttons returns 1");
		check_eq(2, r.AddCalls, "two links");
		check_eq(3, r.AddThisID[0], "button 3 is linked first");
		check_eq(1, r.AddListID[0], "both links are after button 1");
		check_eq(2, r.AddThisID[1], "button 2 is linked second");
		check_eq(6, r.VisitCalls, "the initial and pressed passes visit three buttons");
		check_eq(1, r.VisitID[0], "visit order 1");
		check_eq(2, r.VisitID[1], "visit order 2");
		check_eq(3, r.VisitID[2], "visit order 3");
		check_eq(230, r.VisitX[0], "button 1 x is x + 40");
		check_eq(350, r.VisitX[1], "button 2 is right-aligned");
		check_eq(301, r.VisitX[2], "button 3 is centred by its own width");
		check_eq(38, r.VisitW[2], "button 3 is sized to its text");
	}

	std::printf("==> BUTTON_3|BUTTON_FLAG returns 2\n");
	{
		case_index++;
		Pair p(1);
		push_input(3 | 0x8000);
		int ret = process_string(p, "Hi", "OK", "Cancel", "Three", false);
		check_eq(2, ret, "realval[1] is BUTTON_3");
	}

	std::printf("==> the arrow keys walk the list\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x1004); // KN_LEFT
		push_input(0x1006); // KN_RIGHT
		push_input(0x100D); // KN_RETURN
		int ret = process_string(p, "Hi", "OK", "Cancel", 0, false);
		const CNC_MsgBox_Record &r = cpp_record();
		check_eq(0, ret, "left then right leaves button 1 current");
		check_eq(4, r.TurnOnCalls, "construction, two arrows and the press");
		check_eq(4, r.TurnOffCalls, "two arrows and the two pressed buttons");
		check_eq(3, r.InputCalls, "three input calls");
	}

	std::printf("==> the no-button path flushes the keyboard\n");
	{
		case_index++;
		Pair p(1);
		int ret = process_string(p, "Hello", 0, 0, 0, false);
		const CNC_MsgBox_Record &r = cpp_record();
		check_eq(0, ret, "the unassigned retval is zero on both sides");
		check_eq(1, r.KeyboardClearCalls, "the keyboard is flushed");
		check_eq(0, r.CallBacks, "there is no input loop");
		check_eq(0, r.VisitCalls, "nothing is drawn");
		check_eq(190, r.BoxX, "the box x");
		check_eq(154, r.BoxY, "the 91-pixel box is centred at y 154");
		check_eq(260, r.BoxW, "the box width");
		check_eq(91, r.BoxH, "the height is 11 + 40*RESFACTOR");
	}

	std::printf("==> preserve saves and restores the screen\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x100D);
		int ret = process_string(p, "Hello", "OK", 0, 0, true);
		const CNC_MsgBox_Record &r = cpp_record();
		check_eq(0, ret, "the dialog returns 0");
		check_eq(1, r.BufferSaveCalls, "one To_Buffer");
		check_eq(190, r.BufferSaveX, "the saved x");
		check_eq(134, r.BufferSaveY, "the saved y");
		check_eq(260, r.BufferSaveW, "the saved width");
		check_eq(131, r.BufferSaveH, "the saved height");
		check_eq(1, r.BufferRestoreCalls, "one Buffer_To_Page");
		check_eq(3, r.HideMouse, "draw, pressed pass and restore hide");
		check_eq(3, r.ShowMouse, "draw, pressed pass and restore show");
	}

	std::printf("==> a restored surface forces one redraw\n");
	{
		case_index++;
		Pair p(1);
		set_surfaces(true);
		push_input(0x100D);
		int ret = process_string(p, "Hello", "OK", 0, 0, false);
		const CNC_MsgBox_Record &r = cpp_record();
		check_eq(0, ret, "the dialog returns 0");
		check_eq(2, r.BlitCalls, "the initial save blit plus the restore blit");
		check_eq(2, r.BoxCalls, "the redraw pass paints a second box");
		check_eq(2, r.CaptionCalls, "and a second caption");
		check_eq(2, r.TextPrintCalls, "and a second body print");
		check_eq(3, r.HideMouse, "draw, redraw and pressed pass");
	}

	std::printf("==> the delegating overloads\n");
	{
		case_index++;
		Pair p(1);
		push_input(0x100D);
		int ret = p.cpp.Process(23, 23, 0, 0, false);
		int rust_ret = cnc_msgbox_process_int(p.rust, 23, 23, 0, 0, 0);
		check_eq(ret, rust_ret, "Process(int) agrees");
		compare_records();
		check_eq(0, ret, "Process(int) runs the dialog");

		reset_records();
		push_input(0x100D);
		ret = p.cpp.Process("Hello", 23, 0, 0, false);
		rust_ret = cnc_msgbox_process_string_int(p.rust, "Hello", 23, 0, 0, 0);
		check_eq(ret, rust_ret, "Process(char*, int) agrees");
		compare_records();
		check_eq(0, ret, "Process(char*, int) runs the dialog");
		check_eq(1, cnc_msgbox_get_caption(p.rust), "the caption agrees");
		check_eq(23, TXT_OK, "TXT_OK is the shipped 23");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
