// The behaviour the special-options dialog's closure carries -- recorders.
//
// `TIBERIANDAWN/SPECIAL.CPP` is the dialog's arithmetic: the 236x162 panel at
// (42, 19), the OK/Cancel text buttons, the thirteen check boxes, the
// description switch that seeds each box from `Special`, the redraw pass, the
// input switch that toggles a setting or posts the edited flags, and the final
// map restore. Everything it calls that is not that arithmetic lives here as a
// recorder (C++ side) or in `rust/cnc_special_td` (Rust side), so the
// differential harness can compare both without a display.
//
// The record layout is repeated verbatim in `cpp/harness/special_td_diff.cpp`
// and `rust/cnc_special_td/src/lib.rs`.
#include "special.h"

#include <string.h>

struct CNC_Special_Add {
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

struct CNC_Special_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Special_Record {
	int AddCalls;
	CNC_Special_Add Add[64];

	int CheckBoxCalls;
	int CbxID[32];
	int CbxX[32];
	int CbxY[32];
	int CbxW[32];
	int CbxH[32];

	int ToggleCalls;
	int ToggleID[64];
	int ToggleOn[64];

	int InputCalls;
	int InputKeys[32];

	int LogicPageSets;
	int CallBacks;
	int MainLoops;

	int HideMouse;
	int ShowMouse;

	int DialogBoxCalls;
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
	int PrintID[64];
	int PrintX[64];
	int PrintY[64];
	int PrintFore[64];
	int PrintBack[64];
	int PrintFlag[64];

	int MouseShapeCalls;
	int MouseShape;

	int MouseRevertCalls;

	int HiddenClearCalls;

	int MapFlagCalls;
	int MapFlagComplete;

	int MapRenderCalls;

	int EventCalls;
	/* Separate, Named, DefenderAdvantage, VisibleTarget, TreeTarget,
	** MCVDeploy, SmartDefense, ThreePoint, TGrowth, TSpread, TFast, Road,
	** Scatter -- the fields the dialog's two switches write. */
	int EventSpecial[13];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Special_Visit Visit[128];

	int BoxCalls;
	int BoxX[32];
	int BoxY[32];
	int BoxW[32];
	int BoxH[32];
	int BoxStyle[32];
	int BoxFilled[32];

	int FillCalls;
	int FillX1[64];
	int FillY1[64];
	int FillX2[64];
	int FillY2[64];
	int FillColor[64];

	int LineCalls;
	int LineX1[64];
	int LineY1[64];
	int LineX2[64];
	int LineY2[64];
	int LineColor[64];
};

static CNC_Special_Record Record;
static int InputQueue[32];
static int InputHead;
static int InputTail;
static int MainLoopResult;
static GraphicViewPortClass ThePage;
GraphicViewPortClass *LogicPage = &ThePage;

/* The display globals (`EXTERNS.H`, `GLOBALS.CPP`). */
GraphicViewPortClass SeenBuff = {320, 200};
SurfaceMonitorClass AllSurfaces;
GraphicBufferClass HiddenPage;
DisplayClass Map;
GameType GameToPlay = GAME_NORMAL;
SpecialClass Special;
OutListClass OutList;

/* The fixed metric shims: 6 pixels per character, an 8 pixel font with 2
** pixels of vertical spacing, so the buttons' measured widths are
** deterministic. The dialog's own formulas are what the harness pins. */
int FontHeight = 8;
int FontYSpacing = 2;

int String_Pixel_Width(char const * text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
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

void CNC_Record_Add(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	if (Record.AddCalls < 64) {
		CNC_Special_Add * entry = &Record.Add[Record.AddCalls];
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
	Record.AddCalls++;
}

void CNC_Record_CheckBox(int id, int x, int y, int w, int h)
{
	int i = Record.CheckBoxCalls;
	if (i < 32) {
		Record.CbxID[i] = id;
		Record.CbxX[i] = x;
		Record.CbxY[i] = y;
		Record.CbxW[i] = w;
		Record.CbxH[i] = h;
	}
	Record.CheckBoxCalls++;
}

void CNC_Record_Toggle(int id, int on)
{
	int i = Record.ToggleCalls;
	if (i < 64) {
		Record.ToggleID[i] = id;
		Record.ToggleOn[i] = on;
	}
	Record.ToggleCalls++;
}

void CNC_Record_Input(int key)
{
	int i = Record.InputCalls;
	if (i < 32) {
		Record.InputKeys[i] = key;
	}
	Record.InputCalls++;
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
	if (Record.VisitCalls < 128) {
		CNC_Special_Visit * entry = &Record.Visit[Record.VisitCalls];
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

void CNC_Record_LogicPage(void) { Record.LogicPageSets++; }
void CNC_Record_CallBack(void) { Record.CallBacks++; }
void CNC_Record_MainLoop(void) { Record.MainLoops++; }
void CNC_Record_HideMouse(int) { Record.HideMouse++; }
void CNC_Record_ShowMouse(void) { Record.ShowMouse++; }

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	if (Record.DialogBoxCalls == 0) {
		Record.DialogX = x;
		Record.DialogY = y;
		Record.DialogW = w;
		Record.DialogH = h;
	}
	Record.DialogBoxCalls++;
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

void CNC_Record_Print(int id, int x, int y, int fore, int back, int flag)
{
	int i = Record.PrintCalls;
	if (i < 64) {
		Record.PrintID[i] = id;
		Record.PrintX[i] = x;
		Record.PrintY[i] = y;
		Record.PrintFore[i] = fore;
		Record.PrintBack[i] = back;
		Record.PrintFlag[i] = flag;
	}
	Record.PrintCalls++;
}

void CNC_Record_MouseShape(int mouse)
{
	if (Record.MouseShapeCalls == 0) {
		Record.MouseShape = mouse;
	}
	Record.MouseShapeCalls++;
}

void CNC_Record_MouseRevert(void) { Record.MouseRevertCalls++; }
void CNC_Record_HiddenClear(void) { Record.HiddenClearCalls++; }

void CNC_Record_MapFlag(int complete)
{
	if (Record.MapFlagCalls == 0) {
		Record.MapFlagComplete = complete;
	}
	Record.MapFlagCalls++;
}

void CNC_Record_MapRender(void) { Record.MapRenderCalls++; }

void CNC_Record_Event(void const * special)
{
	SpecialClass const * data = (SpecialClass const *)special;

	Record.EventSpecial[0] = data->IsSeparate;
	Record.EventSpecial[1] = data->IsNamed;
	Record.EventSpecial[2] = data->IsDefenderAdvantage;
	Record.EventSpecial[3] = data->IsVisibleTarget;
	Record.EventSpecial[4] = data->IsTreeTarget;
	Record.EventSpecial[5] = data->IsMCVDeploy;
	Record.EventSpecial[6] = data->IsSmartDefense;
	Record.EventSpecial[7] = data->IsThreePoint;
	Record.EventSpecial[8] = data->IsTGrowth;
	Record.EventSpecial[9] = data->IsTSpread;
	Record.EventSpecial[10] = data->IsTFast;
	Record.EventSpecial[11] = data->IsRoad;
	Record.EventSpecial[12] = data->IsScatter;
	Record.EventCalls++;
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return(0);
	}
	KeyNumType key = InputQueue[InputHead++ % 32];

	/* The sentinel can only come from the scripted source. It stands in for a
	** DirectDraw restore arriving between two passes: the next loop iteration
	** sees the flag, clears it and redraws. The dialog never sees it. */
	if (key == CNC_RESTORE_SURFACES_KEY) {
		AllSurfaces.SurfacesRestored = TRUE;
		return(0x1234);
	}
	return(key);
}

/* The window/display layer, recorded. */
void Set_Logic_Page(GraphicViewPortClass & page)
{
	(void)page;
	CNC_Record_LogicPage();
}

void Hide_Mouse(void)
{
	CNC_Record_HideMouse(0);
}

void Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Record_DialogBox(x, y, w, h);
}

void Draw_Caption(int text, int x, int y, int w)
{
	CNC_Record_Caption(text, x, y, w);
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag)
{
	CNC_Record_Print(text, (int)x, (int)y, (int)fore, (int)back, (int)flag);
}

void Call_Back(void)
{
	CNC_Record_CallBack();
}

bool Main_Loop(void)
{
	CNC_Record_MainLoop();
	return(MainLoopResult != 0);
}

bool DisplayClass::Override_Mouse_Shape(MouseType mouse, bool)
{
	CNC_Record_MouseShape((int)mouse);
	return(true);
}

void DisplayClass::Revert_Mouse_Shape(void)
{
	CNC_Record_MouseRevert();
}

void DisplayClass::Flag_To_Redraw(bool complete)
{
	CNC_Record_MapFlag(complete ? 1 : 0);
}

void DisplayClass::Render(void)
{
	CNC_Record_MapRender();
}

void GraphicBufferClass::Clear(void)
{
	CNC_Record_HiddenClear();
}

/* The checkbox's paint calls (`CHECKBOX.CPP:58-67`). */
void CNC_Record_Box(int x, int y, int w, int h, int style, int filled)
{
	int i = Record.BoxCalls;
	if (i < 32) {
		Record.BoxX[i] = x;
		Record.BoxY[i] = y;
		Record.BoxW[i] = w;
		Record.BoxH[i] = h;
		Record.BoxStyle[i] = style;
		Record.BoxFilled[i] = filled;
	}
	Record.BoxCalls++;
}

void CNC_Record_Fill(int sx, int sy, int dx, int dy, int color)
{
	int i = Record.FillCalls;
	if (i < 64) {
		Record.FillX1[i] = sx;
		Record.FillY1[i] = sy;
		Record.FillX2[i] = dx;
		Record.FillY2[i] = dy;
		Record.FillColor[i] = color;
	}
	Record.FillCalls++;
}

void CNC_Record_Line(int sx, int sy, int dx, int dy, int color)
{
	int i = Record.LineCalls;
	if (i < 64) {
		Record.LineX1[i] = sx;
		Record.LineY1[i] = sy;
		Record.LineX2[i] = dx;
		Record.LineY2[i] = dy;
		Record.LineColor[i] = color;
	}
	Record.LineCalls++;
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	CNC_Record_Fill(sx, sy, dx, dy, (int)color);
}

void GraphicViewPortClass::Draw_Line(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	CNC_Record_Line(sx, sy, dx, dy, (int)color);
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)
{
	CNC_Record_Box(x, y, w, h, (int)up, filled ? 1 : 0);
}

/* `CHECKBOX.CPP:58-67`, body verbatim. */
int CheckBoxClass::Draw_Me(int forced)
{
	if (ToggleClass::Draw_Me(forced)) {
		Hide_Mouse();
		Draw_Box(X, Y, Width, Height, BOXSTYLE_GREEN_DOWN, false);
		LogicPage->Fill_Rect(X+1, Y+1, X+Width-2, Y+Height-2, DKGREY);
		if (IsOn) {
			LogicPage->Draw_Line(X+1, Y+1, X+Width-2, Y+Height-2, BLACK);
			LogicPage->Draw_Line(X+Width-2, Y+1, X+1, Y+Height-2, BLACK);
		}
		Show_Mouse();
		return(true);
	}
	return(false);
}

extern "C" const CNC_Special_Record *CNC_Special_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Special_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
	AllSurfaces.SurfacesRestored = FALSE;
	GameToPlay = GAME_NORMAL;
	MainLoopResult = 0;
}

extern "C" void CNC_Special_Push_Input(int key)
{
	InputQueue[InputTail++ % 32] = key;
}

extern "C" void CNC_Special_Set_Game(int game)
{
	GameToPlay = (GameType)game;
}

extern "C" void CNC_Special_Set_MainLoop(int value)
{
	MainLoopResult = value;
}

extern "C" void CNC_Special_Set_Flags(int separate, int visible, int tree,
	int mcv, int smart, int three, int fast, int road, int scatter, int named,
	int defender, int growth, int spread)
{
	Special.IsSeparate = separate;
	Special.IsVisibleTarget = visible;
	Special.IsTreeTarget = tree;
	Special.IsMCVDeploy = mcv;
	Special.IsSmartDefense = smart;
	Special.IsThreePoint = three;
	Special.IsTFast = fast;
	Special.IsRoad = road;
	Special.IsScatter = scatter;
	Special.IsNamed = named;
	Special.IsDefenderAdvantage = defender;
	Special.IsTGrowth = growth;
	Special.IsTSpread = spread;
	Special.HealthBarDisplayMode = SpecialClass::HB_SELECTED;
	Special.ResourceBarDisplayMode = SpecialClass::RB_SELECTED;
	Special.ModernBalance = false;
}
