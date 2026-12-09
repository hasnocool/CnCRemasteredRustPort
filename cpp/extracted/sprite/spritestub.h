// The vendor surface `REDALERT/SPRITE.CPP` stands on.
//
// `SPRITE.CPP` defines one member, `GraphicBufferClass::Scale_Rotate`: the
// bilinear interpolation that draws a scaled and rotated bitmap into a graphic
// buffer. Everything else the function touches is the Win32 vendor library
// (`<wwlib32.h>`): the `BitmapClass` source, the `TPoint2D` centre, and the
// `GraphicBufferClass` destination with its `Width` and `Get_Buffer()`.
//
// The algorithm is the module; the classes are the surface. This header is the
// de-virtualised closure of that surface: the three plain classes, the two
// fields of `BitmapClass` the interpolation reads, and the destination buffer
// the writes land in. There is no recorder because the module's whole output
// *is* the destination buffer, which the differential harness owns and
// compares byte for byte.
//
// The shipped `long` is 32 bits on Windows; on this 64-bit host it is not, and
// the shipped arithmetic is written against the 32-bit width. `prepare_sprite.py`
// pins every `long` in the extraction to `int32_t`, and this header spells the
// same width.
#ifndef SPRITESTUB_H
#define SPRITESTUB_H

#include <stdint.h>

#ifndef BITMAPCLASS
#define BITMAPCLASS
class BitmapClass
{
	public:
		BitmapClass(int w, int h, unsigned char * data) :
			Width(w), Height(h), Data(data) {};

		int Width;
		int Height;
		unsigned char * Data;
};

class TPoint2D
{
	public:
		TPoint2D(int xx, int yy) : x(xx), y(yy) {};
		TPoint2D(void) : x(0), y(0) {};

		int x;
		int y;
};
#endif

// `GBUFFER.H`'s `GraphicBufferClass`, narrowed to what `Scale_Rotate` uses:
// the buffer's width, the buffer itself, and the one member the unit defines.
class GraphicBufferClass
{
	public:
		GraphicBufferClass(int w, int h, unsigned char * data);

		int Width;
		int Height;
		unsigned char * Data;

		unsigned char * Get_Buffer(void);
		void Scale_Rotate(BitmapClass &bmp, TPoint2D const &pt,
		                  int32_t scale, unsigned char angle);
};

#endif
