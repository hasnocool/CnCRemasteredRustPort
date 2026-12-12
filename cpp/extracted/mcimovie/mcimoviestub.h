#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/MCIMOVIE.CPP (cnc_mcimovie): the reached
// slice of the Win32 MCI surface -- <windows.h> shim types plus the
// MCI_* parameter structs, command constants and the scripted
// mciSendCommand/mciGetErrorString/GetClientRect/ClientToScreen
// recorders. MCIMovie's body sits under #ifdef MCIMPEG, which the
// shipped DEFINES.H leaves commented out; this stub defines it (the
// cnc_debug_td CHEAT_KEYS precedent) so the shipped body translates.
// mcimoviestub.cpp is translated with the unit; lib.rs mirrors the
// record accessors.
#ifndef MCIMOVIESTUB_H
#define MCIMOVIESTUB_H

#define MCIMPEG 1

#include <stdint.h>
// Win32 LONG is 32-bit; the shared shim spells LONG as host `long`
// (64-bit), so its tagPOINT/tagRECT are 16/32 bytes. Mangle the shim
// names on include (its MSG.pt becomes the unused *_shim64 spelling;
// no unit here uses MSG) and define the Win32 layouts below.
#define tagPOINT tagPOINT_shim64
#define tagRECT tagRECT_shim64
#define POINT POINT_shim64
#define RECT RECT_shim64
#include <windows.h>
#undef tagPOINT
#undef tagRECT
#undef POINT
#undef RECT
typedef struct tagPOINT {
	int32_t x;
	int32_t y;
} POINT;
typedef struct tagRECT {
	int32_t left;
	int32_t top;
	int32_t right;
	int32_t bottom;
} RECT;
static_assert(sizeof(POINT) == 8, "Win32 POINT is 8 bytes");
static_assert(sizeof(RECT) == 16, "Win32 RECT is 16 bytes");
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef DWORD MCIERROR;
typedef POINT *LPPOINT;

#define VK_ESCAPE 0x1B
#define SW_SHOW 5

// MCI command ids (mmsystem.h / digitalv.h values).
#define MCI_OPEN 0x0803
#define MCI_CLOSE 0x0804
#define MCI_PLAY 0x0806
#define MCI_PAUSE 0x0809
#define MCI_BREAK 0x080B
#define MCI_WHERE 0x0901
#define MCI_WINDOW 0x0902
#define MCI_PUT 0x0903

// MCI command flags (distinct bits; both sides share this header).
#define MCI_WAIT 0x0002
#define MCI_OPEN_TYPE 0x2000
#define MCI_OPEN_ELEMENT 0x0010
#define MCI_DGV_WHERE_SOURCE 0x0001
#define MCI_BREAK_HWND 0x0001
#define MCI_BREAK_KEY 0x0010
#define MCI_DGV_RECT 0x0010
#define MCI_DGV_PUT_DESTINATION 0x0001
#define MCI_DGV_WINDOW_HWND 0x0001
#define MCI_DGV_WINDOW_STATE 0x0010

typedef struct tagMCI_OPEN_PARMS {
	DWORD dwCallback;
	UINT wDeviceID;
	LPCSTR lpstrDeviceType;
	LPCSTR lpstrElementName;
	LPCSTR lpstrAlias;
} MCI_OPEN_PARMS;

typedef struct tagMCI_PLAY_PARMS {
	DWORD dwCallback;
	DWORD dwFrom;
	DWORD dwTo;
} MCI_PLAY_PARMS;

typedef struct tagMCI_DGV_RECT_PARMS {
	DWORD dwCallback;
	RECT rc;
} MCI_DGV_RECT_PARMS;

typedef struct tagMCI_BREAK_PARMS {
	DWORD dwCallback;
	int nVirtKey;
	HWND hwndBreak;
} MCI_BREAK_PARMS;

typedef struct tagMCI_DGV_PUT_PARMS {
	DWORD dwCallback;
	RECT rc;
} MCI_DGV_PUT_PARMS;

typedef struct tagMCI_DGV_WINDOW_PARMS {
	DWORD dwCallback;
	HWND hWnd;
	UINT nCmdShow;
	HWND hwndParent;
} MCI_DGV_WINDOW_PARMS;

typedef struct tagWNDCLASS {
	UINT style;
	void *lpfnWndProc;
	int cbClsExtra;
	int cbWndExtra;
	HINSTANCE hInstance;
	void *hIcon;
	void *hCursor;
	void *hbrBackground;
	LPCSTR lpszMenuName;
	LPCSTR lpszClassName;
} WNDCLASS;

#ifdef __cplusplus
extern "C" {
#endif
MCIERROR mciSendCommand(UINT wDeviceID, UINT wCommand, DWORD dwFlags, DWORD_PTR dwParam);
BOOL mciGetErrorString(MCIERROR wError, LPSTR pszText, UINT cchText);
BOOL GetClientRect(HWND hWnd, RECT *lpRect);
BOOL ClientToScreen(HWND hWnd, LPPOINT lpPoint);
#ifdef __cplusplus
}
#endif

struct McimovieStubRecord {
	int SendCalls;
	unsigned int LastDevice;
	unsigned int LastCommand;
	cnc_ulong LastFlags;
	unsigned long long LastParam;
	int OpenResult;
	unsigned int OpenDeviceID;
	int WhereResult;
	int WhereLeft;
	int WhereTop;
	int WhereRight;
	int WhereBottom;
	int BreakResult;
	int PlayResult;
	int PauseResult;
	int CloseResult;
	int PutResult;
	int WindowResult;
	int GetErrorStringCalls;
	int LastErrorCode;
	char LastErrorText[64];
	int GetClientRectCalls;
	int ClientLeft;
	int ClientTop;
	int ClientRight;
	int ClientBottom;
	int ClientToScreenCalls;
	int ScreenOffX;
	int ScreenOffY;
};

#ifdef __cplusplus
extern "C" {
#endif
struct McimovieStubRecord *CNC_MCIMOVIE_Record_Get(void);
void CNC_MCIMOVIE_Record_Reset(void);
void CNC_MCIMOVIE_Open_Set(int result, unsigned int device_id);
void CNC_MCIMOVIE_Where_Set(int result, int left, int top, int right, int bottom);
void CNC_MCIMOVIE_Break_Set(int result);
void CNC_MCIMOVIE_Play_Set(int result);
void CNC_MCIMOVIE_Pause_Set(int result);
void CNC_MCIMOVIE_Close_Set(int result);
void CNC_MCIMOVIE_Put_Set(int result);
void CNC_MCIMOVIE_Window_Set(int result);
void CNC_MCIMOVIE_ClientRect_Set(int left, int top, int right, int bottom);
void CNC_MCIMOVIE_ScreenOffset_Set(int dx, int dy);
#ifdef __cplusplus
}
#endif

#endif
