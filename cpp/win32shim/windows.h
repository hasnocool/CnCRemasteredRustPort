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