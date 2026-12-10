// Closure TIBERIANDAWN/WIN32LIB/LOAD.CPP needs, narrowed to the reached slice
// with shipped spellings (IFF.H CompHeaderType/CompressionType, FILE.H
// Open/Read/Write/Close/Seek/File_Size, MEMFLAG.H MemoryFlagType, BUFFER.H
// BufferClass). The file functions are real stdio over an fd table in
// loadstub.cpp (identical semantics in the generated stub TU); Alloc/Free
// wrap malloc/free, Mem_Copy wraps memcpy, and LCW_Uncompress is a recorder
// that copies (real LCW decoding is the lcw unit's semantics, not LOAD's).
// CNC_LOAD_W32_TD_* controls drive both sides identically.
#ifndef LOAD_W32_TD_H
#define LOAD_W32_TD_H
#include <windows.h>
#include <stddef.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#ifndef READ
#define READ 1
#endif
#ifndef WRITE
#define WRITE 2
#endif
#ifndef SEEK_SET
#define SEEK_SET 0
#define SEEK_CUR 1
#endif

typedef enum {
	MEM_NORMAL = 0x0000,
	MEM_NEW = 0x0001,
	MEM_CLEAR = 0x0002,
	MEM_REAL = 0x0004,
	MEM_TEMP = 0x0008,
	MEM_LOCK = 0x0010
} MemoryFlagType;

typedef enum {
	NOCOMPRESS,
	LZW12,
	LZW14,
	HORIZONTAL,
	LCW
} CompressionType;

typedef struct {
	char Method;
	char pad;
	long Size;
	short Skip;
} CompHeaderType;

class BufferClass {
	public:
		BufferClass(void *ptr, long size);
		BufferClass(long size);
		BufferClass();
		~BufferClass();
		void *Get_Buffer(void) { return(Buffer); }
		long Get_Size(void) { return(Size); }
		void *Buffer;
		long Size;
		BOOL Allocated;
	private:
		BufferClass(BufferClass const &);
		BufferClass &operator=(BufferClass const &);
};

int __cdecl Open_File(char const *file_name, int mode);
void __cdecl Close_File(int handle);
long __cdecl Read_File(int handle, void *buf, unsigned long bytes);
long __cdecl Write_File(int handle, void const *buf, unsigned long bytes);
unsigned long __cdecl Seek_File(int handle, long offset, int starting);
unsigned long __cdecl File_Size(int handle);
void *Alloc(unsigned long bytes_to_alloc, MemoryFlagType flags);
void Free(void const *pointer);
void Mem_Copy(void const *source, void *dest, unsigned long length);
extern "C" unsigned long __cdecl LCW_Uncompress(void *source, void *dest, unsigned long length);
inline void *Add_Long_To_Pointer(void const *ptr, long size)
{
	return((void *)((char const *)ptr + size));
}

unsigned long __cdecl Load_Data(char const *name, void *ptr, unsigned long size);
unsigned long __cdecl Write_Data(char const *name, void *ptr, unsigned long size);
void * __cdecl Load_Alloc_Data(char const *name, MemoryFlagType flags);
unsigned long __cdecl Load_Uncompress(char const *file, BufferClass &uncomp_buff, BufferClass &dest_buff, void *reserved_data);
unsigned long __cdecl Uncompress_Data(void const *src, void *dst);

void CNC_LOAD_W32_TD_Reset(void);
int CNC_LOAD_W32_TD_LCWCalls(void);
int CNC_LOAD_W32_TD_MemCopyCalls(void);
int CNC_LOAD_W32_TD_OpenCalls(void);

#endif
