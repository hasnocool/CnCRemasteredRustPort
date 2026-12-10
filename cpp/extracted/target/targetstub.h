// The closure `target.cpp` needs -- the Red Alert copy.
//
// `REDALERT/TARGET.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **387 own live
// lines**, and the class set its own lines spell is the twenty-nine
// `*Class` names from `AbstractClass` to `VesselTypeClass`. Every one of
// those is a foreign runtime class; the unit only packs and unpacks a
// target value, resolves it to a pointer through the object pools (or the
// type-class reference tables), checks `IsActive`, and asks the object for
// its coordinates. They are de-virtualised here to exactly that surface:
//
//   * `AbstractClass` (`ABSTRACT.H:50`) -- the `RTTI`/`ID` pair the
//     `TargetClass` constructors pack, the `IsActive` flag every
//     `check_active` filter tests, and the two virtual coordinate queries
//     `Target_Coord`/`Docking_Coord` (`OBJECT.H:176-177`, `ABSTRACT.H:112`).
//     The queries are recorders: the fixture value is the answer and the
//     call count makes the dispatch observable.
//   * `ObjectClass` (`OBJECT.H:160`) -- `Is_Techno`, the shipped RTTI test
//     verbatim; the seven techno kinds and `TerrainClass`, `BulletClass`,
//     `AnimClass`, `OverlayClass`, `SmudgeClass` carry the base prefix and
//     nothing else. `TriggerClass` and `TeamClass` carry the
//     `AbstractClass` prefix their pool lookups test.
//   * `AbstractTypeClass` (`TYPE.H:59`) -- the `ID` the `TargetClass`
//     constructor packs; the eleven type classes carry it, and the nine
//     reference-resolved types answer `As_Reference` from a static slot
//     table, exactly the shipped lookup narrowed to the reached surface.
//   * `CellClass` (`CELL.H:46`) -- the shipped leading `short ID`, and
//     `MapEditClass`, the shipped `Map` (`EXTERNS.H:188`) narrowed to its
//     `operator[]` over the cell array `xTargetClass::As_Cell` indexes.
//
// The pools are the shipped fixed heaps (`EXTERNS.H:206-222`), narrowed to
// the one reached member: `Raw_Ptr(index)` answers the raw slot pointer,
// exactly like the shipped `FixedIHeapClass` buffer walk, and `NULL`
// outside the capacity. The harness fills the slots directly.
//
// Widths: `TARGET` is the shipped `long` (`DEFINES.H:587`, the Win32
// four-byte word) with the shipped 24-bit mantissa and 8-bit exponent
// (`DEFINES.H:589-602`), `CELL` the signed short (`DEFINES.H:557`),
// `COORDINATE` the four-byte `unsigned long` (`DEFINES.H:543`), `LEPTON`
// the unsigned short (`DEFINES.H:529`).
#ifndef TARGETSTUB_H
#define TARGETSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <assert.h>

/* `DEFINES.H:421-456`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_CELL,
	RTTI_FACTORY,
	RTTI_HOUSE,
	RTTI_HOUSETYPE,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_SPECIAL,
	RTTI_TEAM,
	RTTI_TEAMTYPE,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAIN,
	RTTI_TERRAINTYPE,
	RTTI_TRIGGER,
	RTTI_TRIGGERTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_VESSEL,
	RTTI_VESSELTYPE,

	RTTI_COUNT
} RTTIType;

/* `DEFINES.H:587,589-602`: the shipped target word and its composite,
** little-endian branch verbatim. */
typedef int32_t TARGET;
#define TARGET_NONE ((TARGET)0)
#define TARGET_MANTISSA 24
#define TARGET_EXPONENT 8
typedef union {
	TARGET Target;
	struct {
		unsigned Mantissa:TARGET_MANTISSA;
		unsigned Exponent:TARGET_EXPONENT;
	} Sub;
} TARGET_COMPOSITE;

/* `DEFINES.H:605-613`, verbatim. */
inline TARGET Build_Target(RTTIType kind, int value)
{
	TARGET_COMPOSITE target;

	target.Target = 0;
	target.Sub.Exponent = kind;
	target.Sub.Mantissa = value;
	return(target.Target);
}

/* `DEFINES.H:529,543,557` and the composite layouts `DEFINES.H:530-575`,
** little-endian branches verbatim. */
typedef uint16_t LEPTON;
typedef union {
	LEPTON Raw;
	struct {
		unsigned char Lepton;
		unsigned char Cell;
	} Sub;
} LEPTON_COMPOSITE;

typedef uint32_t COORDINATE;
typedef union {
	COORDINATE Coord;
	struct {
		LEPTON_COMPOSITE X;
		LEPTON_COMPOSITE Y;
	} Sub;
} COORD_COMPOSITE;

typedef int16_t CELL;
typedef union {
	CELL Cell;
	struct {
		unsigned X:7;
		unsigned Y:7;
	} Sub;
} CELL_COMPOSITE;

/* `DISPLAY.H:44,48`. */
#define ICON_LEPTON_W 256
#define CELL_LEPTON_W ICON_LEPTON_W

/* The no-initialisation tag `TARGET.H`'s `TargetClass(NoInitClass const &)`
** constructor takes. */
class NoInitClass {
	public:
		void operator()(void) const {}
};

class AbstractClass;
class AbstractTypeClass;
class ObjectClass;
class TechnoClass;
class InfantryClass;
class UnitClass;
class VesselClass;
class BuildingClass;
class AircraftClass;
class TerrainClass;
class BulletClass;
class AnimClass;
class OverlayClass;
class SmudgeClass;
class TriggerClass;
class TeamClass;
class CellClass;
class TeamTypeClass;
class TriggerTypeClass;
class TechnoTypeClass;
class InfantryTypeClass;
class UnitTypeClass;
class VesselTypeClass;
class AircraftTypeClass;
class BuildingTypeClass;
class BulletTypeClass;
class OverlayTypeClass;
class SmudgeTypeClass;
class TerrainTypeClass;
class AnimTypeClass;

/* The type-index spellings `As_TypeClass`/`As_TechnoType` cast the target
** value through before `As_Reference`. Each is the shipped enum's index
** space; the closure reaches only the integer index. */
typedef int BulletType;
typedef int OverlayType;
typedef int SmudgeType;
typedef int UnitType;
typedef int VesselType;
typedef int StructType;
typedef int InfantryType;
typedef int AircraftType;
typedef int TerrainType;
typedef int AnimType;

/* `ABSTRACT.H:50`, de-virtualised to the reached members. `RTTI` and `ID`
** are the pair the `TargetClass` constructors pack; `IsActive` is the
** shipped flag; the two coordinate queries are the recorders, so the
** fixture value is what the module reads and the call counts make the
** dispatch observable. */
class AbstractClass {
	public:
		RTTIType RTTI;
		int ID;
		unsigned IsActive;
		COORDINATE TargetCoord;
		COORDINATE DockingCoord;

		/* `OBJECT.H:176-177`'s virtual coordinate queries, recorded. */
		COORDINATE Target_Coord(void) const {
			TargetCoordCalls++;
			return(TargetCoord);
		}

		COORDINATE Docking_Coord(void) const {
			DockingCoordCalls++;
			return(DockingCoord);
		}

		/* The differential harness's observation of the recorders. */
		mutable int TargetCoordCalls;
		mutable int DockingCoordCalls;
};

/* `OBJECT.H:160`, verbatim: the techno test is an RTTI comparison. */
class ObjectClass : public AbstractClass {
	public:
		bool Is_Techno(void) const {return(RTTI == RTTI_BUILDING || RTTI == RTTI_UNIT || RTTI == RTTI_INFANTRY || RTTI == RTTI_VESSEL || RTTI == RTTI_AIRCRAFT);};
};

/* The techno kinds and the plain object kinds: the shipped base prefix,
** nothing else. */
class TechnoClass : public ObjectClass {
};

class InfantryClass : public TechnoClass {
};

class UnitClass : public TechnoClass {
};

class VesselClass : public TechnoClass {
};

class BuildingClass : public TechnoClass {
};

class AircraftClass : public TechnoClass {
};

class TerrainClass : public ObjectClass {
};

class BulletClass : public ObjectClass {
};

class AnimClass : public ObjectClass {
};

class OverlayClass : public ObjectClass {
};

class SmudgeClass : public ObjectClass {
};

/* `ABSTRACT.H:42`'s prefix for the two non-object runtime classes. */
class TriggerClass : public AbstractClass {
};

class TeamClass : public AbstractClass {
};

/* `TYPE.H:54-59`'s `AbstractTypeClass`: the packed `RTTI`/`ID` pair. */
class AbstractTypeClass {
	public:
		RTTIType RTTI;
		int ID;
};

class TeamTypeClass : public AbstractTypeClass {
};

class TriggerTypeClass : public AbstractTypeClass {
};

class TechnoTypeClass : public AbstractTypeClass {
};

class InfantryTypeClass : public TechnoTypeClass {
	public:
		static InfantryTypeClass & As_Reference(InfantryType type) {return(Slots[type & 63]);}
		static InfantryTypeClass Slots[64];
};

class UnitTypeClass : public TechnoTypeClass {
	public:
		static UnitTypeClass & As_Reference(UnitType type) {return(Slots[type & 63]);}
		static UnitTypeClass Slots[64];
};

class VesselTypeClass : public TechnoTypeClass {
	public:
		static VesselTypeClass & As_Reference(VesselType type) {return(Slots[type & 63]);}
		static VesselTypeClass Slots[64];
};

class AircraftTypeClass : public TechnoTypeClass {
	public:
		static AircraftTypeClass & As_Reference(AircraftType type) {return(Slots[type & 63]);}
		static AircraftTypeClass Slots[64];
};

class BuildingTypeClass : public TechnoTypeClass {
	public:
		static BuildingTypeClass & As_Reference(StructType type) {return(Slots[type & 63]);}
		static BuildingTypeClass Slots[64];
};

class BulletTypeClass : public AbstractTypeClass {
	public:
		static BulletTypeClass & As_Reference(BulletType type) {return(Slots[type & 63]);}
		static BulletTypeClass Slots[64];
};

class OverlayTypeClass : public AbstractTypeClass {
	public:
		static OverlayTypeClass & As_Reference(OverlayType type) {return(Slots[type & 63]);}
		static OverlayTypeClass Slots[64];
};

class SmudgeTypeClass : public AbstractTypeClass {
	public:
		static SmudgeTypeClass & As_Reference(SmudgeType type) {return(Slots[type & 63]);}
		static SmudgeTypeClass Slots[64];
};

class TerrainTypeClass : public AbstractTypeClass {
	public:
		static TerrainTypeClass & As_Reference(TerrainType type) {return(Slots[type & 63]);}
		static TerrainTypeClass Slots[64];
};

class AnimTypeClass : public AbstractTypeClass {
	public:
		static AnimTypeClass & As_Reference(AnimType type) {return(Slots[type & 63]);}
		static AnimTypeClass Slots[64];
};

/* `CELL.H:46`'s leading shipped member. */
class CellClass {
	public:
		short ID;
};

/* `EXTERNS.H:188`'s `Map`, narrowed to the reached `operator[]`: the cell
** array indexed by the 7+7-bit cell value. */
class MapEditClass {
	public:
		CellClass & operator[](CELL index) {return(Cells[index & 0x3FFF]);}
		CellClass Cells[16384];
};

extern MapEditClass Map;

/* `HEAP.H`'s `TFixedIHeapClass<T>`, narrowed to `Raw_Ptr`. The shipped heap
** answers the raw slot, not the compacted active pointer, and `NULL`
** outside the total capacity. */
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

/* `EXTERNS.H:206-222`'s object pools. */
extern TFixedIHeapClass<AircraftClass> Aircraft;
extern TFixedIHeapClass<AnimClass> Anims;
extern TFixedIHeapClass<BuildingClass> Buildings;
extern TFixedIHeapClass<BulletClass> Bullets;
extern TFixedIHeapClass<InfantryClass> Infantry;
extern TFixedIHeapClass<OverlayClass> Overlays;
extern TFixedIHeapClass<SmudgeClass> Smudges;
extern TFixedIHeapClass<TeamClass> Teams;
extern TFixedIHeapClass<TeamTypeClass> TeamTypes;
extern TFixedIHeapClass<TerrainClass> Terrains;
extern TFixedIHeapClass<TriggerClass> Triggers;
extern TFixedIHeapClass<UnitClass> Units;
extern TFixedIHeapClass<VesselClass> Vessels;
extern TFixedIHeapClass<TriggerTypeClass> TriggerTypes;

/* The umbrella's target-conversion declarations (`FUNCTION.H`). The module
** defines all of them; these are the declarations the shipped umbrella
** supplied. */
TriggerClass * As_Trigger(TARGET target, bool check_active = true);
TeamClass * As_Team(TARGET target, bool check_active = true);
TeamTypeClass * As_TeamType(TARGET target);
AnimClass * As_Animation(TARGET target, bool check_active = true);
BulletClass * As_Bullet(TARGET target, bool check_active = true);
AircraftClass * As_Aircraft(TARGET target, bool check_active = true);
TechnoClass * As_Techno(TARGET target, bool check_active = true);
ObjectClass * As_Object(TARGET target, bool check_active = true);
UnitClass * As_Unit(TARGET target, bool check_active = true);
VesselClass * As_Vessel(TARGET target, bool check_active = true);
InfantryClass * As_Infantry(TARGET target, bool check_active = true);
BuildingClass * As_Building(TARGET target, bool check_active = true);
bool Target_Legal(TARGET target);
CELL As_Cell(TARGET target);
COORDINATE As_Coord(TARGET target);
COORDINATE As_Movement_Coord(TARGET target);
TechnoTypeClass const * As_TechnoType(TARGET target);
TriggerTypeClass * As_TriggerType(TARGET target);

/* `INLINE.H`'s coordinate helpers, verbatim bodies. */
inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	COORD_COMPOSITE coord;

	coord.Sub.X.Raw = x;
	coord.Sub.Y.Raw = y;
	return(coord.Coord);
}

inline LEPTON Coord_X(COORDINATE coord)
{
	return(((COORD_COMPOSITE &)coord).Sub.X.Raw);
}

inline LEPTON Coord_Y(COORDINATE coord)
{
	return(((COORD_COMPOSITE &)coord).Sub.Y.Raw);
}

inline int Cell_X(CELL cell)
{
	return(((CELL_COMPOSITE &)cell).Sub.X);
}

inline int Cell_Y(CELL cell)
{
	return(((CELL_COMPOSITE &)cell).Sub.Y);
}

inline COORDINATE Cell_Coord(CELL cell)
{
	COORD_COMPOSITE coord;

	coord.Sub.X.Sub.Cell = (unsigned char)(((CELL_COMPOSITE &)cell).Sub.X);
	coord.Sub.X.Sub.Lepton = (unsigned char)(CELL_LEPTON_W / 2);
	coord.Sub.Y.Sub.Cell = (unsigned char)(((CELL_COMPOSITE &)cell).Sub.Y);
	coord.Sub.Y.Sub.Lepton = (unsigned char)(CELL_LEPTON_W / 2);
	return(coord.Coord);
}

/* `COORD.CPP:69`, verbatim. */
inline CELL Coord_Cell(COORDINATE coord)
{
	CELL_COMPOSITE cell;
	cell.Cell = 0;
	cell.Sub.X = ((COORD_COMPOSITE &)coord).Sub.X.Sub.Cell;
	cell.Sub.Y = ((COORD_COMPOSITE &)coord).Sub.Y.Sub.Cell;
	return(cell.Cell);
}

#endif
