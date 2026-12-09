// The behaviour the message box's closure carries -- recorders, not a screen.
//
// `REDALERT/MSGBOX.CPP` is the dialog's arithmetic: the button geometry from
// the string metrics and the `RESFACTOR` 2, the window centring, the gadget
// list it builds, the `KN_LEFT`/`KN_RIGHT`/`KN_ESC`/`KN_RETURN` switch, the
// `Extract_Gadget` button toggles and the redraw pass. Everything it calls
// that is not that arithmetic lives here (C++ side) or in `rust/cnc_msgbox`
// (Rust side), so the differential harness can compare both without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/msgbox_diff.cpp` and
// `rust/cnc_msgbox/src/lib.rs`.
#include "msgbox.h"

/* `EXTERNS.H`'s display pages and key source. */
GraphicBufferClass SeenBuff;
GraphicBufferClass VisiblePage;
SurfaceMonitorClass AllSurfaces;
static KeyboardClass TheKeyboard;
KeyboardClass * Keyboard = &TheKeyboard;

/* `GADGET.CPP`'s gadget statics and `GADGET.H:245`'s scheme. */
GadgetClass * GadgetClass::StuckOn = 0;
static RemapControlType Scheme;
RemapControlType * GadgetClass::ColorScheme = &Scheme;

void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

void CNC_Gauge_Color_Set(int bright)
{
	Scheme.Bright = (unsigned char)bright;
}

/* The fixed metric shims: 6 pixels per character, an 8 pixel font with 2
** pixels of vertical spacing. */
int FontHeight = 8;
int FontYSpacing = 2;
int FontXSpacing = 1;

int String_Pixel_Width(char const * text)
{
	return (text ? (int)(6 * strlen(text)) : 0);
}

/* The record of everything the closure was asked to do. */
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

static CNC_MsgBox_Record Record;
static int InputQueue[16];
static int InputHead;
static int InputTail;

GraphicBufferClass::GraphicBufferClass(int width, int height, void * buffer)
{
	(void)width;
	(void)height;
	(void)buffer;
}

int GraphicBufferClass::Get_Width(void)
{
	return (640);
}

int GraphicBufferClass::Get_Height(void)
{
	return (400);
}

void GraphicBufferClass::Blit(GraphicBufferClass & dest)
{
	int i = Record.BlitCalls;
	if (i < 4) {
		Record.BlitFrom[i] = (this == &SeenBuff) ? 1
			: (this == &VisiblePage) ? 2 : 0;
		Record.BlitTo[i] = (&dest == &SeenBuff) ? 1
			: (&dest == &VisiblePage) ? 2 : 0;
	}
	Record.BlitCalls++;
}

void GraphicBufferClass::To_Buffer(int x, int y, int w, int h, void * buffer,
	int)
{
	if (Record.BufferSaveCalls == 0) {
		Record.BufferSaveX = x;
		Record.BufferSaveY = y;
		Record.BufferSaveW = w;
		Record.BufferSaveH = h;
	}
	(void)buffer;
	Record.BufferSaveCalls++;
}

int GraphicBufferClass::Lock(void)
{
	return (TRUE);
}

void GraphicBufferClass::Unlock(void)
{
}

void Buffer_To_Page(int x, int y, int w, int h, void * buffer,
	GraphicBufferClass *)
{
	if (Record.BufferRestoreCalls == 0) {
		Record.BufferRestoreX = x;
		Record.BufferRestoreY = y;
		Record.BufferRestoreW = w;
		Record.BufferRestoreH = h;
	}
	(void)buffer;
	Record.BufferRestoreCalls++;
}

void Set_Logic_Page(GraphicBufferClass &)
{
	Record.LogicPageSets++;
}

void Dialog_Box(int x, int y, int w, int h)
{
	if (Record.BoxCalls == 0) {
		Record.BoxX = x;
		Record.BoxY = y;
		Record.BoxW = w;
		Record.BoxH = h;
	}
	Record.BoxCalls++;
}

void Draw_Caption(int id, int x, int y, int w)
{
	if (Record.CaptionCalls == 0) {
		Record.CaptionID = id;
		Record.CaptionX = x;
		Record.CaptionY = y;
		Record.CaptionW = w;
	}
	Record.CaptionCalls++;
}

void Fancy_Text_Print(char const *, int x, int y, RemapControlType *,
	int, TextPrintType)
{
	if (Record.TextPrintCalls < 4) {
		Record.TextPrintWhich[Record.TextPrintCalls] = 0;
		Record.TextPrintX[Record.TextPrintCalls] = x;
		Record.TextPrintY[Record.TextPrintCalls] = y;
	}
	Record.TextPrintCalls++;
}

/* The fixed line-wrap fixture: 6 pixels per character, 11 pixels per line,
** one line. The dialog consumes both the returned line count and the size. */
int Format_Window_String(char * text, int maxw, int & w, int & h)
{
	int len = 0;
	while (text && text[len]) {
		len++;
	}
	w = len * 6;
	h = 11;
	CNC_Record_FormatWindowString(maxw, 1, w, h);
	return (1);
}

void Hide_Mouse(void)
{
	Record.HideMouse++;
}

void Show_Mouse(void)
{
	Record.ShowMouse++;
}

void Call_Back(void)
{
	Record.CallBacks++;
}

void KeyboardClass::Clear(void)
{
	Record.KeyboardClearCalls++;
}

/* The text resource lookup `Text_String(int)` performs. */
char const * Text_String(int text)
{
	switch (text) {
		case TXT_OK:
			return ("OK");
		default:
			return ("#");
	}
}

void CNC_Record_LogicPage(void)
{
	Record.LogicPageSets++;
}

void CNC_Record_CallBack(void)
{
	Record.CallBacks++;
}

void CNC_Record_HideMouse(void)
{
	Record.HideMouse++;
}

void CNC_Record_ShowMouse(void)
{
	Record.ShowMouse++;
}

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	if (Record.BoxCalls == 0) {
		Record.BoxX = x;
		Record.BoxY = y;
		Record.BoxW = w;
		Record.BoxH = h;
	}
	Record.BoxCalls++;
}

void CNC_Record_Caption(int id, int x, int y, int w)
{
	if (Record.CaptionCalls == 0) {
		Record.CaptionID = id;
		Record.CaptionX = x;
		Record.CaptionY = y;
		Record.CaptionW = w;
	}
	Record.CaptionCalls++;
}

void CNC_Record_TextPrint(int which, int x, int y)
{
	if (Record.TextPrintCalls < 4) {
		Record.TextPrintWhich[Record.TextPrintCalls] = which;
		Record.TextPrintX[Record.TextPrintCalls] = x;
		Record.TextPrintY[Record.TextPrintCalls] = y;
	}
	Record.TextPrintCalls++;
}

void CNC_Record_FormatWindowString(int maxw, int lines, int w, int h)
{
	if (Record.FormatCalls == 0) {
		Record.FormatMaxW = maxw;
		Record.FormatLines = lines;
		Record.FormatW = w;
		Record.FormatH = h;
	}
	Record.FormatCalls++;
}

void CNC_Record_Input(int key)
{
	if (Record.InputCalls < 8) {
		Record.InputKeys[Record.InputCalls] = key;
	}
	Record.InputCalls++;
}

void CNC_Record_Add(int this_id, int list_id)
{
	int i = Record.AddCalls;
	if (i < 8) {
		Record.AddThisID[i] = this_id;
		Record.AddListID[i] = list_id;
	}
	Record.AddCalls++;
}

void CNC_Record_DrawAll(int forced)
{
	(void)forced;
	Record.DrawAllCalls++;
}

void CNC_Record_DrawVisit(int id, int x, int y, int w, int h, int redrew,
	int pressed)
{
	int i = Record.VisitCalls;
	if (i < 8) {
		Record.VisitID[i] = id;
		Record.VisitX[i] = x;
		Record.VisitY[i] = y;
		Record.VisitW[i] = w;
		Record.VisitH[i] = h;
		Record.VisitRedrew[i] = redrew;
		Record.VisitPressed[i] = pressed;
	}
	Record.VisitCalls++;
}

void CNC_Record_TurnOn(int)
{
	Record.TurnOnCalls++;
}

void CNC_Record_TurnOff(int)
{
	Record.TurnOffCalls++;
}

void CNC_Record_Extract(int id, int found)
{
	int i = Record.ExtractCalls;
	if (i < 8) {
		Record.ExtractID[i] = id;
		Record.ExtractFound[i] = found;
	}
	Record.ExtractCalls++;
}

void CNC_Record_KeyboardClear(void)
{
	Record.KeyboardClearCalls++;
}

void CNC_Record_Blit(int, int)
{
	Record.BlitCalls++;
}

void CNC_Record_BufferSave(int, int, int, int)
{
	Record.BufferSaveCalls++;
}

void CNC_Record_BufferRestore(int x, int y, int w, int h)
{
	if (Record.BufferRestoreCalls == 0) {
		Record.BufferRestoreX = x;
		Record.BufferRestoreY = y;
		Record.BufferRestoreW = w;
		Record.BufferRestoreH = h;
	}
	Record.BufferRestoreCalls++;
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return (KN_NONE);
	}
	return (InputQueue[InputHead++ % 16]);
}

extern "C" const CNC_MsgBox_Record *CNC_MsgBox_Record_Get(void)
{
	return (&Record);
}

extern "C" void CNC_MsgBox_Record_Reset(void)
{
	Record = CNC_MsgBox_Record();
	InputHead = 0;
	InputTail = 0;
	for (int i = 0; i < 4; i++) {
		Record.TextPrintWhich[i] = -1;
		Record.TextPrintX[i] = -1;
		Record.TextPrintY[i] = -1;
		Record.BlitFrom[i] = -1;
		Record.BlitTo[i] = -1;
	}
	for (int i = 0; i < 8; i++) {
		Record.InputKeys[i] = -1;
		Record.AddThisID[i] = -1;
		Record.AddListID[i] = -1;
		Record.VisitID[i] = -1;
		Record.VisitX[i] = -1;
		Record.VisitY[i] = -1;
		Record.VisitW[i] = -1;
		Record.VisitH[i] = -1;
		Record.VisitRedrew[i] = -1;
		Record.VisitPressed[i] = -1;
		Record.ExtractID[i] = -1;
		Record.ExtractFound[i] = -1;
	}
	Record.BoxX = Record.BoxY = Record.BoxW = Record.BoxH = -1;
	Record.CaptionID = Record.CaptionX = Record.CaptionY = Record.CaptionW = -1;
	Record.FormatMaxW = -1;
	Record.FormatLines = -1;
	Record.FormatW = -1;
	Record.FormatH = -1;
	Record.BufferSaveX = Record.BufferSaveY = -1;
	Record.BufferSaveW = Record.BufferSaveH = -1;
	Record.BufferRestoreX = Record.BufferRestoreY = -1;
	Record.BufferRestoreW = Record.BufferRestoreH = -1;
}

extern "C" void CNC_MsgBox_Push_Input(int key)
{
	InputQueue[InputTail++ % 16] = key;
}

extern "C" void CNC_MsgBox_Surfaces_Restored(int on)
{
	AllSurfaces.SurfacesRestored = on;
}
