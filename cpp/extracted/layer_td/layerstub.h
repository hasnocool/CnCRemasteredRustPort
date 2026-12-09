// The closure `layer.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/LAYER.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 42 own live lines, and its
// live bodies are `Submit`, `Sort` and `Sorted_Add`. The two `*Class` names it
// reaches are `LayerClass` (the module) and `ObjectClass` (the element type its
// base vector stores). The base, `DynamicVectorClass<ObjectClass *>`, is not a
// `*Class` name the measurement can see -- the unit's own lines spell only its
// inherited members -- but it is the implementation of every storage operation
// the three bodies perform, so it is flattened here too.
//
// The base is de-virtualised, the way `chekliststub.h` de-virtualises
// `ListClass` and `checkboxstub.h` de-virtualises `ToggleClass`:
//
//   * `DynamicVectorClass<ObjectClass *>` / `VectorClass<ObjectClass *>`: the
//     constructors (`VECTOR.CPP:77-92`, `398-403`), `Length`
//     (`VECTOR.H:101`), `Clear` (`VECTOR.H:148`, `VECTOR.CPP:282-292`),
//     `Resize` (`VECTOR.CPP:313-375`, `426-435`), `Add`
//     (`VECTOR.CPP:482-506`) and both `operator[]` overloads
//     (`VECTOR.H:88-89`). This is the reached surface and nothing more: `ID`,
//     `Delete`, `Add_Head`, `Set_Growth_Step`, the copy/assign/equality
//     operators and the `array` form of `Resize` are never named.
//   * `ObjectClass` (`OBJECT.H:58`): only the two comparison operators the
//     sort uses (`OBJECT.H:140-141`) and the `Sort_Y` key they compare
//     (`OBJECT.H:174`). The shipped `Sort_Y` is virtual and overridden by the
//     seven derived game classes; here the virtual dispatch is de-virtualised
//     to the key the object would report, held in `SortY`. The layer never
//     calls `Sort_Y` itself -- it only orders by the result -- so the
//     differential harness supplies that key as an input.
//
// The vector storage is bounded at `LAYER_VECTOR_CAPACITY` instead of calling
// the free store: the shipped `new T[size]` is allocation machinery, not this
// unit's arithmetic, and a resize past the bound returns the shipped failure
// value. `Length`, `ActiveCount`, `VectorMax`, `GrowthStep`, `IsAllocated` and
// the element copy order are the shipped surface.
//
// Widths are pinned: `COORDINATE` is `DEFINES.H:1648`'s `unsigned long`, four
// bytes on Win32, so `uint32_t`.
#ifndef LAYERSTUB_H
#define LAYERSTUB_H

#include <stdint.h>

/* `DEFINES.H:1648`: `typedef unsigned long COORDINATE;` -- four bytes on the
** Win32 target. */
typedef uint32_t COORDINATE;

/* The forward declaration `LAYER.H`'s `Load`/`Save` signatures need. */
class FileClass;

/* The element type `LayerClass` stores, narrowed to the two operators the sort
** uses and the de-virtualised `Sort_Y` key they compare. */
class ObjectClass {
	public:
		ObjectClass(void) : SortY(0) {}

		/* `OBJECT.H:140-141`, body verbatim. */
		int operator < (ObjectClass const & object) const {return Sort_Y() < object.Sort_Y();}
		int operator > (ObjectClass const & object) const {return Sort_Y() > object.Sort_Y();}

		/* `OBJECT.H:174`'s virtual key, de-virtualised: the value the derived
		** object would report. */
		COORDINATE Sort_Y(void) const {return SortY;}

		/* The de-virtualised `Sort_Y` key, supplied by the harness. */
		COORDINATE SortY;
};

/* The storage bound. The shipped vector grows without a fixed limit; the
** harness never approaches it, and a resize past it returns false exactly as a
** failed allocation does. */
enum { LAYER_VECTOR_CAPACITY = 256 };

/* `VECTOR.H:81`'s `VectorClass<T>` + `VECTOR.H:129`'s
** `DynamicVectorClass<T>`, instantiated for `ObjectClass *` and narrowed to
** the reached surface. Spelled non-template, the shape `coordstub.h` uses for
** its single `TRect<int>` instantiation. */
class DynamicVectorClass {
	public:
		DynamicVectorClass(unsigned size = 0);

		/* `VECTOR.H:88-89`, body verbatim. */
		ObjectClass * & operator[](unsigned index) {return(Vector[index]);};
		ObjectClass * const & operator[](unsigned index) const {return(Vector[index]);};

		/* `VECTOR.H:148` + `VECTOR.CPP:282-292`. */
		void Clear(void);

		/* `VECTOR.H:101`, body verbatim. */
		unsigned Length(void) const {return VectorMax;};

		/* `VECTOR.H:151`, body verbatim. */
		int Count(void) const {return(ActiveCount);};

		/* `VECTOR.CPP:426-435`. */
		int Resize(unsigned newsize);

		/* `VECTOR.CPP:482-506`, body verbatim. */
		int Add(ObjectClass * const & object);

	protected:
		/* `VECTOR.H:92,97,105` and `VECTOR.H:154,164`. */
		ObjectClass * Vector[LAYER_VECTOR_CAPACITY];
		unsigned VectorMax;
		unsigned IsAllocated;
		int ActiveCount;
		int GrowthStep;
};

/* `VECTOR.CPP:77-92` + `VECTOR.CPP:398-403`; the allocation is the bounded
** storage above. */
inline DynamicVectorClass::DynamicVectorClass(unsigned size)
{
	VectorMax = size;
	IsAllocated = false;
	ActiveCount = 0;
	GrowthStep = 10;

	if (size) {
		if (size > (unsigned)LAYER_VECTOR_CAPACITY) {
			VectorMax = 0;
			return;
		}
		for (unsigned index = 0; index < size; index++) {
			Vector[index] = 0;
		}
		IsAllocated = true;
	}
}

/* `VECTOR.CPP:282-292`, body verbatim apart from the dropped `delete[]`. */
inline void DynamicVectorClass::Clear(void)
{
	ActiveCount = 0;
	VectorMax = 0;
	IsAllocated = false;
}

/* `VECTOR.CPP:313-375`, body verbatim apart from the bounded storage. */
inline int DynamicVectorClass::Resize(unsigned newsize)
{
	if (newsize) {
		if (newsize > (unsigned)LAYER_VECTOR_CAPACITY) {
			return(false);
		}

		int copycount = (newsize < VectorMax) ? newsize : VectorMax;
		for (int index = 0; index < copycount; index++) {
			Vector[index] = Vector[index];
		}
		for (unsigned index = copycount; index < newsize; index++) {
			Vector[index] = 0;
		}

		VectorMax = newsize;
		IsAllocated = true;

	} else {
		Clear();
	}

	/* `VECTOR.CPP:426-435`'s dynamic clamp. */
	if (Length() < (unsigned)ActiveCount) ActiveCount = Length();

	return(true);
}

/* `VECTOR.CPP:482-506`, body verbatim. */
inline int DynamicVectorClass::Add(ObjectClass * const & object)
{
	if ((unsigned)ActiveCount >= Length()) {
		if ((IsAllocated || !VectorMax) && GrowthStep > 0) {
			if (!Resize(Length() + GrowthStep)) {

				/*
				**	Failure to increase the size of the vector is an error condition.
				**	Return with the error flag.
				*/
				return(false);
			}
		} else {

			/*
			**	Increasing the size of this vector is not allowed! Bail this
			**	routine with the error code.
			*/
			return(false);
		}
	}

	/*
	**	There is room for the new object now. Add it to the end of the object vector.
	*/
	(*this)[ActiveCount++] = object;
	return(true);
}

#endif
