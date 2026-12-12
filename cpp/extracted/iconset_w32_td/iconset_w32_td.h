#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/ICONSET.CPP needs, narrowed to the reached slice
// with shipped spellings/layouts (TILE.H C&C-version IControl_Type: Icons/Map
// are unsigned char* offsets, no MapWidth/MapHeight/ColorMap -- the TD
// struct differs from the RA one), IFF.H chunk
// functions/MAKE_ID, FILE.H file functions, MEMFLAG.H MemoryFlagType,
// WWSTD.H WW_ERROR). The IFF chunk functions mirror WIN32LIB/IFF.CPP's
// algorithm exactly (including the first-iteration seek to offset 12) over
// real stdio in iconsetstub.cpp (identical semantics in the generated stub
// TU); Alloc/Free wrap malloc/free. CNC_ICONSET_W32_TD_* controls drive both
// sides identically.
#ifndef ICONSET_W32_TD_H
#define ICONSET_W32_TD_H
#include <windows.h>
#include <stdio.h>
#include <stddef.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define WW_ERROR -1
#ifndef READ
#define READ 1
#endif
#ifndef WRITE
#define WRITE 2
#endif

#define MAKE_ID(a,b,c,d) ((cnc_long)((cnc_long)d << 24) | ((cnc_long)c << 16) | ((cnc_long)b << 8) | (cnc_long)(a))
#define IFFize_LONG(a) Reverse_Long(a)
template<class T> T MIN(T a, T b) { return (b < a) ? b : a; }

typedef enum {
	MEM_NORMAL = 0x0000,
	MEM_NEW = 0x0001,
	MEM_CLEAR = 0x0002,
	MEM_REAL = 0x0004,
	MEM_TEMP = 0x0008,
	MEM_LOCK = 0x0010
} MemoryFlagType;

typedef struct {
	short Width;
	short Height;
	short Count;
	short Allocated;
	cnc_long Size;
	unsigned char *Icons;
	cnc_long Palettes;
	cnc_long Remaps;
	cnc_long TransFlag;
	unsigned char *Map;
} IControl_Type;

cnc_long __cdecl Reverse_Long(cnc_long number);
int __cdecl Open_File(char const *file_name, int mode);
void __cdecl Close_File(int handle);
cnc_long __cdecl Read_File(int handle, void *buf, cnc_ulong bytes);
cnc_long __cdecl Write_File(int handle, void const *buf, cnc_ulong bytes);
cnc_ulong __cdecl Seek_File(int handle, cnc_long offset, int starting);
void *Alloc(cnc_ulong bytes_to_alloc, MemoryFlagType flags);
void Free(void const *pointer);
inline void *Add_Long_To_Pointer(void const *ptr, cnc_long size)
{
	return((void *)((char const *)ptr + size));
}

int __cdecl Open_Iff_File(char const *filename);
void __cdecl Close_Iff_File(int fh);
cnc_ulong __cdecl Get_Iff_Chunk_Size(int fh, cnc_long id);
cnc_ulong __cdecl Read_Iff_Chunk(int fh, cnc_long id, void *buffer, cnc_ulong maxsize);

void *Load_Icon_Set(char const *filename, void *iconsetptr, cnc_long buffsize);
void Free_Icon_Set(void const *iconset);
cnc_long Get_Icon_Set_Size(void const *iconset);
int Get_Icon_Set_Width(void const *iconset);
int Get_Icon_Set_Height(void const *iconset);
void *Get_Icon_Set_Icondata(void const *iconset);
void *Get_Icon_Set_Trans(void const *iconset);
void *Get_Icon_Set_Remapdata(void const *iconset);
void *Get_Icon_Set_Palettedata(void const *iconset);
int Get_Icon_Set_Count(void const *iconset);
void *Get_Icon_Set_Map(void const *iconset);

void CNC_ICONSET_W32_TD_Reset(void);
int CNC_ICONSET_W32_TD_OpenCalls(void);

#endif
