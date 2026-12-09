// The unit's own header: `TIBERIANDAWN/VECTOR.H`'s `BooleanVectorClass` only.
//
// The shipped header also carries the `VectorClass<T>` / `DynamicVectorClass<T>`
// templates, but the shipped `VECTOR.CPP` compiles its template bodies out
// (`#if (0)`, kept verbatim in the extraction) and this unit's live lines use
// only `VectorClass<unsigned char>`. cpp2rust has no template support, so the
// member is de-templated to the concrete `ByteVector` in `vectorstub.h`, which
// mirrors the four reached `VectorClass<unsigned char>` members
// (`Resize`, `Length`, `Clear`, `operator[]`, `operator=`, `operator==`).
//
// `Get_Bit` / `Set_Bit` / `First_True_Bit` / `First_False_Bit` are `JSHELL.H`'s
// 32-bit bit primitives; the shipped header declares them with MSVC `#pragma
// aux` inline assembly, so the extraction carries their C spelling in the
// stub.
#ifndef VECTOR_H
#define VECTOR_H

#include "vectorstub.h"

class BooleanVectorClass
{
	public:
		BooleanVectorClass(unsigned size=0, unsigned char * array=0);
		BooleanVectorClass(BooleanVectorClass const & vector);

		// Assignment operator.
		BooleanVectorClass & operator =(BooleanVectorClass const & vector);

		// Equivalency operator.
		int operator == (BooleanVectorClass const & vector);

		// Fetch number of boolean objects in vector.
		int Length(void) {return BitCount;};

		// Set all boolean values to false;
		void Reset(void);

		// Set all boolean values to true.
		void Set(void);

		// Resets vector to zero length (frees memory).
		void Clear(void);

		// Change size of this boolean vector.
		int Resize(unsigned size);

		// Fetch reference to specified index.
		bool const & operator[](int index) const {
			if (LastIndex != index) Fixup(index);
			return(Copy);
		};
		bool & operator[](int index) {
			if (LastIndex != index) Fixup(index);
			return(Copy);
		};

		// Quick check on boolean state.
		bool Is_True(int index) const {
			if (index == LastIndex) return(Copy);
			return(Get_Bit(&BitArray[0], index) ? true : false);
		};

		// Find first index that is false.
		int First_False(void) const {
			if (LastIndex != -1) Fixup(-1);

			int retval = First_False_Bit(&BitArray[0]);
			if (retval < BitCount) return(retval);

			/*
			**	Failure to find a false boolean value in the vector. Return this
			**	fact in the form of an invalid index number.
			*/
			return(-1);
		}

		// Find first index that is true.
		int First_True(void) const {
			if (LastIndex != -1) Fixup(-1);

			int retval = First_True_Bit(&BitArray[0]);
			if (retval < BitCount) return(retval);

			/*
			**	Failure to find a true boolean value in the vector. Return this
			**	fact in the form of an invalid index number.
			*/
			return(-1);
		}

	private:
		void Fixup(int index=-1) const;

		/*
		**	This is the number of boolean values in the vector. This value is
		**	not necessarily a multiple of 8, even though the underlying character
		**	vector contains a multiple of 8 bits.
		*/
		int BitCount;

		/*
		**	This is a referential copy of an element in the bit vector. The
		**	purpose of this copy is to allow normal reference access to this
		**	object (for speed reasons). This hides the bit packing scheme from
		**	the user of this class.
		*/
		bool Copy;

		/*
		**	This records the index of the value last fetched into the reference
		**	boolean variable. This index is used to properly restore the value
		**	when the reference copy needs updating.
		*/
		int LastIndex;

		/*
		**	This points to the allocated bitfield array.
		*/
		ByteVector BitArray;
};






#endif
