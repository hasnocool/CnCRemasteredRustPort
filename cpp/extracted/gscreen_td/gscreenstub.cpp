// The recorder TU for the Tiberian Dawn `GScreenClass` extraction.
//
// The statics and the window/display layer the translated `gscreen.cpp` calls
// live here, so the differential harness can compile the shipped body against
// a deterministic fixture. The same record is produced by
// `rust/cnc_gscreen_td`; the harness compares them word by word.

#include "gscreen.h"

#include <stdio.h>

// --- the record -----------------------------------------------------------

static CNC_GScreen_Record RECORD;

static int KEY_QUEUE[16];
static int KEY_HEAD;
static int KEY_TAIL;
static int INPUT_QUEUE[16];
static int INPUT_HEAD;
static int INPUT_TAIL;

// --- the page fixtures ----------------------------------------------------

GraphicViewPortClass SeenBuff;
GraphicBufferClass HidPage;
GraphicBufferClass HiddenPage;

MouseClass * WWMouse;
MapClass Map;
MessageListClass Messages;

static MouseClass MOUSE;
static GraphicViewPortClass * LOGIC_PAGE;

// The three static pages are labelled 0-2; the shadow page `One_Time`
// allocates is labelled 3 by the buffer constructor. The fixture is installed
// from `CNC_GScreen_Record_Reset` rather than a static constructor, so the
// translated Rust side installs it through the same routine.
static void Init_Pages(void)
{
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	SeenBuff.CNC_ID = 0;

	HidPage.Width = 320;
	HidPage.Height = 200;
	HidPage.CNC_ID = 1;

	HiddenPage.Width = 320;
	HiddenPage.Height = 200;
	HiddenPage.CNC_ID = 2;

	WWMouse = &MOUSE;
	LOGIC_PAGE = &SeenBuff;

	Map.TacLeptonWidth = 24;
	Messages.Count = 1;
}

// --- the recorders --------------------------------------------------------

extern "C" const CNC_GScreen_Record * CNC_GScreen_Record_Get(void)
{
	return(&RECORD);
}

extern "C" void CNC_GScreen_Record_Reset(void)
{
	Init_Pages();
	RECORD = CNC_GScreen_Record();
	KEY_HEAD = 0;
	KEY_TAIL = 0;
	INPUT_HEAD = 0;
	INPUT_TAIL = 0;
	LOGIC_PAGE = &SeenBuff;
}

extern "C" void CNC_GScreen_Push_Key(int key)
{
	KEY_QUEUE[KEY_TAIL % 16] = key;
	KEY_TAIL++;
}

extern "C" void CNC_GScreen_Push_Input(int key)
{
	INPUT_QUEUE[INPUT_TAIL % 16] = key;
	INPUT_TAIL++;
}

KeyNumType CNC_Peek_Key(void)
{
	if (KEY_HEAD == KEY_TAIL) return(KN_NONE);
	return(KEY_QUEUE[KEY_HEAD % 16]);
}

KeyNumType CNC_Next_Key(void)
{
	if (KEY_HEAD == KEY_TAIL) return(KN_NONE);
	KeyNumType key = KEY_QUEUE[KEY_HEAD % 16];
	KEY_HEAD++;
	return(key);
}

KeyNumType CNC_Next_Input(void)
{
	if (INPUT_HEAD == INPUT_TAIL) return(KN_NONE);
	KeyNumType key = INPUT_QUEUE[INPUT_HEAD % 16];
	INPUT_HEAD++;
	return(key);
}

void CNC_Record_NewShadow(int w, int h)
{
	RECORD.NewShadowCalls++;
	RECORD.ShadowW = w;
	RECORD.ShadowH = h;
}

void CNC_Record_Clear(int page)
{
	if (page == 2) {
		RECORD.HiddenClears++;
	} else {
		RECORD.ShadowClears++;
	}
}

void CNC_Record_SetLogicPage(int page)
{
	if (RECORD.SetLogicCalls < 8) {
		RECORD.SetLogicPages[RECORD.SetLogicCalls] = page;
	}
	RECORD.SetLogicCalls++;
}

void CNC_Record_AddTail(int this_kind, int this_id, int list_kind, int list_id)
{
	(void)this_kind;
	(void)list_kind;
	if (RECORD.AddTailCalls < 8) {
		RECORD.AddTailThisID[RECORD.AddTailCalls] = this_id;
		RECORD.AddTailListID[RECORD.AddTailCalls] = list_id;
	}
	RECORD.AddTailCalls++;
}

void CNC_Record_Remove(int page)
{
	if (RECORD.RemoveCalls < 8) {
		RECORD.RemoveID[RECORD.RemoveCalls] = page;
	}
	RECORD.RemoveCalls++;
}

void CNC_Record_DrawAll(int forced)
{
	if (RECORD.DrawAllCalls < 8) {
		RECORD.DrawAllForced[RECORD.DrawAllCalls] = forced;
	}
	RECORD.DrawAllCalls++;
}

void CNC_Record_DrawVisit(int, int, int, int)
{
	RECORD.VisitCalls++;
}

void CNC_Record_Input(int key)
{
	if (RECORD.InputCalls < 8) {
		RECORD.InputKeys[RECORD.InputCalls] = key;
	}
	RECORD.InputCalls++;
}

void CNC_Record_IsList(int result)
{
	if (RECORD.IsListCalls < 8) {
		RECORD.IsListResult[RECORD.IsListCalls] = result;
	}
	RECORD.IsListCalls++;
}

void CNC_Record_KeyCheck(int key)
{
	if (RECORD.KeyCheckCalls < 8) {
		RECORD.KeyCheckResult[RECORD.KeyCheckCalls] = key;
	}
	RECORD.KeyCheckCalls++;
}

void CNC_Record_KeyGet(int key)
{
	if (RECORD.KeyGetCalls < 8) {
		RECORD.KeyGetResult[RECORD.KeyGetCalls] = key;
	}
	RECORD.KeyGetCalls++;
}

void CNC_Record_MouseX(int) { RECORD.MouseXCalls++; }
void CNC_Record_MouseY(int) { RECORD.MouseYCalls++; }

void CNC_Record_DrawIt(int forced)
{
	if (RECORD.DrawItCalls < 8) {
		RECORD.DrawItForced[RECORD.DrawItCalls] = forced;
	}
	RECORD.DrawItCalls++;
}

void CNC_Record_AI(int key)
{
	if (RECORD.AICalls < 8) {
		RECORD.AIKeys[RECORD.AICalls] = key;
	}
	RECORD.AICalls++;
}

void CNC_Record_MapFlag(bool) { RECORD.MapFlagCalls++; }
void CNC_Record_MapRender(void) { RECORD.MapRenderCalls++; }

void CNC_Record_MsgWidth(int width)
{
	RECORD.MsgWidthCalls++;
	RECORD.MsgWidth = width;
}

void CNC_Record_MsgDraw(int) { RECORD.MsgDrawCalls++; }

void CNC_Record_Blit(int src, int dst)
{
	RECORD.BlitCalls++;
	RECORD.BlitSrc = src;
	RECORD.BlitDst = dst;
}

void CNC_Record_MouseDraw(int) { RECORD.MouseDrawCalls++; }
void CNC_Record_MouseErase(int) { RECORD.MouseEraseCalls++; }

// --- the window/display layer --------------------------------------------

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

KeyNumType Keyboard::Check(void)
{
	KeyNumType key = CNC_Peek_Key();
	CNC_Record_KeyCheck((int)key);
	return(key);
}

KeyNumType Keyboard::Get(void)
{
	KeyNumType key = CNC_Next_Key();
	CNC_Record_KeyGet((int)key);
	return(key);
}

int Keyboard::Mouse_X(void)
{
	CNC_Record_MouseX(10);
	return(10);
}

int Keyboard::Mouse_Y(void)
{
	CNC_Record_MouseY(20);
	return(20);
}

void MouseClass::Draw_Mouse(GraphicBufferClass * page)
{
	CNC_Record_MouseDraw(page ? page->CNC_ID : -1);
}

void MouseClass::Erase_Mouse(GraphicBufferClass * page, int)
{
	CNC_Record_MouseErase(page ? page->CNC_ID : -1);
}

void MapClass::Flag_To_Redraw(bool complete)
{
	CNC_Record_MapFlag(complete);
}

void MapClass::Render(void)
{
	CNC_Record_MapRender();
}

int Lepton_To_Cell(int leptons)
{
	return((int)(((unsigned)(leptons + 0x0080)) >> 8));
}

void MessageListClass::Set_Width(int width)
{
	CNC_Record_MsgWidth(width);
}

void MessageListClass::Draw(void)
{
	CNC_Record_MsgDraw(Count);
}
