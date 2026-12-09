// The recorder TU for the Red Alert `LoadOptionsClass` extraction.
//
// The statics and the window/display/save-game layer the translated
// `loaddlg.cpp` calls live here, so the differential harness can compile the
// shipped body against a deterministic fixture. The same record is produced by
// `rust/cnc_loaddlg`; the harness compares them word by word.

#include "loaddlg.h"

#include <stdio.h>

// --- the record -----------------------------------------------------------

static CNC_LoadDlg_Record RECORD;

static int INPUT_QUEUE[16];
static int INPUT_HEAD;
static int INPUT_TAIL;
static int MESSAGE_QUEUE[16];
static int MESSAGE_HEAD;
static int MESSAGE_TAIL;

// --- the page fixtures ----------------------------------------------------

GraphicViewPortClass SeenBuff;
GraphicViewPortClass SeenPage;

SurfaceMonitorClass AllSurfaces;

ThemeClass Theme;
SessionClass Session;
PaletteClass GamePalette;

static KeyboardClass KeyboardInstance;
KeyboardClass * Keyboard = &KeyboardInstance;

static RemapControlType CNC_ColorScheme = {CC_GREEN};

int FontHeight;
int FontYSpacing;
int FontXSpacing;

GadgetClass * GadgetClass::Focused;

static GraphicViewPortClass * LOGIC_PAGE;

// --- the recorders --------------------------------------------------------

const CNC_LoadDlg_Record * CNC_LoadDlg_Record_Get(void)
{
	return(&RECORD);
}

void CNC_LoadDlg_Record_Reset(void)
{
	SeenBuff.Width = 640;
	SeenBuff.Height = 400;
	SeenBuff.CNC_ID = 0;

	SeenPage.Width = 640;
	SeenPage.Height = 400;
	SeenPage.CNC_ID = 1;

	LOGIC_PAGE = &SeenBuff;
	Session.Type = GAME_NORMAL;
	FontHeight = 8;
	FontYSpacing = 2;
	FontXSpacing = 1;

	RECORD = CNC_LoadDlg_Record();
	INPUT_HEAD = 0;
	INPUT_TAIL = 0;
	MESSAGE_HEAD = 0;
	MESSAGE_TAIL = 0;
}

void CNC_LoadDlg_Push_Input(int key)
{
	INPUT_QUEUE[INPUT_TAIL % 16] = key;
	INPUT_TAIL++;
}

void CNC_LoadDlg_Push_Message(int result)
{
	MESSAGE_QUEUE[MESSAGE_TAIL % 16] = result;
	MESSAGE_TAIL++;
}

KeyNumType CNC_Next_Input(void)
{
	if (INPUT_HEAD == INPUT_TAIL) return(KN_NONE);
	KeyNumType key = INPUT_QUEUE[INPUT_HEAD % 16];
	INPUT_HEAD++;
	return(key);
}

void CNC_Record_Message(int text)
{
	if (RECORD.MessageCalls < 8) {
		RECORD.MessageText[RECORD.MessageCalls] = text;
	}
	RECORD.MessageCalls++;
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	(void)this_kind;
	(void)list_kind;
	if (RECORD.AddTailCalls < 8) {
		int i = RECORD.AddTailCalls;
		RECORD.AddTailThisID[i] = this_id;
		RECORD.AddTailListID[i] = list_id;
		RECORD.AddTailThisX[i] = this_x;
		RECORD.AddTailThisY[i] = this_y;
		RECORD.AddTailThisW[i] = this_w;
		RECORD.AddTailThisH[i] = this_h;
		RECORD.AddTailListX[i] = list_x;
		RECORD.AddTailListY[i] = list_y;
		RECORD.AddTailListW[i] = list_w;
		RECORD.AddTailListH[i] = list_h;
	}
	RECORD.AddTailCalls++;
}

void CNC_Record_FlagList(void) { RECORD.FlagListCalls++; }

void CNC_Record_Input(int key)
{
	if (RECORD.InputCalls < 8) {
		RECORD.InputKeys[RECORD.InputCalls] = key;
	}
	RECORD.InputCalls++;
}

void CNC_Record_SetLogicPage(int page)
{
	if (RECORD.SetLogicCalls < 8) {
		RECORD.SetLogicPages[RECORD.SetLogicCalls] = page;
	}
	RECORD.SetLogicCalls++;
}

void CNC_Record_ListCtor(int width, int height, int line_height,
	int line_count)
{
	RECORD.ListCtorCalls++;
	RECORD.ListWidth = width;
	RECORD.ListHeight = height;
	RECORD.ListLineHeight = line_height;
	RECORD.ListLineCount = line_count;
}

void CNC_Record_EditCtor(int width, int height)
{
	RECORD.EditCtorCalls++;
	RECORD.EditWidth = width;
	RECORD.EditHeight = height;
}

void CNC_Record_EditText(char const * text, int max_len)
{
	(void)max_len;
	if (RECORD.EditTextCalls < 8) {
		RECORD.EditTextLen[RECORD.EditTextCalls] = (int)strlen(text);
	}
	RECORD.EditTextCalls++;
}

void CNC_Record_Focus(int id)
{
	if (RECORD.FocusCalls < 8) {
		RECORD.FocusID[RECORD.FocusCalls] = id;
	}
	RECORD.FocusCalls++;
}

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	RECORD.DialogBoxCalls++;
	RECORD.DialogX = x;
	RECORD.DialogY = y;
	RECORD.DialogW = w;
	RECORD.DialogH = h;
}

void CNC_Record_Caption(int id, int x, int y, int w)
{
	RECORD.CaptionCalls++;
	RECORD.CaptionID = id;
	RECORD.CaptionX = x;
	RECORD.CaptionY = y;
	RECORD.CaptionW = w;
}

void CNC_Record_Fancy(int text, int x, int y, int fore, int back, int flags)
{
	RECORD.FancyCalls++;
	RECORD.FancyText = text;
	RECORD.FancyX = x;
	RECORD.FancyY = y;
	RECORD.FancyFore = fore;
	RECORD.FancyBack = back;
	RECORD.FancyFlags = flags;
}

void CNC_Record_HideMouse(void) { RECORD.HideMouseCalls++; }
void CNC_Record_ShowMouse(void) { RECORD.ShowMouseCalls++; }
void CNC_Record_HiddenClear(void) { RECORD.HiddenClearCalls++; }
void CNC_Record_VisibleClear(void) { RECORD.VisibleClearCalls++; }
void CNC_Record_Palette(void) { RECORD.PaletteCalls++; }
void CNC_Record_LoadGame(int) { RECORD.LoadGameCalls++; }

void CNC_Record_SaveGame(int number, char const * description)
{
	(void)number;
	(void)description;
	RECORD.SaveGameCalls++;
}

void CNC_Record_DiskSpace(int) { RECORD.DiskSpaceCalls++; }
void CNC_Record_Unlink(char const *) { RECORD.UnlinkCalls++; }
void CNC_Record_Sprintf(char const *) { RECORD.SprintfCalls++; }
void CNC_Record_ClearListRemove(void) { RECORD.ClearListRemoves++; }

void CNC_Record_GetItem(int index)
{
	(void)index;
	RECORD.GetItemCalls++;
}

void CNC_Record_Keyboard(void) { RECORD.KeyboardCalls++; }
void CNC_Record_Theme(void) { RECORD.ThemeCalls++; }
void CNC_Record_Speak(void) { RECORD.SpeakCalls++; }
void CNC_Record_Speaking(void) { RECORD.SpeakingCalls++; }
void CNC_Record_Retrieve(void) { RECORD.RetrieveCalls++; }
void CNC_Record_DrawAll(int) { RECORD.DrawAllCalls++; }
void CNC_Record_Extract(void) { RECORD.ExtractCalls++; }
void CNC_Record_ToggleOn(void) { RECORD.ToggleOnCalls++; }
void CNC_Record_ToggleOff(void) { RECORD.ToggleOffCalls++; }

// --- the display/save-game layer -----------------------------------------

void GraphicViewPortClass::Clear(void)
{
	if (CNC_ID == 2) {
		CNC_Record_HiddenClear();
	} else {
		CNC_Record_VisibleClear();
	}
}

GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass & page)
{
	CNC_Record_SetLogicPage(page.CNC_ID);
	GraphicViewPortClass * old = LOGIC_PAGE;
	LOGIC_PAGE = &page;
	return(old);
}

RemapControlType * GadgetClass::Get_Color_Scheme(void)
{
	return(&CNC_ColorScheme);
}

void const * MFCD::Retrieve(char const * filename)
{
	CNC_Record_Retrieve();
	return(filename);
}

void ThemeClass::Fade_Out(void) { CNC_Record_Theme(); }

void KeyboardClass::Clear(void) { CNC_Record_Keyboard(); }

void PaletteClass::Set(void) { CNC_Record_Palette(); }

void Speak(int) { CNC_Record_Speak(); }

bool Is_Speaking(void)
{
	CNC_Record_Speaking();
	return(false);
}

void Dialog_Box(int x, int y, int w, int h) { CNC_Record_DialogBox(x, y, w, h); }
void Draw_Caption(int id, int x, int y, int w) { CNC_Record_Caption(id, x, y, w); }

void Fancy_Text_Print(int text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flags)
{
	CNC_Record_Fancy(text, (int)x, (int)y, fore ? fore->CNC_Color : -1,
		(int)back, (int)flags);
}

void Hide_Mouse(void) { CNC_Record_HideMouse(); }
void Show_Mouse(void) { CNC_Record_ShowMouse(); }
void Call_Back(void) {}

int Main_Loop(void)
{
	return(0);
}

char const * Text_String(int text)
{
	switch (text) {
		case TXT_LOAD_BUTTON: return("Load");
		case TXT_SAVE_BUTTON: return("Save");
		case TXT_DELETE_BUTTON: return("Delete");
		case TXT_CANCEL: return("Cancel");
		default: return("#");
	}
}

int String_Pixel_Width(char const * text)
{
	return(6 * (int)strlen(text));
}

int Char_Pixel_Width(char) { return(6); }

int Load_Game(int number)
{
	CNC_Record_LoadGame(number);
	return(0);
}

int Save_Game(int number, char * description)
{
	CNC_Record_SaveGame(number, description);
	return(0);
}

int Disk_Space_Available(void)
{
	CNC_Record_DiskSpace(0);
	return(100000000);
}

extern "C" int unlink(char const * path) noexcept
{
	CNC_Record_Unlink(path);
	return(0);
}

int WWMessageBox::Process(int msg, int, int, int)
{
	CNC_Record_Message(msg);
	if (MESSAGE_HEAD == MESSAGE_TAIL) return(0);
	int result = MESSAGE_QUEUE[MESSAGE_HEAD % 16];
	MESSAGE_HEAD++;
	return(result);
}

// --- the string helpers ---------------------------------------------------

void strtrim(char * string)
{
	char * source = string;
	while (*source == ' ' || *source == '\t' || *source == '\r' ||
		*source == '\n') {
		source++;
	}
	if (source != string) {
		char * destination = string;
		while ((*destination++ = *source++) != 0) {}
	}

	int length = (int)strlen(string);
	while (length > 0 && (string[length-1] == ' ' || string[length-1] == '\t' ||
		string[length-1] == '\r' || string[length-1] == '\n')) {
		string[--length] = 0;
	}
}

void _splitpath(char const * path, char *, char *, char *, char * ext)
{
	char const * dot = 0;
	char const * scan = path;

	while (*scan) {
		if (*scan == '.') dot = scan;
		scan++;
	}
	if (dot) {
		int i = 0;
		while (dot[i]) {
			ext[i] = dot[i];
			i++;
		}
		ext[i] = 0;
	} else {
		ext[0] = 0;
	}
}

int atoi(char const * text)
{
	int value = 0;
	int sign = 1;

	if (*text == '-') {
		sign = -1;
		text++;
	}
	while (*text >= '0' && *text <= '9') {
		value = value * 10 + (*text - '0');
		text++;
	}
	return(value * sign);
}
