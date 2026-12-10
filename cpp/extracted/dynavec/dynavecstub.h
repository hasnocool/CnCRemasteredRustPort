// The closure `REDALERT/DYNAVEC.CPP` needs: the `VectorClass<T>` base
// (`VECTOR.H:80-116`, bodies in the shipped `VECTOR.CPP` template block).
//
// `DYNAVEC.CPP` is compiled out in the shipped build (`#if (0)` wraps the
// whole file; `tools/measure_units.py` reports 0 own live lines) and
// cpp2rust has no template support, so the extraction de-templates the
// pair to a concrete `int` element -- the same manoeuvre
// `cpp/extracted/vector/vectorstub.h` performs for
// `VectorClass<unsigned char>`, and the element type is unobservable in
// the shipped logic (assignment, equality and `sizeof` copies only).
// `unsigned char` rather than `int` also keeps the shipped overload pair
// `Delete(T const &)` / `Delete(int)` unambiguous once de-templated:
// `ID` returns `int`, which then selects the index overload exactly.
//
// Only the members the resurrect­ed bodies reach are carried, with the
// shipped bodies: both constructors, the destructor, `operator=`,
// `operator==`, `operator[]`, `Length`, `Resize`, `Clear` and both `ID`
// overloads. Two adaptations, both mirroring `vectorstub.h`:
//
//   * a caller-supplied array is taken as the storage pointer directly
//     (the shipped placement `new` over it constructs `int`s, a no-op);
//   * fresh allocations are zero-filled, because the translator's
//     `new T[n]` lowering zero-fills and the harness must read identical
//     bytes on both sides. The shipped `new T[size]` leaves them
//     uninitialised; no shipped body reads an unwritten slot.
#ifndef DYNAVECSTUB_H
#define DYNAVECSTUB_H

#include <stddef.h>
#include <string.h>

class VectorClass {
	public:
		VectorClass(unsigned size=0, unsigned char const * array=0);
		VectorClass(VectorClass const & vector);
		~VectorClass(void);

		VectorClass & operator =(VectorClass const & vector);
		int operator ==(VectorClass const & vector) const;

		unsigned char & operator[](unsigned index) { return Vector[index]; }
		unsigned char const & operator[](unsigned index) const { return Vector[index]; }

		unsigned Length(void) const { return VectorMax; }

		int Resize(unsigned newsize, unsigned char const * array=0);
		void Clear(void);
		int ID(unsigned char const * ptr);
		int ID(unsigned char const & object);

	protected:
		unsigned char *Vector;
		unsigned VectorMax;
		bool IsAllocated;
};

/* `VECTOR.CPP` template ctor, de-templated. */
inline VectorClass::VectorClass(unsigned size, unsigned char const * array) :
	Vector(0),
	VectorMax(size),
	IsAllocated(false)
{
	if (size) {
		if (array) {
			Vector = const_cast<unsigned char *>(array);
		} else {
			Vector = new unsigned char[size];
			memset(Vector, 0, size * sizeof(unsigned char));
			IsAllocated = true;
		}
	}
}

/* `VECTOR.CPP` template copy ctor, de-templated. */
inline VectorClass::VectorClass(VectorClass const & vector) :
	Vector(0),
	VectorMax(0),
	IsAllocated(false)
{
	*this = vector;
}

inline VectorClass::~VectorClass(void)
{
	Clear();
}

/* `VECTOR.CPP` template `operator =`, de-templated. */
inline VectorClass & VectorClass::operator =(VectorClass const & vector)
{
	if (this != &vector) {
		Clear();
		VectorMax = vector.Length();
		if (VectorMax) {
			Vector = new unsigned char[VectorMax];
			memset(Vector, 0, VectorMax * sizeof(unsigned char));
			if (Vector) {
				IsAllocated = true;
				for (int index = 0; index < (int)VectorMax; index++) {
					Vector[index] = vector[index];
				}
			}
		} else {
			Vector = 0;
			IsAllocated = false;
		}
	}
	return(*this);
}

/* `VECTOR.CPP` template `operator ==`, de-templated. */
inline int VectorClass::operator ==(VectorClass const & vector) const
{
	if (VectorMax == vector.Length()) {
		for (int index = 0; index < (int)VectorMax; index++) {
			if (Vector[index] != vector[index]) {
				return(0);
			}
		}
		return(1);
	}
	return(0);
}

/* `VECTOR.CPP` template pointer `ID`, de-templated. */
inline int VectorClass::ID(unsigned char const * ptr)
{
	return((int)(((unsigned long)ptr - (unsigned long)&(*this)[0]) / sizeof(unsigned char)));
}

/* `VECTOR.CPP` template value `ID`, de-templated. */
inline int VectorClass::ID(unsigned char const & object)
{
	for (int index = 0; index < (int)VectorMax; index++) {
		if ((*this)[index] == object) {
			return(index);
		}
	}
	return(-1);
}

/* `VECTOR.CPP` template `Clear`, de-templated. */
inline void VectorClass::Clear(void)
{
	if (Vector && IsAllocated) {
		delete[] Vector;
		Vector = 0;
	}
	IsAllocated = false;
	VectorMax = 0;
}

/* `VECTOR.CPP` template `Resize`, de-templated. */
inline int VectorClass::Resize(unsigned newsize, unsigned char const * array)
{
	if (newsize) {
		unsigned char *newptr;
		if (!array) {
			newptr = new unsigned char[newsize];
			memset(newptr, 0, newsize * sizeof(unsigned char));
		} else {
			newptr = const_cast<unsigned char *>(array);
		}
		if (!newptr) {
			return(0);
		}
		if (Vector) {
			int copycount = (newsize < VectorMax) ? (int)newsize : (int)VectorMax;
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
	return(1);
}

#endif
