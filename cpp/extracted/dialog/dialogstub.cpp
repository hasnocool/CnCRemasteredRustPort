// The recorder TU for the `REDALERT/DIALOG.CPP` closure.
//
// This is the C++ side of the differential harness. It defines the display
// state the stub header declares and records every graphics, text, shape and
// mouse call the dialog makes. The Rust crate mirrors these recorders in
// `rust/cnc_dialog/src/lib.rs`.
#include "dialogstub.h"

#include <string.h>

struct CNC_Dialog_Box {
	int x1;
	int y1;
	int x2;
	int y2;
	int color;
};

struct CNC_Dialog_Text {
	char text[64];
	unsigned x;
	unsigned y;
	int fore;
	int back;
};

struct CNC_Dialog_Blit {
	int x1;
	int y1;
	int x2;
	int y2;
	int w;
	int h;
	int has_source;
};

struct CNC_Dialog_Hide {
	int x1;
	int y1;
	int x2;
	int y2;
};

struct CNC_Dialog_Shape {
	int shape_num;
	int x;
	int y;
	int window;
	int flags;
};

struct CNC_Dialog_Record {
	struct CNC_Dialog_Box Fill[64];
	int FillCalls;
	struct CNC_Dialog_Box DrawRect[64];
	int DrawRectCalls;
	struct CNC_Dialog_Box DrawLine[64];
	int DrawLineCalls;
	struct CNC_Dialog_Box PutPixel[64];
	int PutPixelCalls;
	struct CNC_Dialog_Text Print[32];
	int PrintCalls;
	struct CNC_Dialog_Blit Blit[32];
	int BlitCalls;
	int LogicPageCalls;
	struct CNC_Dialog_Hide Hide[16];
	int HideCalls;
	int ShowMouseCalls;
	char RetrieveName[64];
	int RetrieveCalls;
	struct CNC_Dialog_Shape Shape[32];
	int ShapeCalls;
	int DrawMouseCalls;
	int EraseMouseCalls;
	int SetFontCalls;
	int SetFontPaletteCalls;
	unsigned char FontPalette[16];
};

extern "C" {
struct CNC_Dialog_Record CNC_Dialog_Rec;
}

int WindowList[9][9];

GraphicViewPortClass SeenBuff = { 640, 400 };
GraphicViewPortClass HidPage = { 640, 400 };
GraphicViewPortClass * LogicPage = &SeenBuff;
static WWMouseClass WWMouseObject;
WWMouseClass * WWMouse = &WWMouseObject;
RemapControlType ColorRemaps[PCOLOR_COUNT];
bool Debug_Map = false;

int FontXSpacing = 0;
int FontYSpacing = 0;
char FontHeight = 10;
static int FontToken[12];
void const * FontPtr = &FontToken[0];
void const * ScoreFontPtr = &FontToken[1];
void const * Metal12FontPtr = &FontToken[2];
void const * MapFontPtr = &FontToken[3];
void const * VCRFontPtr = &FontToken[4];
void const * GradFont6Ptr = &FontToken[5];
void const * Font3Ptr = &FontToken[6];
void const * Font6Ptr = &FontToken[7];
void const * Font8Ptr = &FontToken[8];
void const * FontLEDPtr = &FontToken[9];
void const * TypeFontPtr = &FontToken[10];
void const * EditorFont = &FontToken[11];

static void copy_name(char * dest, char const * source)
{
	size_t i = 0;
	if (source != NULL) {
		while (source[i] != '\0' && i < 63) {
			dest[i] = source[i];
			i++;
		}
	}
	dest[i] = '\0';
}

extern "C" void CNC_Record_FillRect(int x1, int y1, int x2, int y2, int color)
{
	if (CNC_Dialog_Rec.FillCalls < 64) {
		struct CNC_Dialog_Box * call = &CNC_Dialog_Rec.Fill[CNC_Dialog_Rec.FillCalls];
		call->x1 = x1; call->y1 = y1; call->x2 = x2; call->y2 = y2; call->color = color;
	}
	CNC_Dialog_Rec.FillCalls++;
}

extern "C" void CNC_Record_DrawRect(int x1, int y1, int x2, int y2, int color)
{
	if (CNC_Dialog_Rec.DrawRectCalls < 64) {
		struct CNC_Dialog_Box * call = &CNC_Dialog_Rec.DrawRect[CNC_Dialog_Rec.DrawRectCalls];
		call->x1 = x1; call->y1 = y1; call->x2 = x2; call->y2 = y2; call->color = color;
	}
	CNC_Dialog_Rec.DrawRectCalls++;
}

extern "C" void CNC_Record_DrawLine(int x1, int y1, int x2, int y2, int color)
{
	if (CNC_Dialog_Rec.DrawLineCalls < 64) {
		struct CNC_Dialog_Box * call = &CNC_Dialog_Rec.DrawLine[CNC_Dialog_Rec.DrawLineCalls];
		call->x1 = x1; call->y1 = y1; call->x2 = x2; call->y2 = y2; call->color = color;
	}
	CNC_Dialog_Rec.DrawLineCalls++;
}

extern "C" void CNC_Record_PutPixel(int x, int y, int color)
{
	if (CNC_Dialog_Rec.PutPixelCalls < 64) {
		struct CNC_Dialog_Box * call = &CNC_Dialog_Rec.PutPixel[CNC_Dialog_Rec.PutPixelCalls];
		call->x1 = x; call->y1 = y; call->x2 = 0; call->y2 = 0; call->color = color;
	}
	CNC_Dialog_Rec.PutPixelCalls++;
}

extern "C" void CNC_Record_Print(char const * text, unsigned x, unsigned y, int fore, int back)
{
	if (CNC_Dialog_Rec.PrintCalls < 32) {
		struct CNC_Dialog_Text * call = &CNC_Dialog_Rec.Print[CNC_Dialog_Rec.PrintCalls];
		copy_name(call->text, text);
		call->x = x; call->y = y; call->fore = fore; call->back = back;
	}
	CNC_Dialog_Rec.PrintCalls++;
}

extern "C" void CNC_Record_Blit(int x1, int y1, int x2, int y2, int w, int h, int has_source)
{
	if (CNC_Dialog_Rec.BlitCalls < 32) {
		struct CNC_Dialog_Blit * call = &CNC_Dialog_Rec.Blit[CNC_Dialog_Rec.BlitCalls];
		call->x1 = x1; call->y1 = y1; call->x2 = x2; call->y2 = y2;
		call->w = w; call->h = h; call->has_source = has_source;
	}
	CNC_Dialog_Rec.BlitCalls++;
}

extern "C" void CNC_Record_LogicPage(void)
{
	CNC_Dialog_Rec.LogicPageCalls++;
}

extern "C" void CNC_Record_HideMouse(int x1, int y1, int x2, int y2)
{
	if (CNC_Dialog_Rec.HideCalls < 16) {
		struct CNC_Dialog_Hide * call = &CNC_Dialog_Rec.Hide[CNC_Dialog_Rec.HideCalls];
		call->x1 = x1; call->y1 = y1; call->x2 = x2; call->y2 = y2;
	}
	CNC_Dialog_Rec.HideCalls++;
}

extern "C" void CNC_Record_ShowMouse(void)
{
	CNC_Dialog_Rec.ShowMouseCalls++;
}

extern "C" void CNC_Record_Retrieve(char const * name)
{
	copy_name(CNC_Dialog_Rec.RetrieveName, name);
	CNC_Dialog_Rec.RetrieveCalls++;
}

extern "C" void CNC_Record_DrawShape(void const *, int shape_num, int x, int y, int window, int flags)
{
	if (CNC_Dialog_Rec.ShapeCalls < 32) {
		struct CNC_Dialog_Shape * call = &CNC_Dialog_Rec.Shape[CNC_Dialog_Rec.ShapeCalls];
		call->shape_num = shape_num; call->x = x; call->y = y;
		call->window = window; call->flags = flags;
	}
	CNC_Dialog_Rec.ShapeCalls++;
}

extern "C" void CNC_Record_DrawMouse(void)
{
	CNC_Dialog_Rec.DrawMouseCalls++;
}

extern "C" void CNC_Record_EraseMouse(int)
{
	CNC_Dialog_Rec.EraseMouseCalls++;
}

extern "C" void CNC_Record_SetFont(void const *)
{
	CNC_Dialog_Rec.SetFontCalls++;
}

extern "C" void CNC_Record_SetFontPalette(unsigned char const * palette)
{
	memcpy(CNC_Dialog_Rec.FontPalette, palette, 16);
	CNC_Dialog_Rec.SetFontPaletteCalls++;
}

extern "C" void CNC_Dialog_Rec_Reset(void)
{
	memset(&CNC_Dialog_Rec, 0, sizeof(CNC_Dialog_Rec));
	LogicPage = &SeenBuff;
	Debug_Map = false;
}

extern "C" struct CNC_Dialog_Record * CNC_Dialog_Rec_Get(void)
{
	return &CNC_Dialog_Rec;
}
