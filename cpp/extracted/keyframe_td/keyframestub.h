#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#ifndef KEYFRAMESTUB_H
#define KEYFRAMESTUB_H

#include <stdint.h>
#include <cstddef>
#include <cstring>
#include <cstdio>

/* The closure `KEYFRAME.CPP` needs from the umbrella `function.h`.
 *
 * Measured: the unit's live lines reach no `*Class` at all. Everything below is
 * a scalar typedef, a shipped macro, an inline, or an external declaration of a
 * function/global the shipped tree defines elsewhere. Types and globals that
 * `KEYFRAME.CPP` itself defines (`KeyFrameHeaderType`, `ShapeHeaderType`, the
 * buffer globals, `KeyFrameSlots`, `Length`) stay in the unit and are NOT
 * declared here, which is why the extraction still compiles with this stub. */

typedef int BOOL;
typedef int INT;
typedef unsigned int UINT;
typedef unsigned short USHORT;
typedef short SHORT;
typedef char CHAR;
typedef unsigned char UCHAR;
typedef cnc_long LONG;
typedef cnc_ulong ULONG;
typedef void *LPVOID;
typedef const void *LPCVOID;
typedef cnc_ulong DWORD;
typedef size_t SIZE_T;

#define TRUE 1
#define FALSE 0
#ifndef NULL
#define NULL 0
#endif

/* `DEFINES.H`'s keyframe flag bits, verbatim. */
typedef enum {
    KF_NUMBER   = 0x08,
    KF_UNCOMP   = 0x10,
    KF_DELTA    = 0x20,
    KF_KEYDELTA = 0x40,
    KF_KEYFRAME = 0x80,
    KF_MASK     = 0xF0
} KeyFrameType;

/* `MEMFLAG.H`'s inline, verbatim. */
inline void *Add_Long_To_Pointer(void const *ptr, cnc_long size)
{
    return ((void *) ( (char const *) ptr + size));
}

/* `MEMFLAG.H`'s `Mem_Copy` prototype and `IFF.H`'s `LCW_Uncompress`. */
void Mem_Copy(void const *source, void *dest, cnc_ulong bytes_to_copy);
extern cnc_ulong LCW_Uncompress(void *source, void *dest, cnc_ulong length);

/* `WSA.H`'s delta applier, reached through `Apply_Delta`. */
unsigned int Apply_XOR_Delta(char *source_ptr, char *delta_ptr);

/* Win32 memory-status struct and the API `Check_Use_Compressed_Shapes` calls. */
typedef struct _MEMORYSTATUS {
    DWORD dwLength;
    DWORD dwMemoryLoad;
    SIZE_T dwTotalPhys;
    SIZE_T dwAvailPhys;
    SIZE_T dwTotalPageFile;
    SIZE_T dwAvailPageFile;
    SIZE_T dwTotalVirtual;
    SIZE_T dwAvailVirtual;
} MEMORYSTATUS, *LPMEMORYSTATUS;

void GlobalMemoryStatus(LPMEMORYSTATUS lpBuffer);

/* `memory.h`'s `MEM_NORMAL` and the allocator closure. */
#define MEM_NORMAL 0
LPVOID Alloc(UINT size, int flags);
LPVOID Resize_Alloc(LPVOID ptr, UINT size);

/* `MEMFLAG.H`'s error hook and `EXTERNS.H`'s handler. */
extern void (*Memory_Error)(void);
void Memory_Error_Handler(void);

/* `EXTERNS.H`'s debug sink and the global frame counter. */
void CCDebugString(char *string);
extern cnc_long Frame;

#endif