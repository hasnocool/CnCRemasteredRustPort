#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "loadfont_w32_td.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static FILE *Files[16];
static int OpenCalls = 0;
static int CloseCalls = 0;
static int AllocCalls = 0;
static cnc_ulong LastAllocSize = 0;

int __cdecl Open_File(char const *file_name, int mode)
{
	FILE *f;
	int i;
	OpenCalls++;
	if (mode == WRITE) {
		f = fopen(file_name, "r+b");
		if (!f) f = fopen(file_name, "w+b");
	} else {
		f = fopen(file_name, "rb");
	}
	if (!f) return(-1);
	for (i = 0; i < 16; i++) {
		if (!Files[i]) {
			Files[i] = f;
			return(i);
		}
	}
	fclose(f);
	return(-1);
}

void __cdecl Close_File(int handle)
{
	CloseCalls++;
	if (handle >= 0 && handle < 16 && Files[handle]) {
		fclose(Files[handle]);
		Files[handle] = NULL;
	}
}

cnc_long __cdecl Read_File(int handle, void *buf, cnc_ulong bytes)
{
	if (handle < 0 || handle >= 16 || !Files[handle]) return(0);
	return((cnc_long)fread(buf, 1, bytes, Files[handle]));
}

void *Alloc(cnc_ulong bytes_to_alloc, MemoryFlagType flags)
{
	(void)flags;
	AllocCalls++;
	LastAllocSize = bytes_to_alloc;
	return(malloc(bytes_to_alloc));
}

void CNC_LOADFONT_W32_TD_Reset(void)
{
	int i;
	for (i = 0; i < 16; i++) {
		if (Files[i]) fclose(Files[i]);
		Files[i] = NULL;
	}
	OpenCalls = 0;
	CloseCalls = 0;
	AllocCalls = 0;
	LastAllocSize = 0;
	FontXSpacing = 0;
	FontYSpacing = 0;
	FontPtr = NULL;
	FontWidth = 8;
	FontHeight = 8;
	FontWidthBlockPtr = NULL;
}

int CNC_LOADFONT_W32_TD_GetFontXSpacing(void) { return(FontXSpacing); }
void CNC_LOADFONT_W32_TD_SetFontXSpacing(int value) { FontXSpacing = value; }
int CNC_LOADFONT_W32_TD_GetFontYSpacing(void) { return(FontYSpacing); }
void CNC_LOADFONT_W32_TD_SetFontYSpacing(int value) { FontYSpacing = value; }
void *CNC_LOADFONT_W32_TD_GetFontPtr(void) { return((void *)FontPtr); }
void CNC_LOADFONT_W32_TD_SetFontPtr(void *ptr) { FontPtr = ptr; }
int CNC_LOADFONT_W32_TD_GetFontWidth(void) { return(FontWidth); }
void CNC_LOADFONT_W32_TD_SetFontWidth(int value) { FontWidth = (char)value; }
int CNC_LOADFONT_W32_TD_GetFontHeight(void) { return(FontHeight); }
void CNC_LOADFONT_W32_TD_SetFontHeight(int value) { FontHeight = (char)value; }
char *CNC_LOADFONT_W32_TD_GetWidthBlockPtr(void) { return(FontWidthBlockPtr); }
void CNC_LOADFONT_W32_TD_SetWidthBlockPtr(void *ptr) { FontWidthBlockPtr = (char *)ptr; }
int CNC_LOADFONT_W32_TD_OpenCalls(void) { return(OpenCalls); }
int CNC_LOADFONT_W32_TD_CloseCalls(void) { return(CloseCalls); }
int CNC_LOADFONT_W32_TD_AllocCalls(void) { return(AllocCalls); }
cnc_ulong CNC_LOADFONT_W32_TD_LastAllocSize(void) { return(LastAllocSize); }
