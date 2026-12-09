// The behaviour the Red Alert power-bar closure carries -- recorders.
//
// `REDALERT/POWER.CPP` is the power bar's arithmetic: the constructor's null
// state, the fixed `One_Time` geometry, the `Draw_It` shape draws and filled
// region, the `AI` bounce animation toward the desired heights,
// `Power_Height`'s diminishing-steps curve, the `Refresh_Cells` sidebar
// intercept, the button's help text and `Flash_Power`. Everything it calls
// that is not that arithmetic lives here as a recorder (C++ side) or in
// `rust/cnc_power` (Rust side), so the differential harness can compare both
// without a display.
//
// The record layout is repeated verbatim in `cpp/harness/power_diff.cpp` and
// `rust/cnc_power/src/lib.rs`.
#include "power.h"

#include <string.h>

/* The power bar's own statics (`POWER.CPP:37-41`) are defined by the shipped
** unit and translated on the Rust side; the stub only declares them. */
static GraphicViewPortClass Display;
GraphicViewPortClass *LogicPage = &Display;

struct CNC_Power_Record {
	int BaseCalls;
	int BaseKind[64];		/* 1 One_Time, 2 Init_Clear, 3 Draw_It, 4 AI,
							** 5 Refresh_Cells */
	int BaseA[64];			/* Draw_It's complete */
	int BaseB[64];			/* AI's x */
	int BaseC[64];			/* AI's y */
	int BaseCell[64];		/* Refresh_Cells' cell */

	int RedrawCalls;
	int RedrawComplete[32];

	int MouseShapeCalls;
	int MouseShape[8];

	int HelpCalls;
	int HelpText[16];
	int HelpX[16];
	int HelpY[16];
	int HelpColor[16];

	int ActionCalls;
	int ActionFlags[16];
	int ActionKey[16];
	int ActionRet[16];

	int RetrieveCalls;
	int RetrieveWhich[16];	/* 0 the mix lookup */
	int RetrieveName[16];	/* 0 POWER.SHP, 1 POWERBAR.SHP, 2 other */

	int LockCalls;
	int LockResult[32];

	int UnlockCalls;

	int DrawCalls;
	int DrawWhich[32];		/* 0 unknown, 1 the bar, 2 the marker */
	int DrawShapeNum[32];
	int DrawX[32];
	int DrawY[32];
	int DrawWindow[32];
	int DrawFlags[32];
	int DrawFading[32];		/* 0 null, 1 Map.FadingRed */

	int FillCalls;
	int FillX1[32];
	int FillY1[32];
	int FillX2[32];
	int FillY2[32];
	int FillColor[32];
};

static CNC_Power_Record Record;

/* The display globals (`EXTERNS.H`, `GLOBALS.CPP`). */
static int LockSucceeds = 1;

/* The shape pointers the lookup handed out, so `CC_Draw_Shape` can record
** which shape a draw names. Pointer identity is compared inside one process;
** the harness compares the recorded `DrawWhich`, never the pointers. */
static char ShapeBuf[256];
static int ShapeSlot;
static void const * BarShapePtr;
static void const * MarkerShapePtr;

void const * MFCD::Retrieve(char const *filename)
{
	int name = 2;
	if (filename) {
		if (!strcmp(filename, "POWER.SHP")) {
			name = 0;
		} else if (!strcmp(filename, "POWERBAR.SHP")) {
			name = 1;
		}
	}
	CNC_Record_Retrieve(0, name);
	void const * shape = ShapeBuf + ShapeSlot;
	ShapeSlot += 16;
	if (name == 0) {
		MarkerShapePtr = shape;
	} else if (name == 1) {
		BarShapePtr = shape;
	}
	return(shape);
}

void CC_Draw_Shape(void const *shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const *fadingdata)
{
	int which = 0;
	if (shapefile == BarShapePtr) {
		which = 1;
	} else if (shapefile == MarkerShapePtr) {
		which = 2;
	}
	int fading = 0;
	if (fadingdata != 0 && fadingdata == (void const *)MouseClass::FadingRed) {
		fading = 1;
	}
	CNC_Record_Draw(which, shapenum, x, y, (int)window, (int)flags, fading);
}

/* `JSHELL.H:135`'s shipped clamp. */
int Bound(int original, int min, int max)
{
	if (original < min) {
		return(min);
	}
	if (original > max) {
		return(max);
	}
	return(original);
}

/* `WIN32LIB/GBUFFER.H:451-483`'s lock/unlock, recorded: the harness scripts
** the result, and the shipped `Draw_It` gates every draw on it. */
bool GraphicViewPortClass::Lock(void)
{
	CNC_Record_Lock(LockSucceeds);
	return(LockSucceeds != 0);
}

bool GraphicViewPortClass::Unlock(void)
{
	CNC_Record_Unlock();
	return(true);
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	CNC_Record_Fill(sx, sy, dx, dy, (int)color);
}

/* `HOUSE.CPP:4669-4680`, the shipped branches; `Cardinal_To_Fixed(Drain,
** Power)` is the 8-bit fixed-point shift `(Power << 8) / Drain`. */
int HouseClass::Power_Fraction(void) const
{
	if (Power) {
		if (Drain) {
			return(((Power << 8) / Drain));
		} else {
			return(0x0100);
		}
	}
	return(0);
}

HouseClass ThePlayer;
HouseClass *PlayerPtr = &ThePlayer;

MouseClass Map;
unsigned char MouseClass::FadingRed[256];

/* `GADGET.CPP:83-84`: the process-wide scheme is `_GreyScheme = {15}`, so
** `BrightColor` is 15 and `Color` is 0. */
static RemapControlType GreyScheme = {15};
RemapControlType * GadgetClass::Get_Color_Scheme(void)
{
	return(&GreyScheme);
}

/* `GADGET.CPP:95-113`, body verbatim minus the `LinkClass` base fields this
** closure does not carry. */
GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = flags;
	IsSticky = sticky;

	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}
}

/* `GADGET.CPP:351-363`'s shape: true iff any flag is active. */
int GadgetClass::Action(unsigned flags, KeyNumType & key)
{
	CNC_Record_Action(flags, (int)key);
	return(flags ? true : false);
}

/* The `RadarClass` qualified calls and the `DisplayClass::Flag_To_Redraw`
** reached through the chain: recorded, no behaviour. */
RadarClass::RadarClass(void) {}

void RadarClass::One_Time(void)
{
	CNC_Record_Base(1, 0, 0, 0, 0);
}

void RadarClass::Init_Clear(void)
{
	CNC_Record_Base(2, 0, 0, 0, 0);
}

void RadarClass::Draw_It(bool complete)
{
	CNC_Record_Base(3, complete ? 1 : 0, 0, 0, 0);
}

void RadarClass::AI(KeyNumType &input, int x, int y)
{
	(void)input;
	CNC_Record_Base(4, 0, x, y, 0);
}

void RadarClass::Refresh_Cells(CELL cell, short const *list)
{
	(void)list;
	CNC_Record_Base(5, 0, 0, 0, (int)cell);
}

void RadarClass::Flag_To_Redraw(bool complete)
{
	CNC_Record_Redraw(complete ? 1 : 0);
}

bool MouseClass::Override_Mouse_Shape(MouseType mouse, bool)
{
	CNC_Record_MouseShape((int)mouse);
	return(true);
}

void MouseClass::Help_Text(int text, int x, int y, int color, bool, int)
{
	CNC_Record_Help(text, x, y, color);
}

MouseClass::MouseClass(void)
{
	IsSidebarActive = 0;
}

// ---------------------------------------------------------------------------

void CNC_Record_Base(int kind, int complete, int x, int y, int cell)
{
	int i = Record.BaseCalls;
	if (i < 64) {
		Record.BaseKind[i] = kind;
		Record.BaseA[i] = complete;
		Record.BaseB[i] = x;
		Record.BaseC[i] = y;
		Record.BaseCell[i] = cell;
	}
	Record.BaseCalls++;
}

void CNC_Record_Redraw(int complete)
{
	int i = Record.RedrawCalls;
	if (i < 32) {
		Record.RedrawComplete[i] = complete;
	}
	Record.RedrawCalls++;
}

void CNC_Record_MouseShape(int mouse)
{
	int i = Record.MouseShapeCalls;
	if (i < 8) {
		Record.MouseShape[i] = mouse;
	}
	Record.MouseShapeCalls++;
}

void CNC_Record_Help(int text, int x, int y, int color)
{
	int i = Record.HelpCalls;
	if (i < 16) {
		Record.HelpText[i] = text;
		Record.HelpX[i] = x;
		Record.HelpY[i] = y;
		Record.HelpColor[i] = color;
	}
	Record.HelpCalls++;
}

void CNC_Record_Action(unsigned flags, int key)
{
	int i = Record.ActionCalls;
	if (i < 16) {
		Record.ActionFlags[i] = (int)flags;
		Record.ActionKey[i] = key;
		Record.ActionRet[i] = flags ? 1 : 0;
	}
	Record.ActionCalls++;
}

void CNC_Record_Retrieve(int which, int name)
{
	int i = Record.RetrieveCalls;
	if (i < 16) {
		Record.RetrieveWhich[i] = which;
		Record.RetrieveName[i] = name;
	}
	Record.RetrieveCalls++;
}

void CNC_Record_Lock(int locked)
{
	int i = Record.LockCalls;
	if (i < 32) {
		Record.LockResult[i] = locked;
	}
	Record.LockCalls++;
}

void CNC_Record_Unlock(void)
{
	Record.UnlockCalls++;
}

void CNC_Record_Draw(int which, int shapenum, int x, int y, int window,
	int flags, int fading)
{
	int i = Record.DrawCalls;
	if (i < 32) {
		Record.DrawWhich[i] = which;
		Record.DrawShapeNum[i] = shapenum;
		Record.DrawX[i] = x;
		Record.DrawY[i] = y;
		Record.DrawWindow[i] = window;
		Record.DrawFlags[i] = flags;
		Record.DrawFading[i] = fading;
	}
	Record.DrawCalls++;
}

void CNC_Record_Fill(int x1, int y1, int x2, int y2, int color)
{
	int i = Record.FillCalls;
	if (i < 32) {
		Record.FillX1[i] = x1;
		Record.FillY1[i] = y1;
		Record.FillX2[i] = x2;
		Record.FillY2[i] = y2;
		Record.FillColor[i] = color;
	}
	Record.FillCalls++;
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness reads the C++ side through.
// ---------------------------------------------------------------------------

extern "C" const CNC_Power_Record *CNC_Power_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Power_Set_Lock(int value)
{
	LockSucceeds = value;
}

extern "C" void CNC_Power_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	LockSucceeds = 1;
	ShapeSlot = 0;
	BarShapePtr = 0;
	MarkerShapePtr = 0;
	Map.IsSidebarActive = 0;
	ThePlayer.Power = 0;
	ThePlayer.Drain = 0;
}
