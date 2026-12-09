// The closure `REDALERT/VECTOR.CPP`'s `BooleanVectorClass` reaches.
//
// The shipped class stores its packed bits in `VectorClass<unsigned char>`.
// `VectorClass<T>` is a template with virtual members and cpp2rust has no
// template support, so it is de-templated here to `ByteVector`, carrying the
// members the live bodies use: the two constructors, the destructor,
// `operator=`, `operator==`, `operator[]`, `Length`, `Resize` and `Clear`.
// The bodies mirror `VECTOR.H:81-116` and the shipped `VECTOR.CPP` template
// bodies (which the shipped build compiles out and the extraction keeps
// verbatim under `#if (0)`), with one adaptation: a fresh allocation is
// zero-filled, because the translator's `new T[n]` lowering does the same and
// the trailing bits of the last byte are then identical on both sides.
//
// `Get_Bit` / `Set_Bit` / `First_True_Bit` / `First_False_Bit` are `JSHELL.H`'s
// 32-bit bit primitives. The shipped header spells them as MSVC `#pragma aux`
// inline assembly; the C spelling lives in `vectorstub.cpp` (C++ side) and in
// the Rust appendix (translated side), so the differential harness reads one
// semantics. `First_True_Bit` / `First_False_Bit` scan at most 4096 words
// (128 KiB) and return -1 past that; the shipped asm loops unbounded, which is
// the caller's undefined case, not a behaviour to preserve.
#ifndef VECTORSTUB_H
#define VECTORSTUB_H

#include <stddef.h>
#include <string.h>

class ByteVector {
	public:
		ByteVector(unsigned size = 0, unsigned char const * array = 0);
		ByteVector(ByteVector const & vector);
		~ByteVector(void);

		ByteVector & operator =(ByteVector const & vector);
		int operator ==(ByteVector const & vector) const;

		unsigned char & operator[](unsigned index) { return Vector[index]; }
		unsigned char const & operator[](unsigned index) const { return Vector[index]; }

		unsigned Length(void) const { return VectorMax; }

		int Resize(unsigned newsize, unsigned char const * array = 0);
		void Clear(void);

	private:
		unsigned char *Vector;
		unsigned VectorMax;
		bool IsAllocated;
};

inline ByteVector::ByteVector(unsigned size, unsigned char const * array)
	: Vector(0)
	, VectorMax(size)
	, IsAllocated(false)
{
	if (size) {
		if (array) {
			Vector = const_cast<unsigned char *>(array);
		} else {
			Vector = new unsigned char[size];
			memset(Vector, 0, size);
			IsAllocated = true;
		}
	}
}

inline ByteVector::ByteVector(ByteVector const & vector)
	: Vector(0)
	, VectorMax(0)
	, IsAllocated(false)
{
	*this = vector;
}

inline ByteVector::~ByteVector(void)
{
	Clear();
}

inline ByteVector & ByteVector::operator =(ByteVector const & vector)
{
	if (this != &vector) {
		Clear();
		VectorMax = vector.Length();
		if (VectorMax) {
			Vector = new unsigned char[VectorMax];
			memset(Vector, 0, VectorMax);
			if (Vector) {
				IsAllocated = true;
				for (unsigned index = 0; index < VectorMax; index++) {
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

inline int ByteVector::operator ==(ByteVector const & vector) const
{
	if (VectorMax == vector.Length()) {
		for (unsigned index = 0; index < VectorMax; index++) {
			if (Vector[index] != vector[index]) {
				return(0);
			}
		}
		return(1);
	}
	return(0);
}

inline int ByteVector::Resize(unsigned newsize, unsigned char const * array)
{
	if (newsize) {
		unsigned char *newptr;
		if (!array) {
			newptr = new unsigned char[newsize];
			memset(newptr, 0, newsize);
		} else {
			newptr = const_cast<unsigned char *>(array);
		}
		if (!newptr) {
			return(0);
		}
		if (Vector) {
			unsigned copycount = (newsize < VectorMax) ? newsize : VectorMax;
			for (unsigned index = 0; index < copycount; index++) {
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

inline void ByteVector::Clear(void)
{
	if (Vector && IsAllocated) {
		delete[] Vector;
		Vector = 0;
	}
	IsAllocated = false;
	VectorMax = 0;
}

/* `JSHELL.H:207-210`, in C: little-endian 32-bit words, LSB first. */
void Set_Bit(void * array, int bit, int value);
int Get_Bit(void const * array, int bit);
int First_True_Bit(void const * array);
int First_False_Bit(void const * array);

#endif
