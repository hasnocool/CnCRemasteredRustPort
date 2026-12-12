#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The keyframe builder's declarations, as `FUNCTION.H` carries them.
//
// The Tiberian Dawn tree has no `KEYFRAME.H`; `TIBERIANDAWN/KEYFRAME.CPP`
// includes the umbrella `function.h` and the declarations of its own live
// functions live there (`FUNCTION.H`). This header carries those declarations
// and includes `keyframestub.h`, so the extraction's one include reaches the
// whole closure.
#ifndef KEYFRAME_H
#define KEYFRAME_H

#include "keyframestub.h"

/* The block header and the cached-shape header, verbatim from KEYFRAME.CPP.
** They are part of the unit's own closure, so they live here rather than in
** the umbrella stub. */
typedef struct {
	unsigned short frames;
	unsigned short x;
	unsigned short y;
	unsigned short width;
	unsigned short height;
	unsigned short largest_frame_size;
	short flags;
} KeyFrameHeaderType;

typedef struct tShapeHeaderType {
	unsigned draw_flags;
	char *shape_data;
	int shape_buffer;
} ShapeHeaderType;


/* The buffer state the unit defines and the harness reads. `UseBigShapeBuffer`
** sits in the shipped `extern "C"` block, so the declaration matches it. */
extern unsigned BigShapeBufferLength;
extern unsigned TheaterShapeBufferLength;
extern "C" {
extern BOOL UseBigShapeBuffer;
}

/* `FUNCTION.H`'s declarations of the unit's own functions. */
void *Get_Shape_Header_Data(void *ptr);
int Get_Last_Frame_Length(void);
void Reset_Theater_Shapes(void);
void Reallocate_Big_Shape_Buffer(void);
void Check_Use_Compressed_Shapes(void);
void Disable_Uncompressed_Shapes(void);
void Enable_Uncompressed_Shapes(void);
cnc_ulong Build_Frame(void const *dataptr, unsigned short framenumber, void *buffptr);
unsigned short Get_Build_Frame_Count(void const *dataptr);
unsigned short Get_Build_Frame_X(void const *dataptr);
unsigned short Get_Build_Frame_Y(void const *dataptr);
unsigned short Get_Build_Frame_Width(void const *dataptr);
unsigned short Get_Build_Frame_Height(void const *dataptr);
bool Get_Build_Frame_Palette(void const *dataptr, void *palette);

#endif