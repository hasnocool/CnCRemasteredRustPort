// The behaviour the dialog's closure carries -- recorders, not a screen.
//
// `TIBERIANDAWN/DESCDLG.CPP` is the dialog's arithmetic: the shipped window and
// gadget positions, the gadget list it builds, the redraw pass (including the
// `AllSurfaces.SurfacesRestored` redraw), and the input switch. Everything it
// calls that is not that arithmetic lives here as a recorder (C++ side) or in
// `rust/cnc_descdlg_td` (Rust side), so the differential harness can compare
// both without a display:
//
//   * the window layer (`Set_Window`, `Set_Logic_Page`, `Window_Hide_Mouse`,
//     `Box`, `Draw_Caption`, `Show_Mouse`, `Call_Back`);
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the font measurements the `TextButtonClass`/`EditClass` `-1` branches
//     consume -- fixed shims, because a font is not this unit's arithmetic;
//   * `strtrim`, whose body is `READLINE.CPP:29-55` (`strtrimcpp`).
//
// The record layout is repeated verbatim in `cpp/harness/descdlg_td_diff.cpp`
// and `rust/cnc_descdlg_td/src/lib.rs`.
#include "descdlg.h"

#include <ctype.h>
#include <string.h>

struct CNC_DescDlg_AddTail {
	int this_kind;
	int this_id;
	int this_x;
	int this_y;
	int this_w;
	int this_h;
	int list_kind;
	int list_id;
	int list_x;
	int list_y;
	int list_w;
	int list_h;
};

struct CNC_DescDlg_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_DescDlg_Record {
	int SetWindowCalls;
	int WindowID;
	int WinX;
	int WinY;
	int WinW;
	int WinH;

	int LogicPageSets;
	int CallBacks;
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxID;
	int BoxStyle;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int EditFocusCalls;
	int EditFocusID;

	int InputCalls;
	int InputKeys[8];

	int AddTailCalls;
	CNC_DescDlg_AddTail AddTail[8];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_DescDlg_Visit Visit[16];
};

static CNC_DescDlg_Record Record;
static int InputQueue[16];
static int InputHead;
static int InputTail;

// The display and the surface monitor (`WWSTD.H`, `WIN32LIB/MISC.H`).
GraphicViewPortClass SeenBuff = {320, 200};
GraphicViewPortClass * LogicPage;
SurfaceMonitorClass AllSurfaces;

// The fixed metric shims: 6 pixels per character, an 8 pixel font with 2
// pixels of vertical spacing. They exist so `optionsbtn.Width` is deterministic;
// the dialog's own formulas are what the harness pins.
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
		case TXT_OK:
			return("OK");
		case TXT_CANCEL:
			return("Cancel");
		default:
			return("#");
	}
}

void CNC_Record_SetWindow(int window, int x, int y, int w, int h)
{
	if (Record.SetWindowCalls == 0) {
		Record.WindowID = window;
		Record.WinX = x;
		Record.WinY = y;
		Record.WinW = w;
		Record.WinH = h;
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
	if (Record.BoxCalls == 0) {
		Record.BoxID = window;
		Record.BoxStyle = style;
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

void CNC_Record_EditFocus(int id)
{
	if (Record.EditFocusCalls == 0) {
		Record.EditFocusID = id;
	}
	Record.EditFocusCalls++;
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
		CNC_DescDlg_AddTail * entry = &Record.AddTail[Record.AddTailCalls];
		entry->this_kind = this_kind;
		entry->this_id = this_id;
		entry->this_x = this_x;
		entry->this_y = this_y;
		entry->this_w = this_w;
		entry->this_h = this_h;
		entry->list_kind = list_kind;
		entry->list_id = list_id;
		entry->list_x = list_x;
		entry->list_y = list_y;
		entry->list_w = list_w;
		entry->list_h = list_h;
	}
	Record.AddTailCalls++;
}

void CNC_Record_DrawAll(int forced)
{
	if (Record.DrawAllCalls < 8) {
		Record.DrawAllForced[Record.DrawAllCalls] = forced ? 1 : 0;
		Record.DrawAllVisits[Record.DrawAllCalls] = 0;
	}
	Record.DrawAllCalls++;
}

void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint)
{
	if (Record.VisitCalls < 16) {
		CNC_DescDlg_Visit * entry = &Record.Visit[Record.VisitCalls];
		entry->kind = kind;
		entry->id = id;
		entry->x = x;
		entry->y = y;
		entry->w = w;
		entry->h = h;
		entry->redrew = redrew;
		entry->repaint = repaint;
	}
	if (Record.DrawAllCalls > 0 && Record.DrawAllCalls <= 8) {
		Record.DrawAllVisits[Record.DrawAllCalls-1]++;
	}
	Record.VisitCalls++;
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
	CNC_Record_Box(window, (int)style);
}

void Draw_Caption(int id, int x, int y, int w)
{
	CNC_Record_Caption(id, x, y, w);
}

void Window_Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}

void Call_Back(void)
{
	CNC_Record_CallBack();
}

extern "C" const CNC_DescDlg_Record *CNC_DescDlg_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_DescDlg_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
	AllSurfaces.SurfacesRestored = FALSE;
}

extern "C" void CNC_DescDlg_Push_Input(int key)
{
	InputQueue[InputTail++ % 16] = key;
}
