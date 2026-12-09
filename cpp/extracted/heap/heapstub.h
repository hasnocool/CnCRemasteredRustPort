// The closure `REDALERT/HEAP.CPP` needs from the object model.
//
// Measured: 213 own live lines, class set `['FixedHeapClass',
// 'FixedIHeapClass', 'TFixedIHeapClass', ...32 game classes]`. The live lines
// are the two fixed-block heap classes, the four `TFixedIHeapClass` save/load
// bodies, and the thirty-two explicit instantiations over the game object
// model (`HEAP.CPP:63-113`).
//
// `HEAP.H` includes `vector.h` for the two containers the heap drives:
//
//   * `BooleanVectorClass FreeFlag` -- the per-block allocated flags. The live
//     lines use `Resize`, `Clear`, `Reset`, `First_False` and the read/write
//     `operator[]`. The shipped class packs the flags into bits
//     (`VECTOR.H:328-403`); the bit packing is an implementation detail of
//     `First_False`/`operator[]`, not of the heap's arithmetic, so this closure
//     carries the same five operations over a plain `bool` array, bounded by
//     `CNC_HEAP_MAX` (the harness and the tests stay inside it). `First_False`
//     is the shipped scan: the first index whose flag is false, or `-1`
//     (`VECTOR.H:371-382`).
//   * `DynamicVectorClass<void *> ActivePointers` -- the allocated-object list
//     (`HEAP.H:157`). The live lines use `Resize`, `Clear`, `Add`, `Delete`,
//     `Delete_All` and the read/write `operator[]`. `Add` appends;
//     `Delete(T const &)` finds the value and shifts the tail down
//     (`VECTOR.H:663-684`); `Resize` drops the active count; `Clear` and
//     `Delete_All` zero it.
//
// The four `TFixedIHeapClass` bodies (`HEAP.CPP:531-669`) reach two foreign
// runtime classes: `Pipe::Put` (the save sink) and `Straw::Get` (the load
// source). They are recorders here -- a byte buffer plus the shipped return
// conventions: `Put` reports the bytes accepted (`PIPE.CPP:128-134`), `Get`
// reports the bytes read, `0` at the end (`STRAW.CPP:130-136`). The harness
// compares the recorded bytes, so both sides must see the same stream.
// `NoInitClass` is the placement-new tag (`FUNCTION.H:188`).
//
// The thirty-two game classes named by the explicit instantiations are
// flattened to the only shape the template needs: a fixed-size opaque record
// with the `NoInitClass` constructor and the two pointer walkers. They are not
// the game's object model and carry none of its behaviour. `CNC_HEAP_RECORD_BYTES`
// is pinned, and every instantiation is asserted at that size -- the heap
// arithmetic is `count * sizeof(T)`, so a record whose width drifted would move
// every block boundary.
#ifndef HEAPSTUB_H
#define HEAPSTUB_H

#include <stddef.h>
#include <string.h>
#include <new>

// The bound the two closure vectors carry. The shipped vectors allocate; this
// closure is fixed-size so the heap arithmetic is the only allocation the unit
// performs (the `new char[]` in `Set_Heap`).
#define CNC_HEAP_MAX 1024

// The recorder capacity. A full `Save` writes one `int` count plus, per active
// block, one `int` index and `sizeof(T)` bytes: 4 + 1024 * (4 + 16).
#define CNC_HEAP_PIPE_MAX 65536

// The opaque width of every instantiated game record.
#define CNC_HEAP_RECORD_BYTES 16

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

// `FUNCTION.H:188`. The tag constructor does nothing.
struct NoInitClass {
	int Dummy;
};

// `PIPE.H:63-92` narrowed to the one call the unit makes: `Put`. The shipped
// body forwards down the chain and reports the byte count (`PIPE.CPP:128-134`);
// the recorder keeps the bytes so the harness can compare two `Save` streams.
class Pipe
{
	public:
		Pipe(void) : Length(0) {}

		int Put(void const * source, int length) {
			if (length < 0 || Length + length > CNC_HEAP_PIPE_MAX) return(0);
			unsigned char const * bytes = (unsigned char const *)source;
			for (int index = 0; index < length; index++) {
				Buffer[Length + index] = bytes[index];
			}
			Length += length;
			return(length);
		}

		void Reset(void) {Length = 0;}

		unsigned char Buffer[CNC_HEAP_PIPE_MAX];
		int Length;
};

// `STRAW.H:61-84` narrowed to `Get`. The shipped body forwards down the chain
// and reports the bytes read, `0` at the end (`STRAW.CPP:130-136`); the
// recorder reads out of its buffer.
class Straw
{
	public:
		Straw(void) : Offset(0), Length(0) {}

		int Get(void * source, int slength) {
			if (slength < 0) return(0);
			int avail = Length - Offset;
			if (avail < 0) avail = 0;
			int count = slength < avail ? slength : avail;
			unsigned char * bytes = (unsigned char *)source;
			for (int index = 0; index < count; index++) {
				bytes[index] = Buffer[Offset + index];
			}
			Offset += count;
			return(count);
		}

		void Fill(unsigned char const * source, int slength) {
			Offset = 0;
			Length = slength < CNC_HEAP_PIPE_MAX ? slength : CNC_HEAP_PIPE_MAX;
			for (int index = 0; index < Length; index++) {
				Buffer[index] = source[index];
			}
		}

		unsigned char Buffer[CNC_HEAP_PIPE_MAX];
		int Offset;
		int Length;
};

// The game classes the shipped file explicitly instantiates. The translation
// has no template support, so its own record shape is `HeapRecord` (see
// `heap_translate.cpp`); these only have to satisfy the shipped instantiations
// and the harness, which asserts their pinned width.
#ifndef HEAP_TRANSLATION_UNIT

#define CNC_HEAP_RECORD(name) \
	struct name { \
		unsigned char Bytes[CNC_HEAP_RECORD_BYTES]; \
		name(void) {} \
		name(NoInitClass const &) {} \
		void Code_Pointers(void) {} \
		void Decode_Pointers(void) {} \
	}; \
	static_assert(sizeof(name) == CNC_HEAP_RECORD_BYTES, #name " is not the pinned record width")

CNC_HEAP_RECORD(AircraftClass);
CNC_HEAP_RECORD(AircraftTypeClass);
CNC_HEAP_RECORD(AnimClass);
CNC_HEAP_RECORD(AnimTypeClass);
CNC_HEAP_RECORD(BuildingClass);
CNC_HEAP_RECORD(BuildingTypeClass);
CNC_HEAP_RECORD(BulletClass);
CNC_HEAP_RECORD(BulletTypeClass);
CNC_HEAP_RECORD(FactoryClass);
CNC_HEAP_RECORD(HouseClass);
CNC_HEAP_RECORD(HouseTypeClass);
CNC_HEAP_RECORD(InfantryClass);
CNC_HEAP_RECORD(InfantryTypeClass);
CNC_HEAP_RECORD(OverlayClass);
CNC_HEAP_RECORD(OverlayTypeClass);
CNC_HEAP_RECORD(SmudgeClass);
CNC_HEAP_RECORD(SmudgeTypeClass);
CNC_HEAP_RECORD(TeamClass);
CNC_HEAP_RECORD(TeamTypeClass);
CNC_HEAP_RECORD(TemplateClass);
CNC_HEAP_RECORD(TemplateTypeClass);
CNC_HEAP_RECORD(TerrainClass);
CNC_HEAP_RECORD(TerrainTypeClass);
CNC_HEAP_RECORD(TriggerClass);
CNC_HEAP_RECORD(TriggerTypeClass);
CNC_HEAP_RECORD(UnitClass);
CNC_HEAP_RECORD(UnitTypeClass);
CNC_HEAP_RECORD(VesselClass);
CNC_HEAP_RECORD(VesselTypeClass);
CNC_HEAP_RECORD(WarheadTypeClass);
CNC_HEAP_RECORD(WeaponTypeClass);

#endif

#endif
