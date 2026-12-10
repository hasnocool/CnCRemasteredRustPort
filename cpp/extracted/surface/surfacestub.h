// The closure `REDALERT/SURFACE.CPP` needs from the object model: `Buffer`
// (`BUFF.H`/`BUFF.CPP`) and `Rect` (`RECT.H`/`RECT.CPP`).
//
// `SURFACE.CPP` is compiled out in the shipped build (`#if (0)//PG` wraps the
// whole file; `tools/measure_units.py` reports 0 own live lines). The
// extraction resurrects the body verbatim (see `tools/prepare_surface.py`)
// against this stub, which carries only the members the bodies reach, with
// the shipped bodies:
//
//   * `Buffer` -- the pointer/size constructors, the self-allocating
//     constructor, copy assignment, `Reset`, `Get_Buffer`, `Get_Size`,
//     `Is_Valid` and the `char *` conversion (`BUFF.CPP:65-220`);
//   * `Rect` -- the constructor, `Intersect`, `Is_Valid` and `Size`
//     (`RECT.CPP:83-175`).
//
// **The width trap is `long`.** On Win32 it is four bytes; on this 64-bit
// host it is eight. `Buffer::Size` is pinned to `int32_t`, exactly as
// `cpp/extracted/connect/connect.h` pins the shipped `unsigned long`s.
#ifndef SURFACESTUB_H
#define SURFACESTUB_H

#include <cassert>
#include <new>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* `BUFF.H:58-93`'s reached slice, with `long` pinned to `int32_t`. */
class Buffer {
	public:
		Buffer(void * ptr=0, int32_t size=0);
		Buffer(char * ptr, int32_t size=0);
		Buffer(Buffer const & buffer);
		Buffer(int32_t size);
		~Buffer(void);

		Buffer & operator = (Buffer const & buffer);
		operator void * (void) const {return(BufferPtr);}
		operator char * (void) const {return((char *)BufferPtr);}

		void Reset(void);
		void * Get_Buffer(void) const {return(BufferPtr);}
		int32_t Get_Size(void) const {return(Size);}
		bool Is_Valid(void) const {return(BufferPtr != 0);}

	protected:
		void * BufferPtr;
		int32_t Size;
		bool IsAllocated;
};

/* `BUFF.CPP:65-91`. */
inline Buffer::Buffer(void * buffer, int32_t size) :
	BufferPtr(buffer),
	Size(size),
	IsAllocated(false)
{
}

/* `BUFF.CPP:74-81`. */
inline Buffer::Buffer(char * buffer, int32_t size) :
	BufferPtr(buffer),
	Size(size),
	IsAllocated(false)
{
}

/* `BUFF.CPP:108-119`, with `long` pinned. */
inline Buffer::Buffer(int32_t size) :
	BufferPtr(NULL),
	Size(size),
	IsAllocated(false)
{
	if (size > 0) {
		BufferPtr = new char[size];
		IsAllocated = true;
	}
}

/* `BUFF.CPP:135-142`. */
inline Buffer::Buffer(Buffer const & buffer) :
	IsAllocated(false)
{
	BufferPtr = buffer.BufferPtr;
	Size = buffer.Size;
}

/* `BUFF.CPP:158-170`. */
inline Buffer & Buffer::operator = (Buffer const & buffer)
{
	if (this != &buffer) {
		if (IsAllocated) {
			delete [] (char *)BufferPtr;
		}
		IsAllocated = false;
		BufferPtr = buffer.BufferPtr;
		Size = buffer.Size;
	}
	return(*this);
}

/* `BUFF.CPP:186-189` via `Reset` (`BUFF.CPP:209-220`). */
inline Buffer::~Buffer(void)
{
	Reset();
}

inline void Buffer::Reset(void)
{
	if (IsAllocated) {
		delete [] (char *)BufferPtr;
	}
	BufferPtr = NULL;
	Size = 0;
	IsAllocated = false;
}

/* `RECT.H:54-70`'s reached slice. */
class Rect
{
	public:
		Rect(int x=0, int y=0, int w=0, int h=0);

		Rect const Intersect(Rect const & rectangle, int * x=NULL, int * y=NULL) const;

		bool Is_Valid(void) const;
		int Size(void) const {return(Width*Height);}

		int X;
		int Y;
		int Width;
		int Height;
};

/* `RECT.CPP:60-66` (constructor, initializer list). */
inline Rect::Rect(int x, int y, int w, int h) :
	X(x),
	Y(y),
	Width(w),
	Height(h)
{
}

/* `RECT.CPP:83-86`. */
inline bool Rect::Is_Valid(void) const
{
	return(Width > 0 && Height > 0);
}

/* `RECT.CPP:112-170`. */
inline Rect const Rect::Intersect(Rect const & rectangle, int * x, int * y) const
{
	Rect rect(0, 0, 0, 0);
	Rect r = rectangle;

	if (!Is_Valid() || !rectangle.Is_Valid()) return(rect);

	if (r.X < X) {
		r.Width -= X - r.X;
		r.X = X;
	}
	if (r.Width < 1) return(rect);

	if (r.Y < Y) {
		r.Height -= Y - r.Y;
		r.Y = Y;
	}
	if (r.Height < 1) return(rect);

	if (r.X + r.Width > X + Width) {
		r.Width -= (r.X + r.Width) - (X + Width);
	}
	if (r.Width < 1) return(rect);

	if (r.Y + r.Height > Y + Height) {
		r.Height -= (r.Y + r.Height) - (Y + Height);
	}
	if (r.Height < 1) return(rect);

	if (x != NULL) {
		*x -= (r.X-X);
	}
	if (y != NULL) {
		*y -= (r.Y-Y);
	}

	return(r);
}

#endif
