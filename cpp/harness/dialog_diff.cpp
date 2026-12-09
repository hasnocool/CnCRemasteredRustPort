// Differential harness for the Red Alert dialog helpers
// (`REDALERT/DIALOG.CPP`). The C++ side is the shipped unit over
// `dialogstub.h`; the Rust side is `rust/cnc_dialog`. Both are driven with the
// same page/window/font state and every recorder field is compared.
#include "dialogstub.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

struct BoxCall { int x1, y1, x2, y2, color; };
struct TextCall { char text[64]; unsigned x, y; int fore, back; };
struct BlitCall { int x1, y1, x2, y2, w, h, has_source; };
struct HideCall { int x1, y1, x2, y2; };
struct ShapeCall { int shape_num, x, y, window, flags; };

struct CNC_Dialog_Record {
	BoxCall Fill[64]; int FillCalls;
	BoxCall DrawRect[64]; int DrawRectCalls;
	BoxCall DrawLine[64]; int DrawLineCalls;
	BoxCall PutPixel[64]; int PutPixelCalls;
	TextCall Print[32]; int PrintCalls;
	BlitCall Blit[32]; int BlitCalls;
	int LogicPageCalls;
	HideCall Hide[16]; int HideCalls;
	int ShowMouseCalls;
	char RetrieveName[64]; int RetrieveCalls;
	ShapeCall Shape[32]; int ShapeCalls;
	int DrawMouseCalls, EraseMouseCalls;
	int SetFontCalls, SetFontPaletteCalls;
	unsigned char FontPalette[16];
};

extern "C" {
extern struct CNC_Dialog_Record CNC_Dialog_Rec;
struct CNC_Dialog_Record *CNC_Dialog_Rec_Get(void);
void CNC_Dialog_Rec_Reset(void);
}

struct RustTextCall { unsigned char text[64]; uint32_t x, y; int32_t fore, back; };

struct RustDialogRecord {
	BoxCall Fill[64]; int32_t FillCalls;
	BoxCall DrawRect[64]; int32_t DrawRectCalls;
	BoxCall DrawLine[64]; int32_t DrawLineCalls;
	BoxCall PutPixel[64]; int32_t PutPixelCalls;
	RustTextCall Print[32];
	int32_t PrintCalls;
	BlitCall Blit[32]; int32_t BlitCalls;
	int32_t LogicPageCalls;
	HideCall Hide[16]; int32_t HideCalls;
	int32_t ShowMouseCalls;
	unsigned char RetrieveName[64]; int32_t RetrieveCalls;
	ShapeCall Shape[32]; int32_t ShapeCalls;
	int32_t DrawMouseCalls, EraseMouseCalls;
	int32_t SetFontCalls, SetFontPaletteCalls;
	unsigned char FontPalette[16];
};

extern "C" {
void cnc_dialog_reset(void);
const RustDialogRecord *cnc_dialog_record(void);
void cnc_dialog_set_window(int, int, int, int, int);
void cnc_dialog_set_logic_page(int);
void cnc_dialog_set_font_metrics(int, int, int);
void cnc_dialog_set_debug_map(int);
void cnc_draw_box(int, int, int, int, unsigned char, int);
void cnc_dialog_box(int, int, int, int);
void cnc_window_box(unsigned char, unsigned char);
void cnc_simple_text_print(const char *, unsigned, unsigned, RemapControlType *, unsigned, unsigned short);
void cnc_fancy_text_str_int(const char *, unsigned, unsigned, RemapControlType *, unsigned, unsigned short, long long);
void cnc_clip_text_print(const char *, unsigned, unsigned, RemapControlType *, unsigned, unsigned short, int, const int *);
const unsigned char *cnc_font_palette(int);
int cnc_format_window_string(char *, int, int *, int *);
}

// The shipped definitions in `dialog.cpp`.
void Dialog_Box(int, int, int, int);
void Draw_Box(int, int, int, int, BoxStyleEnum, bool);
void Window_Box(WindowNumberType, BoxStyleEnum);
void Simple_Text_Print(char const *, unsigned, unsigned, RemapControlType *, unsigned, TextPrintType);
void Fancy_Text_Print(char const *, unsigned, unsigned, RemapControlType *, unsigned, TextPrintType, ...);
void Conquer_Clip_Text_Print(char const *, unsigned, unsigned, RemapControlType *, unsigned, TextPrintType, int, int const *);
unsigned char *Font_Palette(int);
int Format_Window_String(char *, int, int &, int &);

static int checks = 0;
static int failures = 0;

static void check(bool ok, const char *what)
{
	checks++;
	if (!ok) { failures++; printf("FAIL: %s\n", what); }
}

static void reset(void)
{
	CNC_Dialog_Rec_Reset();
	LogicPage = &SeenBuff;
	Debug_Map = false;
	FontHeight = 10;
	FontXSpacing = 0;
	FontYSpacing = 0;
	cnc_dialog_reset();
	cnc_dialog_set_logic_page(1);
	cnc_dialog_set_font_metrics(10, 0, 0);
	cnc_dialog_set_debug_map(0);
}

static void same(const char *where)
{
	CNC_Dialog_Record *a = CNC_Dialog_Rec_Get();
	const RustDialogRecord *b = cnc_dialog_record();
	bool ok = a->FillCalls == b->FillCalls && a->DrawRectCalls == b->DrawRectCalls
		&& a->DrawLineCalls == b->DrawLineCalls && a->PutPixelCalls == b->PutPixelCalls
		&& a->PrintCalls == b->PrintCalls && a->BlitCalls == b->BlitCalls
		&& a->LogicPageCalls == b->LogicPageCalls && a->HideCalls == b->HideCalls
		&& a->ShowMouseCalls == b->ShowMouseCalls && a->RetrieveCalls == b->RetrieveCalls
		&& a->ShapeCalls == b->ShapeCalls && a->DrawMouseCalls == b->DrawMouseCalls
		&& a->EraseMouseCalls == b->EraseMouseCalls && a->SetFontCalls == b->SetFontCalls
		&& a->SetFontPaletteCalls == b->SetFontPaletteCalls
		&& memcmp(a->Fill, b->Fill, sizeof(a->Fill)) == 0
		&& memcmp(a->DrawLine, b->DrawLine, sizeof(a->DrawLine)) == 0
		&& memcmp(a->Print, b->Print, sizeof(a->Print)) == 0
		&& memcmp(a->Blit, b->Blit, sizeof(a->Blit)) == 0
		&& memcmp(a->FontPalette, b->FontPalette, 16) == 0;
	check(ok, where);
}

int main(void)
{
	reset();
	Draw_Box(10, 20, 100, 50, BOXSTYLE_DOWN, true);
	cnc_draw_box(10, 20, 100, 50, BOXSTYLE_DOWN, 1);
	same("draw box down");
	check(CNC_Dialog_Rec_Get()->Fill[0].x2 == 109, "fill x2");
	check(CNC_Dialog_Rec_Get()->DrawLineCalls == 4, "four lines");
	check(CNC_Dialog_Rec_Get()->PutPixelCalls == 2, "two corners");

	reset();
	Draw_Box(0, 0, 10, 10, BOXSTYLE_DIS_DOWN, true);
	cnc_draw_box(0, 0, 10, 10, BOXSTYLE_DIS_DOWN, 1);
	same("draw box disabled");
	check(CNC_Dialog_Rec_Get()->Fill[0].color == DKGREY, "DKGREY fill");

	reset();
	Draw_Box(0, 0, 10, 10, BOXSTYLE_BORDER, false);
	cnc_draw_box(0, 0, 10, 10, BOXSTYLE_BORDER, 0);
	same("draw box border");
	check(CNC_Dialog_Rec_Get()->DrawRect[0].x2 == 8, "inset rect");

	reset();
	WindowList[WINDOW_PARTIAL][WINDOWX] = 2;
	WindowList[WINDOW_PARTIAL][WINDOWY] = 3;
	WindowList[WINDOW_PARTIAL][WINDOWWIDTH] = 4;
	WindowList[WINDOW_PARTIAL][WINDOWHEIGHT] = 5;
	cnc_dialog_set_window(WINDOW_PARTIAL, 2, 3, 4, 5);
	Window_Box(WINDOW_PARTIAL, BOXSTYLE_BORDER);
	cnc_window_box(WINDOW_PARTIAL, BOXSTYLE_BORDER);
	same("window box");
	check(CNC_Dialog_Rec_Get()->HideCalls == 1, "hide mouse");

	reset();
	Dialog_Box(0, 0, 200, 100);
	cnc_dialog_box(0, 0, 200, 100);
	same("dialog box");
	check(CNC_Dialog_Rec_Get()->RetrieveCalls == 7, "seven shapes");
	check(strcmp(CNC_Dialog_Rec_Get()->RetrieveName, "DD-CRNR.SHP") == 0, "last shape");
	check(CNC_Dialog_Rec_Get()->Blit[0].w == 200, "blit width");

	reset();
	Simple_Text_Print("AB", 100, 50, NULL, 0, TPF_6PT_GRAD|TPF_CENTER|TPF_NOSHADOW);
	cnc_simple_text_print("AB", 100, 50, NULL, 0, TPF_6PT_GRAD|TPF_CENTER|TPF_NOSHADOW);
	same("simple text");
	check(CNC_Dialog_Rec_Get()->Print[0].x == 94, "centred x");
	check(strcmp(CNC_Dialog_Rec_Get()->Print[0].text, "AB") == 0, "text");

	reset();
	Fancy_Text_Print((char const *)"n=%d", 0, 0, NULL, 0, 0, 42);
	cnc_fancy_text_str_int("n=%d", 0, 0, NULL, 0, 0, 42);
	same("fancy text");
	check(strcmp(CNC_Dialog_Rec_Get()->Print[0].text, "n=42") == 0, "formatted");

	reset();
	int tabs[2] = {0, 50};
	Conquer_Clip_Text_Print("AA\tBB", 0, 0, NULL, 0, 0, 200, tabs);
	cnc_clip_text_print("AA\tBB", 0, 0, NULL, 0, 0, 200, tabs);
	same("clip text");
	check(CNC_Dialog_Rec_Get()->PrintCalls == 2, "two blocks");
	check(CNC_Dialog_Rec_Get()->Print[1].x == 50, "tab stop");

	reset();
	char cppbuf[64] = "a b";
	char rustbuf[64] = "a b";
	int cw = 0, ch = 0, rw = 0, rh = 0;
	int lines = Format_Window_String(cppbuf, 12, cw, ch);
	int rlines = cnc_format_window_string(rustbuf, 12, &rw, &rh);
	check(lines == rlines && cw == rw && ch == rh, "format parity");
	check(strcmp(cppbuf, rustbuf) == 0, "format mutation");
	check(lines == 2 && cw == 6 && ch == 20, "format values");

	unsigned char const *pal = Font_Palette(7);
	const unsigned char *rpal = cnc_font_palette(7);
	check(memcmp(pal, rpal, 16) == 0, "font palette");
	check(pal[11] == 7 && rpal[15] == 7, "palette tail");

	printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
