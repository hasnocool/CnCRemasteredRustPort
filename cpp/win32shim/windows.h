// Win32 shim: <windows.h>
//
// Eight CnC modules include this. Scanning their closure shows they need only a
// dozen scalar typedefs and no API at all: the headers pull it in for `HANDLE`
// (rawfile.h), `HWND`/`UINT`/`LONG` (key.h, keyboard.h) and `HBITMAP`/`HPALETTE`
// (bmp8.h), and dde.cpp / ccdde.cpp need the callback typedefs.
//
// This shim is deliberately minimal. It exists to let those modules' *logic*
// translate; any module that actually calls a Windows API will translate but
// not link, which is the honest limit of a shim rather than a hidden one.

#ifndef CNC_SHIM_WINDOWS_H
#define CNC_SHIM_WINDOWS_H

// Real <windows.h> transitively provides these, and CnC relies on that: key.cpp
// and keyboard.cpp use `memset` and `NULL` while including only <windows.h>.
#include <cstddef>
#include <cstring>

#ifdef __cplusplus
extern "C" {
#endif

// --- Handle and pointer types ---------------------------------------------
typedef void *HANDLE;
typedef void *HWND;
typedef void *HDC;
typedef void *HBITMAP;
typedef void *HPALETTE;
typedef void *HBRUSH;
typedef void *HFONT;
typedef void *HPEN;
typedef void *HRGN;
typedef void *HINSTANCE;
typedef void *HMENU;
typedef void *HICON;
typedef void *HCURSOR;
typedef void *HGLOBAL;
typedef void *HLOCAL;
typedef char *LPSTR;
typedef char const *LPCSTR;
typedef void *LPVOID;
typedef void const *LPCVOID;
typedef unsigned short *LPWSTR;
typedef unsigned short const *LPCWSTR;
typedef unsigned short CHAR16;
typedef int INT;
typedef unsigned int UINT;
typedef long LONG;
typedef unsigned long ULONG;
typedef unsigned long DWORD;
typedef unsigned short WORD;
typedef unsigned char BYTE;
typedef int BOOL;
typedef float FLOAT;
typedef double DOUBLE;
typedef unsigned int WPARAM;
typedef long LPARAM;
typedef long LRESULT;
typedef unsigned int COLORREF;
typedef unsigned int ATOM;
// `LOWORD`/`HIWORD` shift a `lParam`; the keyboard units pass a LONG, so the
// macro widens through a pointer-sized unsigned first.
typedef unsigned long long DWORD_PTR;
typedef short SHORT;

// --- Structures ------------------------------------------------------------
typedef struct tagPOINT {
	LONG x;
	LONG y;
} POINT;

typedef struct tagRECT {
	LONG left;
	LONG top;
	LONG right;
	LONG bottom;
} RECT;

typedef struct tagMSG {
	HWND hwnd;
	UINT message;
	WPARAM wParam;
	LPARAM lParam;
	DWORD time;
	POINT pt;
} MSG;

// --- Calling conventions ---------------------------------------------------
#define CALLBACK __stdcall
#define WINAPI __stdcall
#define APIENTRY WINAPI
#define PASCAL __stdcall
#define FAR
#define NEAR

#ifdef __cplusplus
}
#endif

#endif // CNC_SHIM_WINDOWS_H
// ---------------------------------------------------------------------------
// cpp2rust pre-pass: the Win32 user32 surface `key.cpp` and `keyboard.cpp` call.
// ---------------------------------------------------------------------------
//
// Those two units are the only members of their closure that call a Windows
// API, and the shim above is deliberately type-only. Everything below is
// transcribed from the shipped calls, not guessed:
//
//   * `GetKeyState`, `GetAsyncKeyState`, `MapVirtualKey`, `ToAscii`,
//     `PeekMessage`, `GetMessage`, `TranslateMessage`, `DispatchMessage` --
//     the eight functions the shipped bodies name.
//   * The `VK_*` codes `KEY.H` defines and the bodies test. (`KEY.H` itself
//     carries the whole 0x00-0xFF table; these are the ones a live line reads,
//     plus the ones `KEY.ASM`-era code names. Only this shim side needs them:
//     the unit header's own `#define`s already cover the rest.)
//   * `WM_*` from `WINUSER.H` -- `keyboard.cpp`'s `Message_Handler` switches on
//     twelve of them.
//   * `PM_NOREMOVE` (0x0000), the `PeekMessage` flag
//     `Fill_Buffer_From_System` passes.
//   * `LOWORD`/`HIWORD`, which take the packed mouse coordinates apart:
//     `(WORD)(l)`, `(WORD)((l) >> 16)`.
//
// The implementations live in the harness, under the same names the
// translation calls, so both sides of the differential read one state.
#ifndef CNC_SHIM_WINDOWS_USER32_H
#define CNC_SHIM_WINDOWS_USER32_H

#ifdef __cplusplus
extern "C" {
#endif

typedef unsigned char BYTE;
typedef BYTE *PBYTE;
typedef WORD *LPWORD;

SHORT GetKeyState(int vKey);
SHORT GetAsyncKeyState(int vKey);
UINT MapVirtualKey(UINT uCode, UINT uMapType);
int ToAscii(UINT uVirtKey, UINT uScanCode, PBYTE lpKeyState, LPWORD lpChar,
            UINT uFlags);
BOOL PeekMessage(MSG *lpMsg, HWND hWnd, UINT wMsgFilterMin,
                 UINT wMsgFilterMax, UINT wRemoveMsg);
BOOL GetMessage(MSG *lpMsg, HWND hWnd, UINT wMsgFilterMin, UINT wMsgFilterMax);
LONG TranslateMessage(MSG const *lpMsg);
LRESULT DispatchMessage(MSG const *lpMsg);

#define LOWORD(l) ((WORD)((DWORD_PTR)(l) & 0xFFFF))
#define HIWORD(l) ((WORD)(((DWORD_PTR)(l) >> 16) & 0xFFFF))

#define VK_LBUTTON 0x01
#define VK_RBUTTON 0x02
#define VK_CANCEL 0x03
#define VK_MBUTTON 0x04
#define VK_BACK 0x08
#define VK_TAB 0x09
#define VK_CLEAR 0x0C
#define VK_RETURN 0x0D
#define VK_SHIFT 0x10
#define VK_CONTROL 0x11
#define VK_MENU 0x12
#define VK_PAUSE 0x13
#define VK_CAPITAL 0x14
#define VK_ESCAPE 0x1B
#define VK_SPACE 0x20
#define VK_PRIOR 0x21
#define VK_NEXT 0x22
#define VK_END 0x23
#define VK_HOME 0x24
#define VK_LEFT 0x25
#define VK_UP 0x26
#define VK_RIGHT 0x27
#define VK_DOWN 0x28
#define VK_SELECT 0x29
#define VK_PRINT 0x2A
#define VK_EXECUTE 0x2B
#define VK_SNAPSHOT 0x2C
#define VK_INSERT 0x2D
#define VK_DELETE 0x2E
#define VK_HELP 0x2F
#define VK_0 0x30
#define VK_1 0x31
#define VK_2 0x32
#define VK_3 0x33
#define VK_4 0x34
#define VK_5 0x35
#define VK_6 0x36
#define VK_7 0x37
#define VK_8 0x38
#define VK_9 0x39
#define VK_A 0x41
#define VK_B 0x42
#define VK_C 0x43
#define VK_D 0x44
#define VK_E 0x45
#define VK_F 0x46
#define VK_G 0x47
#define VK_H 0x48
#define VK_I 0x49
#define VK_J 0x4A
#define VK_K 0x4B
#define VK_L 0x4C
#define VK_M 0x4D
#define VK_N 0x4E
#define VK_O 0x4F
#define VK_P 0x50
#define VK_Q 0x51
#define VK_R 0x52
#define VK_S 0x53
#define VK_T 0x54
#define VK_U 0x55
#define VK_V 0x56
#define VK_W 0x57
#define VK_X 0x58
#define VK_Y 0x59
#define VK_Z 0x5A
#define VK_NUMPAD0 0x60
#define VK_NUMPAD1 0x61
#define VK_NUMPAD2 0x62
#define VK_NUMPAD3 0x63
#define VK_NUMPAD4 0x64
#define VK_NUMPAD5 0x65
#define VK_NUMPAD6 0x66
#define VK_NUMPAD7 0x67
#define VK_NUMPAD8 0x68
#define VK_NUMPAD9 0x69
#define VK_MULTIPLY 0x6A
#define VK_ADD 0x6B
#define VK_SEPARATOR 0x6C
#define VK_SUBTRACT 0x6D
#define VK_DECIMAL 0x6E
#define VK_DIVIDE 0x6F
#define VK_F1 0x70
#define VK_F2 0x71
#define VK_F3 0x72
#define VK_F4 0x73
#define VK_F5 0x74
#define VK_F6 0x75
#define VK_F7 0x76
#define VK_F8 0x77
#define VK_F9 0x78
#define VK_F10 0x79
#define VK_F11 0x7A
#define VK_F12 0x7B
#define VK_NUMLOCK 0x90
#define VK_SCROLL 0x91

#define WM_KEYDOWN 0x0100
#define WM_KEYUP 0x0101
#define WM_SYSKEYDOWN 0x0104
#define WM_SYSKEYUP 0x0105
#define WM_LBUTTONDOWN 0x0201
#define WM_LBUTTONUP 0x0202
#define WM_LBUTTONDBLCLK 0x0203
#define WM_RBUTTONDOWN 0x0204
#define WM_RBUTTONUP 0x0205
#define WM_RBUTTONDBLCLK 0x0206
#define WM_MBUTTONDOWN 0x0207
#define WM_MBUTTONUP 0x0208
#define WM_MBUTTONDBLCLK 0x0209

#define PM_NOREMOVE 0x0000

#ifdef __cplusplus
}
#endif

#endif // CNC_SHIM_WINDOWS_USER32_H
