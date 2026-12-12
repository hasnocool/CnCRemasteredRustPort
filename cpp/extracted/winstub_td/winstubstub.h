#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for WINSTUB.CPP (TIBERIANDAWN): focus/sound/palette leaves,
// the message-box and mouse/keyboard hooks Memory_Error_Handler
// drives, and the PCX file/buffer types Read_PCX_File decodes into.
//
// Every leaf is a recorder (counters + last-args in CNC_Winstub_*
// globals or on the global stub objects) defined in winstubstub.cpp,
// translated with the unit, so both halves record identically. Two
// documented harness deviations from shipped behaviour: the stub
// ExitProcess records instead of terminating (Memory_Error_Handler
// must return for the harness to compare), and KeyboardClass::Check
// flips ReadyToQuit after a scripted number of calls (the shipped
// loop exits only when the window procedure sets it).
#ifndef WINSTUBSTUB_H
#define WINSTUBSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#ifndef __cdecl
#define __cdecl
#endif

#ifndef MIN
#define MIN(a, b) (((a) < (b)) ? (a) : (b))
#endif

typedef void *HANDLE;
typedef void *HWND;
typedef unsigned int UINT;
// Win32 UINT_PTR (WPARAM) and LONG_PTR (LPARAM) are 32-bit on Win32;
// uintptr_t/intptr_t would silently give the host's 64-bit widths.
// DLGPROC is a pointer-sized dialog proc, not an integer.
typedef uint32_t WPARAM;
typedef int32_t LPARAM;
typedef int BOOL;
typedef unsigned char BYTE;
typedef char const *LPCTSTR;
typedef void *DLGPROC;
static_assert(sizeof(WPARAM) == 4, "WPARAM must be Win32 32-bit");
static_assert(sizeof(LPARAM) == 4, "LPARAM must be Win32 32-bit");
static_assert(sizeof(DLGPROC) == sizeof(void *), "DLGPROC must be pointer-sized");

#define INVALID_HANDLE_VALUE ((HANDLE)(intptr_t)-1)
#define WM_DESTROY 0x0002
#define WM_USER 0x0400

#define TEXT_MEMORY_ERROR "Error - out of memory."
#define TEXT_ABORT "Abort"

enum FileAccessType {
	READ = 0,
	WRITE = 1
};

typedef struct {
	char red;
	char green;
	char blue;
} RGB;

typedef struct {
	char id;
	char version;
	char encoding;
	char pixelsize;
	short x;
	short y;
	short width;
	short height;
	short xres;
	short yres;
	RGB ega_palette[16];
	char nothing;
	char color_planes;
	short byte_per_line;
	short palette_type;
	char filler[58];
} PCX_HEADER;

class GraphicViewPortClass;
class GraphicBufferClass;

class GraphicViewPortClass {
public:
	int Width;
	int Height;
	unsigned char *Buffer;
	int LockCount;
	int ClearCalls;
	int BlitCalls;
	int LastSrcW;
	int LastSrcH;
	GraphicViewPortClass(void);
	void Clear(void);
	int Get_LockCount(void);
};

class GraphicBufferClass {
public:
	int Width;
	int Height;
	unsigned char *Buffer;
	cnc_long Size;
	bool Owned;
	GraphicBufferClass(int width, int height, unsigned char *buffer, cnc_long size);
	~GraphicBufferClass(void);
	unsigned char *Get_Buffer(void);
	void Blit(GraphicViewPortClass &dst);
};

class CCFileClass {
public:
	char Name[32];
	unsigned char const *Data;
	int Len;
	int Pos;
	bool Available;
	bool IsOpen;
	CCFileClass(char const *name);
	bool Is_Available(void);
	int Open(FileAccessType mode);
	int Read(void *buf, int len);
	int Seek(cnc_long offset, int whence);
	void Close(void);
};

typedef enum ThemeType : char {
	THEME_NONE=-1,
	THEME_FIRST=0
} ThemeType;

class ThemeClass {
public:
	int SuspendCalls;
	int StopCalls;
	int WhatPlayingCalls;
	ThemeType Playing;
	ThemeClass(void);
	void Suspend(void);
	void Stop(void);
	ThemeType What_Is_Playing(void);
};

class MapStub {
public:
	int FlagCalls;
	bool LastFlag;
	MapStub(void);
	void Flag_To_Redraw(bool flag);
};

class MouseClass {
public:
	int ClearCalls;
	int SetCalls;
	MouseClass(void);
	void Clear_Cursor_Clip(void);
	void Set_Cursor_Clip(void);
};

class PaletteClass {
public:
	int SetCalls;
	PaletteClass(void);
	void Set(void);
};

class KeyboardStub {
public:
	int CheckCalls;
	KeyboardStub(void);
	void Check(void);
};

class WWMessageBox {
public:
	WWMessageBox(void);
	int Process(char const *a, char const *b, bool c);
};

class CCMessageBox {
public:
	CCMessageBox(void);
	int Process(char const *a, char const *b, bool c);
};

extern ThemeClass Theme;
extern MapStub Map;
extern MouseClass *WWMouse;
extern GraphicViewPortClass VisiblePage;
extern GraphicViewPortClass HiddenPage;
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern PaletteClass CCPalette;
extern KeyboardStub *Keyboard;
extern bool ReadyToQuit;
extern int SoundOn;
extern unsigned char *GamePalette;
extern HANDLE MainWindow;

extern unsigned char PaletteInterpolationTable[256][256];
extern unsigned char *InterpolatedPalettes[100];
extern BOOL PalettesRead;
extern unsigned int PaletteCounter;

void Stop_Primary_Sound_Buffer(void);
void Start_Primary_Sound_Buffer(int flag);
void Restore_Cached_Icons(void);
void Invalidate_Cached_Icons(void);
void Increase_Palette_Luminance(unsigned char *palette, int red_percentage, int green_percentage, int blue_percentage, int cap);
void Set_Palette(unsigned char *palette);
int Get_Mouse_State(void);
void Show_Mouse(void);
int PostMessage(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam);
void ExitProcess(UINT code);
void GlyphX_Debug_Print(char const *text);

// Recorder state (winstubstub.cpp).
extern int CNC_Winstub_StopSoundCalls;
extern int CNC_Winstub_StartSoundCalls;
extern int CNC_Winstub_StartSoundLastArg;
extern int CNC_Winstub_RestoreIconsCalls;
extern int CNC_Winstub_IncreaseCalls;
extern int CNC_Winstub_IncreaseLast[4];
extern unsigned char *CNC_Winstub_IncreasePalette;
extern int CNC_Winstub_SetPaletteCalls;
extern unsigned char *CNC_Winstub_SetPaletteLast;
extern int CNC_Winstub_MouseStateCalls;
extern int CNC_Winstub_MouseTrueRemaining;
extern int CNC_Winstub_ShowMouseCalls;
extern int CNC_Winstub_PostMessageCalls;
extern UINT CNC_Winstub_PostLastMsg;
extern WPARAM CNC_Winstub_PostLastW;
extern LPARAM CNC_Winstub_PostLastL;
extern void *CNC_Winstub_PostLastHwnd;
extern int CNC_Winstub_ExitCalls;
extern UINT CNC_Winstub_ExitCode;
extern int CNC_Winstub_MsgBoxCalls;
extern char CNC_Winstub_MsgBoxA[128];
extern char CNC_Winstub_MsgBoxB[128];
extern int CNC_Winstub_MsgBoxC;
extern int CNC_Winstub_QuitAfter;
extern int CNC_Winstub_InvalidateIconsCalls;
extern int CNC_Winstub_GlyphCalls;
extern char CNC_Winstub_GlyphText[128];

void CNC_Winstub_ResetRecorders(void);
void CNC_Winstub_RegisterFile(char const *name, unsigned char const *data, int len);

#endif
