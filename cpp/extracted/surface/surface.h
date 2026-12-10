// The unit's own header: `REDALERT/SURFACE.H`'s `Surface` class.
//
// `SURFACE.CPP` is compiled out in the shipped build (`#if (0)//PG` wraps the
// whole file), so the extraction resurrects its bodies verbatim against this
// header plus `surfacestub.h` (`Buffer` / `Rect`). The shipped header declares
// two further members, `Copy_To(Rect const &, Surface &, Rect const &) const`
// and `Copy_From(...)`, which the shipped `.cpp` never defines; they are kept
// declared here exactly as shipped and are never called.
//
// `Logical_Size()` is called by the shipped constructor (`SURFACE.CPP:68`)
// but declared nowhere in the shipped headers -- further evidence the file
// was never compiled. The stub supplies it on the class as
// `Bytes_Per_Line() * Height`, the same value `Get_Size()` returns.
#ifndef SURFACE_H
#define SURFACE_H

#include "surfacestub.h"

class Surface
{
	public:
		Surface(void) : Width(0), Height(0), Pitch(0) {}
		Surface(int w, int h, Buffer const * buffer=NULL, int pitch=0);
		Surface(Surface const & surface, int x, int y, int w, int h);
		virtual ~Surface(void) {}

		void Copy_To(Rect const & fromrect, Surface & tosurface, Rect const & torect) const;
		void Copy_To(Rect const & fromrect, Buffer & tobuffer) const;

		void Copy_To(Buffer & buffer, int x=0, int y=0, int w=-1, int h=-1) const;
		void Copy_From(Buffer const & buffer, int x=0, int y=0, int w=-1, int h=-1);

		void * Get_Buffer(void) const {return(SurfaceData.Get_Buffer());}
		int Get_Size(void) const {return(Bytes_Per_Line() * Height);}
		int Get_Width(void) const {return(Width);}
		int Get_Height(void) const {return(Height);}
		int Get_Pitch(void) const {return(Pitch);}

	protected:
		int Bytes_Per_Line(void) const {return(Width+Pitch);}

		/* Stub-supplied; see the header note above. */
		int Logical_Size(void) const {return(Bytes_Per_Line() * Height);}

		Buffer SurfaceData;
		int Width;
		int Height;
		int Pitch;
};

#endif
