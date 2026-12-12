#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "wsa_w32_td.h"
#include <cstdlib>
#include <cstring>

GraphicViewPortClass::GraphicViewPortClass(void)
{
	Offset = 0;
	Width = 0;
	Height = 0;
	XAdd = 0;
	Pitch = 0;
}

static int LockCalls = 0;
static int UnlockCalls = 0;

BOOL GraphicViewPortClass::Lock(void)
{
	LockCalls++;
	return(TRUE);
}

BOOL GraphicViewPortClass::Unlock(void)
{
	UnlockCalls++;
	return(TRUE);
}

static int BufferToPageCalls = 0;

cnc_long Buffer_To_Page(int x, int y, int w, int h, void *Buffer, void *view)
{
	BufferToPageCalls++;
	GraphicViewPortClass *v = (GraphicViewPortClass *)view;
	char *dest = (char *)v->Get_Offset();
	int stride = v->Get_Width() + v->Get_XAdd() + v->Get_Pitch();
	char *src = (char *)Buffer;
	for (int row = 0; row < h; row++) {
		std::memcpy(dest + (y + row) * stride + x, src + row * w, w);
	}
	return(0);
}

struct VFile {
	char name[64];
	unsigned char *data;
	cnc_long length;
	cnc_long pos;
	int is_open;
};

static VFile Files[8];
static cnc_long RamFreeValue = 1 << 28;
static cnc_long FramePixels = 0;
static int AllocCalls = 0;
static int FreeCalls = 0;
static cnc_ulong LastAllocSizeValue = 0;
static int OpenCalls = 0;
static int CloseCalls = 0;
static int LCWCalls = 0;
static int XorCalls = 0;
static int XorPageCalls = 0;
static int LastXorCopyValue = 0;

int __cdecl Open_File(char const *file_name, int mode)
{
	(void)mode;
	for (int i = 0; i < 8; i++) {
		if (Files[i].data && std::strcmp(Files[i].name, file_name) == 0 && !Files[i].is_open) {
			Files[i].pos = 0;
			Files[i].is_open = 1;
			OpenCalls++;
			return(i + 1);
		}
	}
	return(-1);
}

void __cdecl Close_File(int handle)
{
	CloseCalls++;
	if (handle >= 1 && handle <= 8) {
		Files[handle - 1].is_open = 0;
	}
}

cnc_long __cdecl Read_File(int handle, void *buf, cnc_ulong bytes)
{
	if (handle < 1 || handle > 8 || !Files[handle - 1].data) return(0);
	VFile *f = &Files[handle - 1];
	cnc_long avail = f->length - f->pos;
	if (avail <= 0) return(0);
	cnc_long n = (cnc_long)bytes < avail ? (cnc_long)bytes : avail;
	if (n > 0) {
		std::memcpy(buf, f->data + f->pos, n);
		f->pos += n;
	}
	return(n);
}

cnc_ulong __cdecl Seek_File(int handle, cnc_long offset, int starting)
{
	if (handle < 1 || handle > 8 || !Files[handle - 1].data) return(0);
	VFile *f = &Files[handle - 1];
	if (starting == SEEK_SET) {
		f->pos = offset;
	} else if (starting == SEEK_CUR) {
		f->pos += offset;
	} else if (starting == SEEK_END) {
		f->pos = f->length + offset;
	}
	if (f->pos < 0) f->pos = 0;
	return((cnc_ulong)f->pos);
}

void *Alloc(cnc_ulong bytes_to_alloc, MemoryFlagType flags)
{
	AllocCalls++;
	LastAllocSizeValue = bytes_to_alloc;
	void *p = std::malloc(bytes_to_alloc ? bytes_to_alloc : 1);
	if (p && (flags & MEM_CLEAR)) {
		std::memset(p, 0, bytes_to_alloc);
	}
	return(p);
}

void Free(void const *pointer)
{
	FreeCalls++;
	std::free((void *)pointer);
}

cnc_long Ram_Free(MemoryFlagType flag)
{
	(void)flag;
	return(RamFreeValue);
}

void Mem_Copy(void const *source, void *dest, cnc_ulong bytes_to_copy)
{
	unsigned char *d = (unsigned char *)dest;
	unsigned char const *s = (unsigned char const *)source;
	for (cnc_ulong i = 0; i < bytes_to_copy; i++) {
		d[i] = s[i];
	}
}

cnc_ulong __cdecl LCW_Uncompress(void *source, void *dest, cnc_ulong length)
{
	LCWCalls++;
	unsigned char *d = (unsigned char *)dest;
	unsigned char const *s = (unsigned char const *)source;
	for (cnc_ulong i = 0; i < length; i++) {
		d[i] = s[i];
	}
	return(length);
}

extern "C" unsigned int __cdecl Apply_XOR_Delta(char *source_ptr, char *delta_ptr)
{
	XorCalls++;
	for (cnc_long i = 0; i < FramePixels; i++) {
		source_ptr[i] ^= delta_ptr[i];
	}
	return((unsigned int)FramePixels);
}

extern "C" void __cdecl Apply_XOR_Delta_To_Page_Or_Viewport(void *target, void *delta, int width, int nextrow, int copy)
{
	(void)width;
	(void)nextrow;
	XorPageCalls++;
	LastXorCopyValue = copy;
	unsigned char *t = (unsigned char *)target;
	unsigned char *d = (unsigned char *)delta;
	if (copy) {
		std::memcpy(t, d, FramePixels);
	} else {
		for (cnc_long i = 0; i < FramePixels; i++) {
			t[i] ^= d[i];
		}
	}
}

void CNC_WSA_W32_TD_Reset(void)
{
	for (int i = 0; i < 8; i++) {
		std::free(Files[i].data);
		std::memset(&Files[i], 0, sizeof(Files[i]));
	}
	RamFreeValue = 1 << 28;
	FramePixels = 0;
	AllocCalls = 0;
	FreeCalls = 0;
	LastAllocSizeValue = 0;
	OpenCalls = 0;
	CloseCalls = 0;
	LCWCalls = 0;
	XorCalls = 0;
	XorPageCalls = 0;
	LastXorCopyValue = 0;
	BufferToPageCalls = 0;
	LockCalls = 0;
	UnlockCalls = 0;
}

void CNC_WSA_W32_TD_SetFile(char const *name, void const *data, cnc_long length)
{
	for (int i = 0; i < 8; i++) {
		if (!Files[i].data) {
			std::strncpy(Files[i].name, name, sizeof(Files[i].name) - 1);
			Files[i].data = (unsigned char *)std::malloc(length ? length : 1);
			std::memcpy(Files[i].data, data, length);
			Files[i].length = length;
			Files[i].pos = 0;
			Files[i].is_open = 0;
			return;
		}
	}
}

void CNC_WSA_W32_TD_SetRamFree(cnc_long value) { RamFreeValue = value; }
void CNC_WSA_W32_TD_SetFramePixels(cnc_long value) { FramePixels = value; }
int CNC_WSA_W32_TD_AllocCount(void) { return(AllocCalls); }
int CNC_WSA_W32_TD_FreeCount(void) { return(FreeCalls); }
cnc_ulong CNC_WSA_W32_TD_LastAllocSize(void) { return(LastAllocSizeValue); }
int CNC_WSA_W32_TD_OpenCount(void) { return(OpenCalls); }
int CNC_WSA_W32_TD_CloseCount(void) { return(CloseCalls); }
int CNC_WSA_W32_TD_LCWCount(void) { return(LCWCalls); }
int CNC_WSA_W32_TD_XorCount(void) { return(XorCalls); }
int CNC_WSA_W32_TD_XorPageCount(void) { return(XorPageCalls); }
int CNC_WSA_W32_TD_LastXorCopy(void) { return(LastXorCopyValue); }
int CNC_WSA_W32_TD_BufferToPageCount(void) { return(BufferToPageCalls); }
int CNC_WSA_W32_TD_LockCount(void) { return(LockCalls); }
int CNC_WSA_W32_TD_UnlockCount(void) { return(UnlockCalls); }
