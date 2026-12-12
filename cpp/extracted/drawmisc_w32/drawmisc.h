#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// drawmisc.h -- REDALERT/WIN32LIB/DrawMisc.cpp's own declarations.
//
// DrawMisc.cpp has no shipped header of its own; its functions are declared
// across GBUFFER.H/ICONCACH.H/MISC.H. These prototypes are transcribed from
// the definitions in the .cpp (shipped Win32 `long` spellings pinned to
// cnc_long, the 32-bit pin from drawmiscstub.h), so
// the extraction's routing header carries exactly the unit's own surface.
#ifndef DRAWMISC_H
#define DRAWMISC_H

#include "drawmiscstub.h"

void Invalidate_Cached_Icons(void);
void Restore_Cached_Icons(void);
void Register_Icon_Set(void *icon_data, BOOL pre_cache);

extern "C" void Clear_Icon_Pointers(void);
extern "C" void Cache_Copy_Icon(void const *icon_ptr, void *, int);
extern "C" int Is_Icon_Cached(void const *icon_data, int icon);
extern "C" int Get_Icon_Index(void *icon_ptr);
extern "C" int Get_Free_Index(void);
extern "C" BOOL Cache_New_Icon(int icon_index, void *icon_ptr);
extern "C" int Get_Free_Cache_Slot(void);

extern "C" void Set_Font_Palette_Range(void const *palette, INT start_idx, INT end_idx);

void Buffer_Draw_Line(void *this_object, int sx, int sy, int dx, int dy, unsigned char color);
void Buffer_Fill_Rect(void *thisptr, int sx, int sy, int dx, int dy, unsigned char color);
void Buffer_Clear(void *this_object, unsigned char color);
BOOL Linear_Blit_To_Linear(void *this_object, void *dest, int x_pixel, int y_pixel,
                            int dest_x0, int dest_y0, int pixel_width, int pixel_height,
                            BOOL trans);
BOOL Linear_Scale_To_Linear(void *this_object, void *dest, int src_x, int src_y,
                             int dst_x, int dst_y, int src_width, int src_height,
                             int dst_width, int dst_height, BOOL trans, char *remap);
extern "C" void Init_Stamps(unsigned int icondata);
void Buffer_Draw_Stamp(void const *this_object, void const *icondata, int icon,
                       int x_pixel, int y_pixel, void const *remap);
void Buffer_Draw_Stamp_Clip(void const *this_object, void const *icondata, int icon,
                            int x_pixel, int y_pixel, void const *remap,
                            int min_x, int min_y, int max_x, int max_y);
VOID Buffer_Remap(void *this_object, int sx, int sy, int width, int height, void *remap);
unsigned int Apply_XOR_Delta(char *target, char *delta);
void Apply_XOR_Delta_To_Page_Or_Viewport(void *target, void *delta, int width,
                                         int nextrow, int copy);
void XOR_Delta_Buffer(int nextrow);
void Copy_Delta_Buffer(int nextrow);
void *Build_Fading_Table(void const *palette, void const *dest, cnc_long color,
                         cnc_long frac);
void Set_Palette_Range(void *palette);
BOOL Bump_Color(void *pal, int color, int desired);
void Buffer_Put_Pixel(void *this_object, int x_pixel, int y_pixel, unsigned char color);
extern "C" int Clip_Rect(int *x, int *y, int *w, int *h, int width, int height);
extern "C" int Confine_Rect(int *x, int *y, int w, int h, int width, int height);
extern "C" cnc_ulong LCW_Uncompress(void *source, void *dest, cnc_ulong length_);
extern "C" cnc_long Buffer_To_Page(int x_pixel, int y_pixel, int pixel_width,
                               int pixel_height, void *src, void *dest);
extern "C" int Buffer_Get_Pixel(void *this_object, int x_pixel, int y_pixel);

extern IconCacheClass CachedIcons[MAX_CACHED_ICONS];
extern "C" {
extern IconSetType IconSetList[MAX_ICON_SETS];
extern short IconCacheLookup[MAX_LOOKUP_ENTRIES];
}
extern int CachedIconsDrawn;
extern int UnCachedIconsDrawn;
extern BOOL CacheMemoryExhausted;
extern unsigned int MapPtr;
extern unsigned int IconWidth;
extern unsigned int IconHeight;
extern unsigned int IconSize;
extern unsigned int IconCount;
extern "C" unsigned char CurrentPalette[768];
extern "C" unsigned char PaletteTable[1024];

#endif
