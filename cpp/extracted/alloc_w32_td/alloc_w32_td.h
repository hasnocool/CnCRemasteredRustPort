#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/ALLOC.CPP needs, narrowed to the reached slice
// with shipped spellings (MEMFLAG.H MemoryFlagType/prototypes, WWMEM.H).
// WIN32 is defined here (the shipped build defines it; TIMER.H does the
// same), selecting the malloc branch of Alloc/Free. No stub TU: the only
// external calls are libc malloc/free/realloc/memset.
#ifndef ALLOC_W32_TD_H
#define ALLOC_W32_TD_H
#ifndef WIN32
#define WIN32 1
#endif
#include <windows.h>
#include <stddef.h>
typedef void VOID;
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
void DPMI_Lock(VOID const *ptr, cnc_long const size);
void DPMI_Unlock(void const *ptr, cnc_long const size);
void *Resize_Alloc(void *original_ptr, cnc_ulong new_size_in_bytes);
cnc_long Ram_Free(MemoryFlagType flag);
cnc_long Heap_Size(MemoryFlagType flag);
cnc_long Total_Ram_Free(MemoryFlagType flag);

extern void (*Memory_Error)(void);
extern void (*Memory_Error_Exit)(char *string);
extern cnc_ulong MinRam;
extern cnc_ulong MaxRam;

#endif
