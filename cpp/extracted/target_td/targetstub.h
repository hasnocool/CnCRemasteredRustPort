// The closure `target.cpp` needs -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/TARGET.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **152 own live
// lines**, and the class set its own lines spell is
// `['AircraftClass', 'AnimClass', 'BuildingClass', 'BulletClass',
// 'InfantryClass', 'ObjectClass', 'TeamClass', 'TeamTypeClass',
// 'TechnoClass', 'TriggerClass', 'UnitClass']`. Every one of those is a
// foreign runtime class; the unit only resolves a target value to a pointer,
// checks `IsActive`, and asks the object for its coordinates. They are
// de-virtualised here to exactly that surface:
//
//   * `ObjectClass` (`OBJECT.H:58` over `ABSTRACT.H:42`) -- `IsActive`, the
//     `Is_Techno` predicate, and the two virtual coordinate queries
//     `Target_Coord`/`Docking_Coord` (`OBJECT.H:170-171`). The queries are
//     recorders: the fixture value is the answer and the call count makes the
//     module's dispatch observable.
//   * the seven object kinds -- `InfantryClass`, `UnitClass`,
//     `BuildingClass`, `AircraftClass`, `BulletClass`, `AnimClass` and
//     `TerrainClass` -- carry the base prefix and nothing else.
//   * `TechnoClass` (`TECHNO.H:48`) -- the base prefix; `As_Techno` is the
//     only use.
//   * `TriggerClass`, `TeamClass` and `TeamTypeClass` (`ABSTRACT.H:42`'s
//     `IsActive`; `TEAMTYPE.H:81`) -- the active flag `As_Trigger`, `As_Team`
//     and the pool lookups test.
//
// The pools are the shipped fixed heaps (`HEAP.H:170-182`), narrowed to the
// one reached member: `Raw_Ptr(index)` answers the raw slot pointer, exactly
// like the shipped `FixedIHeapClass` buffer walk, and `NULL` outside the
// capacity. The harness fills the slots directly.
//
// Widths: `TARGET` is the shipped `unsigned short` (`DEFINES.H:1651`), `CELL`
// the signed short (`DEFINES.H:1649`), `COORDINATE` the four-byte
// `unsigned long` (`DEFINES.H:1648`).
#ifndef TARGETSTUB_H
#define TARGETSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:1649,1651`. */
typedef int16_t CELL;
typedef uint16_t TARGET;
#define TARGET_NONE ((TARGET)0)

/* `DEFINES.H:1648`: the shipped four-byte coordinate. */
typedef uint32_t COORDINATE;

/* `DEFINES.H:105`'s `MAKE_LONG`, pinned to the Win32 four bytes. */
#define MAKE_LONG(a,b) (((int32_t)(a) << 16) | (int32_t)((b) & 0x0000FFFFL))

class ObjectClass;
class TechnoClass;
class InfantryClass;
class UnitClass;
class BuildingClass;
class AircraftClass;
class BulletClass;
class AnimClass;
class TerrainClass;
class TriggerClass;
class TeamClass;
class TeamTypeClass;

/* `OBJECT.H:58` over `ABSTRACT.H:42`, de-virtualised to the reached members.
** `IsActive` is the shipped one-bit flag; the two coordinate queries are the
** recorders, so the fixture value is what the module reads and the call
** counts make the dispatch observable. */
class ObjectClass {
	public:
		/* `OBJECT.CPP`'s `ObjectClass::Is_Techno`; `TECHNO.CPP` overrides it
		** true for the Techno branch. The fixture flag is that answer. */
		bool Is_Techno(void) const {
			IsTechnoCalls++;
			return(IsTechno != 0);
		}

		/* `OBJECT.CPP:...`'s virtual coordinate queries, recorded. */
		COORDINATE Target_Coord(void) const {
			TargetCoordCalls++;
			return(TargetCoord);
		}

		COORDINATE Docking_Coord(void) const {
			DockingCoordCalls++;
			return(DockingCoord);
		}

		unsigned IsActive;
		unsigned IsTechno;
		COORDINATE TargetCoord;
		COORDINATE DockingCoord;

		/* The differential harness's observation of the recorders. */
		mutable int IsTechnoCalls;
		mutable int TargetCoordCalls;
		mutable int DockingCoordCalls;
};

/* The seven object kinds: the shipped base prefix, nothing else. */
class TechnoClass : public ObjectClass {
};

class InfantryClass : public ObjectClass {
};

class UnitClass : public ObjectClass {
};

class BuildingClass : public TechnoClass {
};

class AircraftClass : public ObjectClass {
};

class BulletClass : public ObjectClass {
};

class AnimClass : public ObjectClass {
};

class TerrainClass : public ObjectClass {
};

/* `ABSTRACT.H:42`'s active flag for the three non-object runtime classes. */
class TriggerClass {
	public:
		unsigned IsActive;
};

class TeamClass {
	public:
		unsigned IsActive;
};

class TeamTypeClass {
	public:
		unsigned IsActive;
};

/* `HEAP.H:170-182`'s `TFixedIHeapClass<T>`, narrowed to `Raw_Ptr`. The
** shipped heap answers the raw slot, not the compacted active pointer, and
** `NULL` outside the total capacity. */
template<class T>
class TFixedIHeapClass {
	public:
		TFixedIHeapClass(void) {}

		T * Raw_Ptr(int index) {
			if (index < 0 || index >= 64) return(NULL);
			return(&Slots[index]);
		}

		T Slots[64];
};

/* `EXTERNS.H:141-154`'s object pools. */
extern TFixedIHeapClass<UnitClass> Units;
extern TFixedIHeapClass<TerrainClass> Terrains;
extern TFixedIHeapClass<InfantryClass> Infantry;
extern TFixedIHeapClass<BulletClass> Bullets;
extern TFixedIHeapClass<BuildingClass> Buildings;
extern TFixedIHeapClass<AnimClass> Anims;
extern TFixedIHeapClass<AircraftClass> Aircraft;
extern TFixedIHeapClass<TriggerClass> Triggers;
extern TFixedIHeapClass<TeamTypeClass> TeamTypes;
extern TFixedIHeapClass<TeamClass> Teams;

/* `FUNCTION.H:713-728`'s target conversions. The module defines all of them;
** these are the declarations the shipped umbrella supplied. */
COORDINATE As_Movement_Coord(TARGET target);
AircraftClass * As_Aircraft(TARGET target, bool check_active = true);
AnimClass * As_Animation(TARGET target, bool check_active = true);
BuildingClass * As_Building(TARGET target, bool check_active = true);
BulletClass * As_Bullet(TARGET target, bool check_active = true);
CELL As_Cell(TARGET target);
COORDINATE As_Coord(TARGET target);
InfantryClass * As_Infantry(TARGET target, bool check_active = true);
TeamClass * As_Team(TARGET target, bool check_active = true);
TeamTypeClass * As_TeamType(TARGET target);
TechnoClass * As_Techno(TARGET target, bool check_active = true);
TriggerClass * As_Trigger(TARGET target, bool check_active = true);
UnitClass * As_Unit(TARGET target, bool check_active = true);
ObjectClass * As_Object(TARGET target, bool check_active = true);
bool Target_Legal(TARGET target);

/* The Win32 pointer probe `As_Coord` calls. The pools answer only valid
** slot pointers, so the shipped guard never fires in this closure. */
inline int IsBadReadPtr(void const * pointer, size_t size) {
	(void)pointer;
	(void)size;
	return(0);
}

/* `MISCASM.CPP:875-887`'s `Coord_Cell`, the Win32 inline-asm body written
** out: the `(y & 0xFF00) >> 2` base, then `or al, bh` with `x >> 8`. */
inline CELL Coord_Cell(COORDINATE coord) {
	uint32_t eax = (uint32_t)coord;
	uint32_t ebx = eax;
	eax >>= 16;
	eax &= 0xFFFFFF00U;
	eax >>= 2;
	eax |= (ebx >> 8) & 0xFFU;
	return((CELL)(eax & 0xFFFFU));
}

/* `FUNCTION.H:757`'s `Cell_Coord`, verbatim. */
inline COORDINATE Cell_Coord(CELL cell) {
	return((COORDINATE)MAKE_LONG((((cell & 0x0FC0) << 2) | 0x80),
	                             ((((cell & 0x003F) << 1) + 1) << 7)));
}

#endif
