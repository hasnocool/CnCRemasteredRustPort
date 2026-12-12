#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "gbuffer_w32_td.h"

static DirectDrawSurfaceStub StubSurface;
static DirectDrawStub StubDD;
static cnc_long StubLockResult = DD_OK;
static cnc_long StubUnlockResult = DD_OK;
static cnc_long StubBltResult = DD_OK;
static void *StubSurfacePtr = NULL;
static cnc_long StubPitchValue = 0;
static int CreateCalls = 0;
static cnc_ulong CreateDescFlags = 0;
static cnc_ulong CreateDescCaps = 0;
static cnc_ulong CreateDescHeight = 0;
static cnc_ulong CreateDescWidth = 0;
static cnc_ulong CreateDescSize = 0;
static int AddCalls = 0;
static int RemoveCalls = 0;
static int RestoreCalls = 0;
static int SurfaceLockCalls = 0;
static int SurfaceUnlockCalls = 0;
static int BltCalls = 0;
static cnc_ulong BltFlags = 0;
static cnc_long BltDestLeft = 0, BltDestTop = 0, BltDestRight = 0, BltDestBottom = 0;
static cnc_long BltSrcLeft = 0, BltSrcTop = 0, BltSrcRight = 0, BltSrcBottom = 0;
static int ReleaseCalls = 0;
static int AttachSurfaceCalls = 0;
static int BlockCalls = 0;
static int UnblockCalls = 0;

LPDIRECTDRAW DirectDrawObject = &StubDD;
LPDIRECTDRAWSURFACE PaletteSurface = NULL;
void (*Gbuffer_Focus_Loss_Function)(void) = NULL;
bool GameInFocus = true;
GraphicViewPortClass *LogicPage = NULL;
SurfaceMonitorClass AllSurfaces;

DirectDrawSurfaceStub::DirectDrawSurfaceStub(void) { StubId = 7; }

HRESULT DirectDrawSurfaceStub::Lock(void *reserved1, DDSURFACEDESC *desc, DWORD flags, void *reserved2)
{
	(void)reserved1;
	(void)flags;
	(void)reserved2;
	SurfaceLockCalls++;
	if (StubLockResult == DD_OK && desc) {
		desc->lpSurface = StubSurfacePtr;
		desc->lPitch = StubPitchValue;
	}
	return((HRESULT)StubLockResult);
}

HRESULT DirectDrawSurfaceStub::Unlock(void *reserved)
{
	(void)reserved;
	SurfaceUnlockCalls++;
	return((HRESULT)StubUnlockResult);
}

HRESULT DirectDrawSurfaceStub::Blt(RECT *dest_rect, DirectDrawSurfaceStub *src_surface, RECT *src_rect, DWORD flags, void *reserved)
{
	(void)src_surface;
	(void)reserved;
	BltCalls++;
	BltFlags = flags;
	if (dest_rect) {
		BltDestLeft = dest_rect->left;
		BltDestTop = dest_rect->top;
		BltDestRight = dest_rect->right;
		BltDestBottom = dest_rect->bottom;
	}
	if (src_rect) {
		BltSrcLeft = src_rect->left;
		BltSrcTop = src_rect->top;
		BltSrcRight = src_rect->right;
		BltSrcBottom = src_rect->bottom;
	}
	return((HRESULT)StubBltResult);
}

HRESULT DirectDrawSurfaceStub::AddAttachedSurface(DirectDrawSurfaceStub *surface)
{
	(void)surface;
	AttachSurfaceCalls++;
	return(DD_OK);
}

void DirectDrawSurfaceStub::Release(void) { ReleaseCalls++; }

HRESULT DirectDrawStub::CreateSurface(DDSURFACEDESC *desc, LPDIRECTDRAWSURFACE *surface, void *outer)
{
	(void)outer;
	CreateCalls++;
	if (desc) {
		CreateDescSize = desc->dwSize;
		CreateDescFlags = desc->dwFlags;
		CreateDescCaps = desc->ddsCaps.dwCaps;
		CreateDescHeight = desc->dwHeight;
		CreateDescWidth = desc->dwWidth;
	}
	if (surface) *surface = &StubSurface;
	return(DD_OK);
}

SurfaceMonitorClass::SurfaceMonitorClass(void)
{
	SurfacesRestored = FALSE;
	InFocus = TRUE;
	for (int i = 0; i < 20; i++) Surface[i] = NULL;
}

void SurfaceMonitorClass::Add_DD_Surface(LPDIRECTDRAWSURFACE surface)
{
	AddCalls++;
	for (int i = 0; i < 20; i++) {
		if (!Surface[i]) {
			Surface[i] = surface;
			break;
		}
	}
}

void SurfaceMonitorClass::Remove_DD_Surface(LPDIRECTDRAWSURFACE surface)
{
	RemoveCalls++;
	for (int i = 0; i < 20; i++) {
		if (Surface[i] == surface) Surface[i] = NULL;
	}
}

BOOL SurfaceMonitorClass::Got_Surface_Already(LPDIRECTDRAWSURFACE surface)
{
	for (int i = 0; i < 20; i++) {
		if (Surface[i] == surface) return(TRUE);
	}
	return(FALSE);
}

void SurfaceMonitorClass::Restore_Surfaces(void) { RestoreCalls++; }
void SurfaceMonitorClass::Set_Surface_Focus(BOOL in_focus) { InFocus = in_focus; }
void SurfaceMonitorClass::Release(void) {}

BufferClass::BufferClass(void *buffer, cnc_long size)
{
	Size = size;
	if (buffer) {
		Buffer = buffer;
		Allocated = FALSE;
	} else {
		Buffer = new BYTE[Size];
		Allocated = TRUE;
	}
}

BufferClass::BufferClass(cnc_long size)
{
	Size = size;
	Buffer = new BYTE[Size];
	Allocated = TRUE;
}

BufferClass::BufferClass(VOID)
{
	Buffer = NULL;
	Size = 0;
	Allocated = FALSE;
}

BufferClass::~BufferClass(VOID)
{
	if (Allocated) {
		delete[] (BYTE *)Buffer;
	}
}

void Block_Mouse(GraphicBufferClass *buffer)
{
	(void)buffer;
	BlockCalls++;
}

void Unblock_Mouse(GraphicBufferClass *buffer)
{
	(void)buffer;
	UnblockCalls++;
}

void CNC_GBUFFER_W32_TD_Reset(void)
{
	StubLockResult = DD_OK;
	StubUnlockResult = DD_OK;
	StubBltResult = DD_OK;
	StubSurfacePtr = NULL;
	StubPitchValue = 0;
	CreateCalls = 0;
	CreateDescFlags = 0;
	CreateDescCaps = 0;
	CreateDescHeight = 0;
	CreateDescWidth = 0;
	CreateDescSize = 0;
	AddCalls = 0;
	RemoveCalls = 0;
	RestoreCalls = 0;
	SurfaceLockCalls = 0;
	SurfaceUnlockCalls = 0;
	BltCalls = 0;
	BltFlags = 0;
	BltDestLeft = BltDestTop = BltDestRight = BltDestBottom = 0;
	BltSrcLeft = BltSrcTop = BltSrcRight = BltSrcBottom = 0;
	ReleaseCalls = 0;
	AttachSurfaceCalls = 0;
	BlockCalls = 0;
	UnblockCalls = 0;
	PaletteSurface = NULL;
	Gbuffer_Focus_Loss_Function = NULL;
	GameInFocus = true;
	LogicPage = NULL;
	DirectDrawObject = &StubDD;
	for (int i = 0; i < 20; i++) AllSurfaces.Surface[i] = NULL;
}

void CNC_GBUFFER_W32_TD_SetGameInFocus(int value) { GameInFocus = value != 0; }
void CNC_GBUFFER_W32_TD_SetLockResult(cnc_long value) { StubLockResult = value; }
void CNC_GBUFFER_W32_TD_SetUnlockResult(cnc_long value) { StubUnlockResult = value; }
void CNC_GBUFFER_W32_TD_SetBltResult(cnc_long value) { StubBltResult = value; }
void CNC_GBUFFER_W32_TD_SetSurfacePtr(void *ptr) { StubSurfacePtr = ptr; }
void CNC_GBUFFER_W32_TD_SetPitch(cnc_long value) { StubPitchValue = value; }
int CNC_GBUFFER_W32_TD_CreateCalls(void) { return(CreateCalls); }
int CNC_GBUFFER_W32_TD_AddCalls(void) { return(AddCalls); }
int CNC_GBUFFER_W32_TD_RemoveCalls(void) { return(RemoveCalls); }
int CNC_GBUFFER_W32_TD_RestoreCalls(void) { return(RestoreCalls); }
int CNC_GBUFFER_W32_TD_SurfaceLockCalls(void) { return(SurfaceLockCalls); }
int CNC_GBUFFER_W32_TD_SurfaceUnlockCalls(void) { return(SurfaceUnlockCalls); }
int CNC_GBUFFER_W32_TD_BltCalls(void) { return(BltCalls); }
cnc_ulong CNC_GBUFFER_W32_TD_BltFlags(void) { return(BltFlags); }
cnc_long CNC_GBUFFER_W32_TD_BltDestLeft(void) { return(BltDestLeft); }
cnc_long CNC_GBUFFER_W32_TD_BltDestTop(void) { return(BltDestTop); }
cnc_long CNC_GBUFFER_W32_TD_BltDestRight(void) { return(BltDestRight); }
cnc_long CNC_GBUFFER_W32_TD_BltDestBottom(void) { return(BltDestBottom); }
cnc_long CNC_GBUFFER_W32_TD_BltSrcLeft(void) { return(BltSrcLeft); }
cnc_long CNC_GBUFFER_W32_TD_BltSrcTop(void) { return(BltSrcTop); }
cnc_long CNC_GBUFFER_W32_TD_BltSrcRight(void) { return(BltSrcRight); }
cnc_long CNC_GBUFFER_W32_TD_BltSrcBottom(void) { return(BltSrcBottom); }
int CNC_GBUFFER_W32_TD_ReleaseCalls(void) { return(ReleaseCalls); }
int CNC_GBUFFER_W32_TD_AttachSurfaceCalls(void) { return(AttachSurfaceCalls); }
int CNC_GBUFFER_W32_TD_BlockCalls(void) { return(BlockCalls); }
int CNC_GBUFFER_W32_TD_UnblockCalls(void) { return(UnblockCalls); }
