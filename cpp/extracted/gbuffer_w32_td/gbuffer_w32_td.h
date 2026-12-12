#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/GBUFFER.CPP needs, narrowed to the reached slice
// with shipped spellings/layouts (GBUFFER.H GraphicViewPortClass/
// GraphicBufferClass, BUFFER.H BufferClass, MISC.H SurfaceMonitorClass,
// DDRAW.H constants). DirectDraw surfaces/objects are recorders in
// gbufferstub.cpp (identical semantics in the generated stub TU);
// CNC_GBUFFER_W32_TD_* controls drive both sides identically. All fields are
// public here so the harness can read/write them directly on both sides.
#ifndef GBUFFER_W32_TD_H
#define GBUFFER_W32_TD_H
#include <windows.h>
#include <string.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef cnc_long HRESULT;
#define MAKE_DDHRESULT(code) ((HRESULT)(((cnc_ulong)1 << 31) | ((cnc_ulong)0x876 << 16) | ((cnc_ulong)(code))))
#define DD_OK 0
#define DDERR_SURFACELOST MAKE_DDHRESULT(450)
#define DDSD_CAPS 0x00000001l
#define DDSD_HEIGHT 0x00000002l
#define DDSD_WIDTH 0x00000004l
#define DDSCAPS_OFFSCREENPLAIN 0x00000040l
#define DDSCAPS_PRIMARYSURFACE 0x00000200l
#define DDSCAPS_MODEX 0x00200000l
#define DDLOCK_WAIT 0x00000001L
#define DDBLT_ASYNC 0x00000200l
#define DDBLT_KEYSRC 0x00008000l
#define DDBLT_WAIT 0x01000000l
#define NOT_LOCKED NULL

typedef struct {
	DWORD dwCaps;
} DDSCAPS;

typedef struct {
	DWORD dwSize;
	DWORD dwFlags;
	DWORD dwHeight;
	DWORD dwWidth;
	LONG lPitch;
	void *lpSurface;
	DDSCAPS ddsCaps;
} DDSURFACEDESC;

class DirectDrawSurfaceStub {
	public:
		DirectDrawSurfaceStub(void);
		HRESULT Lock(void *reserved1, DDSURFACEDESC *desc, DWORD flags, void *reserved2);
		HRESULT Unlock(void *reserved);
		HRESULT Blt(RECT *dest_rect, DirectDrawSurfaceStub *src_surface, RECT *src_rect, DWORD flags, void *reserved);
		HRESULT AddAttachedSurface(DirectDrawSurfaceStub *surface);
		void Release(void);
		cnc_long StubId;
};
typedef DirectDrawSurfaceStub *LPDIRECTDRAWSURFACE;

class DirectDrawStub {
	public:
		HRESULT CreateSurface(DDSURFACEDESC *desc, LPDIRECTDRAWSURFACE *surface, void *outer);
};
typedef DirectDrawStub *LPDIRECTDRAW;
extern LPDIRECTDRAW DirectDrawObject;
extern LPDIRECTDRAWSURFACE PaletteSurface;

class SurfaceMonitorClass {
	public:
		SurfaceMonitorClass(void);
		void Add_DD_Surface(LPDIRECTDRAWSURFACE surface);
		void Remove_DD_Surface(LPDIRECTDRAWSURFACE surface);
		BOOL Got_Surface_Already(LPDIRECTDRAWSURFACE surface);
		void Restore_Surfaces(void);
		void Set_Surface_Focus(BOOL in_focus);
		void Release(void);
		BOOL SurfacesRestored;
		LPDIRECTDRAWSURFACE Surface[20];
		BOOL InFocus;
};
extern SurfaceMonitorClass AllSurfaces;

extern void (*Gbuffer_Focus_Loss_Function)(void);
extern bool GameInFocus;

enum GBC_Enum {
	GBC_NONE = 0,
	GBC_VIDEOMEM = 1,
	GBC_VISIBLE = 2,
};

class BufferClass {
	public:
		BufferClass(void *ptr, cnc_long size);
		BufferClass(cnc_long size);
		BufferClass();
		~BufferClass();
		void *Get_Buffer(void) { return(Buffer); }
		cnc_long Get_Size(void) { return(Size); }
		void *Buffer;
		cnc_long Size;
		BOOL Allocated;
	private:
		BufferClass(BufferClass const &);
		BufferClass &operator=(BufferClass const &);
};

class GraphicBufferClass;

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(GraphicBufferClass *graphic_buff, int x, int y, int w, int h);
		GraphicViewPortClass(void);
		~GraphicViewPortClass();
		cnc_long Get_Offset(void) { return(Offset); }
		int Get_Height(void) { return(Height); }
		int Get_Width(void) { return(Width); }
		int Get_XAdd(void) { return(XAdd); }
		int Get_XPos(void) { return(XPos); }
		int Get_YPos(void) { return(YPos); }
		cnc_long Get_Pitch(void) { return(Pitch); }
		BOOL Get_IsDirectDraw(void) { return(IsDirectDraw); }
		GraphicBufferClass *Get_Graphic_Buffer(void) { return(GraphicBuff); }
		BOOL Change(int x, int y, int w, int h);
		BOOL Lock(void);
		BOOL Unlock(void);
		int Get_LockCount(void) { return(LockCount); }
		HRESULT DD_Linear_Blit_To_Linear(GraphicViewPortClass &dest, int source_x, int source_y, int dest_x, int dest_y, int width, int height, BOOL mask);
		VOID Attach(GraphicBufferClass *graphic_buff, int x, int y, int w, int h);
		cnc_long Offset;
		int Width;
		int Height;
		int XAdd;
		int XPos;
		int YPos;
		cnc_long Pitch;
		GraphicBufferClass *GraphicBuff;
		BOOL IsDirectDraw;
		int LockCount;
};

class GraphicBufferClass : public GraphicViewPortClass, public BufferClass {
	public:
		GraphicBufferClass(int w, int h, GBC_Enum flags);
		GraphicBufferClass(int w, int h, void *buffer, cnc_long size);
		GraphicBufferClass(int w, int h, void *buffer = 0);
		GraphicBufferClass(void);
		~GraphicBufferClass();
		void DD_Init(GBC_Enum flags);
		void Init(int w, int h, void *buffer, cnc_long size, GBC_Enum flags);
		void Un_Init(void);
		void Attach_DD_Surface(GraphicBufferClass *attach_buffer);
		BOOL Lock(void);
		BOOL Unlock(void);
		LPDIRECTDRAWSURFACE Get_DD_Surface(void) { return(VideoSurfacePtr); }
		LPDIRECTDRAWSURFACE VideoSurfacePtr;
		DDSURFACEDESC VideoSurfaceDescription;
};

inline BOOL GraphicViewPortClass::Lock(void)
{
	BOOL lock = GraphicBuff->Lock();
	if (!lock) return(FALSE);
	if (this != GraphicBuff) {
		Attach(GraphicBuff, XPos, YPos, Width, Height);
	}
	return(TRUE);
}

inline BOOL GraphicViewPortClass::Unlock(void)
{
	BOOL unlock = GraphicBuff->Unlock();
	if (!unlock) return(FALSE);
	if (this != GraphicBuff && IsDirectDraw && !GraphicBuff->LockCount) {
		Offset = 0;
	}
	return(TRUE);
}

GraphicViewPortClass *Set_Logic_Page(GraphicViewPortClass *ptr);
GraphicViewPortClass *Set_Logic_Page(GraphicViewPortClass &ptr);
extern GraphicViewPortClass *LogicPage;
void Block_Mouse(GraphicBufferClass *buffer);
void Unblock_Mouse(GraphicBufferClass *buffer);

void CNC_GBUFFER_W32_TD_Reset(void);
void CNC_GBUFFER_W32_TD_SetGameInFocus(int value);
void CNC_GBUFFER_W32_TD_SetLockResult(cnc_long value);
void CNC_GBUFFER_W32_TD_SetUnlockResult(cnc_long value);
void CNC_GBUFFER_W32_TD_SetBltResult(cnc_long value);
void CNC_GBUFFER_W32_TD_SetSurfacePtr(void *ptr);
void CNC_GBUFFER_W32_TD_SetPitch(cnc_long value);
int CNC_GBUFFER_W32_TD_CreateCalls(void);
int CNC_GBUFFER_W32_TD_AddCalls(void);
int CNC_GBUFFER_W32_TD_RemoveCalls(void);
int CNC_GBUFFER_W32_TD_RestoreCalls(void);
int CNC_GBUFFER_W32_TD_SurfaceLockCalls(void);
int CNC_GBUFFER_W32_TD_SurfaceUnlockCalls(void);
int CNC_GBUFFER_W32_TD_BltCalls(void);
cnc_ulong CNC_GBUFFER_W32_TD_BltFlags(void);
cnc_long CNC_GBUFFER_W32_TD_BltDestLeft(void);
cnc_long CNC_GBUFFER_W32_TD_BltDestTop(void);
cnc_long CNC_GBUFFER_W32_TD_BltDestRight(void);
cnc_long CNC_GBUFFER_W32_TD_BltDestBottom(void);
cnc_long CNC_GBUFFER_W32_TD_BltSrcLeft(void);
cnc_long CNC_GBUFFER_W32_TD_BltSrcTop(void);
cnc_long CNC_GBUFFER_W32_TD_BltSrcRight(void);
cnc_long CNC_GBUFFER_W32_TD_BltSrcBottom(void);
int CNC_GBUFFER_W32_TD_ReleaseCalls(void);
int CNC_GBUFFER_W32_TD_AttachSurfaceCalls(void);
int CNC_GBUFFER_W32_TD_BlockCalls(void);
int CNC_GBUFFER_W32_TD_UnblockCalls(void);

#endif
