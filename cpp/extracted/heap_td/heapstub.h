// The closure `TIBERIANDAWN/HEAP.CPP` needs from the object model.
//
// Measured: 118 own live lines, class set
// `['FixedHeapClass', 'FixedIHeapClass']`. `HEAP.H` includes `vector.h` for the
// two classes the unit's live lines touch:
//
//   * `BooleanVectorClass FreeFlag` -- the per-block allocated flags. The live
//     lines use `Resize`, `Clear`, `Reset`, `First_False` and the read/write
//     `operator[]` (`HEAP.CPP:151,190,194,226,312`). The shipped class packs
//     the flags into bits (`VECTOR.H:328-403`); the bit packing is an
//     implementation detail of `First_False`/`operator[]`, not of the heap's
//     arithmetic, so this closure carries the same five operations over a plain
//     `bool` array, bounded by `CNC_HEAP_MAX` (the differential harness and the
//     unit's tests stay inside it). `First_False` is the shipped scan: the first
//     index whose flag is false, or `-1` (`VECTOR.H:371-382`).
//   * `DynamicVectorClass<void *> ActivePointers` -- the allocated-object list
//     (`HEAP.H:156`). The live lines use `Resize`, `Clear`, `Add`, `Delete`,
//     `Delete_All` and the read/write `operator[]` (`HEAP.CPP:337,345,353,
//     390`). `Add` appends; `Delete(T const &)` finds the value and shifts the
//     tail down (`VECTOR.H:663-684`); `Resize` drops the active count; `Clear`
//     and `Delete_All` zero it.
//
// Nothing else from `function.h` reaches the unit: the heap is self-contained
// arithmetic over its own buffer. `HEAP.H` also declares the two template
// interfaces (`TFixedHeapClass`, `TFixedIHeapClass`); their bodies are never
// instantiated in this unit, and the ones in `HEAP.H:198-344`) reference
// `FileClass`, so they are dropped from the extracted header. `HEAP.CPP`'s own
// `#if (0)` template bodies at the end of the file are kept, compiled out.
#ifndef HEAPSTUB_H
#define HEAPSTUB_H

// The bound the two closure vectors carry. The shipped vectors allocate; this
// closure is fixed-size so the heap arithmetic is the only allocation the unit
// performs (the `new char[]` in `Set_Heap`).
#define CNC_HEAP_MAX 1024

class BooleanVectorClass
{
	public:
		BooleanVectorClass(unsigned size=0) : BitCount(0) { Resize(size); }

		int Length(void) const {return BitCount;}

		// `VECTOR.H:340`: set all boolean values to false.
		void Reset(void) {
			for (int index = 0; index < BitCount; index++) {
				Flags[index] = false;
			}
		}

		// `VECTOR.H:343`: reset the vector to zero length.
		void Clear(void) {
			BitCount = 0;
		}

		int Resize(unsigned size) {
			if (size > CNC_HEAP_MAX) return(false);
			BitCount = (int)size;
			for (int index = 0; index < BitCount; index++) {
				Flags[index] = false;
			}
			return(true);
		}

		bool const & operator[](int index) const {return(Flags[index]);}
		bool & operator[](int index) {return(Flags[index]);}

		// `VECTOR.H:371-382`, over the plain flag array.
		int First_False(void) const {
			for (int index = 0; index < BitCount; index++) {
				if (!Flags[index]) return(index);
			}
			return(-1);
		}

	private:
		bool Flags[CNC_HEAP_MAX];
		int BitCount;
};

template<class T>
class DynamicVectorClass
{
	public:
		DynamicVectorClass(void) : ActiveCount(0) {}

		int Count(void) const {return(ActiveCount);}

		int Resize(unsigned size) {
			if (size > CNC_HEAP_MAX) return(false);
			ActiveCount = 0;
			return(true);
		}

		void Clear(void) {ActiveCount = 0;}

		int Add(T const & object) {
			if (ActiveCount >= CNC_HEAP_MAX) return(false);
			Pointers[ActiveCount++] = object;
			return(true);
		}

		int Delete(T const & object) {
			for (int index = 0; index < ActiveCount; index++) {
				if (Pointers[index] == object) {
					return(Delete(index));
				}
			}
			return(false);
		}

		// `VECTOR.H:663-684`: shift the tail down over the deleted slot.
		int Delete(int index) {
			if (index < 0 || index >= ActiveCount) return(false);
			for (int slot = index; slot < ActiveCount-1; slot++) {
				Pointers[slot] = Pointers[slot+1];
			}
			ActiveCount--;
			return(true);
		}

		void Delete_All(void) {ActiveCount = 0;}

		T & operator[](int index) {return(Pointers[index]);}
		T const & operator[](int index) const {return(Pointers[index]);}

	private:
		T Pointers[CNC_HEAP_MAX];
		int ActiveCount;
};

#endif
