#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/LOADFONT.CPP needs, narrowed to the reached slice
// with shipped spellings (FONT.H globals/prototype, FILE.H READ/Open_File/
// Read_File/Close_File, MEMFLAG.H Alloc/MEM_NORMAL, WWSTD.H IBM). The six
// font globals are defined in loadfont.cpp with shipped initializers.
// Open_File/Read_File/Close_File/Alloc live in loadfontstub.cpp (real stdio
// fd table + malloc, iff_w32 precedent); CNC_LOADFONT_W32_TD_* controls drive both sides.
#ifndef LOADFONT_W32_TD_H
#define LOADFONT_W32_TD_H
#include <windows.h>
#include <stddef.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef IBM
#define IBM TRUE
#endif

#define READ	1
#define WRITE	2

typedef enum {
	MEM_NORMAL = 0x0000,
	MEM_NEW = 0x0001,
	MEM_CLEAR = 0x0002,
	MEM_REAL = 0x0004,
	MEM_TEMP = 0x0008,
	MEM_LOCK = 0x0010
} MemoryFlagType;

int __cdecl Open_File(char const *file_name, int mode);
void __cdecl Close_File(int handle);
cnc_long __cdecl Read_File(int handle, void *buf, cnc_ulong bytes);
void *Alloc(cnc_ulong bytes_to_alloc, MemoryFlagType flags);

extern "C" int FontXSpacing;
extern "C" int FontYSpacing;
extern "C" void const *FontPtr;
extern char FontWidth;
extern char FontHeight;
extern char *FontWidthBlockPtr;

void * __cdecl Load_Font(char const *name);

void CNC_LOADFONT_W32_TD_Reset(void);
int CNC_LOADFONT_W32_TD_GetFontXSpacing(void);
void CNC_LOADFONT_W32_TD_SetFontXSpacing(int value);
int CNC_LOADFONT_W32_TD_GetFontYSpacing(void);
void CNC_LOADFONT_W32_TD_SetFontYSpacing(int value);
void *CNC_LOADFONT_W32_TD_GetFontPtr(void);
void CNC_LOADFONT_W32_TD_SetFontPtr(void *ptr);
int CNC_LOADFONT_W32_TD_GetFontWidth(void);
void CNC_LOADFONT_W32_TD_SetFontWidth(int value);
int CNC_LOADFONT_W32_TD_GetFontHeight(void);
void CNC_LOADFONT_W32_TD_SetFontHeight(int value);
char *CNC_LOADFONT_W32_TD_GetWidthBlockPtr(void);
void CNC_LOADFONT_W32_TD_SetWidthBlockPtr(void *ptr);
int CNC_LOADFONT_W32_TD_OpenCalls(void);
int CNC_LOADFONT_W32_TD_CloseCalls(void);
int CNC_LOADFONT_W32_TD_AllocCalls(void);
cnc_ulong CNC_LOADFONT_W32_TD_LastAllocSize(void);

#endif
