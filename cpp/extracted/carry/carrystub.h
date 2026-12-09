// The closure `carry.cpp` needs from the object model.
//
// `REDALERT/CARRY.CPP` is 64 own live lines: the `CarryoverClass` constructor and
// `Create`. It includes `function.h`, the umbrella that pulls in the whole
// object model, but its live lines reach exactly these names through it:
//
//   * `LinkClass`, the base. The shipped link is a doubly linked list with a
//     virtual destructor and eight virtual methods; this unit reaches only the
//     two constructors (the default one, implicitly, and the `NoInitClass` one
//     the header's second constructor chains to). The stub keeps the two
//     constructors and the two pointers, de-virtualized.
//   * `TechnoClass`, the object that is recorded. The constructor reads
//     `What_Am_I()`, `Owner()`, `Strength` and `Coord`; `Create` constructs a
//     `UnitClass`/`InfantryClass`/`BuildingClass`/`VesselClass`, sets
//     `Strength`, and calls `Unlimbo`.
//   * `TechnoTypeClass` and the four `*TypeClass` references, for the byte the
//     constructor copies into `Type`. `Type` is a union of four one-byte type
//     numbers, so the stub's `Type` union carries the same four one-byte
//     members and the same 1-byte width.
//   * `RTTIType`, `HousesType`, `StructType`/`UnitType`/`InfantryType`/
//     `VesselType`, `CELL`, `COORDINATE`.
//   * `Coord_Cell` and `Cell_Coord`, the two coordinate/cell conversions, with
//     the shipped bodies.
//   * `ScenarioInit`, the global `Create` saves, clears for infantry and
//     restores.
//
// Widths, as the shipped Win32 build spells them: `RTTIType` is an
// `unsigned char` enum, `HousesType` a `char` enum, the four object type
// numbers are `char` enums, `CELL` is `signed short`, and `COORDINATE` is
// `unsigned long` -- four bytes there, so it is pinned to 32 bits here rather
// than left as this host's 64-bit `unsigned long`.
#ifndef CARRYSTUB_H
#define CARRYSTUB_H

#include <stdint.h>

typedef uint32_t COORDINATE;
typedef int16_t CELL;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING=5,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_CELL,
	RTTI_FACTORY,
	RTTI_HOUSE,
	RTTI_HOUSETYPE,
	RTTI_INFANTRY=13,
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
	RTTI_UNIT=28,
	RTTI_UNITTYPE,
	RTTI_VESSEL=30,
	RTTI_VESSELTYPE,

	RTTI_COUNT=32
} RTTIType;

typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

// `DEFINES.H:1370,1561,1612,1672`: the four object type numbers are `char`
// enums. This unit only copies whichever one applies into a union of four
// one-byte members, so the stub spells the four as one-byte numbers; their
// enumerators are the game's data tables, not this unit's arithmetic.
typedef char StructType;
typedef char UnitType;
typedef char InfantryType;
typedef char VesselType;

// `EXTERNS.H:315`: the flag the scenario loader sets while it is placing
// objects, which `Create` clears for infantry so the infantry is not treated as
// a scenario object during `Unlimbo`.
extern int ScenarioInit;

// The differential harness's record of the object the last `Unlimbo` placed and
// the flag state at that moment. The translator's preprocessed input does not
// define `CARRY_HARNESS`, so the generated crate carries an equivalent record
// instead of these two writes.
#ifdef CARRY_HARNESS
class TechnoClass;
extern TechnoClass * CNC_Carry_Last_Techno;
extern int CNC_Carry_Unlimbo_Scenario;
#endif

class NoInitClass {
	public:
		NoInitClass(void) {}
};

// `LINK.H:44`'s `LinkClass`, de-virtualized and narrowed to what this unit
// reaches: the two constructors. The shipped default constructor zeroes both
// pointers; the `NoInitClass` one deliberately leaves them alone for saved
// game loading. The stub keeps both pointers so the flattened derived struct
// carries the base's two fields.
class LinkClass {
	public:
		LinkClass(void) : Next(0), Prev(0) {}
		LinkClass(NoInitClass const &) {}

		LinkClass * Next;
		LinkClass * Prev;
};

// `DEFINES.H`'s `LEPTON_COMPOSITE`/`COORD_COMPOSITE`/`CELL_COMPOSITE` read
// through their packed fields, narrowed to the conversions this unit reaches.
// A lepton's low byte is the sub-cell lepton and its high byte is the cell, and
// a cell packs its X in bits 0..6 and its Y in bits 7..13.
inline CELL Coord_Cell(COORDINATE coord)
{
	CELL cell = 0;
	cell = (CELL)((((coord >> 8) & 0x7fu) | (((coord >> 24) & 0x7fu) << 7)));
	return(cell);
}

// `INLINE.H:449`'s `Cell_Coord`, body verbatim over the same packing: the
// coordinate of a cell's center, both leptons at half a cell.
inline COORDINATE Cell_Coord(CELL cell)
{
	uint32_t const half = 128;
	uint32_t x = (uint32_t)((((uint32_t)cell) & 0x7fu) << 8) | half;
	uint32_t y = (uint32_t)(((((uint32_t)cell) >> 7) & 0x7fu) << 8) | half;
	return((COORDINATE)(x | (y << 16)));
}

// `ABSTRACT.H`'s four type classes, narrowed to the one field the constructor
// reads: `Type`, a one-byte object type number. The shipped cast spells each
// class explicitly, so each stub class carries its own `Type` rather than a
// shared union.
class TechnoTypeClass {};

class UnitTypeClass : public TechnoTypeClass {
	public:
		UnitTypeClass(UnitType type = 0) : Type(type) {}
		UnitType Type;
		static UnitTypeClass const & As_Reference(UnitType type);
};

class InfantryTypeClass : public TechnoTypeClass {
	public:
		InfantryTypeClass(InfantryType type = 0) : Type(type) {}
		InfantryType Type;
		static InfantryTypeClass const & As_Reference(InfantryType type);
};

class BuildingTypeClass : public TechnoTypeClass {
	public:
		BuildingTypeClass(StructType type = 0) : Type(type) {}
		StructType Type;
		static BuildingTypeClass const & As_Reference(StructType type);
};

class VesselTypeClass : public TechnoTypeClass {
	public:
		VesselTypeClass(VesselType type = 0) : Type(type) {}
		VesselType Type;
		static VesselTypeClass const & As_Reference(VesselType type);
};

// `ABSTRACT.H`'s `TechnoClass`, de-virtualized: `What_Am_I` answers the stored
// RTTI, `Owner` the stored house, and `Unlimbo` records the coordinate it was
// given. The derived objects this unit constructs carry the one extra value the
// constructor reads -- the type number -- through `Class->Type`.
class TechnoClass {
	public:
		TechnoClass(RTTIType rtti = RTTI_NONE, HousesType house = HOUSE_NONE)
			: RTTI(rtti), House(house), Strength(0), Coord(0),
			  UnlimboCalls(0), LastUnlimbo(0) {}

		RTTIType What_Am_I(void) const { return RTTI; }
		HousesType Owner(void) const { return House; }

		bool Unlimbo(COORDINATE coord) {
			LastUnlimbo = coord;
			UnlimboCalls++;
#ifdef CARRY_HARNESS
			CNC_Carry_Last_Techno = this;
			CNC_Carry_Unlimbo_Scenario = ScenarioInit;
#endif
			return(true);
		}

		RTTIType RTTI;
		HousesType House;
		int Strength;
		COORDINATE Coord;
		int UnlimboCalls;
		COORDINATE LastUnlimbo;
};

class UnitClass : public TechnoClass {
	public:
		UnitClass(UnitType type, HousesType house)
			: TechnoClass(RTTI_UNIT, house)
		{
			Class = &UnitTypeClass::As_Reference(type);
		}
		UnitTypeClass const * Class;
};

class InfantryClass : public TechnoClass {
	public:
		InfantryClass(InfantryType type, HousesType house)
			: TechnoClass(RTTI_INFANTRY, house)
		{
			Class = &InfantryTypeClass::As_Reference(type);
		}
		InfantryTypeClass const * Class;
};

class BuildingClass : public TechnoClass {
	public:
		BuildingClass(StructType type, HousesType house)
			: TechnoClass(RTTI_BUILDING, house)
		{
			Class = &BuildingTypeClass::As_Reference(type);
		}
		BuildingTypeClass const * Class;
};

class VesselClass : public TechnoClass {
	public:
		VesselClass(VesselType type, HousesType house)
			: TechnoClass(RTTI_VESSEL, house)
		{
			Class = &VesselTypeClass::As_Reference(type);
		}
		VesselTypeClass const * Class;
};


#endif
