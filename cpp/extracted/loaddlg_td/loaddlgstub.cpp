// The recorder TU for the Tiberian Dawn `LoadOptionsClass` extraction.
//
// The statics and the window/display/save-game layer the translated
// `loaddlg.cpp` calls live here, so the differential harness can compile the
// shipped body against a deterministic fixture. The same record is produced by
// `rust/cnc_loaddlg_td`; the harness compares them word by word.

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
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
GraphicBufferClass HidPage;

SurfaceMonitorClass AllSurfaces;
MapClass Map;
void * Palette;
void * GamePalette;
int InMainLoop;
GameType GameToPlay;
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
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	SeenBuff.CNC_ID = 0;

	VisiblePage.Width = 320;
	VisiblePage.Height = 200;
	VisiblePage.CNC_ID = 1;

	HiddenPage.Width = 320;
	HiddenPage.Height = 200;
	HiddenPage.CNC_ID = 2;

	HidPage.Width = 320;
	HidPage.Height = 200;
	HidPage.CNC_ID = 3;

	LOGIC_PAGE = &SeenBuff;
	InMainLoop = 0;
	GameToPlay = GAME_NORMAL;
	FontHeight = 8;
	FontYSpacing = 2;
	FontXSpacing = 1;
	Palette = 0;
	GamePalette = 0;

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

void CNC_Record_EditFlagToRedraw(void) { RECORD.EditFlagCalls++; }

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
void CNC_Record_MapFlag(bool) { RECORD.MapFlagCalls++; }
void CNC_Record_MapRender(void) { RECORD.MapRenderCalls++; }
void CNC_Record_Title(void) { RECORD.TitleCalls++; }
void CNC_Record_BlitHid(void) { RECORD.BlitHidCalls++; }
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

// --- the display/save-game layer -----------------------------------------

void GraphicViewPortClass::Clear(void)
{
	if (CNC_ID == 2) {
		CNC_Record_HiddenClear();
	} else {
		CNC_Record_VisibleClear();
	}
}

GraphicBufferClass::GraphicBufferClass(void)
{
	Width = 0;
	Height = 0;
	CNC_ID = 3;
}

GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass & page)
{
	CNC_Record_SetLogicPage(page.CNC_ID);
	GraphicViewPortClass * old = LOGIC_PAGE;
	LOGIC_PAGE = &page;
	return(static_cast<GraphicBufferClass *>(old));
}

GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass * page)
{
	if (page == NULL) return(0);
	CNC_Record_SetLogicPage(page->CNC_ID);
	GraphicViewPortClass * old = LOGIC_PAGE;
	LOGIC_PAGE = page;
	return(static_cast<GraphicBufferClass *>(old));
}

void const * Hires_Retrieve(char const * name)
{
	return(name);
}

void Load_Title_Screen(char const *, GraphicBufferClass *, void *)
{
	CNC_Record_Title();
}

void Blit_Hid_Page_To_Seen_Buff(void) { CNC_Record_BlitHid(); }
void Set_Palette(void *) { CNC_Record_Palette(); }

void Dialog_Box(int x, int y, int w, int h) { CNC_Record_DialogBox(x, y, w, h); }
void Draw_Caption(int id, int x, int y, int w) { CNC_Record_Caption(id, x, y, w); }

void Fancy_Text_Print(int text, int x, int y, int fore, int back,
	TextPrintType flags)
{
	CNC_Record_Fancy(text, x, y, fore, back, (int)flags);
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

void MapClass::Flag_To_Redraw(bool complete) { CNC_Record_MapFlag(complete); }
void MapClass::Render(void) { CNC_Record_MapRender(); }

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

int unlink(char const * path)
{
	CNC_Record_Unlink(path);
	return(0);
}

CCMessageBoxClass CCMessageBox(void)
{
	return(CCMessageBoxClass());
}

int CCMessageBoxClass::Process(int text, int, int, int)
{
	CNC_Record_Message(text);
	if (MESSAGE_HEAD == MESSAGE_TAIL) return(0);
	int result = MESSAGE_QUEUE[MESSAGE_HEAD % 16];
	MESSAGE_HEAD++;
	return(result);
}

// --- the file-name helpers ------------------------------------------------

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
