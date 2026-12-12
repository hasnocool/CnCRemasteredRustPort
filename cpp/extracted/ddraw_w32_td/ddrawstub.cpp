#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "ddraw_w32_td.h"
#include <stdlib.h>
#include <string.h>

static cnc_long GetCapsResult = DD_OK;
static cnc_ulong StubCaps = 0;
static cnc_ulong StubVidMemFree = 0;
static cnc_long WaitResult = DD_OK;
static cnc_long RestoreResult = DD_OK;
static cnc_long BltStatusBusyCalls = 0;
static cnc_long BltStatusCalls = 0;
static int BltStatusLost = 0;
static int BlitSmear = 0;
static int MessageBoxCalls = 0;
static char MbText[512];
static char MbCaption[128];
static unsigned MbType = 0;
static int RestoreDisplayModeCalls = 0;
static int ReleaseCalls = 0;
static int GetCapsCalls = 0;
static int WaitCalls = 0;
static cnc_ulong WaitFlags = 0;
static int SetPaletteCalls = 0;
static int SetEntriesCalls = 0;
static PALETTEENTRY LastEntries[256];
static cnc_ulong LastSetEntriesFlags = 0;
static cnc_ulong LastSetEntriesStart = 0;
static cnc_ulong LastSetEntriesCount = 0;

int ScreenWidth = 640;

unsigned char CurrentPalette[768] = {0};

DirectDrawSurfaceStub::DirectDrawSurfaceStub(void) { StubId = 11; }

HRESULT DirectDrawSurfaceStub::Restore(void) { return((HRESULT)RestoreResult); }
void DirectDrawSurfaceStub::Release(void) { ReleaseCalls++; }
HRESULT DirectDrawSurfaceStub::SetPalette(void *palette)
{
	(void)palette;
	SetPaletteCalls++;
	return(DD_OK);
}
HRESULT DirectDrawSurfaceStub::GetBltStatus(DWORD flags)
{
	(void)flags;
	BltStatusCalls++;
	if (BltStatusCalls <= BltStatusBusyCalls) return(DDERR_WASSTILLDRAWING);
	if (BltStatusLost) return(DDERR_SURFACELOST);
	return(DD_OK);
}

HRESULT DirectDrawPaletteStub::SetEntries(DWORD flags, DWORD start, DWORD count, PALETTEENTRY *entries)
{
	SetEntriesCalls++;
	LastSetEntriesFlags = flags;
	LastSetEntriesStart = start;
	LastSetEntriesCount = count;
	if (entries) memcpy(LastEntries, entries, sizeof(LastEntries));
	return(DD_OK);
}

HRESULT DirectDrawStub::RestoreDisplayMode(void)
{
	RestoreDisplayModeCalls++;
	return(DD_OK);
}
HRESULT DirectDrawStub::Release(void)
{
	ReleaseCalls++;
	return(DD_OK);
}
HRESULT DirectDrawStub::GetCaps(DDCAPS *caps, DDCAPS *emulated)
{
	(void)emulated;
	GetCapsCalls++;
	if (caps) {
		caps->dwCaps = (DWORD)StubCaps;
		caps->dwVidMemFree = (DWORD)StubVidMemFree;
	}
	return((HRESULT)GetCapsResult);
}
HRESULT DirectDrawStub::WaitForVerticalBlank(DWORD flags, HANDLE event)
{
	(void)event;
	WaitCalls++;
	WaitFlags = flags;
	return((HRESULT)WaitResult);
}

int MessageBox(void *hwnd, char const *text, char const *caption, UINT type)
{
	(void)hwnd;
	MessageBoxCalls++;
	strncpy(MbText, text ? text : "", sizeof(MbText) - 1);
	MbText[sizeof(MbText) - 1] = '\0';
	strncpy(MbCaption, caption ? caption : "", sizeof(MbCaption) - 1);
	MbCaption[sizeof(MbCaption) - 1] = '\0';
	MbType = type;
	return(1);
}

GraphicBufferClass::GraphicBufferClass(void)
{
	Buffer = NULL;
	Size = 0;
	Width = 0;
	Height = 0;
	Allocated = FALSE;
}

GraphicBufferClass::~GraphicBufferClass(void)
{
	if (Allocated) delete[] Buffer;
}

void GraphicBufferClass::Init(int w, int h, void *buffer, cnc_long size, GBC_Enum flags)
{
	(void)flags;
	Width = w;
	Height = h;
	Size = size;
	if (buffer) {
		Buffer = (unsigned char *)buffer;
		Allocated = FALSE;
	} else {
		if (!Size) Size = w * h;
		Buffer = new unsigned char[Size];
		Allocated = TRUE;
	}
}

void GraphicBufferClass::Clear(void)
{
	if (Buffer) memset(Buffer, 0, Size);
}

void GraphicBufferClass::Put_Pixel(int x, int y, unsigned char color)
{
	if (Buffer && x >= 0 && y >= 0 && x < Width && y < Height) {
		Buffer[y * Width + x] = color;
	}
}

int GraphicBufferClass::Get_Pixel(int x, int y)
{
	if (!Buffer || x < 0 || y < 0 || x >= Width || y >= Height) return(0);
	return(Buffer[y * Width + x]);
}

cnc_long GraphicBufferClass::Blit(GraphicBufferClass &dest, int sx, int sy, int dx, int dy, int w, int h)
{
	if (!Buffer || !dest.Buffer) return(0);
	if (BlitSmear) {
		for (int row = 0; row < h; row++) {
			unsigned char *srow = Buffer + (sy + row) * Width + sx;
			unsigned char *drow = dest.Buffer + (dy + row) * dest.Width + dx;
			for (int col = 0; col < w; col++) drow[col] = srow[col];
		}
	} else {
		unsigned char *tmp = new unsigned char[w * h];
		for (int row = 0; row < h; row++) {
			memcpy(tmp + row * w, Buffer + (sy + row) * Width + sx, w);
		}
		for (int row = 0; row < h; row++) {
			memcpy(dest.Buffer + (dy + row) * dest.Width + dx, tmp + row * w, w);
		}
		delete[] tmp;
	}
	return(0);
}

static DirectDrawStub StubDDInstance;

void CNC_DDRAW_W32_TD_Reset(void)
{
	GetCapsResult = DD_OK;
	StubCaps = 0;
	StubVidMemFree = 0;
	WaitResult = DD_OK;
	RestoreResult = DD_OK;
	BltStatusBusyCalls = 0;
	BltStatusCalls = 0;
	BltStatusLost = 0;
	BlitSmear = 0;
	MessageBoxCalls = 0;
	MbText[0] = '\0';
	MbCaption[0] = '\0';
	MbType = 0;
	RestoreDisplayModeCalls = 0;
	ReleaseCalls = 0;
	GetCapsCalls = 0;
	WaitCalls = 0;
	WaitFlags = 0;
	SetPaletteCalls = 0;
	SetEntriesCalls = 0;
	memset(LastEntries, 0, sizeof(LastEntries));
	LastSetEntriesFlags = 0;
	LastSetEntriesStart = 0;
	LastSetEntriesCount = 0;
	ScreenWidth = 640;
	memset(CurrentPalette, 0, sizeof(CurrentPalette));
}

DirectDrawSurfaceStub *CNC_DDRAW_W32_TD_NewSurface(void) { return(new DirectDrawSurfaceStub()); }
DirectDrawStub *CNC_DDRAW_W32_TD_GetDD(void) { return(&StubDDInstance); }
void CNC_DDRAW_W32_TD_SetGetCapsResult(cnc_long value) { GetCapsResult = value; }
void CNC_DDRAW_W32_TD_SetCaps(cnc_ulong caps, cnc_ulong vid_mem_free)
{
	StubCaps = caps;
	StubVidMemFree = vid_mem_free;
}
void CNC_DDRAW_W32_TD_SetWaitResult(cnc_long value) { WaitResult = value; }
void CNC_DDRAW_W32_TD_SetRestoreResult(cnc_long value) { RestoreResult = value; }
void CNC_DDRAW_W32_TD_SetBltStatusBusy(cnc_long calls)
{
	BltStatusBusyCalls = calls;
	BltStatusCalls = 0;
}
void CNC_DDRAW_W32_TD_SetBltStatusLost(int value) { BltStatusLost = value; }
void CNC_DDRAW_W32_TD_SetBlitSmear(int value) { BlitSmear = value; }
void CNC_DDRAW_W32_TD_SetScreenWidth(int value) { ScreenWidth = value; }
int CNC_DDRAW_W32_TD_MessageBoxCalls(void) { return(MessageBoxCalls); }
void CNC_DDRAW_W32_TD_MessageBoxLastText(char *buf, int cap)
{
	strncpy(buf, MbText, cap - 1);
	buf[cap - 1] = '\0';
}
void CNC_DDRAW_W32_TD_MessageBoxLastCaption(char *buf, int cap)
{
	strncpy(buf, MbCaption, cap - 1);
	buf[cap - 1] = '\0';
}
unsigned CNC_DDRAW_W32_TD_MessageBoxLastType(void) { return(MbType); }
int CNC_DDRAW_W32_TD_RestoreDisplayModeCalls(void) { return(RestoreDisplayModeCalls); }
int CNC_DDRAW_W32_TD_ReleaseCalls(void) { return(ReleaseCalls); }
int CNC_DDRAW_W32_TD_GetCapsCalls(void) { return(GetCapsCalls); }
int CNC_DDRAW_W32_TD_WaitCalls(void) { return(WaitCalls); }
cnc_ulong CNC_DDRAW_W32_TD_WaitFlags(void) { return(WaitFlags); }
int CNC_DDRAW_W32_TD_SetPaletteCalls(void) { return(SetPaletteCalls); }
int CNC_DDRAW_W32_TD_SetEntriesCalls(void) { return(SetEntriesCalls); }
void CNC_DDRAW_W32_TD_SetEntriesLast(PALETTEENTRY *out) { memcpy(out, LastEntries, sizeof(LastEntries)); }
