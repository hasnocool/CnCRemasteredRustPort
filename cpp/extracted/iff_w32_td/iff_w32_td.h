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

#define MAKE_ID(a,b,c,d) ((long)((long)d << 24) | ((long)c << 16) | ((long)b << 8) | (long)(a))
#define IFFize_LONG(a) Reverse_Long(a)

template<class T> T MIN(T a, T b) { return (b < a) ? b : a; }

long __cdecl Reverse_Long(long number);
int __cdecl Open_File(char const *file_name, int mode);
void __cdecl Close_File(int handle);
long __cdecl Read_File(int handle, void *buf, unsigned long bytes);
long __cdecl Write_File(int handle, void const *buf, unsigned long bytes);
unsigned long __cdecl Seek_File(int handle, long offset, int starting);

int __cdecl Open_Iff_File(char const *filename);
void __cdecl Close_Iff_File(int fh);
unsigned long __cdecl Get_Iff_Chunk_Size(int fh, long id);
unsigned long __cdecl Read_Iff_Chunk(int fh, long id, void *buffer, unsigned long maxsize);
void __cdecl Write_Iff_Chunk(int file, long id, void *buffer, long length);

void CNC_IFF_W32_TD_Reset(void);
int CNC_IFF_W32_TD_OpenCalls(void);

#endif
