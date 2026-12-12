#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "iconset_w32_td.h"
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

#define ID_FORM MAKE_ID('F', 'O', 'R', 'M')

int __cdecl Open_Iff_File(char const *filename)
{
	int fh;
	cnc_long type = 0;
	fh = Open_File(filename, READ);
	Read_File(fh, &type, 4L);
	if (type == ID_FORM) {
		Seek_File(fh, 4L, SEEK_CUR);
	} else {
		Close_File(fh);
		fh = WW_ERROR;
	}
	return(fh);
}

void __cdecl Close_Iff_File(int fh)
{
	if (fh != WW_ERROR) Close_File(fh);
}

cnc_ulong __cdecl Get_Iff_Chunk_Size(int fh, cnc_long id)
{
	cnc_long form = 0;
	cnc_long chunksize = 0;
	char first_iteration = TRUE;
	for (;;) {
		if (Read_File(fh, &form, 4L) != 4L && !first_iteration) break;
		if (Read_File(fh, (char *)&chunksize, 4L) != 4L && !first_iteration) break;
		chunksize = Reverse_Long(chunksize);
		if (id == form) {
			Seek_File(fh, -8L, SEEK_CUR);
			return((cnc_ulong)chunksize);
		} else {
			if (first_iteration) {
				Seek_File(fh, 12L, SEEK_SET);
				first_iteration = FALSE;
			} else {
				chunksize = (chunksize + 1) & 0xFFFFFFFEL;
				Seek_File(fh, chunksize, SEEK_CUR);
			}
		}
	}
	return(0L);
}

cnc_ulong __cdecl Read_Iff_Chunk(int fh, cnc_long id, void *buffer, cnc_ulong maxsize)
{
	cnc_long form = 0;
	cnc_ulong chunksize = 0;
	char first_iteration = TRUE;
	for (;;) {
		if (Read_File(fh, &form, 4L) != 4L && !first_iteration) break;
		if (Read_File(fh, (char *)&chunksize, 4L) != 4L && !first_iteration) break;
		chunksize = (cnc_ulong)Reverse_Long((cnc_long)chunksize);
		if (id == form) {
			maxsize = MIN(maxsize, chunksize);
			Read_File(fh, buffer, maxsize);
			chunksize = (chunksize + 1) & 0xFFFFFFFEL;
			if (maxsize < chunksize) {
				Seek_File(fh, (cnc_long)(chunksize - maxsize), SEEK_CUR);
			}
			return(maxsize);
		} else {
			if (first_iteration) {
				Seek_File(fh, 12L, SEEK_SET);
				first_iteration = FALSE;
			} else {
				chunksize = (chunksize + 1) & 0xFFFFFFFEL;
				Seek_File(fh, (cnc_long)chunksize, SEEK_CUR);
			}
		}
	}
	return(0L);
}

void CNC_ICONSET_W32_TD_Reset(void)
{
	int i;
	for (i = 0; i < 16; i++) {
		if (Files[i]) fclose(Files[i]);
		Files[i] = NULL;
	}
	OpenCalls = 0;
}

int CNC_ICONSET_W32_TD_OpenCalls(void) { return(OpenCalls); }
