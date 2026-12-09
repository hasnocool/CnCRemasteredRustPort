// The behaviour the power-bar closure carries -- recorders.
//
// `TIBERIANDAWN/POWER.CPP` is the power bar's arithmetic: the constructor's
// null state, the geometry `One_Time` derives from the resolution factor, the
// `Draw_It` clip windows and shape draws, the `AI` bounce animation toward the
// desired heights, `Power_Height`'s diminishing-steps curve, the
// `Refresh_Cells` sidebar intercept and the button's help text. Everything it
// calls that is not that arithmetic lives here as a recorder (C++ side) or in
// `rust/cnc_power_td` (Rust side), so the differential harness can compare
// both without a display.
//
// The record layout is repeated verbatim in `cpp/harness/power_td_diff.cpp`
// and `rust/cnc_power_td/src/lib.rs`.
#include "power.h"

#include <string.h>

/* The power bar's own statics (`POWER.CPP:37-41`) are defined by the shipped
** unit and translated on the Rust side; the stub only declares them. */
GraphicViewPortClass SeenBuff;
GraphicViewPortClass *LogicPage = &SeenBuff;

/* `POWER.H:45-46` declares the two virtual file-I/O members; their shipped
** bodies live in the sidebar chain (`SIDEBAR.CPP`), outside this unit's
** closure and never reached by any live line here. The definitions exist so
** the vtable links. */
void PowerClass::Code_Pointers(void) {}
void PowerClass::Decode_Pointers(void) {}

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
	int RetrieveWhich[16];	/* 0 mix, 1 hires */
	int RetrieveName[16];	/* 0 POWER.SHP, 1 HPOWER.SHP, 2 PWRBAR.SHP */

	int LockCalls;
	int LockResult[32];

	int UnlockCalls;

	int DrawCalls;
	int DrawWhich[32];		/* 0 unknown, 1 the mix shape, 2 the hires bar */
	int DrawShapeNum[32];
	int DrawX[32];
	int DrawY[32];
	int DrawWindow[32];
	int DrawFlags[32];
};

static CNC_Power_Record Record;

/* The display globals (`EXTERNS.H`, `GLOBALS.CPP`). */
static int ScreenWidth = 320;
static int ScreenHeight = 200;
static int LockSucceeds = 1;

int GraphicViewPortClass::Get_Width(void) { return(ScreenWidth); }
int GraphicViewPortClass::Get_Height(void) { return(ScreenHeight); }

/* The shape pointers the two lookups handed out, so `CC_Draw_Shape` can
** record which shape a draw names. Pointer identity is compared inside one
** process; the harness compares the recorded `DrawWhich`, never the
** pointers. */
static char ShapeBuf[256];
static int ShapeSlot;
static void const * MixShapePtr;
static void const * HiresShapePtr;

void const * MixFileClass::Retrieve(char const *filename)
{
	int name = 2;
	if (filename) {
		if (!strcmp(filename, "POWER.SHP")) {
			name = 0;
		} else if (!strcmp(filename, "HPOWER.SHP")) {
			name = 1;
		}
	}
	CNC_Record_Retrieve(0, name);
	MixShapePtr = ShapeBuf + ShapeSlot;
	ShapeSlot += 16;
	return(MixShapePtr);
}

void const * Hires_Retrieve(char *name)
{
	(void)name;
	CNC_Record_Retrieve(1, 2);
	HiresShapePtr = ShapeBuf + ShapeSlot;
	ShapeSlot += 16;
	return(HiresShapePtr);
}

void CC_Draw_Shape(void const *shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags)
{
	int which = 0;
	if (shapefile == HiresShapePtr) {
		which = 2;
	} else if (shapefile == MixShapePtr) {
		which = 1;
	}
	CNC_Record_Draw(which, shapenum, x, y, (int)window, (int)flags);
}

/* `JSHELL.H:135`'s shipped clamp (`CONQUER.CPP`'s helper, the same shape the
** DOS build's `Bound` carried). */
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

/* `CONQUER.CPP:4205-4207`, body verbatim over the `SeenBuff` recorder. */
int Get_Resolution_Factor(void)
{
	return ((SeenBuff.Get_Width() == 320) ? 0 : 1);
}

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

/* `HOUSE.CPP:4669-4680`, the shipped branches; `Cardinal_To_Fixed(Drain,
** Power)` is the 8-bit fixed-point shift `(Power << 8) / Drain`
** (`COORD.CPP:313-320`'s shipped divisor). `Validate` is the shipped debug
** access check, not arithmetic. */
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
int WindowList[8][8];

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

/* `GADGET.CPP:351-363`'s shape: true iff any flag is active; the
** `IsToRepaint`/`Sticky_Process` side effects are the input dispatcher's,
** not this unit's. */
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
	RadWidth = 0;
	RadY = 0;
	RadHeight = 0;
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
	int flags)
{
	int i = Record.DrawCalls;
	if (i < 32) {
		Record.DrawWhich[i] = which;
		Record.DrawShapeNum[i] = shapenum;
		Record.DrawX[i] = x;
		Record.DrawY[i] = y;
		Record.DrawWindow[i] = window;
		Record.DrawFlags[i] = flags;
	}
	Record.DrawCalls++;
}

extern "C" const CNC_Power_Record *CNC_Power_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Power_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	memset(WindowList, 0, sizeof(WindowList));
	ScreenWidth = 320;
	ScreenHeight = 200;
	LockSucceeds = 1;
	ShapeSlot = 0;
	MixShapePtr = 0;
	HiresShapePtr = 0;
	Map.IsSidebarActive = 0;
	Map.RadWidth = 0;
	Map.RadY = 0;
	Map.RadHeight = 0;
	ThePlayer.Power = 0;
	ThePlayer.Drain = 0;
}

extern "C" void CNC_Power_Set_Screen(int width, int height)
{
	ScreenWidth = width;
	ScreenHeight = height;
}

extern "C" void CNC_Power_Set_Lock(int value)
{
	LockSucceeds = value;
}

extern "C" void CNC_Power_Set_Sidebar(int active)
{
	Map.IsSidebarActive = active ? 1 : 0;
}

extern "C" void CNC_Power_Set_Map(int radwidth, int rady, int radheight)
{
	Map.RadWidth = radwidth;
	Map.RadY = rady;
	Map.RadHeight = radheight;
}

extern "C" void CNC_Power_Set_House(int power, int drain)
{
	ThePlayer.Power = power;
	ThePlayer.Drain = drain;
}

extern "C" const int *CNC_Power_Window_Get(void)
{
	return(&WindowList[0][0]);
}
