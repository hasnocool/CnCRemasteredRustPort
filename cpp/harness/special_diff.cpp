// Differential harness for the Red Alert `special` unit
// (`REDALERT/SPECIAL.CPP`: `SpecialClass::Init`, `PWEditClass::Draw_Text`,
// `Fetch_Password`, `Fetch_Difficulty`).
//
// The C++ side is the shipped code over the closure stub in
// `cpp/extracted/special`; the Rust side is `rust/cnc_special`. Both are driven
// with the same flags, fonts, game mode, fine-difficulty setting and scripted
// keys, and both record every gadget construction, list insertion, redraw
// visit, slider transition, window call, text paint and return value. The
// harness checks the two records word for word, then pins the shipped
// arithmetic on the C++ side:
//
//   Init sets the shipped defaults: growth/spread true, every other flag
//   false (13 flags).
//   The password dialog at 320x200: button height 12, width max(20,30) = 30,
//   message width 295 (255 + 40) and height 95 (10 + 85), origin (12, 52);
//   OK button id 1 at (144, 130) 30x12; edit id 2, max length 45, at
//   (38, 112) 244x10; one Add after the OK button; one forced Draw_All with
//   two visits; `Set_Focus` on the edit; `KN_ESC`, `KN_RETURN`, `1|BUTTON_FLAG`
//   and `2|BUTTON_FLAG` all end the loop.
//   The difficulty dialog: 250x80 at (35, 60); OK button id 1 at (235, 122)
//   30x12; slider id 2 at (55, 111) 210x8; the slider's constructor records
//   max 255, then the fine/normal maximum (5 or 3) and value (2 or 1); the
//   labels are printed at 265/55/160 with flags 550/38/294; `KN_RETURN` and
//   `1|BUTTON_FLAG` end the loop; the return is `Get_Value() * (fine ? 1 : 2)`.
//
// The record layout is repeated verbatim from `specialstub.cpp` and the
// crate's `#[repr(C)] SpecialRecord`.
#include "special.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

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

// --- the C++ recorder (defined in specialstub.cpp) ------------------------

struct CNC_Special_Record {
	int InitCalls;
	int InitFlags[13];

	int ConquerCalls;
	int ConquerHash[8];
	int ConquerX[8];
	int ConquerY[8];
	int ConquerFore[8];
	int ConquerBack[8];
	int ConquerFlag[8];
	int ConquerWidth[8];

	int TextButtonCalls;
	int TbID[8];
	int TbText[8];
	int TbX[8];
	int TbY[8];
	int TbW[8];
	int TbH[8];

	int PWEditCalls;
	int PwID[4];
	int PwMaxLen[4];
	int PwX[4];
	int PwY[4];
	int PwW[4];
	int PwH[4];

	int SliderCalls;
	int SliderID[4];
	int SliderX[4];
	int SliderY[4];
	int SliderW[4];
	int SliderH[4];

	int SliderOpCalls;
	int SliderOp[16];
	int SliderValue[16];
	int SliderCur[16];
	int SliderMax[16];
	int SliderThumb[16];
	int SliderThumbSize[16];
	int SliderThumbStart[16];

	int AddCalls;
	int AddThis[16];
	int AddList[16];

	int FocusCalls;
	int FocusID[8];

	int InputCalls;
	int InputKeys[16];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	int VisitKind[32];
	int VisitID[32];
	int VisitX[32];
	int VisitY[32];
	int VisitW[32];
	int VisitH[32];
	int VisitRedrew[32];

	int LogicPageSets;
	int CallBacks;
	int HideMouse;
	int ShowMouse;

	int DialogCalls;
	int DialogX;
	int DialogY;
	int DialogW;
	int DialogH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int PrintCalls;
	int PrintText[32];
	int PrintX[32];
	int PrintY[32];
	int PrintFore[32];
	int PrintBack[32];
	int PrintFlag[32];

	int FormatCalls;
	int FormatMaxWidth[8];
	int FormatWidth[8];
	int FormatHeight[8];

	int PasswordCalls;
	int PasswordHash[4];

	int DifficultyCalls;
	int DifficultyValue[4];

	int FineDifficulty;
};

extern "C" const CNC_Special_Record *CNC_Special_Record_Get(void);
extern "C" void CNC_Special_Record_Reset(int fine_difficulty);
extern "C" void CNC_Special_Push_Input(int key);
extern "C" void CNC_Special_Set_Fonts(int grad);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_special_init(void);
void cnc_special_draw_text(const char * text, int x, int y, int width,
	int height, int max_len, int focus);
const char *cnc_special_fetch_password(int caption, int message, int btext);
int cnc_special_fetch_difficulty(void);
void cnc_special_record_reset(int fine_difficulty);
void cnc_special_push_input(int key);
void cnc_special_set_fonts(int grad);
const CNC_Special_Record *cnc_special_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

const int BTN = 0x8000;
const int RESTORE = 0x5EED;

int checks = 0;
int failures = 0;

void expect_int(char const *what, int index, int actual, int expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s[%d]: got %d, expected %d\n", what, index,
			actual, expected);
	}
}

void expect_eq(char const *what, int actual, int expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s: got %d, expected %d\n", what, actual, expected);
	}
}

void compare_records(const char *name)
{
	const CNC_Special_Record *cpp_record = CNC_Special_Record_Get();
	const CNC_Special_Record *rust_record = cnc_special_record();
	const int *cpp_words = reinterpret_cast<const int *>(cpp_record);
	const int *rust_words = reinterpret_cast<const int *>(rust_record);
	int words = (int)(sizeof(CNC_Special_Record) / sizeof(int));
	for (int index = 0; index < words; ++index) {
		++checks;
		if (rust_words[index] != cpp_words[index]) {
			++failures;
			std::printf("FAIL %s record[%d]: got %d, expected %d\n", name,
				index, rust_words[index], cpp_words[index]);
		}
	}
}

void run_init(void)
{
	std::printf("==> SpecialClass::Init\n");
	CNC_Special_Record_Reset(0);
	SpecialClass cpp_special;
	std::memset(&cpp_special, 0, sizeof(cpp_special));
	cpp_special.Init();
	CNC_Record_Init(cpp_special);

	cnc_special_record_reset(0);
	cnc_special_init();

	compare_records("init");
}

void run_draw_text(const char *name, int grad, int focus, const char *text,
	int x, int y, int width, int height, int max_len)
{
	std::printf("==> %s\n", name);

	CNC_Special_Record_Reset(0);
	CNC_Special_Set_Fonts(grad);
	char buffer[64];
	std::strncpy(buffer, text, sizeof(buffer)-1);
	buffer[sizeof(buffer)-1] = 0;
	PWEditClass cpp_edit(2, buffer, max_len,
		TPF_6PT_GRAD|TPF_NOSHADOW, x, y, width, height);
	if (focus) {
		cpp_edit.Set_Focus();
	}
	cpp_edit.Draw_Text(buffer);

	cnc_special_record_reset(0);
	cnc_special_set_fonts(grad);
	cnc_special_draw_text(text, x, y, width, height, max_len, focus);

	compare_records(name);
}

void run_password(const char *name, int caption, int message, int btext,
	int const *keys, int key_count)
{
	std::printf("==> %s\n", name);

	CNC_Special_Record_Reset(0);
	for (int i = 0; i < key_count; ++i) {
		CNC_Special_Push_Input(keys[i]);
	}
	const char *cpp_password = Fetch_Password(caption, message, btext);
	CNC_Record_Password(cpp_password);

	cnc_special_record_reset(0);
	for (int i = 0; i < key_count; ++i) {
		cnc_special_push_input(keys[i]);
	}
	cnc_special_fetch_password(caption, message, btext);

	compare_records(name);
}

void run_difficulty(const char *name, int fine, int const *keys, int key_count)
{
	std::printf("==> %s\n", name);

	CNC_Special_Record_Reset(fine);
	for (int i = 0; i < key_count; ++i) {
		CNC_Special_Push_Input(keys[i]);
	}
	int cpp_value = Fetch_Difficulty();
	CNC_Record_Difficulty(cpp_value);

	cnc_special_record_reset(fine);
	for (int i = 0; i < key_count; ++i) {
		cnc_special_push_input(keys[i]);
	}
	cnc_special_fetch_difficulty();

	compare_records(name);
}

} // namespace

int main(void)
{
	// The shipped constants, read off the Red Alert headers.
	expect_eq("TXT_NONE", TXT_NONE, 0);
	expect_eq("TXT_CANCEL", TXT_CANCEL, 19);
	expect_eq("TXT_OK", TXT_OK, 23);
	expect_eq("TXT_EASY", TXT_EASY, 469);
	expect_eq("TXT_HARD", TXT_HARD, 470);
	expect_eq("TXT_NORMAL", TXT_NORMAL, 471);
	expect_eq("TXT_DIFFICULTY", TXT_DIFFICULTY, 472);
	expect_eq("TPF_6PT_GRAD", (int)TPF_6PT_GRAD, 6);
	expect_eq("TPF_NOSHADOW", (int)TPF_NOSHADOW, 16);
	expect_eq("TPF_DROPSHADOW", (int)TPF_DROPSHADOW, 32);
	expect_eq("TPF_CENTER", (int)TPF_CENTER, 256);
	expect_eq("TPF_RIGHT", (int)TPF_RIGHT, 512);
	expect_eq("TPF_BRIGHT_COLOR", (int)TPF_BRIGHT_COLOR, 8192);
	expect_eq("TPF_USE_GRAD_PAL", (int)TPF_USE_GRAD_PAL, 16384);
	expect_eq("TBLACK", TBLACK, 0);
	expect_eq("BLACK", BLACK, 12);
	expect_eq("DKGREY", DKGREY, 13);
	expect_eq("CC_GREEN", CC_GREEN, 3);
	expect_eq("PCOLOR_GREY", (int)PCOLOR_GREY, 6);
	expect_eq("PCOLOR_DIALOG_BLUE", (int)PCOLOR_DIALOG_BLUE, 10);
	expect_eq("KN_ESC", KN_ESC, 0x101B);
	expect_eq("KN_RETURN", KN_RETURN, 0x100D);
	expect_eq("BUTTON_FLAG", BUTTON_FLAG, 0x8000);
	expect_eq("RESFACTOR", RESFACTOR, 1);
	expect_eq("LEFTPRESS", (int)GadgetClass::LEFTPRESS, 1);
	expect_eq("LEFTHELD", (int)GadgetClass::LEFTHELD, 2);
	expect_eq("LEFTRELEASE", (int)GadgetClass::LEFTRELEASE, 4);

	run_init();

	run_draw_text("password paint, gradient font", 1, 0, "secret", 40, 112,
		244, 10, 44);
	run_draw_text("password paint, focused", 1, 1, "secret", 40, 112, 244,
		10, 44);
	run_draw_text("password paint, plain font", 0, 0, "secret", 40, 112, 244,
		10, 44);
	run_draw_text("password paint, plain focused", 0, 1, "secret", 40, 112,
		244, 10, 44);
	run_draw_text("password paint, full buffer", 1, 1, "0123456789012345678901234567890123456789012",
		40, 112, 244, 10, 44);

	int esc[] = {KN_ESC};
	int ok[] = {1 | BTN};
	int cancel[] = {2 | BTN};
	int enter[] = {KN_RETURN};
	int none_esc[] = {KN_NONE, KN_ESC};
	int restore_esc[] = {RESTORE, KN_ESC};
	int unknown_esc[] = {0x1234, KN_ESC};

	run_password("password escape", 0, TXT_DIFFICULTY, TXT_OK, esc, 1);
	run_password("password ok", 0, TXT_DIFFICULTY, TXT_OK, ok, 1);
	run_password("password cancel", 0, TXT_DIFFICULTY, TXT_OK, cancel, 1);
	run_password("password return", 0, TXT_DIFFICULTY, TXT_OK, enter, 1);
	run_password("password default button text", 0, TXT_DIFFICULTY, TXT_NONE,
		esc, 1);
	run_password("password KN_NONE continues", 0, TXT_DIFFICULTY, TXT_OK,
		none_esc, 2);
	run_password("password surface restore continues", 0, TXT_DIFFICULTY,
		TXT_OK, restore_esc, 2);
	run_password("password unknown key continues", 0, TXT_DIFFICULTY, TXT_OK,
		unknown_esc, 2);

	run_difficulty("difficulty normal escape", 0, enter, 1);
	run_difficulty("difficulty fine escape", 1, enter, 1);
	run_difficulty("difficulty normal ok button", 0, ok, 1);
	run_difficulty("difficulty fine ok button", 1, ok, 1);
	run_difficulty("difficulty KN_NONE continues", 0, none_esc, 2);
	run_difficulty("difficulty unknown key continues", 1, unknown_esc, 2);

	// ----- pin the Init defaults ------------------------------------------
	{
		CNC_Special_Record_Reset(0);
		SpecialClass cpp_special;
		std::memset(&cpp_special, 0, sizeof(cpp_special));
		cpp_special.Init();
		CNC_Record_Init(cpp_special);
		const CNC_Special_Record *record = CNC_Special_Record_Get();
		int expected[13] = {0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0};
		expect_eq("InitCalls", record->InitCalls, 1);
		for (int i = 0; i < 13; ++i) {
			expect_int("InitFlags", i, record->InitFlags[i], expected[i]);
		}
	}

	// ----- pin the password geometry -------------------------------------
	{
		CNC_Special_Record_Reset(0);
		CNC_Special_Push_Input(KN_ESC);
		Fetch_Password(0, TXT_DIFFICULTY, TXT_OK);
		const CNC_Special_Record *record = CNC_Special_Record_Get();

		expect_eq("TextButtonCalls", record->TextButtonCalls, 1);
		expect_eq("ok.id", record->TbID[0], 1);
		expect_eq("ok.text", record->TbText[0], TXT_OK);
		expect_eq("ok.x", record->TbX[0], 144);
		expect_eq("ok.y", record->TbY[0], 130);
		expect_eq("ok.w", record->TbW[0], 30);
		expect_eq("ok.h", record->TbH[0], 12);

		expect_eq("PWEditCalls", record->PWEditCalls, 1);
		expect_eq("edit.id", record->PwID[0], 2);
		expect_eq("edit.maxlen", record->PwMaxLen[0], 45);
		expect_eq("edit.x", record->PwX[0], 38);
		expect_eq("edit.y", record->PwY[0], 112);
		expect_eq("edit.w", record->PwW[0], 244);
		expect_eq("edit.h", record->PwH[0], 10);

		expect_eq("FormatCalls", record->FormatCalls, 1);
		expect_eq("format.maxwidth", record->FormatMaxWidth[0], 255);
		expect_eq("format.width", record->FormatWidth[0], 255);
		expect_eq("format.height", record->FormatHeight[0], 10);

		expect_eq("AddCalls", record->AddCalls, 1);
		expect_eq("add.this", record->AddThis[0], 2);
		expect_eq("add.list", record->AddList[0], 1);

		expect_eq("DialogCalls", record->DialogCalls, 1);
		expect_eq("dialog.x", record->DialogX, 12);
		expect_eq("dialog.y", record->DialogY, 52);
		expect_eq("dialog.w", record->DialogW, 295);
		expect_eq("dialog.h", record->DialogH, 95);
		expect_eq("CaptionCalls", record->CaptionCalls, 1);
		expect_eq("caption.id", record->CaptionID, 0);
		expect_eq("caption.x", record->CaptionX, 12);
		expect_eq("caption.y", record->CaptionY, 52);
		expect_eq("caption.w", record->CaptionW, 295);

		expect_eq("LogicPageSets", record->LogicPageSets, 1);
		expect_eq("HideMouse", record->HideMouse, 1);
		expect_eq("ShowMouse", record->ShowMouse, 1);
		expect_eq("CallBacks", record->CallBacks, 1);
		expect_eq("DrawAllCalls", record->DrawAllCalls, 1);
		expect_eq("DrawAllForced", record->DrawAllForced[0], 1);
		expect_eq("DrawAllVisits", record->DrawAllVisits[0], 2);
		expect_eq("VisitCalls", record->VisitCalls, 2);
		expect_eq("visit0.kind", record->VisitKind[0], 3);
		expect_eq("visit0.id", record->VisitID[0], 1);
		expect_eq("visit0.x", record->VisitX[0], 144);
		expect_eq("visit0.y", record->VisitY[0], 130);
		expect_eq("visit1.kind", record->VisitKind[1], 4);
		expect_eq("visit1.id", record->VisitID[1], 2);
		expect_eq("visit1.x", record->VisitX[1], 38);
		expect_eq("visit1.y", record->VisitY[1], 112);
		expect_eq("FocusCalls", record->FocusCalls, 1);
		expect_eq("focus.id", record->FocusID[0], 2);
		expect_eq("InputCalls", record->InputCalls, 1);
		expect_eq("input.key", record->InputKeys[0], KN_ESC);
		expect_eq("PasswordCalls", record->PasswordCalls, 1);
		expect_eq("empty password hash",
			record->PasswordHash[0], (int)2166136261u);
	}

	// ----- pin the difficulty geometry and the slider arithmetic ---------
	{
		CNC_Special_Record_Reset(0);
		CNC_Special_Push_Input(KN_RETURN);
		int value = Fetch_Difficulty();
		CNC_Record_Difficulty(value);
		const CNC_Special_Record *record = CNC_Special_Record_Get();

		expect_eq("return value", record->DifficultyValue[0], 0);
		expect_eq("SliderCalls", record->SliderCalls, 1);
		expect_eq("slider.id", record->SliderID[0], 2);
		expect_eq("slider.x", record->SliderX[0], 55);
		expect_eq("slider.y", record->SliderY[0], 111);
		expect_eq("slider.w", record->SliderW[0], 210);
		expect_eq("slider.h", record->SliderH[0], 8);

		expect_eq("SliderOpCalls", record->SliderOpCalls, 6);
		expect_eq("ctor.max", record->SliderOp[0], 1);
		expect_eq("ctor.max.value", record->SliderValue[0], 255);
		expect_eq("ctor.max.max", record->SliderMax[0], 255);
		expect_eq("ctor.value", record->SliderOp[1], 3);
		expect_eq("ctor.thumb", record->SliderOp[2], 2);
		expect_eq("ctor.thumb.value", record->SliderValue[2], 1);
		expect_eq("ctor.thumb.size", record->SliderThumbSize[2], 4);
		expect_eq("normal.max", record->SliderOp[3], 1);
		expect_eq("normal.max.value", record->SliderValue[3], 3);
		expect_eq("normal.max.size", record->SliderThumbSize[3], 70);
		expect_eq("normal.value", record->SliderOp[4], 3);
		expect_eq("normal.value.value", record->SliderValue[4], -67);
		expect_eq("normal.value.cur", record->SliderCur[4], 0);
		expect_eq("normal.value.start", record->SliderThumbStart[4], 0);

		expect_eq("DialogCalls", record->DialogCalls, 1);
		expect_eq("dialog.x", record->DialogX, 35);
		expect_eq("dialog.y", record->DialogY, 60);
		expect_eq("dialog.w", record->DialogW, 250);
		expect_eq("dialog.h", record->DialogH, 80);

		expect_eq("PrintCalls", record->PrintCalls, 4);
		expect_eq("label.hard.id", record->PrintText[1], TXT_HARD);
		expect_eq("label.hard.x", record->PrintX[1], 265);
		expect_eq("label.hard.y", record->PrintY[1], 102);
		expect_eq("label.hard.fore", record->PrintFore[1], 5);
		expect_eq("label.hard.flag", record->PrintFlag[1], 550);
		expect_eq("label.easy.id", record->PrintText[2], TXT_EASY);
		expect_eq("label.easy.x", record->PrintX[2], 55);
		expect_eq("label.easy.flag", record->PrintFlag[2], 38);
		expect_eq("label.normal.id", record->PrintText[3], TXT_NORMAL);
		expect_eq("label.normal.x", record->PrintX[3], 160);
		expect_eq("label.normal.flag", record->PrintFlag[3], 294);

		expect_eq("DrawAllVisits", record->DrawAllVisits[0], 2);
		expect_eq("visit0.kind", record->VisitKind[0], 3);
		expect_eq("visit1.kind", record->VisitKind[1], 5);
		expect_eq("visit1.id", record->VisitID[1], 2);
	}
	{
		CNC_Special_Record_Reset(1);
		CNC_Special_Push_Input(KN_RETURN);
		int value = Fetch_Difficulty();
		CNC_Record_Difficulty(value);
		const CNC_Special_Record *record = CNC_Special_Record_Get();
		expect_eq("fine.max.value", record->SliderValue[3], 5);
		expect_eq("fine.max.size", record->SliderThumbSize[3], 42);
		expect_eq("fine.value.value", record->SliderValue[4], -37);
		expect_eq("fine return", record->DifficultyValue[0], 0);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
