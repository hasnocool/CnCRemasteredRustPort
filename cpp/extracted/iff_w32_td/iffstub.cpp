#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "iff_w32_td.h"
#include <stdlib.h>
#include <string.h>

static FILE *Files[16];
static int OpenCalls = 0;

cnc_long __cdecl Reverse_Long(cnc_long number)
{
	cnc_ulong n = (cnc_ulong)number;
	cnc_ulong r = ((n & 0x000000FFUL) << 24) | ((n & 0x0000FF00UL) << 8) | ((n & 0x00FF0000UL) >> 8) | ((n & 0xFF000000UL) >> 24);
	return((cnc_long)r);
}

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

void CNC_IFF_W32_TD_Reset(void)
{
	int i;
	for (i = 0; i < 16; i++) {
		if (Files[i]) fclose(Files[i]);
		Files[i] = NULL;
	}
	OpenCalls = 0;
}

int CNC_IFF_W32_TD_OpenCalls(void) { return(OpenCalls); }
