#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/WRITEPCX.CPP needs, narrowed to the reached slice
// with shipped spellings/layouts (FILEPCX.H PCX_HEADER/RGB, GBUFFER.H
// GraphicViewPortClass/GraphicBufferClass accessors, FILE.H file functions,
// WWSTD.H WW_ERROR). File functions are real stdio over an fd table in
// writepcxstub.cpp (identical semantics in the generated stub TU);
// Mem_Copy is a recorder wrapping memcpy. CNC_WRITEPCX_W32_TD_* controls
// drive both sides identically.
#ifndef WRITEPCX_W32_TD_H
#define WRITEPCX_W32_TD_H
#include <windows.h>
#include <stddef.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define WW_ERROR -1
#ifndef WRITE
#define WRITE 2
#endif

typedef struct {
	char red;
	char green;
	char blue;
} RGB;

typedef struct {
	char id;
	char version;
	char encoding;
	char pixelsize;
	short x;
	short y;
	short width;
	short height;
	short xres;
	short yres;
	RGB ega_palette[16];
	char nothing;
	char color_planes;
	short byte_per_line;
	short palette_type;
	char filler[58];
} PCX_HEADER;

class GraphicBufferClass {
	public:
		GraphicBufferClass(void *buffer, cnc_long size);
		~GraphicBufferClass(void) {}
		void *Get_Buffer(void) { return(Buffer); }
		cnc_long Get_Size(void) { return(Size); }
		void *Buffer;
		cnc_long Size;
		BOOL Allocated;
	private:
		GraphicBufferClass(GraphicBufferClass const &);
		GraphicBufferClass &operator=(GraphicBufferClass const &);
};

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void *buffer, cnc_long size, int width, int height, int xpos, int ypos, int xadd);
		int Get_Width(void) { return(Width); }
		int Get_Height(void) { return(Height); }
		int Get_XAdd(void) { return(XAdd); }
		int Get_XPos(void) { return(XPos); }
		int Get_YPos(void) { return(YPos); }
		GraphicBufferClass *Get_Graphic_Buffer(void) { return(&GraphicBuffer); }
		GraphicBufferClass GraphicBuffer;
		int Width;
		int Height;
		int XPos;
		int YPos;
		int XAdd;
};

int __cdecl Open_File(char const *file_name, int mode);
void __cdecl Close_File(int handle);
cnc_long __cdecl Write_File(int handle, void const *buf, cnc_ulong bytes);
void Mem_Copy(void const *source, void *dest, cnc_ulong length);

int Write_PCX_File(char *name, GraphicViewPortClass &pic, unsigned char *palette);

void CNC_WRITEPCX_W32_TD_Reset(void);
int CNC_WRITEPCX_W32_TD_MemCopyCalls(void);
int CNC_WRITEPCX_W32_TD_OpenCalls(void);

#endif
