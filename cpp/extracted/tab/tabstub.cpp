#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The behaviour the tab's closure carries -- recorders, not paint.
//
// `REDALERT/TAB.CPP`'s own bodies are the module: the redraw flag, the credits
// tab shapes, the hilited tab and its label, the tab hit-test and input
// rewrite, the two activations, the one-time sizing and the money flash. The
// display, dialog and clock calls they make are the closure declared in
// `tabstub.h`. This file supplies those calls for the C++ side of the
// differential harness, recording what was asked for so the Rust side can be
// compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/tab_diff.cpp` (one
// definition per translation unit, identical tokens). The accessor is a plain
// C symbol both sides declare.
#include "tab.h"

struct CNC_Tab_Record {
	int BaseDrawItCalls;
	int BaseDrawItComplete[4];

	int ShapeCalls;
	int ShapeNum[4];
	int ShapeX[4];
	int ShapeY[4];
	int ShapeWindow[4];
	int ShapeFlags[4];

	int TextCalls;
	int TextNum[4];
	int TextX[4];
	int TextY[4];
	int TextForeColor[4];
	int TextBack[4];
	int TextFlag[4];

	int BaseAICalls;
	int BaseAIInput[4];
	int BaseAIX[4];
	int BaseAIY[4];

	int CreditsAICalls;
	int OneTimeCalls;

	int QueueOptionsCalls;

	int ActivateCalls;
	int ActivateControl[4];

	int MouseShapeCalls;
	int MouseShapeType[4];
	int MouseShapeSmall[4];

	int RetrieveCalls;
	char RetrieveName[32];

	int RawFileCalls;
	char RawFileName[32];

	int FlagToRedrawCalls;
	int FlagToRedrawComplete[4];

	/* Inputs, not recorded calls: the width the shipped `Get_Width` reports
	** and the countdown timer's two observations. */
	int TheWidth;
	int MissionTimerActive;
	int MissionTimerValue;
};

static CNC_Tab_Record Record;

GraphicViewPortClass SeenBuff;
bool Debug_Map = false;
RemapControlType MetalScheme;
MouseClass Map;
ScenarioClass Scen;
RulesClass Rule;

int GraphicViewPortClass::Get_Width(void)
{
	return Record.TheWidth;
}

RawFileClass::RawFileClass(char const * filename)
{
	int i = 0;
	if (Record.RawFileCalls < 4) {
		Record.RawFileName[0] = '\0';
		while (filename[i] != '\0' && i < 31) {
			Record.RawFileName[i] = filename[i];
			i++;
		}
		Record.RawFileName[i] = '\0';
	}
	Record.RawFileCalls++;
}

SidebarClass::SidebarClass(void)
{
}

void SidebarClass::One_Time(void)
{
	Record.OneTimeCalls++;
}

void SidebarClass::AI(KeyNumType & input, int x, int y)
{
	int i = Record.BaseAICalls;
	if (i < 4) {
		Record.BaseAIInput[i] = (int)input;
		Record.BaseAIX[i] = x;
		Record.BaseAIY[i] = y;
	}
	Record.BaseAICalls++;
}

void SidebarClass::Draw_It(bool complete)
{
	int i = Record.BaseDrawItCalls;
	if (i < 4) {
		Record.BaseDrawItComplete[i] = complete ? 1 : 0;
	}
	Record.BaseDrawItCalls++;
}

bool SidebarClass::Activate(int control)
{
	int i = Record.ActivateCalls;
	if (i < 4) {
		Record.ActivateControl[i] = control;
	}
	Record.ActivateCalls++;
	return(true);
}

void SidebarClass::Flag_To_Redraw(bool complete)
{
	int i = Record.FlagToRedrawCalls;
	if (i < 4) {
		Record.FlagToRedrawComplete[i] = complete ? 1 : 0;
	}
	Record.FlagToRedrawCalls++;
}

void CreditClass::AI(void)
{
	Record.CreditsAICalls++;
}

bool MissionTimerClass::Is_Active(void) const
{
	return Record.MissionTimerActive != 0;
}

MissionTimerClass::operator cnc_ulong(void) const
{
	return (cnc_ulong)Record.MissionTimerValue;
}

bool Override_Mouse_Shape(MouseType mouse, bool wsmall)
{
	int i = Record.MouseShapeCalls;
	if (i < 4) {
		Record.MouseShapeType[i] = (int)mouse;
		Record.MouseShapeSmall[i] = wsmall ? 1 : 0;
	}
	Record.MouseShapeCalls++;
	return(true);
}

bool Queue_Options(void)
{
	Record.QueueOptionsCalls++;
	return(true);
}

void const * MFCD::Retrieve(char const * filename)
{
	int i = 0;
	if (Record.RetrieveCalls < 4) {
		Record.RetrieveName[0] = '\0';
		while (filename[i] != '\0' && i < 31) {
			Record.RetrieveName[i] = filename[i];
			i++;
		}
		Record.RetrieveName[i] = '\0';
	}
	Record.RetrieveCalls++;
	return(&Record);
}

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags)
{
	(void)shapefile;
	int i = Record.ShapeCalls;
	if (i < 4) {
		Record.ShapeNum[i] = shapenum;
		Record.ShapeX[i] = x;
		Record.ShapeY[i] = y;
		Record.ShapeWindow[i] = (int)window;
		Record.ShapeFlags[i] = (int)flags;
	}
	Record.ShapeCalls++;
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore,
	unsigned back, TextPrintType flag, ...)
{
	int i = Record.TextCalls;
	if (i < 4) {
		Record.TextNum[i] = text;
		Record.TextX[i] = (int)x;
		Record.TextY[i] = (int)y;
		Record.TextForeColor[i] = fore != NULL ? (int)fore->Color : -1;
		Record.TextBack[i] = (int)back;
		Record.TextFlag[i] = (int)flag;
	}
	Record.TextCalls++;
}

extern "C" const CNC_Tab_Record * CNC_Tab_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. Every
** argument slot starts at -1 so an unrecorded call can never read as a
** painted zero. The inputs are reset to the shipped defaults: a 640-wide
** display, a stopped countdown timer and `TimerWarning` 2 (`RULES.CPP:204`). */
extern "C" void CNC_Tab_Record_Reset(void)
{
	int i;
	Record.BaseDrawItCalls = 0;
	Record.ShapeCalls = 0;
	Record.TextCalls = 0;
	Record.BaseAICalls = 0;
	Record.CreditsAICalls = 0;
	Record.OneTimeCalls = 0;
	Record.QueueOptionsCalls = 0;
	Record.ActivateCalls = 0;
	Record.MouseShapeCalls = 0;
	Record.RetrieveCalls = 0;
	Record.RawFileCalls = 0;
	Record.FlagToRedrawCalls = 0;
	for (i = 0; i < 4; i++) {
		Record.BaseDrawItComplete[i] = -1;
		Record.ShapeNum[i] = -1;
		Record.ShapeX[i] = -1;
		Record.ShapeY[i] = -1;
		Record.ShapeWindow[i] = -1;
		Record.ShapeFlags[i] = -1;
		Record.TextNum[i] = -1;
		Record.TextX[i] = -1;
		Record.TextY[i] = -1;
		Record.TextForeColor[i] = -1;
		Record.TextBack[i] = -1;
		Record.TextFlag[i] = -1;
		Record.BaseAIInput[i] = -1;
		Record.BaseAIX[i] = -1;
		Record.BaseAIY[i] = -1;
		Record.ActivateControl[i] = -1;
		Record.MouseShapeType[i] = -1;
		Record.MouseShapeSmall[i] = -1;
		Record.FlagToRedrawComplete[i] = -1;
	}
	for (i = 0; i < 32; i++) {
		Record.RetrieveName[i] = '\0';
		Record.RawFileName[i] = '\0';
	}
	Record.TheWidth = 640;
	Record.MissionTimerActive = 0;
	Record.MissionTimerValue = 0;

	MetalScheme.Color = 0;
	Map.MoneyFlashTimer = 0;
	Map.FlasherTimer = 0;
	Rule.TimerWarning = 2;
}

extern "C" void CNC_Tab_Record_SetWidth(int width)
{
	Record.TheWidth = width;
}

extern "C" void CNC_Tab_Record_SetMissionTimer(int value, int active)
{
	Record.MissionTimerValue = value;
	Record.MissionTimerActive = active;
}

/* The constructor leaves the record at zero; the harness always calls Reset
** first, but a direct read of a fresh process sees the reset state. */
struct CNC_Tab_Record_Initializer {
	CNC_Tab_Record_Initializer() { CNC_Tab_Record_Reset(); }
};
static CNC_Tab_Record_Initializer TheInitializer;
