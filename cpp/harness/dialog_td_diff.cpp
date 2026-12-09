// Differential harness for the Tiberian Dawn dialog helpers
// (`TIBERIANDAWN/DIALOG.CPP`). The C++ side is the shipped unit over
// `dialogstub.h`; the Rust side is `rust/cnc_dialog_td`.
#include "dialogstub.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

struct BoxCall { int x1, y1, x2, y2, color; };
struct TextCall { char text[64]; unsigned x, y; int fore, back; };
struct HideCall { int x1, y1, x2, y2; };
struct TextureCall { int shape_num, x, y, w, h; };

struct CNC_Dialog_Record {
	BoxCall Fill[64]; int FillCalls;
	BoxCall DrawRect[64]; int DrawRectCalls;
	BoxCall DrawLine[64]; int DrawLineCalls;
	BoxCall PutPixel[64]; int PutPixelCalls;
	TextCall Print[32]; int PrintCalls;
	int LogicPageCalls;
	HideCall Hide[16]; int HideCalls;
	int ShowMouseCalls;
	char RetrieveName[64]; int RetrieveCalls;
	TextureCall Texture[16]; int TextureCalls;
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
	RustTextCall Print[32]; int32_t PrintCalls;
	int32_t LogicPageCalls;
	HideCall Hide[16]; int32_t HideCalls;
	int32_t ShowMouseCalls;
	unsigned char RetrieveName[64]; int32_t RetrieveCalls;
	TextureCall Texture[16]; int32_t TextureCalls;
	int32_t SetFontCalls, SetFontPaletteCalls;
	unsigned char FontPalette[16];
};

extern "C" {
void cnc_dialog_td_reset(void);
const RustDialogRecord *cnc_dialog_td_record(void);
void cnc_dialog_td_set_window(int, int, int, int, int);
void cnc_dialog_td_set_logic_page(int);
void cnc_dialog_td_set_font_metrics(int, int, int);
void cnc_dialog_td_set_in_main_loop(int);
void cnc_draw_box_td(int, int, int, int, unsigned char, int);
void cnc_dialog_td_box(int, int, int, int);
void cnc_window_box_td(unsigned char, unsigned char);
void cnc_simple_text_print_td(const char *, unsigned, unsigned, unsigned, unsigned, unsigned short);
void cnc_fancy_text_str_int_td(const char *, unsigned, unsigned, unsigned, unsigned, unsigned short, long long);
void cnc_clip_text_print_td(const char *, unsigned, unsigned, unsigned, unsigned, unsigned short, unsigned, const int *);
int cnc_format_window_string_td(char *, int, int *, int *);
}

void Dialog_Box(int, int, int, int);
void Draw_Box(int, int, int, int, BoxStyleEnum, bool);
void Window_Box(WindowNumberType, BoxStyleEnum);
void Simple_Text_Print(char const *, unsigned, unsigned, unsigned, unsigned, TextPrintType);
void Fancy_Text_Print(char const *, unsigned, unsigned, unsigned, unsigned, TextPrintType, ...);
void Conquer_Clip_Text_Print(char const *, unsigned, unsigned, unsigned, unsigned, TextPrintType, unsigned, int const *);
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
	InMainLoop = false;
	FontHeight = 10;
	FontXSpacing = 0;
	FontYSpacing = 0;
	cnc_dialog_td_reset();
	cnc_dialog_td_set_logic_page(1);
	cnc_dialog_td_set_font_metrics(10, 0, 0);
	cnc_dialog_td_set_in_main_loop(0);
}

static void same(const char *where)
{
	CNC_Dialog_Record *a = CNC_Dialog_Rec_Get();
	const RustDialogRecord *b = cnc_dialog_td_record();
	bool ok = a->FillCalls == b->FillCalls && a->DrawRectCalls == b->DrawRectCalls
		&& a->DrawLineCalls == b->DrawLineCalls && a->PutPixelCalls == b->PutPixelCalls
		&& a->PrintCalls == b->PrintCalls && a->LogicPageCalls == b->LogicPageCalls
		&& a->HideCalls == b->HideCalls && a->ShowMouseCalls == b->ShowMouseCalls
		&& a->RetrieveCalls == b->RetrieveCalls && a->TextureCalls == b->TextureCalls
		&& a->SetFontCalls == b->SetFontCalls
		&& a->SetFontPaletteCalls == b->SetFontPaletteCalls
		&& memcmp(a->Fill, b->Fill, sizeof(a->Fill)) == 0
		&& memcmp(a->DrawLine, b->DrawLine, sizeof(a->DrawLine)) == 0
		&& memcmp(a->Print, b->Print, sizeof(a->Print)) == 0
		&& memcmp(a->Texture, b->Texture, sizeof(a->Texture)) == 0;
	check(ok, where);
}

int main(void)
{
	reset();
	Dialog_Box(10, 20, 100, 50);
	cnc_dialog_td_box(10, 20, 100, 50);
	same("dialog box");
	check(CNC_Dialog_Rec_Get()->DrawRectCalls == 1, "one border rect");
	check(CNC_Dialog_Rec_Get()->DrawRect[0].x2 == 108, "border x2");
	check(CNC_Dialog_Rec_Get()->FillCalls == 1, "BLACK fill");

	reset();
	Draw_Box(0, 0, 10, 10, BOXSTYLE_GREEN_DIS_DOWN, true);
	cnc_draw_box_td(0, 0, 10, 10, BOXSTYLE_GREEN_DIS_DOWN, 1);
	same("draw box disabled");
	check(CNC_Dialog_Rec_Get()->Fill[0].color == DKGREY, "DKGREY fill");

	reset();
	Draw_Box(0, 0, 10, 10, BOXSTYLE_GREEN_DOWN, true);
	cnc_draw_box_td(0, 0, 10, 10, BOXSTYLE_GREEN_DOWN, 1);
	same("draw box green down");
	check(CNC_Dialog_Rec_Get()->TextureCalls == 1, "green texture");
	check(strcmp(CNC_Dialog_Rec_Get()->RetrieveName, "BTEXTURE.SHP") == 0, "texture name");

	reset();
	WindowList[0][WINDOWX] = 2;
	WindowList[0][WINDOWY] = 3;
	WindowList[0][WINDOWWIDTH] = 4;
	WindowList[0][WINDOWHEIGHT] = 5;
	cnc_dialog_td_set_window(0, 2, 3, 4, 5);
	Window_Box((WindowNumberType)0, BOXSTYLE_GREEN_BORDER);
	cnc_window_box_td(0, BOXSTYLE_GREEN_BORDER);
	same("window box");
	check(CNC_Dialog_Rec_Get()->Hide[0].x1 == 16, "window <<3");
	check(CNC_Dialog_Rec_Get()->Hide[0].x2 == 48, "hide right");

	reset();
	Simple_Text_Print("AB", 100, 50, 0, 0, TPF_CENTER);
	cnc_simple_text_print_td("AB", 100, 50, 0, 0, TPF_CENTER);
	same("simple text");
	check(CNC_Dialog_Rec_Get()->Print[0].x == 94, "centred x");

	reset();
	Fancy_Text_Print((char const *)"n=%d", 0, 0, 0, 0, 0, 42);
	cnc_fancy_text_str_int_td("n=%d", 0, 0, 0, 0, 0, 42);
	same("fancy text");
	check(strcmp(CNC_Dialog_Rec_Get()->Print[0].text, "n=42") == 0, "formatted");

	reset();
	int tabs[2] = {0, 50};
	Conquer_Clip_Text_Print("AA\tBB", 0, 0, 0, 0, 0, 200, tabs);
	cnc_clip_text_print_td("AA\tBB", 0, 0, 0, 0, 0, 200, tabs);
	same("clip text");
	check(CNC_Dialog_Rec_Get()->PrintCalls == 2, "two blocks");

	reset();
	char cppbuf[64] = "a b";
	char rustbuf[64] = "a b";
	int cw = 0, ch = 0, rw = 0, rh = 0;
	int lines = Format_Window_String(cppbuf, 12, cw, ch);
	int rlines = cnc_format_window_string_td(rustbuf, 12, &rw, &rh);
	check(lines == rlines && cw == rw && ch == rh, "format parity");
	check(strcmp(cppbuf, rustbuf) == 0, "format mutation");
	check(lines == 2 && cw == 6 && ch == 20, "format values");

	printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
