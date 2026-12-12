#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/IFF.CPP needs, narrowed to the reached slice
// with shipped spellings (IFF.H MAKE_ID/IFFize_LONG, FILE.H file functions,
// MISC.H Reverse_Long, WWSTD.H WW_ERROR/MIN). File functions are real stdio
// over an fd table in iffstub.cpp (identical semantics in the generated
// stub TU); Reverse_Long is the shipped byte swap. CNC_IFF_W32_TD_* controls
// drive both sides identically.
#ifndef IFF_W32_TD_H
#define IFF_W32_TD_H
#include <windows.h>
#include <stdio.h>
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

cnc_long __cdecl Reverse_Long(cnc_long number);
int __cdecl Open_File(char const *file_name, int mode);
void __cdecl Close_File(int handle);
cnc_long __cdecl Read_File(int handle, void *buf, cnc_ulong bytes);
cnc_long __cdecl Write_File(int handle, void const *buf, cnc_ulong bytes);
cnc_ulong __cdecl Seek_File(int handle, cnc_long offset, int starting);

int __cdecl Open_Iff_File(char const *filename);
void __cdecl Close_Iff_File(int fh);
cnc_ulong __cdecl Get_Iff_Chunk_Size(int fh, cnc_long id);
cnc_ulong __cdecl Read_Iff_Chunk(int fh, cnc_long id, void *buffer, cnc_ulong maxsize);
void __cdecl Write_Iff_Chunk(int file, cnc_long id, void *buffer, cnc_long length);

void CNC_IFF_W32_TD_Reset(void);
int CNC_IFF_W32_TD_OpenCalls(void);

#endif
