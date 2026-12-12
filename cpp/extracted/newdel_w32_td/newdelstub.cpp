#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "newdel_w32_td.h"
#include <stdlib.h>

static int AllocCount = 0;
static int FreeCount = 0;
static cnc_ulong LastAllocSize = 0;
static int LastAllocFlags = 0;
static void *LastAllocPtr = NULL;
static void *LastFreePtr = NULL;

void *Alloc(cnc_ulong bytes_to_alloc, MemoryFlagType flags)
{
	void *p = malloc(bytes_to_alloc ? bytes_to_alloc : 1);
	AllocCount++;
	LastAllocSize = bytes_to_alloc;
	LastAllocFlags = (int)flags;
	LastAllocPtr = p;
	return(p);
}

void Free(void const *pointer)
{
	FreeCount++;
	LastFreePtr = (void *)pointer;
	free((void *)pointer);
}

void CNC_NEWDEL_W32_TD_Reset(void)
{
	AllocCount = 0;
	FreeCount = 0;
	LastAllocSize = 0;
	LastAllocFlags = 0;
	LastAllocPtr = NULL;
	LastFreePtr = NULL;
}

int CNC_NEWDEL_W32_TD_AllocCount(void) { return(AllocCount); }
int CNC_NEWDEL_W32_TD_FreeCount(void) { return(FreeCount); }
cnc_ulong CNC_NEWDEL_W32_TD_LastAllocSize(void) { return(LastAllocSize); }
int CNC_NEWDEL_W32_TD_LastAllocFlags(void) { return(LastAllocFlags); }
void *CNC_NEWDEL_W32_TD_LastAllocPtr(void) { return(LastAllocPtr); }
void *CNC_NEWDEL_W32_TD_LastFreePtr(void) { return(LastFreePtr); }
