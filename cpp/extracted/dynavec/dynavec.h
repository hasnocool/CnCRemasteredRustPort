// The unit's own class: `REDALERT/VECTOR.H`'s `DynamicVectorClass<T>`,
// de-templated to the concrete `unsigned char` element `dynavecstub.h`
// carries (see the stub's note on the `Delete` overload pair).
//
// `DYNAVEC.CPP` is compiled out in the shipped build (`#if (0)` wraps the
// whole file), so the extraction resurrects its bodies verbatim apart from
// the de-templating (see `tools/prepare_dynavec.py`). The shipped members
// are kept in the shipped order and spelling; the `virtual` specifiers are
// dropped because the extraction is the only user of the class and never
// dispatches through a base pointer (the `vectorstub.h` precedent).
#ifndef DYNAVEC_H
#define DYNAVEC_H

#include "dynavecstub.h"

class DynamicVectorClass : public VectorClass
{
	public:
		DynamicVectorClass(unsigned size=0, unsigned char const * array=0);

		// Change maximum size of vector.
		int Resize(unsigned newsize, unsigned char const * array=0);

		// Resets and frees the vector array.
		void Clear(void) {ActiveCount = 0;VectorClass::Clear();};

		// Fetch number of "allocated" vector objects.
		int Count(void) const {return(ActiveCount);};

		// Add object to vector (growing as necessary).
		int Add(unsigned char const & object);
		int Add_Head(unsigned char const & object);

		// Delete object just like this from vector.
		int Delete(unsigned char const & object);

		// Delete object at this vector index.
		int Delete(int index);

		// Deletes all objects in the vector.
		void Delete_All(void) {ActiveCount = 0;};

		// Set amount that vector grows by.
		int Set_Growth_Step(int step) {return(GrowthStep = step);};

		// Fetch current growth step rate.
		int Growth_Step(void) {return GrowthStep;};

		int ID(unsigned char const * ptr) {return(VectorClass::ID(ptr));};
		int ID(unsigned char const & ptr);

	protected:
		int ActiveCount;
		int GrowthStep;
};

#endif
