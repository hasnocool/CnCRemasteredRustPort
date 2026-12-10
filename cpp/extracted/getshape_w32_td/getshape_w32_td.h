// Closure TIBERIANDAWN/WIN32LIB/GETSHAPE.CPP needs, narrowed to the reached slice
// with shipped spellings/layouts (SHAPE.H Shape_Type/ShapeBlock_Type). No
// external calls: every function reads or writes the shape header in place.
#ifndef GETSHAPE_W32_TD_H
#define GETSHAPE_W32_TD_H
#include <windows.h>
#include <stdint.h>
#ifndef cdecl
#define cdecl __cdecl
#endif
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef struct {
	unsigned short ShapeType;
	unsigned char Height;
	unsigned short Width;
	unsigned char OriginalHeight;
	unsigned short ShapeSize;
	unsigned short DataLength;
	unsigned char Colortable[16];
} Shape_Type;

typedef struct {
	unsigned short NumShapes;
	int32_t Offsets[];
} ShapeBlock_Type;

int __cdecl Get_Shape_Size(VOID const *shape);
int Get_Shape_Uncomp_Size(VOID const *shape);
WORD __cdecl Get_Shape_Data(VOID const *shape, WORD data);
int __cdecl Extract_Shape_Count(VOID const *buffer);
VOID * __cdecl Extract_Shape(VOID const *buffer, int shape);
int Get_Shape_Width(VOID const *shape);
int Get_Shape_Height(VOID const *shape);
int __cdecl Set_Shape_Height(VOID const *shape, WORD newheight);
int __cdecl Restore_Shape_Height(VOID *shape);
int Get_Shape_Original_Height(VOID const *shape);

#endif
