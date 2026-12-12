#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "writepcx_w32_td.h"
#include <stdio.h>
#include <string.h>

static FILE *Files[16];
static int MemCopyCalls = 0;
static int OpenCalls = 0;

GraphicBufferClass::GraphicBufferClass(void *buffer, cnc_long size)
{
	Buffer = buffer;
	Size = size;
	Allocated = FALSE;
}

GraphicViewPortClass::GraphicViewPortClass(void *buffer, cnc_long size, int width, int height, int xpos, int ypos, int xadd)
	: GraphicBuffer(buffer, size)
{
	Width = width;
	Height = height;
	XPos = xpos;
	YPos = ypos;
	XAdd = xadd;
}

int __cdecl Open_File(char const *file_name, int mode)
{
	FILE *f;
	int i;
	OpenCalls++;
	f = fopen(file_name, (mode == WRITE) ? "wb" : "rb");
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
	if (handle >= 0 && handle < 16 && Files[handle]) {
		fclose(Files[handle]);
		Files[handle] = NULL;
	}
}

cnc_long __cdecl Write_File(int handle, void const *buf, cnc_ulong bytes)
{
	if (handle < 0 || handle >= 16 || !Files[handle]) return(0);
	return((cnc_long)fwrite(buf, 1, bytes, Files[handle]));
}

void Mem_Copy(void const *source, void *dest, cnc_ulong length)
{
	MemCopyCalls++;
	memcpy(dest, source, length);
}

void CNC_WRITEPCX_W32_TD_Reset(void)
{
	int i;
	for (i = 0; i < 16; i++) {
		if (Files[i]) fclose(Files[i]);
		Files[i] = NULL;
	}
	MemCopyCalls = 0;
	OpenCalls = 0;
}

int CNC_WRITEPCX_W32_TD_MemCopyCalls(void) { return(MemCopyCalls); }
int CNC_WRITEPCX_W32_TD_OpenCalls(void) { return(OpenCalls); }
