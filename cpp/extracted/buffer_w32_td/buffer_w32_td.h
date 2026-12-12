#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/WIN32LIB/BUFFER.CPP needs, narrowed to the reached slice
// with shipped spellings (BUFFER.H BufferClass). Fields are public here so
// the harness can read Buffer/Size/Allocated directly on both sides.
#ifndef BUFFER_H
#define BUFFER_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

class GraphicViewPortClass;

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

#endif
