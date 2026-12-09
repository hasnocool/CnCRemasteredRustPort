// The closure `layer.cpp` needs from the object model.
//
// `REDALERT/LAYER.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 42 own live lines, and its three
// live bodies are `Submit`, `Sort` and `Sorted_Add`. The two `*Class` names it
// reaches are `LayerClass` (the module) and `ObjectClass` (the elements it
// stores). The container between them is the shipped template
// `DynamicVectorClass<ObjectClass *>` (`LAYER.H:43`); its reached surface is
// flattened here into one class, the way `chekliststub.h` flattens its own
// `DynamicVectorClass<char const *>`. Flattening the two shipped levels
// (`VectorClass<T>` then `DynamicVectorClass<T>`) changes no field order: the
// combined layout is still `Vector`, `VectorMax`, `IsAllocated`, then
// `ActiveCount`, `GrowthStep`.
//
// The reached members, transcribed from the shipped bodies:
//
//   * constructor (`VECTOR.CPP:89-107` for the base half, `VECTOR.H:451-457`
//     for the derived half);
//   * destructor, which calls `Clear` (`VECTOR.CPP:125-128`);
//   * `Clear` (`VECTOR.CPP:295-305`), `Resize` (`VECTOR.CPP:326-385`) with the
//     derived clamp (`VECTOR.H:471-482`), `Add` (`VECTOR.H:539-570`),
//     `Length` (`VECTOR.H:92`), `Count` (`VECTOR.H:150`) and both `operator[]`
//     accessors (`VECTOR.H:84-85`).
//
// `ObjectClass` is the element. The unit only ever asks it two things: the
// sorting coordinate (`Sort_Y`, `OBJECT.CPP:612-619`) and the two comparison
// operators spelled over it (`OBJECT.H:142-143`). Nothing else of the object
// model is reached, so the stub carries only `Coord` and those three members.
// `Sort_Y`'s two asserts (`this != 0`, `IsActive`) are test-time assertions,
// not arithmetic; they are not part of the closure.
//
// The shipped values are pinned:
//
//   * `COORDINATE` is `typedef unsigned long` (`DEFINES.H:543`), four bytes in
//     the shipped Win32 build, so it is `uint32_t` here (the same spelling as
//     `coord_td/coordstub.h` and `fuse/fusestub.h`);
//   * the growth step is 10 (`VECTOR.H:455`);
//   * the default vector size is 0 (`VECTOR.H:451`), so a default layer grows
//     from empty: `!VectorMax` admits the first `Resize`.
#ifndef LAYERSTUB_H
#define LAYERSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <new>

class Straw;
class Pipe;

/* `DEFINES.H:543`'s `COORDINATE`, the shipped four-byte Win32 width. */
typedef uint32_t COORDINATE;

/* `OBJECT.H:142-143,180` and `OBJECT.CPP:612-619`, narrowed to the members
** `LAYER.CPP` reaches. */
class ObjectClass {
	public:
		ObjectClass(void) {Coord = 0;}

		virtual COORDINATE Sort_Y(void) const {return Coord;};
		int operator < (ObjectClass const & object) const {return Sort_Y() < object.Sort_Y();};
		int operator > (ObjectClass const & object) const {return Sort_Y() > object.Sort_Y();};

		COORDINATE Coord;
};

/* `VECTOR.H:72-176`'s `VectorClass<T>`/`DynamicVectorClass<T>` at the single
** instantiation the game uses, `T = ObjectClass *` (`LAYER.H:43`), flattened
** onto the reached surface. The field order is the shipped order. */
class DynamicVectorClass
{
	public:
		DynamicVectorClass(unsigned size=0, ObjectClass * const * array=0);
		virtual ~DynamicVectorClass(void);

		ObjectClass * & operator[](unsigned index) {return(Vector[index]);};
		ObjectClass * const & operator[](unsigned index) const {return(Vector[index]);};

		/* `VECTOR.H:92,150,162,166,455`, verbatim. */
		unsigned Length(void) const {return VectorMax;};
		int Count(void) const {return(ActiveCount);};
		int Set_Growth_Step(int step) {return(GrowthStep = step);};
		int Growth_Step(void) {return GrowthStep;};

		/* `VECTOR.CPP:125-128,295-305,326-385` and `VECTOR.H:471-482,539-570`. */
		virtual int Resize(unsigned newsize, ObjectClass * const * array=0);
		virtual void Clear(void);
		int Add(ObjectClass * const & object);

	protected:
		ObjectClass * * Vector;
		unsigned VectorMax;
		unsigned IsAllocated:1;

		int ActiveCount;
		int GrowthStep;
};

/* `VECTOR.CPP:89-107` (the base half) + `VECTOR.H:451-457` (the derived half),
** body verbatim. */
inline DynamicVectorClass::DynamicVectorClass(unsigned size, ObjectClass * const * array) :
	Vector(0),
	VectorMax(size),
	IsAllocated(false)
{
	if (size) {
		if (array) {
			Vector = new((void*)array) ObjectClass *[size];
		} else {
			Vector = new ObjectClass *[size];
			IsAllocated = true;
		}
	}

	GrowthStep = 10;
	ActiveCount = 0;
}

/* `VECTOR.CPP:125-128`, body verbatim. */
inline DynamicVectorClass::~DynamicVectorClass(void)
{
	Clear();
}

/* `VECTOR.CPP:295-305`, body verbatim. */
inline void DynamicVectorClass::Clear(void)
{
	if (Vector && IsAllocated) {
		delete[] Vector;
		Vector = 0;
	}
	IsAllocated = false;
	VectorMax = 0;

	/*
	**	The derived half (`VECTOR.H:151`): `DynamicVectorClass::Clear` also
	**	resets the active count.
	*/
	ActiveCount = 0;
}

/* `VECTOR.CPP:326-385`, body verbatim, with the derived clamp from
** `VECTOR.H:471-482` folded in. */
inline int DynamicVectorClass::Resize(unsigned newsize, ObjectClass * const * array)
{
	if (newsize) {
		ObjectClass * * newptr;
		if (!array) {
			newptr = new ObjectClass *[newsize];
		} else {
			newptr = new((void*)array) ObjectClass *[newsize];
		}
		if (!newptr) {
			return(false);
		}

		if (Vector) {
			int copycount = (newsize < VectorMax) ? newsize : VectorMax;
			for (int index = 0; index < copycount; index++) {
				newptr[index] = Vector[index];
			}

			if (IsAllocated) {
				delete[] Vector;
				Vector = 0;
			}
		}

		Vector = newptr;
		VectorMax = newsize;
		IsAllocated = (Vector && !array);

	} else {
		Clear();
	}

	if (Length() < (unsigned)ActiveCount) ActiveCount = Length();
	return(true);
}

/* `VECTOR.H:539-570`, body verbatim. */
inline int DynamicVectorClass::Add(ObjectClass * const & object)
{
	if (ActiveCount >= (int)Length()) {
		if ((IsAllocated || !VectorMax) && GrowthStep > 0) {
			if (!Resize(Length() + GrowthStep)) {
				return(false);
			}
		}
		else {
			return(false);
		}
	}

	(*this)[ActiveCount++] = object;
	return(true);
}

#endif
