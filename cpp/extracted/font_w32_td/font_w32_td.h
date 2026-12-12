#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/FONT.CPP needs, narrowed to the reached slice
// with shipped spellings (FONT.H globals/prototypes, WWSTD.H MAX,
// GBUFFER.H GraphicViewPortClass accessors). FontWidthBlockPtr/FontXSpacing
// are defined in fontstub.cpp with LOADFONT.CPP initializers; the shipped
// <sys\stat.h> include resolves to the literal-backslash shim header in
// this directory (measure_stubs/sys\timeb.h precedent).
#ifndef FONT_W32_TD_H
#define FONT_W32_TD_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

template<class T> T MAX(T a, T b) { return (b > a) ? b : a; }

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		int Get_Width(void) { return(Width); }
		int Get_XAdd(void) { return(XAdd); }
		cnc_long Get_Offset(void) { return(Offset); }
		int Width;
		int XAdd;
		cnc_long Offset;
};

extern char *FontWidthBlockPtr;
extern "C" int FontXSpacing;

int __cdecl Char_Pixel_Width(char chr);
unsigned int __cdecl String_Pixel_Width(char const *string);
VOID __cdecl Get_Next_Text_Print_XY(GraphicViewPortClass &gp, cnc_ulong offset, INT *x, INT *y);

void CNC_FONT_W32_TD_Reset(void);
void CNC_FONT_W32_TD_SetFontXSpacing(int value);
int CNC_FONT_W32_TD_GetFontXSpacing(void);
void CNC_FONT_W32_TD_SetWidthBlockPtr(void *ptr);
void *CNC_FONT_W32_TD_GetWidthBlockPtr(void);

#endif
