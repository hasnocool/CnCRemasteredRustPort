#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the message box's closure carries -- recorders, not a screen.
//
// `TIBERIANDAWN/MSGBOX.CPP` is the dialog's arithmetic: the button geometry
// (`bwidth`/`bheight` from the string metrics and the `factor`), the window
// centring, the gadget list it builds, the `KN_LEFT`/`KN_RIGHT`/`KN_ESC`/
// `KN_RETURN` switch and the no-button countdown. Everything it calls that is
// not that arithmetic lives here (C++ side) or in `rust/cnc_msgbox_td` (Rust
// side), so the differential harness can compare both without a display:
//
//   * the window layer (`Set_Logic_Page`, `Dialog_Box`, `Draw_Caption`,
//     `Hide_Mouse`, `Show_Mouse`, `Call_Back`);
//   * the text formatter (`Fancy_Text_Print`, `Format_Window_String`);
//   * the saved screen (`GraphicBufferClass::Blit`, `To_Buffer`,
//     `Buffer_To_Page`, `Lock`/`Unlock`);
//   * the scripted key source the shipped input loop is replaced by;
//   * the font measurements the button widths consume -- fixed shims, because
//     a font is not this unit's arithmetic;
//   * the countdown clock: a deterministic tick counter, because the shipped
//     timer waits on the system clock and the unit only observes `Time() > 0`.
//
// The record layout is repeated verbatim in `cpp/harness/msgbox_td_diff.cpp`
// and `rust/cnc_msgbox_td/src/lib.rs`.
#include "msgbox.h"

/* `EXTERNS.H`'s display pages. */
GraphicBufferClass SeenBuff;
GraphicBufferClass VisiblePage;
SurfaceMonitorClass AllSurfaces;

/* `GADGET.CPP:64`, body verbatim. */
GadgetClass * GadgetClass::StuckOn = 0;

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

/* `GADGET.CPP:668-671`, body verbatim. */
void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

int GraphicBufferClass::Get_Width(void)
{
	return (320);
}

int GraphicBufferClass::Get_Height(void)
{
	return (200);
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

static void Record_TextPrint(int which, int x, int y)
{
	if (Record.TextPrintCalls < 4) {
		Record.TextPrintWhich[Record.TextPrintCalls] = which;
		Record.TextPrintX[Record.TextPrintCalls] = x;
		Record.TextPrintY[Record.TextPrintCalls] = y;
	}
	Record.TextPrintCalls++;
}

void Fancy_Text_Print(int text, int x, int y, int, int, TextPrintType)
{
	Record_TextPrint(text ? 1 : 0, x, y);
}

void Fancy_Text_Print(char const *, int x, int y, int, int, TextPrintType)
{
	Record_TextPrint(0, x, y);
}

/* The fixed line-wrap fixture: 6 pixels per character, 11 pixels per line,
** one line. `msgbox.cpp` only consumes the returned width and height. */
void Format_Window_String(char * text, int maxw, int & w, int & h)
{
	CNC_Record_FormatWindowString(text, maxw);
	int len = 0;
	while (text && text[len]) {
		len++;
	}
	w = len * 6;
	h = 11;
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

void Keyboard::Clear(void)
{
	Record.KeyboardClearCalls++;
}

/* The countdown clock: `Time()` yields the remaining ticks and consumes one
** per call, so the wait loop runs exactly `Set` times. */
CountDownTimerClass::CountDownTimerClass(BaseTimerEnum, long long set, int)
{
	DelayTime = set;
	Accumulated = 0;
}

CountDownTimerClass::CountDownTimerClass(BaseTimerEnum, int)
{
	DelayTime = 0;
	Accumulated = 0;
}

cnc_long CountDownTimerClass::Set(cnc_long set, BOOL)
{
	DelayTime = set;
	Accumulated = 0;
	return (DelayTime);
}

cnc_long CountDownTimerClass::Start(void)
{
	return (Time());
}

cnc_long CountDownTimerClass::Time(void)
{
	cnc_long remaining = DelayTime - Accumulated;
	Accumulated++;
	return (remaining);
}

/* `CONQUER.H`'s text lookup; the harness only needs it to be stable. */
char const * Text_String(int text);

static char const * CNC_Text(int text)
{
	switch (text) {
		case TXT_OK:
			return ("OK");
		default:
			return ("#");
	}
}

char const * Text_String(int text)
{
	return (CNC_Text(text));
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

void CNC_Record_TextPrint(int which, int x, int y, int, int)
{
	Record_TextPrint(which, x, y);
}

void CNC_Record_FormatWindowString(char const *, int maxw)
{
	if (Record.FormatCalls == 0) {
		Record.FormatMaxW = maxw;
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

void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew)
{
	int i = Record.VisitCalls;
	if (i < 8) {
		(void)kind;
		Record.VisitID[i] = id;
		Record.VisitX[i] = x;
		Record.VisitY[i] = y;
		Record.VisitW[i] = w;
		Record.VisitH[i] = h;
		Record.VisitRedrew[i] = redrew;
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
	}
	Record.BoxX = Record.BoxY = Record.BoxW = Record.BoxH = -1;
	Record.CaptionID = Record.CaptionX = Record.CaptionY = Record.CaptionW = -1;
	Record.FormatMaxW = -1;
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
