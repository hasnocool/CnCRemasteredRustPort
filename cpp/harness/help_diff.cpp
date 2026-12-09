// Differential harness for the Red Alert `HelpClass`.
//
// The C++ side is the shipped `HELP.CPP` over the closure stub; the Rust side
// is `rust/cnc_help`. Both are driven with the same inputs, and both record
// what they asked the object-model layer to do. Every recorded value is checked
// against the shipped arguments and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/help/helpstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] HelpRecord` in that crate.

#include "helpstub.h"

#define private public
#include "help.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

// --- the C++ recorder (defined in helpstub.cpp) ---------------------------

struct CNC_Help_Record {
	int BaseInitClearCalls;
	int BaseAICalls;
	int BaseAIInput[4];
	int BaseAIX[4];
	int BaseAIY[4];
	int BaseDrawItCalls;
	int BaseDrawItComplete[4];
	int BaseScrollMapCalls;
	int BaseScrollFacing[4];
	int BaseScrollDistance[4];
	int BaseScrollReally[4];
	int BaseSetTacticalCalls;
	unsigned BaseSetTacticalCoord[4];

	int MouseX;
	int MouseY;

	int RefreshCalls;
	int RefreshCell[4];
	int RefreshList[4][4];

	int OverlapListCalls;
	char OverlapText[4][32];
	int OverlapX[4];
	int OverlapY[4];

	int WidthCalls;
	char WidthString[4][32];
	unsigned WidthResult[4];

	int PrintCalls;
	int PrintKind[4];
	int PrintTextNum[4];
	char PrintString[4][32];
	unsigned PrintX[4];
	unsigned PrintY[4];
	unsigned PrintFore[4];
	unsigned PrintBack[4];
	unsigned PrintFlag[4];

	int LockCalls;
	int UnlockCalls;
	int LockResult;

	int RectCalls;
	int RectSX[4];
	int RectSY[4];
	int RectDX[4];
	int RectDY[4];
	int RectColor[4];

	int LineCalls;
	int LineSX[4];
	int LineSY[4];
	int LineDX[4];
	int LineDY[4];
	int LineColor[4];

	int TextStringCalls;
	char TextStringBuf[64];
};

extern "C" const CNC_Help_Record *CNC_Help_Record_Get(void);
extern "C" void CNC_Help_Record_Reset(void);
extern "C" void CNC_Help_Record_SetInputs(int mouse_x, int mouse_y,
	int font_height, int lock_result);

// --- the Rust recorder (`HelpRecord`) ------------------------------------

struct RustHelpRecord {
	int32_t BaseInitClearCalls;
	int32_t BaseAICalls;
	int32_t BaseAIInput[4];
	int32_t BaseAIX[4];
	int32_t BaseAIY[4];
	int32_t BaseDrawItCalls;
	int32_t BaseDrawItComplete[4];
	int32_t BaseScrollMapCalls;
	int32_t BaseScrollFacing[4];
	int32_t BaseScrollDistance[4];
	int32_t BaseScrollReally[4];
	int32_t BaseSetTacticalCalls;
	uint32_t BaseSetTacticalCoord[4];

	int32_t MouseX;
	int32_t MouseY;

	int32_t RefreshCalls;
	int32_t RefreshCell[4];
	int32_t RefreshList[4][4];

	int32_t OverlapListCalls;
	int8_t OverlapText[4][32];
	int32_t OverlapX[4];
	int32_t OverlapY[4];

	int32_t WidthCalls;
	int8_t WidthString[4][32];
	uint32_t WidthResult[4];

	int32_t PrintCalls;
	int32_t PrintKind[4];
	int32_t PrintTextNum[4];
	int8_t PrintString[4][32];
	uint32_t PrintX[4];
	uint32_t PrintY[4];
	uint32_t PrintFore[4];
	uint32_t PrintBack[4];
	uint32_t PrintFlag[4];

	int32_t LockCalls;
	int32_t UnlockCalls;
	int32_t LockResult;

	int32_t RectCalls;
	int32_t RectSX[4];
	int32_t RectSY[4];
	int32_t RectDX[4];
	int32_t RectDY[4];
	int32_t RectColor[4];

	int32_t LineCalls;
	int32_t LineSX[4];
	int32_t LineSY[4];
	int32_t LineDX[4];
	int32_t LineDY[4];
	int32_t LineColor[4];

	int32_t TextStringCalls;
	int8_t TextStringBuf[64];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_help_create(void);
void cnc_help_destroy(void *help);
void cnc_help_init_clear(void *help);
void cnc_help_help_text(void *help, int text, int x, int y, int color,
	int quick);
uint32_t cnc_help_ai(void *help, uint32_t key, int x, int y);
void cnc_help_draw_it(void *help, int forced);
void cnc_help_set_text(void *help, int text);
void cnc_help_set_cost(void *help, int cost);
int cnc_help_scroll_map(void *help, unsigned char facing, int *distance,
	int really);
void cnc_help_set_tactical_position(void *help, uint32_t coord);
void cnc_help_set_timer(void *help, uint32_t value);
int cnc_help_text(void *help);
int cnc_help_x(void *help);
int cnc_help_y(void *help);
int cnc_help_draw_x(void *help);
int cnc_help_draw_y(void *help);
int cnc_help_width(void *help);
int cnc_help_color(void *help);
int cnc_help_cost(void *help);
int cnc_help_is_right(void *help);
uint32_t cnc_help_tactical_coord(void *help);
void cnc_help_set_text_number(void *help, int text);
void cnc_help_set_x(void *help, int x);
void cnc_help_set_y(void *help, int y);
void cnc_help_set_color(void *help, int color);
void cnc_help_set_tactical_coord(void *help, uint32_t coord);
void cnc_help_set_tac_pixel(void *help, int x, int y);
void cnc_help_set_tac_lepton(void *help, int w, int h);
void cnc_help_set_is_right(void *help, int flag);
int cnc_help_overlap_list_value(void *help, int index);
void cnc_help_reset(void);
void cnc_help_set_inputs(int mouse_x, int mouse_y, int font_height,
	int lock_result);
const RustHelpRecord *cnc_help_record(void);
}

// --- checks ---------------------------------------------------------------

static int Checks;
static int Failures;

static void check_eq(long long expect, long long actual, const char *what)
{
	Checks++;
	if (expect != actual) {
		Failures++;
		if (Failures < 40) {
			printf("MISMATCH %-44s expected %lld, got %lld\n",
				what, expect, actual);
		}
	}
}

static void check_bytes(const void *a, const void *b, size_t n,
	const char *what)
{
	Checks++;
	if (memcmp(a, b, n) != 0) {
		Failures++;
		if (Failures < 40) {
			printf("MISMATCH %s (bytes differ)\n", what);
		}
	}
}

static void check_arrays(const int *a, const int32_t *b, int n, const char *what)
{
	for (int i = 0; i < n; i++) {
		check_eq(a[i], b[i], what);
	}
}

static void check_records(const CNC_Help_Record &c, const RustHelpRecord &r)
{
	check_eq(c.BaseInitClearCalls, r.BaseInitClearCalls, "BaseInitClearCalls");
	check_eq(c.BaseAICalls, r.BaseAICalls, "BaseAICalls");
	check_arrays(c.BaseAIInput, r.BaseAIInput, 4, "BaseAIInput");
	check_arrays(c.BaseAIX, r.BaseAIX, 4, "BaseAIX");
	check_arrays(c.BaseAIY, r.BaseAIY, 4, "BaseAIY");
	check_eq(c.BaseDrawItCalls, r.BaseDrawItCalls, "BaseDrawItCalls");
	check_arrays(c.BaseDrawItComplete, r.BaseDrawItComplete, 4,
		"BaseDrawItComplete");
	check_eq(c.BaseScrollMapCalls, r.BaseScrollMapCalls, "BaseScrollMapCalls");
	check_arrays(c.BaseScrollFacing, r.BaseScrollFacing, 4, "BaseScrollFacing");
	check_arrays(c.BaseScrollDistance, r.BaseScrollDistance, 4,
		"BaseScrollDistance");
	check_arrays(c.BaseScrollReally, r.BaseScrollReally, 4, "BaseScrollReally");
	check_eq(c.BaseSetTacticalCalls, r.BaseSetTacticalCalls,
		"BaseSetTacticalCalls");
	for (int i = 0; i < 4; i++) {
		check_eq(c.BaseSetTacticalCoord[i], r.BaseSetTacticalCoord[i],
			"BaseSetTacticalCoord");
	}

	check_eq(c.MouseX, r.MouseX, "MouseX");
	check_eq(c.MouseY, r.MouseY, "MouseY");

	check_eq(c.RefreshCalls, r.RefreshCalls, "RefreshCalls");
	check_arrays(c.RefreshCell, r.RefreshCell, 4, "RefreshCell");
	for (int i = 0; i < 4; i++) {
		check_arrays(c.RefreshList[i], r.RefreshList[i], 4, "RefreshList");
	}

	check_eq(c.OverlapListCalls, r.OverlapListCalls, "OverlapListCalls");
	check_bytes(c.OverlapText, r.OverlapText, sizeof(c.OverlapText),
		"OverlapText");
	check_arrays(c.OverlapX, r.OverlapX, 4, "OverlapX");
	check_arrays(c.OverlapY, r.OverlapY, 4, "OverlapY");

	check_eq(c.WidthCalls, r.WidthCalls, "WidthCalls");
	check_bytes(c.WidthString, r.WidthString, sizeof(c.WidthString),
		"WidthString");
	for (int i = 0; i < 4; i++) {
		check_eq(c.WidthResult[i], r.WidthResult[i], "WidthResult");
	}

	check_eq(c.PrintCalls, r.PrintCalls, "PrintCalls");
	check_arrays(c.PrintKind, r.PrintKind, 4, "PrintKind");
	check_arrays(c.PrintTextNum, r.PrintTextNum, 4, "PrintTextNum");
	check_bytes(c.PrintString, r.PrintString, sizeof(c.PrintString),
		"PrintString");
	for (int i = 0; i < 4; i++) {
		check_eq(c.PrintX[i], r.PrintX[i], "PrintX");
		check_eq(c.PrintY[i], r.PrintY[i], "PrintY");
		check_eq(c.PrintFore[i], r.PrintFore[i], "PrintFore");
		check_eq(c.PrintBack[i], r.PrintBack[i], "PrintBack");
		check_eq(c.PrintFlag[i], r.PrintFlag[i], "PrintFlag");
	}

	check_eq(c.LockCalls, r.LockCalls, "LockCalls");
	check_eq(c.UnlockCalls, r.UnlockCalls, "UnlockCalls");
	check_eq(c.LockResult, r.LockResult, "LockResult");

	check_eq(c.RectCalls, r.RectCalls, "RectCalls");
	check_arrays(c.RectSX, r.RectSX, 4, "RectSX");
	check_arrays(c.RectSY, r.RectSY, 4, "RectSY");
	check_arrays(c.RectDX, r.RectDX, 4, "RectDX");
	check_arrays(c.RectDY, r.RectDY, 4, "RectDY");
	check_arrays(c.RectColor, r.RectColor, 4, "RectColor");

	check_eq(c.LineCalls, r.LineCalls, "LineCalls");
	check_arrays(c.LineSX, r.LineSX, 4, "LineSX");
	check_arrays(c.LineSY, r.LineSY, 4, "LineSY");
	check_arrays(c.LineDX, r.LineDX, 4, "LineDX");
	check_arrays(c.LineDY, r.LineDY, 4, "LineDY");
	check_arrays(c.LineColor, r.LineColor, 4, "LineColor");

	check_eq(c.TextStringCalls, r.TextStringCalls, "TextStringCalls");
	check_bytes(c.TextStringBuf, r.TextStringBuf, sizeof(c.TextStringBuf),
		"TextStringBuf");
}

static void check_objects(HelpClass &c, void *r, const char *stage)
{
	(void)stage;
	check_eq(c.Text, cnc_help_text(r), "object Text");
	check_eq(c.X, cnc_help_x(r), "object X");
	check_eq(c.Y, cnc_help_y(r), "object Y");
	check_eq(c.DrawX, cnc_help_draw_x(r), "object DrawX");
	check_eq(c.DrawY, cnc_help_draw_y(r), "object DrawY");
	check_eq(c.Width, cnc_help_width(r), "object Width");
	check_eq(c.Color, cnc_help_color(r), "object Color");
	check_eq(c.Cost, cnc_help_cost(r), "object Cost");
	check_eq(c.IsRight ? 1 : 0, cnc_help_is_right(r), "object IsRight");
	check_eq((long long)(unsigned)c.TacticalCoord,
		(long long)cnc_help_tactical_coord(r), "object TacticalCoord");
	for (int i = 0; i < 60; i++) {
		check_eq(c.OverlapList[i], cnc_help_overlap_list_value(r, i),
			"object OverlapList");
	}
}

// --- the pair under test --------------------------------------------------

static GraphicViewPortClass Page;

struct Pair {
	HelpClass *cpp;
	void *rust;

	Pair(int mouse_x, int mouse_y, int font_height, int lock_result)
	{
		CNC_Help_Record_Reset();
		CNC_Help_Record_SetInputs(mouse_x, mouse_y, font_height, lock_result);
		cnc_help_reset();
		cnc_help_set_inputs(mouse_x, mouse_y, font_height, lock_result);
		LogicPage = &Page;
		FontHeight = (char)font_height;
		void *storage = ::operator new(sizeof(HelpClass));
		memset(storage, 0, sizeof(HelpClass));
		cpp = new (storage) HelpClass();
		rust = cnc_help_create();
	}

	~Pair()
	{
		cpp->~HelpClass();
		::operator delete(static_cast<void *>(cpp));
		cnc_help_destroy(rust);
	}

	void inputs(int mouse_x, int mouse_y, int font_height, int lock_result)
	{
		CNC_Help_Record_Reset();
		CNC_Help_Record_SetInputs(mouse_x, mouse_y, font_height, lock_result);
		cnc_help_reset();
		cnc_help_set_inputs(mouse_x, mouse_y, font_height, lock_result);
		LogicPage = &Page;
		FontHeight = (char)font_height;
	}

	void timer(uint32_t value)
	{
		cpp->CountDownTimer = value;
		cnc_help_set_timer(rust, value);
	}

	void compare(const char *stage)
	{
		check_objects(*cpp, rust, stage);
		check_records(*CNC_Help_Record_Get(), *cnc_help_record());
	}
};

int main(void)
{
	printf("==> HelpClass (Red Alert) differential test\n");

	// 1. The constructor.
	{
		printf("==> the constructor, both sides\n");
		Pair p(-7, -9, 8, 1);
		check_eq(0, p.cpp->Text, "shipped constructor Text is TXT_NONE");
		check_eq(14, p.cpp->Color, "shipped constructor Color is LTGREY");
		check_eq(0, p.cpp->X, "constructor X");
		check_eq(0, p.cpp->Y, "constructor Y");
		check_eq(0, p.cpp->Width, "constructor Width");
		check_eq(0, p.cpp->Cost, "constructor Cost");
		check_eq(0, p.cpp->IsRight ? 1 : 0, "constructor IsRight");
		check_eq(0, (long long)p.cpp->CountDownTimer.Value(),
			"the constructor's timer starts at 0");
		p.compare("constructor");
	}

	// 2. Overlap_List with no text.
	{
		printf("==> Overlap_List, both sides\n");
		Pair p(0, 0, 8, 1);
		const short *list = (const short *)p.cpp->Overlap_List();
		check_eq(32767, p.cpp->OverlapList[0], "no text puts REFRESH_EOL first");
		check_eq(32767, list[0], "the returned list starts with REFRESH_EOL");
		check_eq((long long)(uintptr_t)list,
			(long long)(uintptr_t)(const void *)p.cpp->OverlapList,
			"the shipped list is returned");
		p.compare("Overlap_List empty");
	}

	// 3. Help_Text: the quick and the delayed pop-up, and the right-justified
	// flag. Red Alert ignores the colour argument and always prints at 80.
	{
		printf("==> Help_Text, both sides\n");
		Pair p(-7, -9, 8, 1);
		p.cpp->Help_Text(100, -1, -1, 5, false);
		cnc_help_help_text(p.rust, 100, -1, -1, 5, 0);
		check_eq(-7, p.cpp->X, "the -1 x takes Get_Mouse_X");
		check_eq(-9, p.cpp->Y, "the -1 y takes Get_Mouse_Y");
		check_eq(0, p.cpp->IsRight ? 1 : 0, "movement coordinates are left");
		check_eq(80, p.cpp->Color, "Red Alert always uses HELP_TEXT_COLOR");
		p.compare("Help_Text mouse");

		p.cpp->Help_Text(101, 40, 50, 6, true);
		cnc_help_help_text(p.rust, 101, 40, 50, 6, 1);
		check_eq(1, p.cpp->IsRight ? 1 : 0, "explicit coordinates are right");
		check_eq(0, p.cpp->Cost, "Help_Text resets the cost to 0");
		p.compare("Help_Text explicit");

		// The same text changes nothing, timer included.
		p.inputs(0, 0, 8, 1);
		p.cpp->Help_Text(101, 1, 2, 3, false);
		cnc_help_help_text(p.rust, 101, 1, 2, 3, 0);
		p.compare("Help_Text same text");
	}

	// 4. Help_Text resets the old text through Refresh_Cells.
	{
		printf("==> the refresh of the previous text, both sides\n");
		Pair p(0, 0, 8, 1);
		p.cpp->Help_Text(100, 10, 20, 5, false);
		cnc_help_help_text(p.rust, 100, 10, 20, 5, 0);
		p.cpp->TacticalCoord = 0x00020003;
		cnc_help_set_tactical_coord(p.rust, 0x00020003);
		p.cpp->Help_Text(200, 10, 20, 5, false);
		cnc_help_help_text(p.rust, 200, 10, 20, 5, 0);
		const CNC_Help_Record *r = CNC_Help_Record_Get();
		check_eq(1, r->RefreshCalls, "the old text triggers one refresh");
		check_eq(0, r->RefreshCell[0], "Coord_Cell of 0x00020003");
		p.compare("Help_Text refresh");
	}

	// 5. AI: a stationary active timer re-measures; a moved mouse restarts the
	// timer and clears the text through Help_Text(TXT_NONE).
	{
		printf("==> AI delay and mouse moves, both sides\n");
		Pair p(10, 20, 8, 1);
		p.cpp->Help_Text(100, 10, 20, 5, false);
		cnc_help_help_text(p.rust, 100, 10, 20, 5, 0);
		KeyNumType first = KN_NONE;
		p.cpp->AI(first, 10, 20);
		uint32_t key = 0;
		cnc_help_ai(p.rust, key, 10, 20);
		check_eq(1, CNC_Help_Record_Get()->BaseAICalls, "the base AI is called");
		check_eq(100, (int)p.cpp->Text, "AI keeps the stationary pop-up text");
		check_eq(1, CNC_Help_Record_Get()->WidthCalls,
			"the stationary pop-up re-measures");
		p.compare("AI stationary");

		// The mouse moved: with a left-placed pop-up the timer restarts and
		// Help_Text(TXT_NONE) clears the text.
		p.inputs(99, 99, 8, 1);
		p.cpp->IsRight = 0;
		cnc_help_set_is_right(p.rust, 0);
		KeyNumType k = KN_NONE;
		p.cpp->AI(k, 77, 78);
		key = 0;
		cnc_help_ai(p.rust, key, 77, 78);
		// The shipped branch records X/Y = (77, 78), then calls
		// Help_Text(TXT_NONE), whose default -1 arguments replace both with
		// the recorded mouse position.
		check_eq(99, p.cpp->X, "Help_Text(TXT_NONE) takes Get_Mouse_X");
		check_eq(99, p.cpp->Y, "Help_Text(TXT_NONE) takes Get_Mouse_Y");
		check_eq(0, (int)p.cpp->Text, "Help_Text(TXT_NONE) clears Text");
		p.compare("AI moved");

		// An expired timer with the mouse in place does nothing but the base.
		p.inputs(10, 20, 8, 1);
		p.timer(0);
		KeyNumType k2 = KN_NONE;
		p.cpp->AI(k2, 10, 20);
		key = 0;
		cnc_help_ai(p.rust, key, 10, 20);
		p.compare("AI expired timer");
	}

	// 6. Draw_It: the forced argument is cleared, so a draw needs an expired
	// timer; the cost line; a failed lock.
	{
		printf("==> Draw_It, both sides\n");
		Pair p(0, 0, 8, 1);
		p.cpp->Help_Text(100, 10, 20, 5, false);
		cnc_help_help_text(p.rust, 100, 10, 20, 5, 0);
		p.cpp->Set_Text(100);
		cnc_help_set_text(p.rust, 100);
		p.inputs(0, 0, 8, 1);
		p.timer(0);
		p.cpp->Draw_It(true);
		cnc_help_draw_it(p.rust, 1);
		const CNC_Help_Record *r = CNC_Help_Record_Get();
		check_eq(1, r->LockCalls, "the logic page is locked");
		check_eq(1, r->PrintCalls, "one text print");
		check_eq(0, r->PrintKind[0], "the text-number renderer is used");
		check_eq(100, r->PrintTextNum[0], "the text number is printed");
		check_eq(23, (int)r->PrintFlag[0], "TPF_MAP|TPF_NOSHADOW is 0x17");
		check_eq(12, (int)r->PrintBack[0], "the print background is BLACK");
		check_eq(80, (int)r->PrintFore[0], "the print foreground is 80");
		check_eq(1, r->RectCalls, "the text box is drawn");
		check_eq(1, r->UnlockCalls, "the logic page is unlocked");
		p.compare("Draw_It forced");

		// A cost adds the second line: the `$%d` renderer, its box and the
		// underline at min(width+1, Width) - 1.
		p.inputs(0, 0, 8, 1);
		p.cpp->Set_Cost(1234);
		cnc_help_set_cost(p.rust, 1234);
		p.timer(0);
		p.cpp->Draw_It(true);
		cnc_help_draw_it(p.rust, 1);
		r = CNC_Help_Record_Get();
		check_eq(2, r->PrintCalls, "the cost adds a second print");
		check_eq(1, r->PrintKind[1], "the cost uses the string renderer");
		check_bytes(r->PrintString[1], "$1234", 6, "the cost text is $1234");
		check_eq(2, r->RectCalls, "the cost adds a second box");
		check_eq(1, r->LineCalls, "the cost adds the underline");
		check_eq(12, r->LineColor[0], "the underline is BLACK");
		p.compare("Draw_It cost");

		// A live timer draws nothing even when the caller passes forced.
		p.inputs(0, 0, 8, 1);
		p.timer(60);
		p.cpp->Draw_It(true);
		cnc_help_draw_it(p.rust, 1);
		check_eq(0, CNC_Help_Record_Get()->LockCalls,
			"the shipped body clears forced; a live timer prints nothing");
		p.compare("Draw_It live timer");

		p.inputs(0, 0, 8, 0);
		p.timer(0);
		p.cpp->Draw_It(true);
		cnc_help_draw_it(p.rust, 1);
		check_eq(1, CNC_Help_Record_Get()->LockCalls, "the lock is attempted");
		check_eq(0, CNC_Help_Record_Get()->PrintCalls,
			"a failed lock prints nothing");
		p.compare("Draw_It lock failure");
	}

	// 7. Set_Text: right-justified, the offset placement, the edge clamps and
	// the 60-entry buffer's terminator.
	{
		printf("==> Set_Text placement, both sides\n");
		Pair p(0, 0, 8, 1);
		p.cpp->IsRight = 1;
		cnc_help_set_is_right(p.rust, 1);
		p.cpp->X = 100;
		p.cpp->Y = 30;
		cnc_help_set_x(p.rust, 100);
		cnc_help_set_y(p.rust, 30);
		p.cpp->Set_Text(100);
		cnc_help_set_text(p.rust, 100);
		// Text_String(100) is "T#100", 5 characters, 35 pixels.
		check_eq(35, p.cpp->Width, "the synthetic width is 7 per character");
		check_eq(65, p.cpp->DrawX, "right-justified DrawX is X - Width");
		check_eq(30, p.cpp->DrawY, "right-justified DrawY is Y");
		check_eq(1, CNC_Help_Record_Get()->OverlapListCalls,
			"Set_Text builds the overlap list");
		p.compare("Set_Text right");

		// The left placement with the shipped X_OFFSET/Y_OFFSET and clamps.
		p.inputs(0, 0, 8, 1);
		p.cpp->IsRight = 0;
		cnc_help_set_is_right(p.rust, 0);
		p.cpp->X = 5;
		p.cpp->Y = 5;
		cnc_help_set_x(p.rust, 5);
		cnc_help_set_y(p.rust, 5);
		p.cpp->TacPixelX = 0;
		p.cpp->TacPixelY = 0;
		cnc_help_set_tac_pixel(p.rust, 0, 0);
		p.cpp->TacLeptonWidth = 640;
		p.cpp->TacLeptonHeight = 400;
		cnc_help_set_tac_lepton(p.rust, 640, 400);
		p.cpp->Set_Text(100);
		cnc_help_set_text(p.rust, 100);
		check_eq(17, p.cpp->DrawX, "the offset draw X is X + X_OFFSET");
		check_eq(5, p.cpp->DrawY, "the offset draw Y is Y + Y_OFFSET");
		p.compare("Set_Text offset");

		// A clamped placement: the text would run past the tactical edge.
		// Lepton_To_Pixel(200) = 19, Lepton_To_Pixel(160) = 15; with
		// RESFACTOR 2 the right edge is 10+19-6 and the bottom 10+15-2.
		p.inputs(0, 0, 8, 1);
		p.cpp->IsRight = 0;
		cnc_help_set_is_right(p.rust, 0);
		p.cpp->X = 300;
		p.cpp->Y = 180;
		cnc_help_set_x(p.rust, 300);
		cnc_help_set_y(p.rust, 180);
		p.cpp->TacPixelX = 10;
		p.cpp->TacPixelY = 10;
		cnc_help_set_tac_pixel(p.rust, 10, 10);
		p.cpp->TacLeptonWidth = 200;
		p.cpp->TacLeptonHeight = 160;
		cnc_help_set_tac_lepton(p.rust, 200, 160);
		p.cpp->Set_Text(200);
		cnc_help_set_text(p.rust, 200);
		check_eq(11, p.cpp->DrawX, "the right clamp lands on the left edge");
		check_eq(11, p.cpp->DrawY, "the bottom edge is clamped to the map");
		p.compare("Set_Text clamp");

		// The 60-entry buffer's terminator is written after the copy.
		check_eq(32767, p.cpp->OverlapList[59], "the last entry is REFRESH_EOL");
		check_eq(32767, cnc_help_overlap_list_value(p.rust, 59),
			"the translated last entry is REFRESH_EOL");

		// TXT_NONE changes nothing.
		p.inputs(0, 0, 8, 1);
		int before = p.cpp->Width;
		p.cpp->Set_Text(0);
		cnc_help_set_text(p.rust, 0);
		check_eq(before, p.cpp->Width, "TXT_NONE is ignored by Set_Text");
		p.compare("Set_Text none");
	}

	// 8. Scroll_Map, Set_Tactical_Position and Init_Clear.
	{
		printf("==> the map resets, both sides\n");
		Pair p(0, 0, 8, 1);
		p.cpp->Help_Text(100, 10, 20, 5, false);
		cnc_help_help_text(p.rust, 100, 10, 20, 5, 0);
		int distance = 7;
		p.cpp->Scroll_Map(DIR_N, distance, false);
		int rdistance = 7;
		cnc_help_scroll_map(p.rust, 0, &rdistance, 0);
		check_eq(100, p.cpp->Text, "a dry scroll keeps the text");
		check_eq(1, CNC_Help_Record_Get()->BaseScrollMapCalls,
			"the base scroll is called");
		check_eq(7, rdistance, "the distance passes through");
		p.compare("Scroll_Map dry");

		p.inputs(0, 0, 8, 1);
		distance = 9;
		p.cpp->Scroll_Map(DIR_N, distance, true);
		rdistance = 9;
		cnc_help_scroll_map(p.rust, 0, &rdistance, 1);
		check_eq(0, p.cpp->Text, "a real scroll resets the text");
		p.compare("Scroll_Map real");

		p.inputs(0, 0, 8, 1);
		p.cpp->TacticalCoord = 0x00010002;
		cnc_help_set_tactical_coord(p.rust, 0x00010002);
		p.cpp->Help_Text(100, 10, 20, 5, false);
		cnc_help_help_text(p.rust, 100, 10, 20, 5, 0);
		p.cpp->Set_Tactical_Position(0x00030004);
		cnc_help_set_tactical_position(p.rust, 0x00030004);
		check_eq(0, p.cpp->Text, "a new tactical position resets the text");
		check_eq(1, CNC_Help_Record_Get()->BaseSetTacticalCalls,
			"the base position is called");
		p.compare("Set_Tactical_Position");

		p.inputs(0, 0, 8, 1);
		p.cpp->Help_Text(100, 10, 20, 5, false);
		cnc_help_help_text(p.rust, 100, 10, 20, 5, 0);
		p.cpp->Init_Clear();
		cnc_help_init_clear(p.rust);
		check_eq(100, p.cpp->Text, "Init_Clear's Set_Text(TXT_NONE) leaves Text");
		p.compare("Init_Clear");
	}

	printf("all ok: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
