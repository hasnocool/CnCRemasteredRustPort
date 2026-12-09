#ifndef _2KEYFRAMSTUB_H_
#define _2KEYFRAMSTUB_H_

#include <stddef.h>
#include <string.h>
#include <stdint.h>

// Win32 pinned widths
typedef int BOOL;
typedef uint32_t DWORD;
typedef unsigned short WORD;
typedef unsigned char BYTE;
typedef uint32_t ULONG;
typedef int32_t LONG;

#ifndef NULL
#define NULL ((void*)0)
#endif

// From DEFINES.H
#define TRUE 1
#define FALSE 0
#define MAX_SLOTS 1500
#define THEATER_SLOT_START 1000

#define SUBFRAMEOFFS 7

// KeyFrameType enum from DEFINES.H:3559-3564
enum KeyFrameType {
	KF_NUMBER   = 0x08,
	KF_LCW      = 0x10,
	KF_DELTA    = 0x20,
	KF_KEYDELTA = 0x40,
	KF_KEYFRAME = 0x80,
	KF_MASK     = 0xF0
};

#define INITIAL_BIG_SHAPE_BUFFER_SIZE 8000000
#define THEATER_BIG_SHAPE_BUFFER_SIZE 4000000
#define UNCOMPRESS_MAGIC_NUMBER 56789

// From MEMFLAG.H
#define MEM_NORMAL 0x0000

// From function.h / WWALLOC.H / WINSTUB.CPP
extern "C" {
	void *Alloc(uint32_t bytes_to_alloc, uint32_t flags);
	void *Resize_Alloc(void const *original_ptr, uint32_t new_size_in_bytes);
	void Memory_Error_Handler(void);
}

// From MEMFLAG.H / WWALLOC.H
extern void (*Memory_Error)(void);
extern void (*Memory_Error_Exit)(char *string);

// From MEMFLAG.H:94 inline
inline void *Add_Long_To_Pointer(void const *ptr, int32_t size) {
	return (void *)((char const *)ptr + size);
}

// From MiscAsm.cpp
void Mem_Copy(void const *source, void *dest, uint32_t bytes_to_copy);

// From IFF.H / LCWUNCMP.CPP
uint32_t __cdecl LCW_Uncompress(void *source, void *dest, uint32_t length);

// From WSA.H / DrawMisc.cpp (assembly)
unsigned int __cdecl Apply_XOR_Delta(char *target, char *delta);

// Global state - declare as extern to avoid redefinition with 2keyfram.cpp
extern "C" {
	extern unsigned BigShapeBufferLength;
	extern unsigned TheaterShapeBufferLength;
	extern char *BigShapeBufferStart;
	extern char *TheaterShapeBufferStart;
	extern BOOL UseBigShapeBuffer;
	extern bool IsTheaterShape;
#ifdef FIXIT_SCORE_CRASH
	extern bool OriginalUseBigShapeBuffer;
#endif
	extern char *BigShapeBufferPtr;
	extern int TotalBigShapes;
	extern BOOL ReallocShapeBufferFlag;
	extern char *TheaterShapeBufferPtr;
	extern int TotalTheaterShapes;
	extern char **KeyFrameSlots[MAX_SLOTS];
	extern int TotalSlotsUsed;
	extern int TheaterSlotsUsed;
}

// Macro from 2KEYFRAM.CPP:44
#define Apply_Delta(buffer, delta) Apply_XOR_Delta((char*)(buffer), (char*)(delta))

#endif // _2KEYFRAMSTUB_H_