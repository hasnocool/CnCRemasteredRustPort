#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/NEWDEL.CPP needs, narrowed to the reached
// slice with shipped spellings (WWMEM.H Alloc/Free/MemoryFlagType). Alloc/Free
// are recorders in newdelstub.cpp (malloc/free based, so the C++ side global
// operator new override does not recurse); CNC_NEWDEL_W32_TD_* controls drive
// both sides identically.
#ifndef NEWDEL_W32_TD_H
#define NEWDEL_W32_TD_H
#include <stddef.h>
#include <windows.h>
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef enum {
	MEM_NORMAL = 0x0000,
	MEM_NEW = 0x0001,
	MEM_CLEAR = 0x0002,
	MEM_REAL = 0x0004,
	MEM_TEMP = 0x0008,
	MEM_LOCK = 0x0010
} MemoryFlagType;

void *Alloc(cnc_ulong bytes_to_alloc, MemoryFlagType flags);
void Free(void const *pointer);

void CNC_NEWDEL_W32_TD_Reset(void);
int CNC_NEWDEL_W32_TD_AllocCount(void);
int CNC_NEWDEL_W32_TD_FreeCount(void);
cnc_ulong CNC_NEWDEL_W32_TD_LastAllocSize(void);
int CNC_NEWDEL_W32_TD_LastAllocFlags(void);
void *CNC_NEWDEL_W32_TD_LastAllocPtr(void);
void *CNC_NEWDEL_W32_TD_LastFreePtr(void);

#endif
