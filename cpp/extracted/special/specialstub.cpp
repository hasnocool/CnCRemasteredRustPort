// The behaviour the Red Alert password/difficulty dialogs' closure carries --
// scripts and recorders, not a screen.
//
// `REDALERT/SPECIAL.CPP`'s live unit is `SpecialClass::Init`,
// `PWEditClass::Draw_Text`, `Fetch_Password` and `Fetch_Difficulty`.
// Everything those call that is not their own arithmetic lives here (C++ side)
// or in `rust/cnc_special/src/lib.rs` (Rust side), so the differential harness
// can compare both without a display, a font or a disk:
//
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the font metrics the edit/button measurements consume and the
//     `Format_Window_String` wrapper;
//   * the window and display layer, recorded rather than painted;
//   * the `FontPtr == GradFont6Ptr` switch, so both `PWEditClass::Draw_Text`
//     branches are reachable.
//
// The record layout is repeated verbatim in `specialstub.h` and in the crate's
// `#[repr(C)]` record.
#include "special.h"

// --- the recorded event stream ---------------------------------------------

static CNC_Special_Record Record;

void CNC_Special_Push(int kind, int a, int b, int c, int d, int e, int f,
	int g, int h, void const *data, int length)
{
	int i = Record.Count;
	if (i < 1024) {
		CNC_Special_Event *event = &Record.Event[i];
		event->Kind = kind;
		event->A = a;
		event->B = b;
		event->C = c;
		event->D = d;
		event->E = e;
		event->F = f;
		event->G = g;
		event->H = h;
		if (length < 0) length = 0;
		if (length > 192) length = 192;
		if (data && length) {
			memcpy(event->Text, data, (size_t)length);
		}
		event->TextLength = length;
	}
	Record.Count++;
}

extern "C" const CNC_Special_Record *CNC_Special_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Special_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

// --- the scripted inputs ---------------------------------------------------

#define CNC_INPUT_LIMIT 32

static int InputKeys[CNC_INPUT_LIMIT];
static int InputCount;
static int InputHead;
static int FontHeightValue = 8;
static int FontYSpacingValue = 2;
static int FontXSpacingValue = 1;
static int GradFont = 0;
static int FineDifficulty = 0;

void CNC_Input_Clear(void)
{
	InputCount = 0;
	InputHead = 0;
}

void CNC_Input_Add(int key)
{
	if (InputCount < CNC_INPUT_LIMIT) {
		InputKeys[InputCount++] = key;
	}
}

void CNC_Font_Metrics_Set(int height, int yspacing, int xspacing)
{
	FontHeightValue = height;
	FontYSpacingValue = yspacing;
	FontXSpacingValue = xspacing;
}

void CNC_Grad_Font_Set(int value)
{
	GradFont = value;
}

void CNC_Fine_Difficulty_Set(int value)
{
	FineDifficulty = value;
}

void CNC_Surfaces_Restored_Set(int value)
{
	AllSurfaces.SurfacesRestored = value;
}

extern "C" void CNC_Special_Reset(void)
{
	CNC_Special_Record_Reset();
	CNC_Input_Clear();
	FontHeightValue = 8;
	FontYSpacingValue = 2;
	FontXSpacingValue = 1;
	GradFont = 0;
	FineDifficulty = 0;
	FontPtr = 0;
	GradFont6Ptr = 0;
	SeenBuff.Width = 640;
	SeenBuff.Height = 400;
	LogicPage = &SeenBuff;
	AllSurfaces.SurfacesRestored = 0;
	memset(&CNC_ColorScheme, 0, sizeof(CNC_ColorScheme));
	memset(ColorRemaps, 0, sizeof(ColorRemaps));
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead < InputCount) {
		KeyNumType key = InputKeys[InputHead++];
		if (key == CNC_RESTORE_SURFACES_KEY) {
			AllSurfaces.SurfacesRestored = TRUE;
			return(KN_NONE);
		}
		return(key);
	}
	return(KN_NONE);
}

int CNC_Special_Font_Height(void)
{
	return(FontHeightValue);
}

int CNC_Special_Font_YSpacing(void)
{
	return(FontYSpacingValue);
}

int CNC_Special_Font_XSpacing(void)
{
	return(FontXSpacingValue);
}

int CNC_Special_Grad_Font(void)
{
	return(GradFont);
}

int CNC_Special_Fine_Difficulty(void)
{
	return(FineDifficulty);
}

int String_Pixel_Width(char const *text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

int Char_Pixel_Width(char)
{
	return(6);
}

// `FUNCTION.H`'s text lookup, supplied as stable per-call buffers.
char const * Text_String(int text)
{
	static char Buffers[16][64];
	static int Next;
	char *buffer = Buffers[Next++ % 16];
	int length = 0;

	switch (text) {
		case TXT_OK: strcpy(buffer, "OK"); break;
		case TXT_CANCEL: strcpy(buffer, "Cancel"); break;
		case TXT_EASY: strcpy(buffer, "Easy"); break;
		case TXT_HARD: strcpy(buffer, "Hard"); break;
		case TXT_NORMAL: strcpy(buffer, "Normal"); break;
		case TXT_DIFFICULTY: strcpy(buffer, "Select a difficulty level."); break;
		default: sprintf(buffer, "text%d", text); break;
	}
	length = (int)strlen(buffer);
	CNC_Special_Push(CNC_EV_TEXT_STRING, text, length, 0, 0, 0, 0, 0, 0,
		buffer, length + 1);
	return(buffer);
}

/* A deterministic line wrapper: split at `maxlinelen` characters, width is the
** longest line in pixels, height is the line count times the font line. This
** is the closure seam, not the shipped `PROFILE.CPP` scanner. */
void Format_Window_String(char *string, int maxlinelen, int &width, int &height)
{
	int length = string ? (int)strlen(string) : 0;
	int lines = 1;
	int longest = 0;
	int current = 0;

	for (int i = 0; i < length; i++) {
		if (string[i] == '\n') {
			if (current > longest) longest = current;
			current = 0;
			lines++;
			continue;
		}
		current++;
		if (current > maxlinelen) {
			if (current - 1 > longest) longest = current - 1;
			current = 0;
			lines++;
		}
	}
	if (current > longest) longest = current;

	width = longest * 6;
	height = lines * (FontHeightValue + FontYSpacingValue);
	CNC_Special_Push(CNC_EV_FORMAT, maxlinelen, width, height, lines, 0, 0, 0,
		0, string, string ? length : 0);
}

void CNC_Special_Init_Result(int out[12])
{
	SpecialClass special;
	special.Init();
	out[0] = special.IsShadowGrow;
	out[1] = special.IsSpeedBuild;
	out[2] = special.IsFromInstall;
	out[3] = special.IsCaptureTheFlag;
	out[4] = special.IsInert;
	out[5] = special.IsThreePoint;
	out[6] = special.IsTGrowth;
	out[7] = special.IsTSpread;
	out[8] = special.UseMCVDeploy;
	out[9] = special.IsMCVDeploy;
	out[10] = special.IsEarlyWin;
	out[11] = special.ModernBalance;
	CNC_Special_Push(CNC_EV_INIT, out[0], out[1], out[2], out[3], out[4],
		out[5], out[6], out[7], NULL, 0);
}

// --- the display and window layer -----------------------------------------

GraphicViewPortClass SeenBuff = {640, 400};
GraphicViewPortClass *LogicPage = &SeenBuff;
RemapControlType CNC_ColorScheme;
RemapControlType ColorRemaps[PCOLOR_COUNT];
void const *FontPtr;
void const *GradFont6Ptr;
int FontHeight = 8;
int FontYSpacing = 2;
int FontXSpacing = 1;
SurfaceMonitorClass AllSurfaces;
RuleClass Rule;

void Set_Logic_Page(GraphicViewPortClass &ptr)
{
	LogicPage = &ptr;
	CNC_Special_Push(CNC_EV_WINDOW, 5, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Special_Push(CNC_EV_WINDOW, 3, x, y, w, h, 0, 0, 0, NULL, 0);
}

void Draw_Caption(int text, int x, int y, int w)
{
	CNC_Special_Push(CNC_EV_WINDOW, 4, text, x, y, w, 0, 0, 0, NULL, 0);
}

void Call_Back(void)
{
	CNC_Special_Push(CNC_EV_WINDOW, 8, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Hide_Mouse(void)
{
	CNC_Special_Push(CNC_EV_WINDOW, 1, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Show_Mouse(void)
{
	CNC_Special_Push(CNC_EV_WINDOW, 2, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	CNC_Special_Push(CNC_EV_WINDOW, 9, x1, y1, x2, y2, 0, 0, 0, NULL, 0);
}

void Conditional_Show_Mouse(void)
{
	CNC_Special_Push(CNC_EV_WINDOW, 10, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, bool decorative)
{
	CNC_Special_Push(CNC_EV_WINDOW, 11, x, y, w, h, (int)style,
		decorative ? 1 : 0, 0, NULL, 0);
}

void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag, ...)
{
	(void)fore;
	CNC_Special_Push(CNC_EV_PRINT, (int)x, (int)y, (int)back, (int)flag, -1,
		0, 0, 0, text, text ? (int)strlen(text) : 0);
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType *fore,
	unsigned back, TextPrintType flag, ...)
{
	(void)fore;
	char const *string = Text_String(text);
	CNC_Special_Push(CNC_EV_PRINT, (int)x, (int)y, (int)back, (int)flag, text,
		0, 0, 0, string, string ? (int)strlen(string) : 0);
}

void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag, int width,
	int const *tabs)
{
	(void)fore;
	(void)tabs;
	CNC_Special_Push(CNC_EV_PRINT, (int)x, (int)y, (int)back, (int)flag,
		width, 0, 0, 0, text, text ? (int)strlen(text) : 0);
}
