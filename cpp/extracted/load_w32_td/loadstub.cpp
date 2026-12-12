#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "load_w32_td.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static FILE *Files[16];
static int LCWCalls = 0;
static int MemCopyCalls = 0;
static int OpenCalls = 0;

BufferClass::BufferClass(void *buffer, cnc_long size)
{
	Size = size;
	if (buffer) {
		Buffer = buffer;
		Allocated = FALSE;
	} else {
		Buffer = new BYTE[Size];
		Allocated = TRUE;
	}
}

BufferClass::BufferClass(cnc_long size)
{
	Size = size;
	Buffer = new BYTE[Size];
	Allocated = TRUE;
}

BufferClass::BufferClass(VOID)
{
	Buffer = NULL;
	Size = 0;
	Allocated = FALSE;
}

BufferClass::~BufferClass(VOID)
{
	if (Allocated) {
		delete[] (BYTE *)Buffer;
	}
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

cnc_long __cdecl Read_File(int handle, void *buf, cnc_ulong bytes)
{
	if (handle < 0 || handle >= 16 || !Files[handle]) return(0);
	return((cnc_long)fread(buf, 1, bytes, Files[handle]));
}

cnc_long __cdecl Write_File(int handle, void const *buf, cnc_ulong bytes)
{
	if (handle < 0 || handle >= 16 || !Files[handle]) return(0);
	return((cnc_long)fwrite(buf, 1, bytes, Files[handle]));
}

cnc_ulong __cdecl Seek_File(int handle, cnc_long offset, int starting)
{
	if (handle < 0 || handle >= 16 || !Files[handle]) return(0);
	fseek(Files[handle], offset, starting);
	return((cnc_ulong)ftell(Files[handle]));
}

cnc_ulong __cdecl File_Size(int handle)
{
	cnc_long pos, size;
	if (handle < 0 || handle >= 16 || !Files[handle]) return(0);
	pos = ftell(Files[handle]);
	fseek(Files[handle], 0, SEEK_END);
	size = ftell(Files[handle]);
	fseek(Files[handle], pos, SEEK_SET);
	return((cnc_ulong)size);
}

void *Alloc(cnc_ulong bytes_to_alloc, MemoryFlagType flags)
{
	void *p = malloc(bytes_to_alloc);
	if (p && (flags & MEM_CLEAR)) {
		memset(p, 0, bytes_to_alloc);
	}
	return(p);
}

void Free(void const *pointer)
{
	free((void *)pointer);
}

void Mem_Copy(void const *source, void *dest, cnc_ulong length)
{
	MemCopyCalls++;
	memcpy(dest, source, length);
}

extern "C" cnc_ulong __cdecl LCW_Uncompress(void *source, void *dest, cnc_ulong length)
{
	LCWCalls++;
	memcpy(dest, source, length);
	return(length);
}

void CNC_LOAD_W32_TD_Reset(void)
{
	int i;
	for (i = 0; i < 16; i++) {
		if (Files[i]) fclose(Files[i]);
		Files[i] = NULL;
	}
	LCWCalls = 0;
	MemCopyCalls = 0;
	OpenCalls = 0;
}

int CNC_LOAD_W32_TD_LCWCalls(void) { return(LCWCalls); }
int CNC_LOAD_W32_TD_MemCopyCalls(void) { return(MemCopyCalls); }
int CNC_LOAD_W32_TD_OpenCalls(void) { return(OpenCalls); }
