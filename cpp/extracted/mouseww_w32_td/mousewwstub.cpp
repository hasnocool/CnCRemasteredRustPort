#include "mouseww_w32_td.h"
#include <string.h>

static int32_t StubCursorX = 0;
static int32_t StubCursorY = 0;
static int32_t CursorPosCalls = 0;
static int BeginCalls = 0;
static int EndCalls = 0;
static int KillCalls = 0;

bool GameInFocus = false;
int DLLForceMouseX = -1;
int DLLForceMouseY = -1;

void InitializeCriticalSection(LPCRITICAL_SECTION cs)
{
	cs->EnterCount = 0;
	cs->LeaveCount = 0;
	cs->InitCount = 1;
	cs->DeleteCount = 0;
}

void DeleteCriticalSection(LPCRITICAL_SECTION cs) { cs->DeleteCount++; }
void EnterCriticalSection(LPCRITICAL_SECTION cs) { cs->EnterCount++; }
void LeaveCriticalSection(LPCRITICAL_SECTION cs) { cs->LeaveCount++; }

BOOL GetCursorPos(POINT *pt)
{
	CursorPosCalls++;
	pt->x = StubCursorX;
	pt->y = StubCursorY;
	return(TRUE);
}

MMRESULT timeBeginPeriod(UINT uPeriod)
{
	(void)uPeriod;
	BeginCalls++;
	return(0);
}

MMRESULT timeEndPeriod(UINT uPeriod)
{
	(void)uPeriod;
	EndCalls++;
	return(0);
}

MMRESULT timeSetEvent(UINT uDelay, UINT uResolution, void (__stdcall *lpFunction)(UINT, UINT, uint32_t, uint32_t, uint32_t), uint32_t dwUser, UINT fuEvent)
{
	(void)uDelay;
	(void)uResolution;
	(void)lpFunction;
	(void)dwUser;
	(void)fuEvent;
	return(42);
}

MMRESULT timeKillEvent(UINT uTimerID)
{
	(void)uTimerID;
	KillCalls++;
	return(0);
}

GraphicViewPortClass::GraphicViewPortClass(void)
{
	GfxBuff = NULL;
	Width = 0;
	Height = 0;
	LockCount = 0;
}

GraphicViewPortClass::GraphicViewPortClass(GraphicBufferClass *gbuf, int width, int height)
{
	GfxBuff = gbuf;
	Width = width;
	Height = height;
	LockCount = 0;
}

void CNC_MOUSEWW_W32_TD_Reset(void)
{
	StubCursorX = 0;
	StubCursorY = 0;
	CursorPosCalls = 0;
	BeginCalls = 0;
	EndCalls = 0;
	KillCalls = 0;
	GameInFocus = false;
	DLLForceMouseX = -1;
	DLLForceMouseY = -1;
}

void CNC_MOUSEWW_W32_TD_SetCursorPos(int32_t x, int32_t y)
{
	StubCursorX = x;
	StubCursorY = y;
}

int32_t CNC_MOUSEWW_W32_TD_CursorPosCalls(void) { return(CursorPosCalls); }
void CNC_MOUSEWW_W32_TD_SetForceMouseX(int value) { DLLForceMouseX = value; }
void CNC_MOUSEWW_W32_TD_SetForceMouseY(int value) { DLLForceMouseY = value; }
int CNC_MOUSEWW_W32_TD_BeginCalls(void) { return(BeginCalls); }
int CNC_MOUSEWW_W32_TD_EndCalls(void) { return(EndCalls); }
int CNC_MOUSEWW_W32_TD_KillCalls(void) { return(KillCalls); }
