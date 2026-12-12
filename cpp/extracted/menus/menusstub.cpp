#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The behaviour the menu's closure carries -- recorders and scripted inputs,
// not a screen or a keyboard.
//
// `REDALERT/MENUS.CPP` is the menu arithmetic: `Select_To_Entry`,
// `Flash_Line`, `Coordinates_In_Region`, `Setup_Menu`, `Check_Menu`,
// `Do_Menu` and `Main_Menu`. Everything those live lines call that is not that
// arithmetic is defined here, so the C++ half of the differential harness
// observes exactly what the translated half observes:
//
//   * the window layer (`Set_Logic_Page`, `Hide_Mouse`, `Show_Mouse`,
//     `Window_Box`, `Change_Window`, `Call_Back`, `Delay`, `Load_Title_Page`);
//   * the two text printers, the text lookup and the fixed font metric;
//   * the keyboard and the gadget input source, both scripted from one queue;
//   * the menu tables and the absolute origin (`MenuList`, `WindowList`,
//     `WinX`/`WinY`);
//   * the option/theme/palette/random globals the menu reads and writes;
//   * the CD and expansion probes and the DDE probe.
//
// `CNC_Menus_Record_Reset` is what the harness calls before every case; the
// translated half calls the same function (it is in this TU, which cpp2rust
// translates alongside the module).
#include "menusstub.h"

#include <string.h>

static CNC_Menus_Record Record;

static int InputQueue[64];
static int InputHead;
static int InputTail;

static KeyboardClass KeyboardInstance;

GraphicViewPortClass SeenBuff = {320, 200};
GraphicViewPortClass HidPage = {320, 200};
GraphicViewPortClass SeenPage = {320, 200};
SurfaceMonitorClass AllSurfaces = {0};
MouseClass Map;
ThemeClass Theme;
PaletteClass CCPalette;
RandomStraw CryptRandom;
OptionsClass Options;
KeyboardClass *Keyboard = &KeyboardInstance;
DDEServerClass DDEServer;

cnc_ulong TickCount;
int RequiredCD;
int RunningAsDLL;
bool AntsEnabled;

int MenuList[8][8];
int WindowList[9][9];
unsigned int WinX;
unsigned int WinY;
int FontWidth = 8;
int FontHeight = 8;
int FontYSpacing = 2;

static void Record_Plain(int ch, int x, int y, unsigned fore, unsigned back,
	unsigned flag)
{
	if (Record.PlainCalls < 64) {
		CNC_Menus_Plain * p = &Record.Plain[Record.PlainCalls];
		p->ch = ch;
		p->x = x;
		p->y = y;
		p->fore = (int)fore;
		p->back = (int)back;
		p->flag = (int)flag;
	}
	Record.PlainCalls++;
}

static void Record_Fancy(int text, int x, int y, int color, unsigned back,
	unsigned flag)
{
	if (Record.FancyCalls < 16) {
		CNC_Menus_Fancy * f = &Record.Fancy[Record.FancyCalls];
		f->text = text;
		f->x = x;
		f->y = y;
		f->color = color;
		f->back = (int)back;
		f->flag = (int)flag;
	}
	Record.FancyCalls++;
}

void CNC_Record_Toggle(int on, unsigned id)
{
	if (Record.ToggleCalls < 32) {
		Record.Toggle[Record.ToggleCalls].on = on;
		Record.Toggle[Record.ToggleCalls].id = (int)id;
	}
	Record.ToggleCalls++;
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	if (Record.AddTailCalls < 16) {
		CNC_Menus_AddTail * a = &Record.AddTail[Record.AddTailCalls];
		a->this_kind = this_kind;
		a->this_id = this_id;
		a->this_x = this_x;
		a->this_y = this_y;
		a->this_w = this_w;
		a->this_h = this_h;
		a->list_kind = list_kind;
		a->list_id = list_id;
		a->list_x = list_x;
		a->list_y = list_y;
		a->list_w = list_w;
		a->list_h = list_h;
	}
	Record.AddTailCalls++;
}

void CNC_Record_Text(int id)
{
	if (Record.TextCalls < 32) {
		Record.TextID[Record.TextCalls] = id;
	}
	Record.TextCalls++;
}

void CNC_Record_Input(int key)
{
	if (Record.InputCalls < 32) {
		Record.InputKeys[Record.InputCalls] = key;
	}
	Record.InputCalls++;
}

int CNC_Next_Input(void)
{
	int key = 0;
	if (InputHead < InputTail) {
		key = InputQueue[InputHead % 64];
		InputHead++;
	}
	CNC_Record_Input(key);
	return (key);
}

KeyNumType KeyboardClass::Get(void)
{
	Record.KeyboardGets++;
	int key = 0;
	if (InputHead < InputTail) {
		key = InputQueue[InputHead % 64];
		InputHead++;
	}
	return (key);
}

int KeyboardClass::Check(void)
{
	Record.KeyboardChecks++;
	return (InputHead < InputTail);
}

KeyASCIIType KeyboardClass::To_ASCII(KeyNumType key)
{
	Record.KeyboardAscii = key & 0x0FF;
	return (key & 0x0FF);
}

void KeyboardClass::Clear(void)
{
	Record.KeyboardClears++;
}

int KeyboardClass::Down(KeyNumType)
{
	Record.KeyboardDownds++;
	return (0);
}

void GraphicViewPortClass::Blit(GraphicViewPortClass &)
{
	Record.BlitCalls++;
}

void MouseClass::Flag_To_Redraw(bool)
{
	Record.MapFlagCalls++;
}

int ThemeClass::Play_Song(int index)
{
	if (Record.ThemeCalls < 8) {
		Record.ThemeSong[Record.ThemeCalls] = index;
	}
	Record.ThemeCalls++;
	return (0);
}

void PaletteClass::Set(void)
{
	Record.PaletteSets++;
}

void RandomStraw::Seed_Byte(char seed)
{
	if (Record.CryptCalls < 8) {
		Record.CryptSeed[Record.CryptCalls] = (int)(unsigned char)seed;
	}
	Record.CryptCalls++;
}

void OptionsClass::Set_Score_Volume(fixed volume, bool)
{
	Record.ScoreVolumeValue = (int)volume;
	Record.ScoreVolumeSets++;
}

void Set_Logic_Page(GraphicViewPortClass &)
{
	Record.LogicPageSets++;
}

void Hide_Mouse(void)
{
	Record.HideMouse++;
}

void Show_Mouse(void)
{
	Record.ShowMouse++;
}

void Delay(int)
{
	Record.Delays++;
}

void Call_Back(void)
{
	Record.CallBacks++;
}

int Change_Window(int windnum)
{
	if (Record.ChangeWindowCalls < 8) {
		Record.ChangeWindow[Record.ChangeWindowCalls] = windnum;
	}
	Record.ChangeWindowCalls++;
	return (0);
}

void Window_Box(int windnum, BoxStyleEnum style)
{
	if (Record.BoxCalls < 8) {
		Record.BoxWindow[Record.BoxCalls] = windnum;
		Record.BoxStyle[Record.BoxCalls] = (int)style;
	}
	Record.BoxCalls++;
}

void Load_Title_Page(bool)
{
	Record.LoadTitle++;
}

void GetSystemTime(SYSTEMTIME * time)
{
	if (time) {
		time->wMilliseconds = 0;
	}
}

char const * Version_Name(void)
{
	return ("V1.000");
}

bool Force_CD_Available(int cd)
{
	Record.ForceCDArg = cd;
	Record.ForceCDCalls++;
	return (true);
}

bool Expansion_CS_Present(void)
{
	return (Record.Expansions != 0);
}

void Plain_Text_Print(char const * text, int x, int y, unsigned fore,
	unsigned back, TextPrintType flag)
{
	int ch = (text && text[0]) ? (unsigned char)text[0] : 0;
	Record_Plain(ch, x, y, fore, back, flag);
}

void Fancy_Text_Print(char const * text, int x, int y,
	RemapControlType * fore, unsigned back, TextPrintType flag,
	char const *)
{
	int ch = (text && text[0]) ? (unsigned char)text[0] : 0;
	int color = (fore) ? (int)fore->Color : 0;
	Record_Fancy(ch, x, y, color, back, flag);
}

void Fancy_Text_Print(char const * text, int x, int y,
	RemapControlType * fore, unsigned back, TextPrintType flag)
{
	int ch = (text && text[0]) ? (unsigned char)text[0] : 0;
	int color = (fore) ? (int)fore->Color : 0;
	Record_Fancy(ch, x, y, color, back, flag);
}

int String_Pixel_Width(char const * text)
{
	Record.StringWidthCalls++;
	return (text ? (int)(6 * strlen(text)) : 0);
}

char const * Text_String(int text)
{
	CNC_Record_Text(text);
	return ("T");
}

int Get_Mouse_X(void)
{
	return (Record.MouseX);
}

int Get_Mouse_Y(void)
{
	return (Record.MouseY);
}

char * DDEServerClass::Get_MPlayer_Game_Info(void)
{
	Record.DdeCalls++;
	return (0);
}

/* `GADGET.CPP:83-84`: the grey scheme's `Color` is 0. */
static RemapControlType Scheme = {15, 0};

RemapControlType * GadgetClass::Get_Color_Scheme(void)
{
	return (&Scheme);
}

void CNC_Menus_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
	memset(MenuList, 0, sizeof(MenuList));
	memset(WindowList, 0, sizeof(WindowList));
	WinX = 0;
	WinY = 0;
	FontWidth = 8;
	FontHeight = 8;
	FontYSpacing = 2;
	TickCount = 0;
	RequiredCD = 0;
	RunningAsDLL = 0;
	AntsEnabled = false;
	Options.ScoreVolume = fixed(0);
	AllSurfaces.SurfacesRestored = 0;
	KeyboardInstance.MouseQX = 0;
	KeyboardInstance.MouseQY = 0;
}

const CNC_Menus_Record * CNC_Menus_Record_Get(void)
{
	return (&Record);
}

void CNC_Menus_Push_Input(int key)
{
	InputQueue[InputTail % 64] = key;
	InputTail++;
}

void CNC_Menus_Set_Mouse(int x, int y)
{
	Record.MouseX = x;
	Record.MouseY = y;
	KeyboardInstance.MouseQX = x;
	KeyboardInstance.MouseQY = y;
}

void CNC_Menus_Set_Expansions(int on)
{
	Record.Expansions = on ? 1 : 0;
}

void CNC_Menus_Set_Running_As_DLL(int on)
{
	RunningAsDLL = on ? 1 : 0;
}

void CNC_Menus_Set_Required_CD(int cd)
{
	RequiredCD = cd;
}

void CNC_Menus_Set_Options_Volume(int volume)
{
	Options.ScoreVolume = fixed(volume);
}
