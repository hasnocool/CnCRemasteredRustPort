#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/DDRAW.CPP needs, narrowed to the reached slice
// with shipped spellings/values (DDRAW.H DDERR_*/DDCAPS_*, MISC.H
// SurfaceMonitorClass/VIDEO_*). DirectDraw objects/surfaces/palettes and
// MessageBox are recorders in ddrawstub.cpp (identical semantics in the
// generated stub TU); CNC_DDRAW_W32_TD_* controls drive both sides identically.
#ifndef DDRAW_W32_TD_H
#define DDRAW_W32_TD_H
#include <windows.h>
#include <string.h>
#include <stdio.h>
extern unsigned char CurrentPalette[768];
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef cnc_long HRESULT;
#ifndef E_NOTIMPL
#define E_NOTIMPL ((HRESULT)0x80004001L)
#endif
#ifndef E_FAIL
#define E_FAIL ((HRESULT)0x80004005L)
#endif
#ifndef E_INVALIDARG
#define E_INVALIDARG ((HRESULT)0x80070057L)
#endif
#ifndef E_OUTOFMEMORY
#define E_OUTOFMEMORY ((HRESULT)0x8007000EL)
#endif
#define MAKE_DDHRESULT(code) ((HRESULT)(((cnc_ulong)1 << 31) | ((cnc_ulong)0x876 << 16) | ((cnc_ulong)(code))))
#define DD_OK 0
#define DDERR_ALREADYINITIALIZED MAKE_DDHRESULT( 5 )
#define DDERR_BLTFASTCANTCLIP MAKE_DDHRESULT( 574 )
#define DDERR_CANNOTATTACHSURFACE MAKE_DDHRESULT( 10 )
#define DDERR_CANNOTDETACHSURFACE MAKE_DDHRESULT( 20 )
#define DDERR_CANTCREATEDC MAKE_DDHRESULT( 585 )
#define DDERR_CANTDUPLICATE MAKE_DDHRESULT( 583 )
#define DDERR_CANTLOCKSURFACE MAKE_DDHRESULT( 435 )
#define DDERR_CLIPPERISUSINGHWND MAKE_DDHRESULT( 567 )
#define DDERR_COLORKEYNOTSET MAKE_DDHRESULT( 400 )
#define DDERR_CURRENTLYNOTAVAIL MAKE_DDHRESULT( 40 )
#define DDERR_DIRECTDRAWALREADYCREATED MAKE_DDHRESULT( 562 )
#define DDERR_EXCEPTION MAKE_DDHRESULT( 55 )
#define DDERR_EXCLUSIVEMODEALREADYSET MAKE_DDHRESULT( 581 )
#define DDERR_GENERIC E_FAIL
#define DDERR_HEIGHTALIGN MAKE_DDHRESULT( 90 )
#define DDERR_HWNDALREADYSET MAKE_DDHRESULT( 571 )
#define DDERR_HWNDSUBCLASSED MAKE_DDHRESULT( 570 )
#define DDERR_IMPLICITLYCREATED MAKE_DDHRESULT( 588 )
#define DDERR_INCOMPATIBLEPRIMARY MAKE_DDHRESULT( 95 )
#define DDERR_INVALIDCAPS MAKE_DDHRESULT( 100 )
#define DDERR_INVALIDCLIPLIST MAKE_DDHRESULT( 110 )
#define DDERR_INVALIDDIRECTDRAWGUID MAKE_DDHRESULT( 561 )
#define DDERR_INVALIDMODE MAKE_DDHRESULT( 120 )
#define DDERR_INVALIDOBJECT MAKE_DDHRESULT( 130 )
#define DDERR_INVALIDPARAMS E_INVALIDARG
#define DDERR_INVALIDPIXELFORMAT MAKE_DDHRESULT( 145 )
#define DDERR_INVALIDPOSITION MAKE_DDHRESULT( 579 )
#define DDERR_INVALIDRECT MAKE_DDHRESULT( 150 )
#define DDERR_INVALIDSURFACETYPE MAKE_DDHRESULT( 592 )
#define DDERR_LOCKEDSURFACES MAKE_DDHRESULT( 160 )
#define DDERR_NO3D MAKE_DDHRESULT( 170 )
#define DDERR_NOALPHAHW MAKE_DDHRESULT( 180 )
#define DDERR_NOANTITEARHW MAKE_DDHRESULT( 590 )
#define DDERR_NOBLTHW MAKE_DDHRESULT( 575 )
#define DDERR_NOBLTQUEUEHW MAKE_DDHRESULT( 591 )
#define DDERR_NOCLIPLIST MAKE_DDHRESULT( 205 )
#define DDERR_NOCLIPPERATTACHED MAKE_DDHRESULT( 568 )
#define DDERR_NOCOLORCONVHW MAKE_DDHRESULT( 210 )
#define DDERR_NOCOLORKEY MAKE_DDHRESULT( 215 )
#define DDERR_NOCOLORKEYHW MAKE_DDHRESULT( 220 )
#define DDERR_NOCOOPERATIVELEVELSET MAKE_DDHRESULT( 212 )
#define DDERR_NODC MAKE_DDHRESULT( 586 )
#define DDERR_NODDROPSHW MAKE_DDHRESULT( 576 )
#define DDERR_NODIRECTDRAWHW MAKE_DDHRESULT( 563 )
#define DDERR_NODIRECTDRAWSUPPORT MAKE_DDHRESULT( 222 )
#define DDERR_NOEMULATION MAKE_DDHRESULT( 565 )
#define DDERR_NOEXCLUSIVEMODE MAKE_DDHRESULT( 225 )
#define DDERR_NOFLIPHW MAKE_DDHRESULT( 230 )
#define DDERR_NOGDI MAKE_DDHRESULT( 240 )
#define DDERR_NOHWND MAKE_DDHRESULT( 569 )
#define DDERR_NOMIRRORHW MAKE_DDHRESULT( 250 )
#define DDERR_NOOVERLAYDEST MAKE_DDHRESULT( 578 )
#define DDERR_NOOVERLAYHW MAKE_DDHRESULT( 260 )
#define DDERR_NOPALETTEATTACHED MAKE_DDHRESULT( 572 )
#define DDERR_NOPALETTEHW MAKE_DDHRESULT( 573 )
#define DDERR_NORASTEROPHW MAKE_DDHRESULT( 280 )
#define DDERR_NOROTATIONHW MAKE_DDHRESULT( 290 )
#define DDERR_NOSTRETCHHW MAKE_DDHRESULT( 310 )
#define DDERR_NOT4BITCOLOR MAKE_DDHRESULT( 316 )
#define DDERR_NOT4BITCOLORINDEX MAKE_DDHRESULT( 317 )
#define DDERR_NOT8BITCOLOR MAKE_DDHRESULT( 320 )
#define DDERR_NOTAOVERLAYSURFACE MAKE_DDHRESULT( 580 )
#define DDERR_NOTEXTUREHW MAKE_DDHRESULT( 330 )
#define DDERR_NOTFLIPPABLE MAKE_DDHRESULT( 582 )
#define DDERR_NOTFOUND MAKE_DDHRESULT( 255 )
#define DDERR_NOTLOCKED MAKE_DDHRESULT( 584 )
#define DDERR_NOTPALETTIZED MAKE_DDHRESULT( 589 )
#define DDERR_NOVSYNCHW MAKE_DDHRESULT( 335 )
#define DDERR_NOZBUFFERHW MAKE_DDHRESULT( 340 )
#define DDERR_NOZOVERLAYHW MAKE_DDHRESULT( 350 )
#define DDERR_OUTOFCAPS MAKE_DDHRESULT( 360 )
#define DDERR_OUTOFMEMORY E_OUTOFMEMORY
#define DDERR_OUTOFVIDEOMEMORY MAKE_DDHRESULT( 380 )
#define DDERR_OVERLAYCANTCLIP MAKE_DDHRESULT( 382 )
#define DDERR_OVERLAYCOLORKEYONLYONEACTIVE MAKE_DDHRESULT( 384 )
#define DDERR_OVERLAYNOTVISIBLE MAKE_DDHRESULT( 577 )
#define DDERR_PALETTEBUSY MAKE_DDHRESULT( 387 )
#define DDERR_PRIMARYSURFACEALREADYEXISTS MAKE_DDHRESULT( 564 )
#define DDERR_REGIONTOOSMALL MAKE_DDHRESULT( 566 )
#define DDERR_SURFACEALREADYATTACHED MAKE_DDHRESULT( 410 )
#define DDERR_SURFACEALREADYDEPENDENT MAKE_DDHRESULT( 420 )
#define DDERR_SURFACEBUSY MAKE_DDHRESULT( 430 )
#define DDERR_SURFACEISOBSCURED MAKE_DDHRESULT( 440 )
#define DDERR_SURFACELOST MAKE_DDHRESULT( 450 )
#define DDERR_SURFACENOTATTACHED MAKE_DDHRESULT( 460 )
#define DDERR_TOOBIGHEIGHT MAKE_DDHRESULT( 470 )
#define DDERR_TOOBIGSIZE MAKE_DDHRESULT( 480 )
#define DDERR_TOOBIGWIDTH MAKE_DDHRESULT( 490 )
#define DDERR_UNSUPPORTED E_NOTIMPL
#define DDERR_UNSUPPORTEDFORMAT MAKE_DDHRESULT( 510 )
#define DDERR_UNSUPPORTEDMASK MAKE_DDHRESULT( 520 )
#define DDERR_VERTICALBLANKINPROGRESS MAKE_DDHRESULT( 537 )
#define DDERR_WASSTILLDRAWING MAKE_DDHRESULT( 540 )
#define DDERR_WRONGMODE MAKE_DDHRESULT( 587 )
#define DDERR_XALIGN MAKE_DDHRESULT( 560 )
#define DD_OK 0

#define DDCAPS_BLT 0x00000040l
#define DDCAPS_BLTQUEUE 0x00000080l
#define DDCAPS_PALETTEVSYNC 0x00010000l
#define DDCAPS_BLTCOLORFILL 0x04000000l
#define DDCAPS_NOHARDWARE 0x02000000l
#define DDCAPS_BANKSWITCHED 0x08000000l
#define DDWAITVB_BLOCKBEGIN 0x00000001l
#define DDGBS_ISBLTDONE 0x00000002l
#define VIDEO_BLITTER 1
#define VIDEO_BLITTER_ASYNC 2
#define VIDEO_SYNC_PALETTE 4
#define VIDEO_BANK_SWITCHED 8
#define VIDEO_COLOR_FILL 16
#define VIDEO_NO_HARDWARE_ASSIST 32
#define MB_OK 0
#define MB_ICONEXCLAMATION 0x30

typedef struct {
	DWORD dwSize;
	DWORD dwCaps;
	DWORD dwVidMemFree;
	DWORD dwSVBCaps;
	DWORD dwVSBCaps;
	DWORD dwSSBCaps;
} DDCAPS;

typedef struct {
	unsigned char peRed;
	unsigned char peGreen;
	unsigned char peBlue;
	unsigned char peFlags;
} PALETTEENTRY;

class DirectDrawSurfaceStub {
	public:
		DirectDrawSurfaceStub(void);
		HRESULT Restore(void);
		void Release(void);
		HRESULT SetPalette(void *palette);
		HRESULT GetBltStatus(DWORD flags);
		cnc_long StubId;
};
typedef DirectDrawSurfaceStub *LPDIRECTDRAWSURFACE;

class DirectDrawPaletteStub {
	public:
		HRESULT SetEntries(DWORD flags, DWORD start, DWORD count, PALETTEENTRY *entries);
		cnc_long StubId;
};
typedef DirectDrawPaletteStub *LPDIRECTDRAWPALETTE;

class DirectDrawStub {
	public:
		HRESULT RestoreDisplayMode(void);
		HRESULT Release(void);
		HRESULT GetCaps(DDCAPS *caps, DDCAPS *emulated);
		HRESULT WaitForVerticalBlank(DWORD flags, HANDLE event);
};
typedef DirectDrawStub *LPDIRECTDRAW;
typedef DirectDrawStub *LPDIRECTDRAW2;

int MessageBox(void *hwnd, char const *text, char const *caption, UINT type);

enum GBC_Enum {
	GBC_NONE = 0,
	GBC_VIDEOMEM = 1,
	GBC_VISIBLE = 2,
};

class GraphicBufferClass {
	public:
		GraphicBufferClass(void);
		~GraphicBufferClass(void);
		void Init(int w, int h, void *buffer, cnc_long size, GBC_Enum flags);
		void Clear(void);
		void Put_Pixel(int x, int y, unsigned char color);
		int Get_Pixel(int x, int y);
		cnc_long Blit(GraphicBufferClass &dest, int sx, int sy, int dx, int dy, int w, int h);
		int Get_Width(void) { return(Width); }
		int Get_Height(void) { return(Height); }
		unsigned char *Buffer;
		cnc_long Size;
		int Width;
		int Height;
		BOOL Allocated;
};

#define MAX_SURFACES 20
class SurfaceMonitorClass {
	public:
		SurfaceMonitorClass(void);
		void Add_DD_Surface(LPDIRECTDRAWSURFACE new_surface);
		void Remove_DD_Surface(LPDIRECTDRAWSURFACE old_surface);
		BOOL Got_Surface_Already(LPDIRECTDRAWSURFACE test_surface);
		void Restore_Surfaces(void);
		void Set_Surface_Focus(BOOL in_focus);
		void Release(void);
		BOOL SurfacesRestored;
		LPDIRECTDRAWSURFACE Surface[MAX_SURFACES];
		BOOL InFocus;
};

void Process_DD_Result(HRESULT result, int display_ok_msg);
void Check_Overlapped_Blit_Capability(void);
BOOL Set_Video_Mode(HWND hwnd, int w, int h, int bits_per_pixel);
void Reset_Video_Mode(void);
unsigned int Get_Free_Video_Memory(void);
unsigned Get_Video_Hardware_Capabilities(void);
void Wait_Vert_Blank(void);
void Set_DD_Palette(void *palette);
void Wait_Blit(void);

void CNC_DDRAW_W32_TD_Reset(void);
DirectDrawSurfaceStub *CNC_DDRAW_W32_TD_NewSurface(void);
DirectDrawStub *CNC_DDRAW_W32_TD_GetDD(void);
void CNC_DDRAW_W32_TD_SetGetCapsResult(cnc_long value);
void CNC_DDRAW_W32_TD_SetCaps(cnc_ulong caps, cnc_ulong vid_mem_free);
void CNC_DDRAW_W32_TD_SetWaitResult(cnc_long value);
void CNC_DDRAW_W32_TD_SetRestoreResult(cnc_long value);
void CNC_DDRAW_W32_TD_SetBltStatusBusy(cnc_long calls);
void CNC_DDRAW_W32_TD_SetBltStatusLost(int value);
void CNC_DDRAW_W32_TD_SetBlitSmear(int value);
void CNC_DDRAW_W32_TD_SetScreenWidth(int value);
int CNC_DDRAW_W32_TD_MessageBoxCalls(void);
void CNC_DDRAW_W32_TD_MessageBoxLastText(char *buf, int cap);
void CNC_DDRAW_W32_TD_MessageBoxLastCaption(char *buf, int cap);
unsigned CNC_DDRAW_W32_TD_MessageBoxLastType(void);
int CNC_DDRAW_W32_TD_RestoreDisplayModeCalls(void);
int CNC_DDRAW_W32_TD_ReleaseCalls(void);
int CNC_DDRAW_W32_TD_GetCapsCalls(void);
int CNC_DDRAW_W32_TD_WaitCalls(void);
cnc_ulong CNC_DDRAW_W32_TD_WaitFlags(void);
int CNC_DDRAW_W32_TD_SetPaletteCalls(void);
int CNC_DDRAW_W32_TD_SetEntriesCalls(void);
void CNC_DDRAW_W32_TD_SetEntriesLast(PALETTEENTRY *out);

#endif
