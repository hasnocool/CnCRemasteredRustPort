#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/WSA.CPP needs, narrowed to the reached
// slice with shipped spellings (WWSTD.H PRIVATE/ABS, WSA.H WSAType/
// WSAOpenType/prototypes/Apply_XOR_Delta, GBUFFER.H GraphicViewPortClass
// accessors + Buffer_To_Page inline, FILE.H file functions, MEMFLAG.H
// MemoryFlagType/Alloc/Free/Ram_Free/Mem_Copy/Add_Long_To_Pointer,
// IFF.H LCW_Uncompress). The file functions run over a virtual file table
// in wsastub.cpp; Alloc/Free wrap malloc/free, Ram_Free is a control
// value, Mem_Copy wraps memmove, LCW_Uncompress copies (real LCW decoding
// is the lcw unit's semantics, not WSA's), and the Apply_XOR_Delta /
// Buffer_To_Page asm routines are recorders over the control-set frame
// pixel count. CNC_WSA_W32_TD_* controls drive both sides identically.
#ifndef WSA_W32_TD_H
#define WSA_W32_TD_H
#include <windows.h>
#include <stddef.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef PRIVATE
#define PRIVATE static
#endif

template<class T> T ABS(T a) { return (a < 0) ? -a : a; }

typedef enum {
	WSA_NORMAL,
	WSA_GHOST = 0x1000,
	WSA_PRIORITY2 = 0x2000,
	WSA_TRANS = 0x4000,
	WSA_PRIORITY = 0x8000
} WSAType;

typedef enum {
	WSA_OPEN_FROM_MEM = 0x0000,
	WSA_OPEN_INDIRECT = 0x0000,
	WSA_OPEN_FROM_DISK = 0x0001,
	WSA_OPEN_DIRECT = 0x0002,
	WSA_OPEN_TO_PAGE = WSA_OPEN_DIRECT,
	WSA_OPEN_TO_BUFFER = WSA_OPEN_INDIRECT,
} WSAOpenType;

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		BOOL Lock(void);
		BOOL Unlock(void);
		int Get_Width(void) { return(Width); }
		int Get_Height(void) { return(Height); }
		int Get_XAdd(void) { return(XAdd); }
		int Get_Pitch(void) { return(Pitch); }
		cnc_long Get_Offset(void) { return(Offset); }
		cnc_long Offset;
		int Width;
		int Height;
		int XAdd;
		int Pitch;
};

cnc_long Buffer_To_Page(int x, int y, int w, int h, void *Buffer, void *view);
inline cnc_long Buffer_To_Page(int x, int y, int w, int h, void *Buffer, GraphicViewPortClass &view)
{
	cnc_long return_code = 0;
	if (view.Lock()) {
		return_code = (Buffer_To_Page(x, y, w, h, Buffer, &view));
	}
	view.Unlock();
	return (return_code);
}

#ifndef READ
#define READ 1
#endif
#ifndef SEEK_SET
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#endif

int __cdecl Open_File(char const *file_name, int mode);
void __cdecl Close_File(int handle);
cnc_long __cdecl Read_File(int handle, void *buf, cnc_ulong bytes);
cnc_ulong __cdecl Seek_File(int handle, cnc_long offset, int starting);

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
cnc_long Ram_Free(MemoryFlagType flag);
void Mem_Copy(void const *source, void *dest, cnc_ulong bytes_to_copy);

inline void *Add_Long_To_Pointer(void const *ptr, cnc_long size)
{
	return ((void *)((char const *)ptr + size));
}

cnc_ulong __cdecl LCW_Uncompress(void *source, void *dest, cnc_ulong length);

void * __cdecl Open_Animation(char const *file_name, char *user_buffer, cnc_long user_buffer_size, WSAOpenType user_flags, unsigned char *palette);
void __cdecl Close_Animation(void *handle);
BOOL __cdecl Animate_Frame(void *handle, GraphicViewPortClass& view,
                         int frame_number, int x_pixel, int y_pixel,
                         WSAType flags_and_prio, void *magic_cols, void *magic);
int __cdecl Get_Animation_Frame_Count(void *handle);
int __cdecl Get_Animation_X(void const *handle);
int __cdecl Get_Animation_Y(void const *handle);
int __cdecl Get_Animation_Width(void const *handle);
int __cdecl Get_Animation_Height(void const *handle);
int __cdecl Get_Animation_Palette(void const *handle);
cnc_ulong __cdecl Get_Animation_Size(void const *handle);

extern "C" {
unsigned int __cdecl Apply_XOR_Delta(char *source_ptr, char *delta_ptr);
void __cdecl Apply_XOR_Delta_To_Page_Or_Viewport(void *target, void *delta, int width, int nextrow, int copy);
}

void CNC_WSA_W32_TD_Reset(void);
void CNC_WSA_W32_TD_SetFile(char const *name, void const *data, cnc_long length);
void CNC_WSA_W32_TD_SetRamFree(cnc_long value);
void CNC_WSA_W32_TD_SetFramePixels(cnc_long value);
int CNC_WSA_W32_TD_AllocCount(void);
int CNC_WSA_W32_TD_FreeCount(void);
cnc_ulong CNC_WSA_W32_TD_LastAllocSize(void);
int CNC_WSA_W32_TD_OpenCount(void);
int CNC_WSA_W32_TD_CloseCount(void);
int CNC_WSA_W32_TD_LCWCount(void);
int CNC_WSA_W32_TD_XorCount(void);
int CNC_WSA_W32_TD_XorPageCount(void);
int CNC_WSA_W32_TD_LastXorCopy(void);
int CNC_WSA_W32_TD_BufferToPageCount(void);
int CNC_WSA_W32_TD_LockCount(void);
int CNC_WSA_W32_TD_UnlockCount(void);

#endif
