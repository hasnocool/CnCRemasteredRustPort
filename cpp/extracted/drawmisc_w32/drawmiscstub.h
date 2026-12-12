// drawmiscstub.h -- the narrowed surface REDALERT/WIN32LIB/DrawMisc.cpp reaches.
//
// The shipped file includes "gbuffer.h", "MISC.H" and (RA only) "WSA.H".
// Measured live surface of the unit's own C++ code (everything outside the
// MSVC __asm blocks and /* */ comment copies): GraphicViewPortClass fields
// (asm operands [reg]GraphicViewPortClass.Offset/Width/Height/XAdd/Pitch --
// the C respelling names them), IconCacheClass and its MAX_* limits
// (ICONCACH.H, pulled in transitively by gbuffer.h), Set_DD_Palette
// (MISC.H:61, called by the one pure-C body, Set_Palette_Range), and the
// BOOL/INT/VOID scalars. WSA.H contributes no live symbol (no socket
// identifier occurs in the file) and is dropped by the routing.
// Spellings transcribed from WIN32LIB/GBUFFER.H (GraphicViewPortClass
// protected field order Offset/Width/Height/XAdd/XPos/YPos/Pitch/
// GraphicBuff/IsDirectDraw/LockCount; Offset and Pitch are shipped `long`
// on the 32-bit target, pinned to cnc_long here the miscasm way),
// WIN32LIB/ICONCACH.H (IconCacheClass, MAX_CACHED_ICONS/MAX_ICON_SETS/
// MAX_LOOKUP_ENTRIES, IconSetType with IControl_Type* spelled void* --
// no live code touches IconSetPtr) and WIN32LIB/MISC.H (Set_DD_Palette).
#ifndef DRAWMISCSTUB_H
#define DRAWMISCSTUB_H

#include <stdint.h>
#include <string.h>
#include <windows.h>

typedef int32_t cnc_long;

#ifndef VOID_DEFINED
typedef void VOID;
#define VOID_DEFINED
#endif
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

// Shipped LPDIRECTDRAWSURFACE (DirectDraw surface pointer); the one live
// use is IconCacheClass::Draw_It, whose shipped body is empty.
typedef void *LPDIRECTDRAWSURFACE;

#define MAX_CACHED_ICONS 500
#define MAX_ICON_SETS 100
#define MAX_LOOKUP_ENTRIES 3000

class GraphicBufferClass;

class GraphicViewPortClass
{
	public:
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
// IControl_Type at the head of a loaded icon set (WIN32LIB/TILE.H live
// typedef; shipped `long` fields pinned to cnc_long). Field order gives
// Width@0 Height@2 Count@4 Allocated@6 MapWidth@8 MapHeight@10 Size@12
// Icons@16 Palettes@20 Remaps@24 TransFlag@28 ColorMap@32 Map@36.
typedef struct {
	short Width;
	short Height;
	short Count;
	short Allocated;
	short MapWidth;
	short MapHeight;
	cnc_long Size;
	cnc_long Icons;
	cnc_long Palettes;
	cnc_long Remaps;
	cnc_long TransFlag;
	cnc_long ColorMap;
	cnc_long Map;
} IControl_Type;

class IconCacheClass
{
	public:
		IconCacheClass(void);
		~IconCacheClass(void);
		void Draw_It(LPDIRECTDRAWSURFACE dest_surface, int x_pixel, int y_pixel,
		             int window_left, int window_top, int window_width,
		             int window_height);

		int TimesDrawn;
		int TimesFailed;

	private:
		LPDIRECTDRAWSURFACE CacheSurface;
		BOOL IsCached;
		BOOL SurfaceLost;
		int DrawFrequency;
		void *IconSource;
};

typedef struct tIconSetType {
	void *IconSetPtr;
	int IconListOffset;
} IconSetType;

extern "C" void Set_DD_Palette(void *palette);

// Recorder seam for Set_DD_Palette, read by a future differential harness.
extern int CNC_DrawMisc_SetDDPaletteCalls;
extern void *CNC_DrawMisc_LastPalette;

#endif
