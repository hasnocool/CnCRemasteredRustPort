#ifndef _2KEYFRAM_H_
#define _2KEYFRAM_H_

#include "2keyframstub.h"

typedef struct {
	unsigned short frames;
	unsigned short x;
	unsigned short y;
	unsigned short width;
	unsigned short height;
	unsigned short largest_frame_size;
	short				flags;
} KeyFrameHeaderType;

typedef struct {
	unsigned draw_flags;
	char		*shape_data;
	int		shape_buffer;
} ShapeHeaderType;

unsigned short Get_Build_Frame_Count(void const *dataptr);
unsigned short Get_Build_Frame_X(void const *dataptr);
unsigned short Get_Build_Frame_Y(void const *dataptr);
unsigned short Get_Build_Frame_Width(void const *dataptr);
unsigned short Get_Build_Frame_Height(void const *dataptr);
bool Get_Build_Frame_Palette(void const * dataptr, void * palette);
uint32_t Build_Frame(void const *dataptr, unsigned short framenumber, void *buffptr);
void *Get_Shape_Header_Data(void *ptr);
int Get_Last_Frame_Length(void);
void Reset_Theater_Shapes(void);
void Reallocate_Big_Shape_Buffer(void);
void Disable_Uncompressed_Shapes(void);
void Enable_Uncompressed_Shapes(void);
void Check_Use_Compressed_Shapes(void);

#endif // _2KEYFRAM_H_