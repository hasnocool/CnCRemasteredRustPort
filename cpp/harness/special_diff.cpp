// Differential harness for the Red Alert `special` unit
// (`REDALERT/SPECIAL.CPP`: `SpecialClass::Init`, `PWEditClass::Draw_Text`,
// `Fetch_Password`, `Fetch_Difficulty`).
//
// The C++ side is the shipped code over the closure stub in
// `cpp/extracted/special`; the Rust side is `rust/cnc_special`. Both are
// driven with the same font metrics, fine-difficulty setting and scripted
// keys, and both record every gadget construction, list insertion, redraw
// visit, slider construction, window call and text paint into the event
// stream declared in `specialstub.h`. The harness compares the two streams
// event by event, then pins the shipped arithmetic on the C++ side:
//
//   Init sets the shipped defaults: growth/spread true, the other ten
//   flags false (12 flags).
//   The password dialog at 640x400 with RESFACTOR 2: button height
//   8+2+4 = 14, width max(12+16, 60) = 60; the 26-character message wraps
//   to 156x10, so the dialog is 236x180 at (202, 110); OK button id 1 at
//   (290, 266) 60x12; edit id 2, max length 44, at (254, 220) 132x20; one
//   Add; one forced Draw_All with two visits (the edit visit paints its
//   box and the obscured text); KN_ESC, KN_RETURN, `1|BUTTON_FLAG` and
//   `2|BUTTON_FLAG` all end the loop.
//   The difficulty dialog: 500x160 at (70, 120); OK button id 1 at
//   (470, 244) 60x12; slider id 2 at (110, 222) 420x16; the labels are
//   printed at 530/110/320 with flags 550/38/294; KN_RETURN and
//   `1|BUTTON_FLAG` end the loop; the return is the slider value (1 or 2)
//   times (fine ? 1 : 2) -- 2 either way.
//
// The record layout is `CNC_Special_Record` from `specialstub.h`, repeated
// verbatim in the crate's generated types.
#include "special.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

// The shipped `PWEditClass` is defined inside `special.cpp`; the harness
// repeats the definition so it can call the shipped `Draw_Text` symbol.
class PWEditClass : public EditClass
{
	public:
		PWEditClass(int id, char * text, int max_len, TextPrintType flags,
			int x, int y, int w=-1, int h=-1) :
			EditClass(id, text, max_len, flags, x, y, w, h, ALPHANUMERIC) {};

		virtual void Draw_Text(char const * text);
};

char const * Fetch_Password(int caption, int message, int btext);
int Fetch_Difficulty(void);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_special_reset(void);
void cnc_special_input_clear(void);
void cnc_special_input_add(int key);
void cnc_special_font_metrics_set(int height, int yspacing, int xspacing);
void cnc_special_grad_font_set(int value);
void cnc_special_fine_difficulty_set(int value);
void cnc_special_surfaces_restored_set(int value);
void cnc_special_set_fonts(int grad);
void cnc_special_init_result(int *out);
void cnc_special_draw_text(char const *text, int x, int y, int width,
	int height, int max_len, int focus);
char const *cnc_special_fetch_password(int caption, int message, int btext);
int cnc_special_fetch_difficulty(void);
const CNC_Special_Record *cnc_special_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

void check(bool condition, char const *what, int line)
{
	checks++;
	if (!condition) {
		failures++;
		if (failures <= 20) {
			std::printf("FAIL (line %d): %s\n", line, what);
		}
	}
}

#define CHECK(cond, what) check((cond), (what), __LINE__)

const int BTN = 0x8000;
const int RESTORE = 0x5EED;

struct Script {
	std::vector<int> keys;
	int fine;

	Script() : fine(0) {}
};

void configure_cpp(Script const &script)
{
	CNC_Special_Reset();
	CNC_Input_Clear();
	for (size_t i = 0; i < script.keys.size(); i++) {
		CNC_Input_Add(script.keys[i]);
	}
	// The shipped `Fetch_Difficulty` reads `Rule.IsFineDifficulty` directly.
	Rule.IsFineDifficulty = script.fine != 0;
}

void configure_rust(Script const &script)
{
	cnc_special_reset();
	cnc_special_input_clear();
	for (size_t i = 0; i < script.keys.size(); i++) {
		cnc_special_input_add(script.keys[i]);
	}
	cnc_special_fine_difficulty_set(script.fine);
}

void compare_records(char const *label)
{
	CNC_Special_Record const *cpp = CNC_Special_Record_Get();
	CNC_Special_Record const *rust = cnc_special_record();

	checks++;
	if (cpp->Count != rust->Count) {
		failures++;
		std::printf("FAIL %s: event count %d != %d\n", label, cpp->Count,
			rust->Count);
	}

	int count = cpp->Count < rust->Count ? cpp->Count : rust->Count;
	if (count > 1024) count = 1024;
	for (int index = 0; index < count; index++) {
		CNC_Special_Event const &a = cpp->Event[index];
		CNC_Special_Event const &b = rust->Event[index];
		CHECK(a.Kind == b.Kind && a.A == b.A && a.B == b.B && a.C == b.C
				&& a.D == b.D && a.E == b.E && a.F == b.F && a.G == b.G
				&& a.H == b.H, "an event's arguments agree");
		CHECK(a.TextLength == b.TextLength, "an event's text length agrees");
		CHECK(std::memcmp(a.Text, b.Text, sizeof(a.Text)) == 0,
			"an event's text bytes agree");
	}
}

CNC_Special_Event const *find_event(CNC_Special_Record const *record,
	int kind, int nth = 0)
{
	for (int index = 0; index < record->Count && index < 1024; index++) {
		if (record->Event[index].Kind == kind) {
			if (nth == 0) return(&record->Event[index]);
			nth--;
		}
	}
	return(NULL);
}

CNC_Special_Event const *find_gadget(CNC_Special_Record const *record,
	int gadgetId)
{
	for (int index = 0; index < record->Count && index < 1024; index++) {
		CNC_Special_Event const &event = record->Event[index];
		if (event.Kind == CNC_EV_GADGET && event.B == gadgetId) {
			return(&event);
		}
	}
	return(NULL);
}

CNC_Special_Event const *find_window(CNC_Special_Record const *record,
	int subkind, int nth = 0)
{
	for (int index = 0; index < record->Count && index < 1024; index++) {
		CNC_Special_Event const &event = record->Event[index];
		if (event.Kind == CNC_EV_WINDOW && event.A == subkind) {
			if (nth == 0) return(&event);
			nth--;
		}
	}
	return(NULL);
}

std::string event_text(CNC_Special_Event const &event)
{
	int length = event.TextLength;
	for (int i = 0; i < length; i++) {
		if (event.Text[i] == 0) {
			length = i;
			break;
		}
	}
	return(std::string(event.Text, length));
}

int count_kind(CNC_Special_Record const *record, int kind)
{
	int count = 0;
	for (int index = 0; index < record->Count && index < 1024; index++) {
		if (record->Event[index].Kind == kind) count++;
	}
	return(count);
}

void test_init()
{
	std::printf("==> SpecialClass::Init\n");
	int cpp_out[12];
	int rust_out[12];

	CNC_Special_Reset();
	CNC_Special_Init_Result(cpp_out);

	cnc_special_reset();
	cnc_special_init_result(rust_out);

	compare_records("init");
	int const expected[12] = {0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0};
	for (int i = 0; i < 12; i++) {
		CHECK(cpp_out[i] == expected[i], "the shipped Init defaults");
		CHECK(rust_out[i] == cpp_out[i], "the Rust Init defaults agree");
	}
	CNC_Special_Record const *record = CNC_Special_Record_Get();
	CNC_Special_Event const *init = find_event(record, CNC_EV_INIT);
	CHECK(init != NULL, "init event");
	if (init) {
		CHECK(init->A == 0 && init->B == 0 && init->C == 0 && init->D == 0
			&& init->E == 0 && init->F == 0 && init->G == 1 && init->H == 1,
			"the INIT event carries the first eight flags");
	}
}

void run_draw_text(char const *label, int grad, int focus, char const *text,
	int x, int y, int width, int height, int max_len)
{
	std::printf("==> %s\n", label);

	CNC_Special_Reset();
	FontPtr = (void const *)1;
	GradFont6Ptr = grad ? FontPtr : (void const *)2;
	char buffer[64];
	std::strncpy(buffer, text, sizeof(buffer) - 1);
	buffer[sizeof(buffer) - 1] = 0;
	PWEditClass cpp_edit(2, buffer, max_len,
		TPF_6PT_GRAD|TPF_NOSHADOW, x, y, width, height);
	if (focus) {
		cpp_edit.Set_Focus();
	}
	cpp_edit.Draw_Text(buffer);

	cnc_special_reset();
	cnc_special_set_fonts(grad);
	cnc_special_draw_text(text, x, y, width, height, max_len, focus);

	compare_records(label);
}

void test_draw_text()
{
	run_draw_text("password paint, gradient font", 1, 0, "secret", 40, 112,
		244, 10, 44);
	run_draw_text("password paint, focused", 1, 1, "secret", 40, 112, 244,
		10, 44);
	run_draw_text("password paint, plain font", 0, 0, "secret", 40, 112,
		244, 10, 44);
	run_draw_text("password paint, plain focused", 0, 1, "secret", 40, 112,
		244, 10, 44);
	run_draw_text("password paint, full buffer", 1, 1,
		"0123456789012345678901234567890123456789012",
		40, 112, 244, 10, 44);

	// Pin the focused gradient paint: obscured text plus the cursor.
	CNC_Special_Reset();
	FontPtr = (void const *)1;
	GradFont6Ptr = FontPtr;
	char buffer[64];
	std::strncpy(buffer, "secret", sizeof(buffer) - 1);
	buffer[sizeof(buffer) - 1] = 0;
	PWEditClass cpp_edit(2, buffer, 44, TPF_6PT_GRAD|TPF_NOSHADOW,
		40, 112, 244, 10);
	cpp_edit.Set_Focus();
	cpp_edit.Draw_Text(buffer);

	CNC_Special_Record const *record = CNC_Special_Record_Get();
	CHECK(count_kind(record, CNC_EV_PRINT) == 2,
		"the focused paint prints the text and the cursor");
	CNC_Special_Event const *first = find_event(record, CNC_EV_PRINT);
	CHECK(first != NULL, "first paint");
	if (first) {
		CHECK(first->A == 41 && first->B == 113, "the paint starts at X+1, Y+1");
		CHECK(first->D == 0x2016, "the focused paint is bright");
		CHECK(first->E == 242, "the paint clips at Width-2");
		CHECK(event_text(*first) == "******", "the paint obscures the text");
	}
	CNC_Special_Event const *cursor = find_event(record, CNC_EV_PRINT, 1);
	CHECK(cursor != NULL, "cursor paint");
	if (cursor) {
		CHECK(cursor->A == 41 + 36 && cursor->B == 113,
			"the cursor follows the obscured text");
		CHECK(cursor->E == -1, "the cursor paint is unclipped");
		CHECK(event_text(*cursor) == "_", "the cursor glyph");
	}
}

enum Entry { ENTRY_PASSWORD, ENTRY_DIFFICULTY };

struct Outcome {
	std::string text;
	int value;
};

Outcome run_cpp(Entry entry, Script const &script, int btext)
{
	configure_cpp(script);
	Outcome outcome;
	outcome.value = 0;
	if (entry == ENTRY_PASSWORD) {
		char const *result = Fetch_Password(0, TXT_DIFFICULTY, btext);
		outcome.text = result ? result : "";
	} else {
		outcome.value = Fetch_Difficulty();
	}
	return(outcome);
}

Outcome run_rust(Entry entry, Script const &script, int btext)
{
	configure_rust(script);
	Outcome outcome;
	outcome.value = 0;
	if (entry == ENTRY_PASSWORD) {
		char const *result = cnc_special_fetch_password(0, TXT_DIFFICULTY,
			btext);
		outcome.text = result ? result : "";
	} else {
		outcome.value = cnc_special_fetch_difficulty();
	}
	return(outcome);
}

void compare_outcomes(char const *label, Outcome const &cpp,
	Outcome const &rust)
{
	CHECK(cpp.text == rust.text, "the returned password text agrees");
	CHECK(cpp.value == rust.value, "the returned difficulty agrees");
	if (cpp.text != rust.text || cpp.value != rust.value) {
		std::printf("FAIL %s: text '%s'/'%s' value %d/%d\n", label,
			cpp.text.c_str(), rust.text.c_str(), cpp.value, rust.value);
	}
}

void pin_password_geometry()
{
	CNC_Special_Record const *record = CNC_Special_Record_Get();

	CNC_Special_Event const *ok = find_gadget(record, 1);
	CNC_Special_Event const *edit = find_gadget(record, 2);
	CHECK(ok != NULL && edit != NULL, "password gadgets");
	if (ok && edit) {
		CHECK(ok->A == 3 && ok->C == 290 && ok->D == 266 && ok->E == 60
			&& ok->F == 12 && ok->G == TXT_OK, "the OK button geometry");
		CHECK(edit->A == 6 && edit->C == 254 && edit->D == 220
			&& edit->E == 132 && edit->F == 20 && edit->G == 22
			&& edit->H == 44, "the password edit geometry");
	}

	CNC_Special_Event const *format = find_event(record, CNC_EV_FORMAT);
	CHECK(format != NULL, "format event");
	if (format) {
		CHECK(format->A == 255 && format->B == 156 && format->C == 10
			&& format->D == 1, "the message wraps to 156x10 on one line");
		CHECK(event_text(*format) == "Select a difficulty level.",
			"the formatted message");
	}

	CNC_Special_Event const *link = find_event(record, CNC_EV_LINK);
	CHECK(link != NULL, "link event");
	if (link) {
		CHECK(link->A == 6 && link->B == 3 && link->C == 254
			&& link->D == 220, "the edit is added after the OK button");
	}

	CNC_Special_Event const *dialog = find_window(record, 3);
	CHECK(dialog != NULL, "dialog window");
	if (dialog) {
		CHECK(dialog->B == 202 && dialog->C == 110 && dialog->D == 236
			&& dialog->E == 180, "the password dialog geometry");
	}
	CNC_Special_Event const *caption = find_window(record, 4);
	CHECK(caption != NULL && caption->B == 0 && caption->C == 202
		&& caption->D == 110 && caption->E == 236, "the caption geometry");

	CNC_Special_Event const *print = find_event(record, CNC_EV_PRINT);
	CHECK(print != NULL, "message print");
	if (print) {
		CHECK(print->A == 242 && print->B == 160 && print->D == 0x4016,
			"the message prints at x+40, y+50");
		CHECK(event_text(*print) == "Select a difficulty level.",
			"the printed message");
	}

	CHECK(count_kind(record, CNC_EV_VISIT) == 2, "two redraw visits");
	CNC_Special_Event const *visit0 = find_event(record, CNC_EV_VISIT);
	CNC_Special_Event const *visit1 = find_event(record, CNC_EV_VISIT, 1);
	CHECK(visit0 != NULL && visit0->A == 3 && visit0->C == 290
		&& visit0->D == 266, "visit 1 is the OK button");
	CHECK(visit1 != NULL && visit1->A == 6 && visit1->C == 254
		&& visit1->D == 220, "visit 2 is the password edit");

	CNC_Special_Event const *box = find_window(record, 11);
	CHECK(box != NULL && box->B == 254 && box->C == 220 && box->D == 132
		&& box->E == 20 && box->F == BOXSTYLE_BOX && box->G == 1,
		"the edit background box");
}

void test_password()
{
	int esc[] = {KN_ESC};
	int ok[] = {1 | BTN};
	int cancel[] = {2 | BTN};
	int enter[] = {KN_RETURN};
	int none_esc[] = {KN_NONE, KN_ESC};
	int restore_esc[] = {RESTORE, KN_ESC};
	int unknown_esc[] = {0x1234, KN_ESC};

	struct Case {
		char const *label;
		int const *keys;
		int count;
		int btext;
	};
	Case cases[] = {
		{"password escape", esc, 1, TXT_OK},
		{"password ok", ok, 1, TXT_OK},
		{"password cancel", cancel, 1, TXT_OK},
		{"password return", enter, 1, TXT_OK},
		{"password default button text", esc, 1, TXT_NONE},
		{"password KN_NONE continues", none_esc, 2, TXT_OK},
		{"password surface restore continues", restore_esc, 2, TXT_OK},
		{"password unknown key continues", unknown_esc, 2, TXT_OK},
	};
	for (size_t c = 0; c < sizeof(cases) / sizeof(cases[0]); c++) {
		std::printf("==> %s\n", cases[c].label);
		Script script;
		for (int i = 0; i < cases[c].count; i++) {
			script.keys.push_back(cases[c].keys[i]);
		}
		Outcome cpp = run_cpp(ENTRY_PASSWORD, script, cases[c].btext);
		Outcome rust = run_rust(ENTRY_PASSWORD, script, cases[c].btext);
		compare_records(cases[c].label);
		compare_outcomes(cases[c].label, cpp, rust);
		CHECK(cpp.text.empty(), "the untyped password is empty");
		if (c == 0) {
			// Re-run on the C++ side to pin the geometry.
			configure_cpp(script);
			Fetch_Password(0, TXT_DIFFICULTY, TXT_OK);
			pin_password_geometry();
		}
	}
}

void pin_difficulty_geometry(int fine, int expectedValue)
{
	CNC_Special_Record const *record = CNC_Special_Record_Get();

	CNC_Special_Event const *ok = find_gadget(record, 1);
	CHECK(ok != NULL, "difficulty OK button");
	if (ok) {
		CHECK(ok->C == 470 && ok->D == 244 && ok->E == 60 && ok->F == 12,
			"the difficulty OK geometry");
	}
	CNC_Special_Event const *slider = find_event(record, CNC_EV_SLIDER);
	CHECK(slider != NULL, "slider event");
	if (slider) {
		CHECK(slider->A == 2 && slider->B == 110 && slider->C == 222
			&& slider->D == 420 && slider->E == 16, "the slider geometry");
	}
	CNC_Special_Event const *link = find_event(record, CNC_EV_LINK);
	CHECK(link != NULL && link->A == 7 && link->B == 3 && link->C == 110
		&& link->D == 222, "the slider is added after the OK button");

	CNC_Special_Event const *dialog = find_window(record, 3);
	CHECK(dialog != NULL && dialog->B == 70 && dialog->C == 120
		&& dialog->D == 500 && dialog->E == 160, "the difficulty dialog");

	CNC_Special_Event const *hard = find_event(record, CNC_EV_PRINT, 1);
	CNC_Special_Event const *easy = find_event(record, CNC_EV_PRINT, 2);
	CNC_Special_Event const *normal = find_event(record, CNC_EV_PRINT, 3);
	CHECK(hard != NULL && hard->A == 530 && hard->B == 204 && hard->D == 550
		&& hard->E == TXT_HARD, "the HARD label");
	CHECK(easy != NULL && easy->A == 110 && easy->B == 204 && easy->D == 38
		&& easy->E == TXT_EASY, "the EASY label");
	CHECK(normal != NULL && normal->A == 320 && normal->B == 204
		&& normal->D == 294 && normal->E == TXT_NORMAL, "the NORMAL label");

	CHECK(count_kind(record, CNC_EV_VISIT) == 2, "two difficulty visits");
	CNC_Special_Event const *visit1 = find_event(record, CNC_EV_VISIT, 1);
	CHECK(visit1 != NULL && visit1->A == 7 && visit1->C == 110
		&& visit1->D == 222, "visit 2 is the slider");

	CHECK(expectedValue == 2, "the difficulty return is 2 either way");
	(void)fine;
}

void test_difficulty()
{
	int enter[] = {KN_RETURN};
	int ok[] = {1 | BTN};
	int none_enter[] = {KN_NONE, KN_RETURN};
	int unknown_enter[] = {0x1234, KN_RETURN};

	struct Case {
		char const *label;
		int fine;
		int const *keys;
		int count;
	};
	Case cases[] = {
		{"difficulty normal return", 0, enter, 1},
		{"difficulty fine return", 1, enter, 1},
		{"difficulty normal ok button", 0, ok, 1},
		{"difficulty fine ok button", 1, ok, 1},
		{"difficulty KN_NONE continues", 0, none_enter, 2},
		{"difficulty unknown key continues", 1, unknown_enter, 2},
	};
	for (size_t c = 0; c < sizeof(cases) / sizeof(cases[0]); c++) {
		std::printf("==> %s\n", cases[c].label);
		Script script;
		script.fine = cases[c].fine;
		for (int i = 0; i < cases[c].count; i++) {
			script.keys.push_back(cases[c].keys[i]);
		}
		Outcome cpp = run_cpp(ENTRY_DIFFICULTY, script, TXT_OK);
		Outcome rust = run_rust(ENTRY_DIFFICULTY, script, TXT_OK);
		compare_records(cases[c].label);
		compare_outcomes(cases[c].label, cpp, rust);
		CHECK(cpp.value == 2, "the difficulty return is 2");
		if (c == 0) {
			configure_cpp(script);
			Fetch_Difficulty();
			pin_difficulty_geometry(0, cpp.value);
		}
		if (c == 1) {
			configure_cpp(script);
			Fetch_Difficulty();
			pin_difficulty_geometry(1, cpp.value);
		}
	}
}

} // namespace

int main(void)
{
	// The shipped constants, read off the Red Alert headers.
	CHECK(TXT_NONE == 0, "TXT_NONE");
	CHECK(TXT_CANCEL == 27, "TXT_CANCEL");
	CHECK(TXT_OK == 37, "TXT_OK");
	CHECK(TXT_EASY == 469, "TXT_EASY");
	CHECK(TXT_HARD == 470, "TXT_HARD");
	CHECK(TXT_NORMAL == 471, "TXT_NORMAL");
	CHECK(TXT_DIFFICULTY == 472, "TXT_DIFFICULTY");
	CHECK(TPF_6PT_GRAD == 0x0006, "TPF_6PT_GRAD");
	CHECK(TPF_NOSHADOW == 0x0010, "TPF_NOSHADOW");
	CHECK(TPF_DROPSHADOW == 0x0020, "TPF_DROPSHADOW");
	CHECK(TPF_CENTER == 0x0100, "TPF_CENTER");
	CHECK(TPF_RIGHT == 0x0200, "TPF_RIGHT");
	CHECK(TPF_MEDIUM_COLOR == 0x1000, "TPF_MEDIUM_COLOR");
	CHECK(TPF_BRIGHT_COLOR == 0x2000, "TPF_BRIGHT_COLOR");
	CHECK(TPF_USE_GRAD_PAL == 0x4000, "TPF_USE_GRAD_PAL");
	CHECK(TPF_BUTTON == (0x0100|0x0006|0x0010), "TPF_BUTTON");
	CHECK(TBLACK == 0, "TBLACK");
	CHECK(PCOLOR_GREY == 6, "PCOLOR_GREY");
	CHECK(PCOLOR_DIALOG_BLUE == 10, "PCOLOR_DIALOG_BLUE");
	CHECK(KN_ESC == 0x1B, "KN_ESC");
	CHECK(KN_RETURN == 0x0D, "KN_RETURN");
	CHECK(BUTTON_FLAG == 0x8000, "BUTTON_FLAG");
	CHECK(RESFACTOR == 2, "RESFACTOR");
	CHECK(LEFTPRESS == 1, "LEFTPRESS");
	CHECK(LEFTHELD == 2, "LEFTHELD");
	CHECK(LEFTRELEASE == 4, "LEFTRELEASE");
	CHECK(BOXSTYLE_BOX == 4, "BOXSTYLE_BOX");

	test_init();
	test_draw_text();
	test_password();
	test_difficulty();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return(0);
	}
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return(1);
}
