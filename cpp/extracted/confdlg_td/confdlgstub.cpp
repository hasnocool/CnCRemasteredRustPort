// The behaviour the confirmation dialog's closure carries -- recorders, not a
// screen.
//
// `TIBERIANDAWN/CONFDLG.CPP` is the dialog's arithmetic: the shipped window
// geometry (`(320*factor - width)/2`), the gadget list it builds, the redraw
// pass (including the `AllSurfaces.SurfacesRestored` redraw), the
// `KN_LEFT`/`KN_RIGHT`/`KN_ESC`/`KN_RETURN` switch and the countdown to
// `result`. Everything it calls that is not that arithmetic lives here as a
// recorder (C++ side) or in `rust/cnc_confdlg_td` (Rust side), so the
// differential harness can compare both without a display:
//
//   * the window layer (`Set_Logic_Page`, `Dialog_Box`, `Draw_Caption`,
//     `Hide_Mouse`, `Show_Mouse`, `Call_Back`, `Main_Loop`);
//   * the text formatter (`Fancy_Text_Print`, `Format_Window_String`);
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the font measurements the button definitions consume -- fixed shims,
//     because a font is not this unit's arithmetic;
//   * `strtrim`, whose body is `READLINE.CPP:29-55` (`strtrimcpp`).
//
// The record layout is repeated verbatim in `cpp/harness/confdlg_td_diff.cpp`
// and `rust/cnc_confdlg_td/src/lib.rs`.
#include "confdlg.h"

#include <ctype.h>
#include <string.h>

struct CNC_ConfDlg_Record {
	int SetWindowCalls;
	int WindowID;

	int LogicPageSets;
	int CallBacks;
	int HideMouse;
	int ShowMouse;
	int MainLoopCalls;
	int MainLoopDone;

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

	int AddTailCalls;
	int AddTailThisID[8];
	int AddTailListID[8];

	int DrawAllCalls;

	int TurnOnCalls;
	int TurnOffCalls;
	int FlagToRedrawCalls;
	int VisitCalls;

	int SurfacesRestored;
	int Result;
};

static CNC_ConfDlg_Record Record;
static int InputQueue[16];
static int InputHead;
static int InputTail;

// The display and the surface monitor (`WWSTD.H`, `WIN32LIB/MISC.H`).
GraphicViewPortClass SeenBuff = {320, 200};
GraphicViewPortClass * LogicPage;
SurfaceMonitorClass AllSurfaces;
int GameToPlay = GAME_NORMAL;

// The fixed metric shims: 6 pixels per character, an 8 pixel font with 2
// pixels of vertical spacing.
int FontHeight = 8;
int FontYSpacing = 2;
int FontXSpacing = 1;

int String_Pixel_Width(char const * text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

int Char_Pixel_Width(char)
{
	return(6);
}

char const * Text_String(int text)
{
	switch (text) {
		case TXT_YES:
			return("Yes");
		case TXT_NO:
			return("No");
		case TXT_CONFIRMATION:
			return("Confirmation");
		default:
			return("#");
	}
}

void CNC_Record_SetWindow(int window, int x, int y, int w, int h)
{
	if (Record.SetWindowCalls == 0) {
		Record.WindowID = window;
	}
	Record.SetWindowCalls++;
}

void CNC_Record_LogicPage(void)
{
	Record.LogicPageSets++;
}

void CNC_Record_CallBack(void)
{
	Record.CallBacks++;
}

void CNC_Record_MainLoop(int done)
{
	if (Record.MainLoopCalls == 0) {
		Record.MainLoopDone = done;
	}
	Record.MainLoopCalls++;
}

void CNC_Record_HideMouse(void)
{
	Record.HideMouse++;
}

void CNC_Record_ShowMouse(void)
{
	Record.ShowMouse++;
}

void CNC_Record_Box(int window, int style)
{
	Record.BoxCalls++;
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

void CNC_Record_TextPrint(int which, int x, int y, int fore, int back)
{
	if (Record.TextPrintCalls < 4) {
		Record.TextPrintWhich[Record.TextPrintCalls] = which;
		Record.TextPrintX[Record.TextPrintCalls] = x;
		Record.TextPrintY[Record.TextPrintCalls] = y;
	}
	Record.TextPrintCalls++;
}

void CNC_Record_FormatWindowString(char const * text, int maxw)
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

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	if (Record.AddTailCalls < 8) {
		Record.AddTailThisID[Record.AddTailCalls] = this_id;
		Record.AddTailListID[Record.AddTailCalls] = list_id;
	}
	Record.AddTailCalls++;
}

void CNC_Record_DrawAll(int forced)
{
	Record.DrawAllCalls++;
}

void CNC_Record_EditFocus(int id)
{
}

void CNC_Record_TurnOn(int id)
{
	Record.TurnOnCalls++;
}

void CNC_Record_TurnOff(int id)
{
	Record.TurnOffCalls++;
}

void CNC_Record_FlagToRedraw(int id)
{
	Record.FlagToRedrawCalls++;
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return(0);
	}
	KeyNumType key = InputQueue[InputHead++ % 16];

	// The sentinel can only come from the scripted source. It stands in for a
	// DirectDraw restore arriving between two passes: the next loop iteration
	// sees the flag, clears it and redraws. `Process` never sees the sentinel.
	if (key == CNC_RESTORE_SURFACES_KEY) {
		AllSurfaces.SurfacesRestored = TRUE;
		return(0x1234);
	}
	return(key);
}

// `READLINE.CPP:29-55` (`strtrimcpp`), body verbatim.
void strtrim(char * buffer)
{
	if (buffer) {
		char * source = buffer;

		while (isspace((unsigned char)*source)) {
			source++;
		}
		if (source != buffer) {
			strcpy(buffer, source);
		}

		for (int index = (int)strlen(buffer)-1; index >= 0; index--) {
			if (isspace((unsigned char)buffer[index])) {
				buffer[index] = '\0';
			} else {
				break;
			}
		}
	}
}

void Set_Window(int window, int x, int y, int w, int h)
{
	CNC_Record_SetWindow(window, x, y, w, h);
}

void Set_Logic_Page(GraphicViewPortClass & page)
{
	LogicPage = &page;
	CNC_Record_LogicPage();
}

void Window_Hide_Mouse(int)
{
	CNC_Record_HideMouse();
}

void Window_Box(int window, BoxStyleEnum style)
{
	Record.SurfacesRestored = AllSurfaces.SurfacesRestored;
	CNC_Record_Box(window, (int)style);
}

void Window_Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}

void Call_Back(void)
{
	CNC_Record_CallBack();
}

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Record_DialogBox(x, y, w, h);
}

void Draw_Caption(int id, int x, int y, int w)
{
	CNC_Record_Caption(id, x, y, w);
}

void Fancy_Text_Print(char const * text, int x, int y, int fore, int back,
	TextPrintType flags)
{
	CNC_Record_TextPrint(0, x, y, fore, back);
}

void Fancy_Text_Print(int text, int x, int y, int fore, int back,
	TextPrintType flags)
{
	CNC_Record_TextPrint(text, x, y, fore, back);
}

void Format_Window_String(char * text, int maxw, int &w, int &h)
{
	CNC_Record_FormatWindowString(text, maxw);
	// The shipped formatter wraps `text` to `maxw` and reports the block size.
	// Fixed fixture: one line of 6 px per character, 11 px per line.
	int len = (int)strlen(text);
	w = len * 6;
	h = 11;
}

int Main_Loop(void)
{
	CNC_Record_MainLoop(0);
	return(0);
}

void Hide_Mouse(void)
{
	CNC_Record_HideMouse();
}

void Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}


void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint)
{
	Record.VisitCalls++;
}

extern "C" const CNC_ConfDlg_Record *CNC_ConfDlg_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_ConfDlg_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
	AllSurfaces.SurfacesRestored = FALSE;
}

extern "C" void CNC_ConfDlg_Push_Input(int key)
{
	InputQueue[InputTail++ % 16] = key;
}

extern "C" void CNC_ConfDlg_Set_Result(int result)
{
	Record.Result = result;
}
