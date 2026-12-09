// The concrete heap the translator sees.
//
// `REDALERT/HEAP.CPP` is a template translation unit: the two fixed-block heap
// classes, a `TFixedIHeapClass<T>` interface with four out-of-line bodies, and
// thirty-two explicit instantiations over the game object model. `cpp2rust` has
// no template support (measured on `ccptr`: translating a template unit exits
// with `ERROR: empty output file`), so this header is the same two classes
// verbatim plus `TFixedIHeapClass` over one concrete record (`HeapRecord`).
//
// The shipped template stays in `heap.h`, and that is what the C++ side of
// `cpp/harness/heap_diff.cpp` compiles; this file only feeds the translator.
#ifndef HEAPTRANSLATE_H
#define HEAPTRANSLATE_H

#include "heapstub.h"

// The one concrete record. Every instantiated game class is the same pinned
// opaque width (`heapstub.h`), so one shape covers the template.
struct HeapRecord {
	unsigned char Bytes[CNC_HEAP_RECORD_BYTES];
	HeapRecord(void) {}
	HeapRecord(NoInitClass const &) {}
	void Code_Pointers(void) {}
	void Decode_Pointers(void) {}
};
static_assert(sizeof(HeapRecord) == CNC_HEAP_RECORD_BYTES, "record width");

class FixedHeapClass
{
	public:
		FixedHeapClass(int size);
		virtual ~FixedHeapClass(void);

		int Count(void) const {return ActiveCount;};
		int Length(void) const {return TotalCount;};
		int Avail(void) const {return TotalCount-ActiveCount;};

		virtual int ID(void const * pointer) const;
		virtual int Set_Heap(int count, void * buffer=0);
		virtual void * Allocate(void);
		virtual void Clear(void);
		virtual int Free(void * pointer);
		virtual int Free_All(void);

		void * operator[](int index) {return ((char *)Buffer) + (index * Size);};
		void const * operator[](int index) const {return ((char *)Buffer) + (index * Size);};

	protected:
		unsigned IsAllocated:1;
		int Size;
		int TotalCount;
		int ActiveCount;
		void * Buffer;
		BooleanVectorClass FreeFlag;

	private:
		FixedHeapClass & operator = (FixedHeapClass const &);
		FixedHeapClass(FixedHeapClass const &);
};

class FixedIHeapClass : public FixedHeapClass
{
	public:
		FixedIHeapClass(int size) : FixedHeapClass(size) {};
		virtual ~FixedIHeapClass(void) {};

		virtual int Set_Heap(int count, void * buffer=0);
		virtual void * Allocate(void);
		virtual void Clear(void);
		virtual int Free(void * pointer);
		virtual int Free_All(void);
		virtual int Logical_ID(void const * pointer) const;
		virtual int Logical_ID(int id) const {return(Logical_ID((*this)[id]));}

		virtual void * Active_Ptr(int index) {return ActivePointers[index];};
		virtual void const * Active_Ptr(int index) const {return ActivePointers[index];};

		DynamicVectorClass<void *> ActivePointers;
};

class TFixedIHeapClass : public FixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : FixedIHeapClass(sizeof(HeapRecord)) {};
		virtual ~TFixedIHeapClass(void) {};

		virtual int ID(HeapRecord const * pointer) const {return FixedHeapClass::ID(pointer);};
		// The shipped spelling is `FixedHeapClass::Logical_ID(...)`
		// (`HEAP.H:187-188`), but `Logical_ID` is declared on
		// `FixedIHeapClass` (`HEAP.H:161-162`). The template member is never
		// instantiated in the shipped build, so the wrong qualification is
		// inert there; the concrete translation must name the class that
		// declares it.
		virtual int Logical_ID(HeapRecord const * pointer) const {return(FixedIHeapClass::Logical_ID(pointer));}
		virtual int Logical_ID(int id) const {return(FixedIHeapClass::Logical_ID(id));}
		virtual HeapRecord * Alloc(void) {return (HeapRecord*)FixedIHeapClass::Allocate();};
		virtual int Free(HeapRecord * pointer) {return FixedIHeapClass::Free(pointer);};
		virtual int Free(void * pointer) {return FixedIHeapClass::Free(pointer);};
		virtual int Save(Pipe & file) const;
		virtual int Load(Straw & file);
		virtual void Code_Pointers(void);
		virtual void Decode_Pointers(void);

		virtual HeapRecord * Ptr(int index) const {return (HeapRecord*)FixedIHeapClass::ActivePointers[index];};
		virtual HeapRecord * Raw_Ptr(int index) {return (index >= 0 && index < Length()) ? (HeapRecord*)((*this)[index]) : NULL;};
};

#endif
