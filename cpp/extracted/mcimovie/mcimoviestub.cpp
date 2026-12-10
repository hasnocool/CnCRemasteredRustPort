// mcimoviestub.cpp -- scripted MCI recorder definitions for
// REDALERT/MCIMOVIE.CPP closure. Translated with the unit; lib.rs
// mirrors the record accessors.
#include "mcimoviestub.h"
#include <cstdio>
#include <cstring>

static McimovieStubRecord record;

extern "C" MCIERROR mciSendCommand(UINT wDeviceID, UINT wCommand, DWORD dwFlags, DWORD_PTR dwParam)
{
	record.SendCalls++;
	record.LastDevice = wDeviceID;
	record.LastCommand = wCommand;
	record.LastFlags = dwFlags;
	record.LastParam = (unsigned long long)dwParam;
	switch (wCommand) {
	case MCI_OPEN:
		if (dwParam) ((MCI_OPEN_PARMS *)(void *)dwParam)->wDeviceID = record.OpenDeviceID;
		return (MCIERROR)record.OpenResult;
	case MCI_WHERE:
		if (dwParam) {
			MCI_DGV_RECT_PARMS *p = (MCI_DGV_RECT_PARMS *)(void *)dwParam;
			p->rc.left = record.WhereLeft;
			p->rc.top = record.WhereTop;
			p->rc.right = record.WhereRight;
			p->rc.bottom = record.WhereBottom;
		}
		return (MCIERROR)record.WhereResult;
	case MCI_BREAK:
		return (MCIERROR)record.BreakResult;
	case MCI_PLAY:
		return (MCIERROR)record.PlayResult;
	case MCI_PAUSE:
		return (MCIERROR)record.PauseResult;
	case MCI_CLOSE:
		return (MCIERROR)record.CloseResult;
	case MCI_PUT:
		return (MCIERROR)record.PutResult;
	case MCI_WINDOW:
		return (MCIERROR)record.WindowResult;
	default:
		return 0;
	}
}

extern "C" BOOL mciGetErrorString(MCIERROR wError, LPSTR pszText, UINT cchText)
{
	record.GetErrorStringCalls++;
	record.LastErrorCode = (int)wError;
	if (pszText && cchText > 0) {
		std::snprintf(record.LastErrorText, sizeof(record.LastErrorText), "MCIERR %d", (int)wError);
		std::snprintf(pszText, cchText, "MCIERR %d", (int)wError);
	}
	return TRUE;
}

extern "C" BOOL GetClientRect(HWND hWnd, RECT *lpRect)
{
	(void)hWnd;
	record.GetClientRectCalls++;
	if (lpRect) {
		lpRect->left = record.ClientLeft;
		lpRect->top = record.ClientTop;
		lpRect->right = record.ClientRight;
		lpRect->bottom = record.ClientBottom;
	}
	return TRUE;
}

extern "C" BOOL ClientToScreen(HWND hWnd, LPPOINT lpPoint)
{
	(void)hWnd;
	record.ClientToScreenCalls++;
	if (lpPoint) {
		lpPoint->x += record.ScreenOffX;
		lpPoint->y += record.ScreenOffY;
	}
	return TRUE;
}

extern "C" {
McimovieStubRecord *CNC_MCIMOVIE_Record_Get(void) { return &record; }
void CNC_MCIMOVIE_Record_Reset(void) { memset(&record, 0, sizeof(record)); }
void CNC_MCIMOVIE_Open_Set(int result, unsigned int device_id)
{
	record.OpenResult = result;
	record.OpenDeviceID = device_id;
}
void CNC_MCIMOVIE_Where_Set(int result, int left, int top, int right, int bottom)
{
	record.WhereResult = result;
	record.WhereLeft = left;
	record.WhereTop = top;
	record.WhereRight = right;
	record.WhereBottom = bottom;
}
void CNC_MCIMOVIE_Break_Set(int result) { record.BreakResult = result; }
void CNC_MCIMOVIE_Play_Set(int result) { record.PlayResult = result; }
void CNC_MCIMOVIE_Pause_Set(int result) { record.PauseResult = result; }
void CNC_MCIMOVIE_Close_Set(int result) { record.CloseResult = result; }
void CNC_MCIMOVIE_Put_Set(int result) { record.PutResult = result; }
void CNC_MCIMOVIE_Window_Set(int result) { record.WindowResult = result; }
void CNC_MCIMOVIE_ClientRect_Set(int left, int top, int right, int bottom)
{
	record.ClientLeft = left;
	record.ClientTop = top;
	record.ClientRight = right;
	record.ClientBottom = bottom;
}
void CNC_MCIMOVIE_ScreenOffset_Set(int dx, int dy)
{
	record.ScreenOffX = dx;
	record.ScreenOffY = dy;
}
} /* extern "C" */
