// The concrete `CCPtr` the translator sees.
//
// `REDALERT/CCPTR.CPP` is a template translation unit: a template class
// definition plus thirty-one explicit instantiations. `cpp2rust` has no
// template support -- measured, a trial translation of the shipped file exits
// with `ERROR: empty output file` -- so the translation is the same class with
// its one concrete object type (`CCPtrObject`, the stub's reached shape) and
// the two shipped out-of-line member bodies verbatim.
//
// The shipped template stays in `ccptr.h`, and that is what the C++ side of
// `cpp/harness/ccptr_diff.cpp` compiles; this file only feeds the translator.
#define CCPTR_TRANSLATION_UNIT
#include "ccptrstub.h"

struct CCPtrObject {
	int ID;
	char NameBuf[64];
	char const * Name(void) const { return NameBuf; }
};

class CCPtr
{
	public:
		CCPtr(void) : ID(-1) {};
		CCPtr(NoInitClass const & ) {};
		CCPtr(CCPtrObject * ptr);

		operator CCPtrObject * (void) const {
			if (ID == -1) return(NULL);
			assert(Heap != NULL && ID < Heap->Length());
			return((CCPtrObject*) (*Heap)[ID]);
		}
		CCPtrObject & operator * (void) const {
			assert(Heap != NULL && ID < Heap->Length());
			return(*(CCPtrObject*)(*Heap)[ID]);
		}
		CCPtrObject * operator -> (void) const {
			if (ID == -1) return(NULL);
			assert(Heap != NULL && ID < Heap->Length());
			return((CCPtrObject*) (*Heap)[ID]);
		}

		bool Is_Valid(void) const {return(ID != -1);}

		bool operator == (CCPtr const & rvalue) const {return(ID == rvalue.ID);}
		bool operator != (CCPtr const & rvalue) const {return(ID != rvalue.ID);}
		bool operator > (CCPtr const & rvalue) const;
		bool operator <= (CCPtr const & rvalue) const {return (rvalue > *this);}
		bool operator < (CCPtr const & rvalue) const {return (*this != rvalue && rvalue > *this);}
		bool operator >= (CCPtr const & rvalue) const {return (*this == rvalue || rvalue > *this);}

		// The shipped `long` is Win32's 32-bit width; the translation pins it.
		int32_t Raw(void) const {return(ID);}
		void Set_Raw(int32_t value) {ID = value;}

		static void Set_Heap(FixedIHeapClass *heap) {Heap = heap;}

	private:
		static FixedIHeapClass * Heap;
		int ID;
};

FixedIHeapClass * CCPtr::Heap = NULL;

/*
**	The shipped bodies, verbatim (`CCPTR.CPP:83-89` and `:107-111`).
*/
CCPtr::CCPtr(CCPtrObject * ptr) : ID(-1)
{
	if (ptr != NULL) {
		ID = ptr->ID;
	}
}

bool CCPtr::operator > (CCPtr const & rvalue) const
{
	return (stricmp((*this)->Name(), rvalue->Name()) > 0);
}
