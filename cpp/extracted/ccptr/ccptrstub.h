// The closure `REDALERT/CCPTR.CPP` reaches through `function.h` -- and nothing
// else.
//
// `CCPtr<T>` is a save/load-safe smart pointer: it stores an object's `ID`
// rather than a pointer, and resolves it through a `FixedIHeapClass`. The
// unit's own code therefore touches exactly four things:
//
//   * the heap's `Length()` and `operator[]`, used by the pointer conversion,
//     `operator*` and `operator->`;
//   * the object's `ID` field, read by the constructor;
//   * the object's `Name()` method, called by `operator >` and compared with
//     `stricmp`;
//   * `NoInitClass`, the constructor tag.
//
// The thirty-one game classes named by the shipped explicit instantiations are
// flattened to that shape: an `ID`, a name buffer and `Name()`. They are not
// the game's object model and carry none of its behaviour; the differential
// harness instantiates `CCPtr<UnitClass>` over one of them.
#ifndef CCPTRSTUB_H
#define CCPTRSTUB_H

#include <assert.h>
#include <stdint.h>
#include <string.h>

// Win32's `stricmp` is the case-insensitive compare. Both the stub and the Rust
// translation route it onto the same support symbol, so the harness compares
// two callers of one function rather than two implementations of it.
#define stricmp cnc_strcasecmp
extern "C" int cnc_strcasecmp(char const *, char const *);

// `FixedIHeapClass` is the game's ID-indexed object table: `Length()` bounds the
// handle and `operator[]` resolves it. The shipped template is the only user,
// so the container is reproduced exactly as far as that use needs.
class FixedIHeapClass
{
	public:
		FixedIHeapClass(void);
		~FixedIHeapClass(void);

		int Length(void) const;
		void * operator [] (int index) const;

		// Harness-side fill and clear, not part of the template's use.
		void Set(int index, void * object);
		void Reset(void);

	private:
		void * Slots[64];
		int Count;
};

// `CCPtr(NoInitClass const &)` is a tag constructor that leaves `ID` alone.
class NoInitClass
{
	public:
		int Dummy;
};

// The translation instantiates only the concrete `CCPtr` over `CCPtrObject`
// (cpp2rust has no template support); the game classes only have to satisfy
// the shipped explicit instantiations, so they are left out of that unit.
#ifndef CCPTR_TRANSLATION_UNIT

#define CCPTR_STUB_OBJECT(name) \
	struct name { \
		int ID; \
		char NameBuf[64]; \
		char const * Name(void) const { return NameBuf; } \
	}

CCPTR_STUB_OBJECT(AircraftClass);
CCPTR_STUB_OBJECT(AircraftTypeClass);
CCPTR_STUB_OBJECT(AnimClass);
CCPTR_STUB_OBJECT(AnimTypeClass);
CCPTR_STUB_OBJECT(BuildingClass);
CCPTR_STUB_OBJECT(BuildingTypeClass);
CCPTR_STUB_OBJECT(BulletClass);
CCPTR_STUB_OBJECT(BulletTypeClass);
CCPTR_STUB_OBJECT(FactoryClass);
CCPTR_STUB_OBJECT(HouseClass);
CCPTR_STUB_OBJECT(HouseTypeClass);
CCPTR_STUB_OBJECT(InfantryClass);
CCPTR_STUB_OBJECT(InfantryTypeClass);
CCPTR_STUB_OBJECT(OverlayClass);
CCPTR_STUB_OBJECT(OverlayTypeClass);
CCPTR_STUB_OBJECT(SmudgeClass);
CCPTR_STUB_OBJECT(SmudgeTypeClass);
CCPTR_STUB_OBJECT(TeamClass);
CCPTR_STUB_OBJECT(TeamTypeClass);
CCPTR_STUB_OBJECT(TemplateClass);
CCPTR_STUB_OBJECT(TemplateTypeClass);
CCPTR_STUB_OBJECT(TerrainClass);
CCPTR_STUB_OBJECT(TerrainTypeClass);
CCPTR_STUB_OBJECT(TriggerClass);
CCPTR_STUB_OBJECT(TriggerTypeClass);
CCPTR_STUB_OBJECT(UnitClass);
CCPTR_STUB_OBJECT(UnitTypeClass);
CCPTR_STUB_OBJECT(VesselClass);
CCPTR_STUB_OBJECT(VesselTypeClass);
CCPTR_STUB_OBJECT(WarheadTypeClass);
CCPTR_STUB_OBJECT(WeaponTypeClass);

#endif

#endif
