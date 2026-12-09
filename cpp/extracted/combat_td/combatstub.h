// The closure `combat.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/COMBAT.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with `tools/measure_units.py --defines
// shipped`: 76 own live lines, and the class set is
// `['CellClass', 'ObjectClass', 'OverlayTypeClass', 'TechnoClass',
// 'WarheadTypeClass']`. All five are flattened here, de-virtualised the way
// `carrystub.h` de-virtualises `TechnoClass` and `warheadstub.h` flattens its
// heap:
//
//   * `ObjectClass` (`OBJECT.H:58`) keeps only the members `Explosion_Damage`
//     reads: `IsDown`, `IsToDamage`, `IsInLimbo`, `IsActive`, `Next`, and the
//     two virtuals it calls, `What_Am_I` (`:139`) and `Center_Coord` (`:172`),
//     plus the virtual `Take_Damage` (`:230`). De-virtualised, `What_Am_I`
//     answers the stored `RTTI` and `Center_Coord` the stored `Center`; a
//     `Take_Damage` call is recorded. The stub also records what the live
//     `Cell_Occupier` loop tests through `IsActive`.
//   * `TechnoClass` (`TECHNO.H:51`) is only the source pointer's type. It is
//     an empty `ObjectClass` so the shipped `object != source` comparison and
//     the `TechnoClass *` parameter keep their meaning.
//   * `CellClass` (`CELL.H:46`) is narrowed to the fields and methods the unit
//     reaches: `Cell_Occupier` (`CELL.CPP:2509`), both `Adjacent_Cell`
//     overloads (`CELL.CPP:1815`, `CELL.H:198`), `Reduce_Tiberium`
//     (`CELL.CPP:1483`), `Reduce_Wall` (`CELL.CPP:1519`), `Cell_Number`
//     (`FUNCTION.H:958`), and the `Overlay`/`OverlayData`/`Land`/`Owner`
//     fields. `Recalc_Attributes`, `Redraw_Objects` and `Wall_Update` keep
//     call counts instead of their display side effects.
//   * `OverlayTypeClass` (`TYPE.H:1832`) keeps the four fields the wall path
//     reads: `IsWall`, `IsWooden`, `DamagePoints`, `DamageLevels`, with
//     `As_Reference` indexing the global table. The table is loaded from the
//     rules at run time in the shipped build, so it is closure input here.
//   * `WarheadTypeClass` (`TYPE.H:99`) keeps `SpreadFactor`, the three wall
//     flags and `Modifier[ARMOR_COUNT]`. Its global table is the shipped
//     `CONST.CPP:111` table, value for value.
//
// The helpers are the shipped bodies:
//
//   * `Fixed_To_Cardinal` is `COORDA.ASM:111`: a 32-bit multiply, `+ 0x80`,
//     `0xFFFF` when the high byte is set, else `>> 8`.
//   * `Bound` is `JSHELL.H:188`'s `#pragma aux`: the two limits are swapped
//     when they arrive out of order, then the value is clamped.
//   * `Coord_Cell` is the commented C spelling at `FUNCTION.H:199`; it is the
//     only in-tree body for the conversion.
//   * `Distance` is the `#ifdef NEVER` fallback at `FUNCTION.H:896-911`, the
//     near metric: the larger axis plus half the smaller. The live
//     `Distance_Coord` is only a MASM `#pragma aux`.
//   * `Adjacent_Cell(CELL, FacingType)` is `FUNCTION.H:768`, over the shipped
//     `AdjacentCell` table (`CONST.CPP:144`).
//   * `Random_Pick` is `IRandom` in the shipped build. It is a closure input
//     here, answered deterministically with the low bound, exactly as
//     `coord_td`'s stub answers it, so `Reduce_Wall`'s probability branch is
//     reproducible on both sides.
//
// Widths are the shipped Win32 ones: `COORDINATE` is the four-byte
// `unsigned long` (`DEFINES.H:1648`), pinned to 32 bits; `CELL` is
// `signed short`. The one-bit fields are plain `unsigned` because every
// reached use is a boolean test and the translator emits full-width fields.
#ifndef COMBATSTUB_H
#define COMBATSTUB_H

#include <stddef.h>
#include <stdint.h>

typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* `DEFINES.H:193`'s `RTTIType : unsigned char`, complete so the numbering is
** the shipped one. This unit tests only `RTTI_AIRCRAFT` (5) and
** `RTTI_BUILDING` (7). */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_TERRAIN,
	RTTI_ABSTRACTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H:1849`'s `ArmorType : unsigned char`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT
} ArmorType;

/* `DEFINES.H:1781`'s `WarheadType : char`, verbatim. The Tiberian Dawn table
** has no `WARHEAD_MECHANICAL`; `WARHEAD_COUNT` is 12. */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,

	WARHEAD_SA,
	WARHEAD_HE,
	WARHEAD_AP,
	WARHEAD_FIRE,
	WARHEAD_LASER,
	WARHEAD_PB,
	WARHEAD_FIST,
	WARHEAD_FOOT,
	WARHEAD_HOLLOW_POINT,
	WARHEAD_SPORE,
	WARHEAD_HEADBUTT,
	WARHEAD_FEEDME,

	WARHEAD_COUNT
} WarheadType;

/* `DEFINES.H:2072`'s `FacingType : char`, verbatim. */
typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,

	FACING_COUNT,
	FACING_FIRST=0
} FacingType;

/* `DEFINES.H:2087` leaves the postfix increment commented out, but
** `COMBAT.CPP:153` increments a `FacingType` in its cell sweep. The shipment
** must have supplied it from the compiler or an older header; the closure
** spells the only possible meaning, `(int)f + 1` narrowed back to the enum. */
inline FacingType operator++(FacingType & f, int)
{
	FacingType old = f;
	f = (FacingType)((int)f + 1);
	return (old);
}

/* `DEFINES.H:1971`'s `LandType : unsigned char`, verbatim. */
typedef enum LandType : unsigned char {
	LAND_CLEAR,
	LAND_ROAD,
	LAND_WATER,
	LAND_ROCK,
	LAND_WALL,
	LAND_TIBERIUM,
	LAND_BEACH,

	LAND_COUNT
} LandType;

/* `DEFINES.H:929`'s `OverlayType : char`, verbatim. */
typedef enum OverlayType : char {
	OVERLAY_NONE=-1,
	OVERLAY_CONCRETE,
	OVERLAY_SANDBAG_WALL,
	OVERLAY_CYCLONE_WALL,
	OVERLAY_BRICK_WALL,
	OVERLAY_BARBWIRE_WALL,
	OVERLAY_WOOD_WALL,
	OVERLAY_TIBERIUM1,
	OVERLAY_TIBERIUM2,
	OVERLAY_TIBERIUM3,
	OVERLAY_TIBERIUM4,
	OVERLAY_TIBERIUM5,
	OVERLAY_TIBERIUM6,
	OVERLAY_TIBERIUM7,
	OVERLAY_TIBERIUM8,
	OVERLAY_TIBERIUM9,
	OVERLAY_TIBERIUM10,
	OVERLAY_TIBERIUM11,
	OVERLAY_TIBERIUM12,
	OVERLAY_ROAD,
	OVERLAY_SQUISH,
	OVERLAY_V12,
	OVERLAY_V13,
	OVERLAY_V14,
	OVERLAY_V15,
	OVERLAY_V16,
	OVERLAY_V17,
	OVERLAY_V18,
	OVERLAY_FLAG_SPOT,
	OVERLAY_WOOD_CRATE,
	OVERLAY_STEEL_CRATE,

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

/* `DEFINES.H:655`'s `HousesType : char`, narrowed to the two members this unit
** spells: `HOUSE_NONE` (the wall destruction reset) and `HOUSE_FIRST`. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `DEFINES.H:269-277`. */
#define MAP_CELL_MAX_X_BITS 6
#define MAP_CELL_MAX_Y_BITS 6
#define MAP_CELL_W (1 << MAP_CELL_MAX_X_BITS)
#define MAP_CELL_H (1 << MAP_CELL_MAX_Y_BITS)
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)

/* `DISPLAY.H:44`. */
#define ICON_LEPTON_W 256

/* `WWSTD.H`'s word spellings, with the Win32 `long` pinned to 32 bits. */
#define LOW_WORD(a) ((unsigned short)((int32_t)(a) & 0x0000FFFFL))
#define HIGH_WORD(a) ((uint32_t)(a) >> 16)

/* `FUNCTION.H`'s coordinate accessors, verbatim. */
inline int Coord_X(COORDINATE coord) {return (short)(LOW_WORD(coord));}
inline int Coord_Y(COORDINATE coord) {return (short)(HIGH_WORD(coord));}

/* `FUNCTION.H:199`'s commented C spelling of the MASM `Coord_Cell`. */
inline CELL Coord_Cell(COORDINATE coord)
{
	return (CELL)(((*(((unsigned short *)&coord)+1) & 0xFF00) >> 2) | *(((unsigned char *)&coord)+1));
}

/* `FUNCTION.H:896-911`'s `#ifdef NEVER` fallback: the near metric. */
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int diff1, diff2;
	diff1 = Coord_Y(coord1) - Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Coord_X(coord1) - Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return(diff1 + (diff2>>1));
	}
	return(diff2 + (diff1>>1));
}

/* `COORDA.ASM:111`'s `Fixed_To_Cardinal`, statement for statement. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* `JSHELL.H:188`'s `Bound`, statement for statement. */
inline int Bound(int original, int minval, int maxval)
{
	if (minval >= maxval) {
		int temp = minval;
		minval = maxval;
		maxval = temp;
	}
	if (original <= minval) original = minval;
	if (original >= maxval) original = maxval;
	return(original);
}

/* `CONST.CPP:144`'s `AdjacentCell`, verbatim. */
CELL const AdjacentCell[FACING_COUNT] = {
	-(MAP_CELL_W),
	-(MAP_CELL_W-1),
	1,
	MAP_CELL_W+1,
	MAP_CELL_W,
	MAP_CELL_W-1,
	-1,
	-(MAP_CELL_W+1)
};

/* `FUNCTION.H:768`, body verbatim. */
inline CELL Adjacent_Cell(CELL cell, FacingType dir)
{
	return (CELL)(cell + AdjacentCell[dir]);
}

/* The shipped `Random_Pick` is an `IRandom` draw. It is a closure input here;
** the deterministic stand-in answers the low bound, as `coord_td` does. */
inline int Random_Pick(int low, int high)
{
	(void)high;
	return (low);
}

class ObjectClass;
class TechnoClass;
class CellClass;
class MapClass;

/* `TYPE.H:99`'s `WarheadTypeClass`, narrowed to the reached members. */
class WarheadTypeClass {
	public:
		int SpreadFactor;
		bool IsWallDestroyer;
		bool IsWoodDestroyer;
		bool IsTiberiumDestroyer;
		unsigned Modifier[ARMOR_COUNT];
};

/* `CONST.CPP:111`'s table, value for value. */
extern WarheadTypeClass const Warheads[WARHEAD_COUNT];

/* `TYPE.H:1832`'s `OverlayTypeClass`, narrowed to the wall path. */
class OverlayTypeClass {
	public:
		unsigned IsWall;
		unsigned IsWooden;
		int DamagePoints;
		int DamageLevels;

		static OverlayTypeClass const & As_Reference(OverlayType type);
};

/* The overlay table is loaded from the rules at run time in the shipped build;
** it is closure input here. */
extern OverlayTypeClass OverlayTypes[OVERLAY_COUNT];

inline OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType type)
{
	return (OverlayTypes[(int)type]);
}

/* `SPECIAL.H:38`'s `SpecialClass`, narrowed to the one flag this unit reads. */
class SpecialClass {
	public:
		unsigned IsInert;
};

/* `EXTERNS.H:135,346` and `MAP.H:43`. */
extern SpecialClass Special;
extern MapClass Map;

/* `OBJECT.H:58`'s `ObjectClass`, de-virtualised. The bit fields are plain
** `unsigned`; `Take_Damage` records the shipped arguments instead of applying
** them. */
class ObjectClass {
	public:
		ObjectClass(void) : RTTI(RTTI_NONE), IsDown(0), IsToDamage(0), IsInLimbo(0),
			IsActive(0), Next(NULL), Center(0), DamageCalls(0), LastDamage(0),
			LastDistance(0), LastWarhead(WARHEAD_NONE), LastSource(NULL) {}

		RTTIType What_Am_I(void) const { return (RTTI); }
		COORDINATE Center_Coord(void) const { return (Center); }

		int Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)
		{
			DamageCalls++;
			LastDamage = damage;
			LastDistance = distance;
			LastWarhead = warhead;
			LastSource = source;
			return (0);
		}

		static void Detach_This_From_All(int target)
		{
			(void)target;
		}

		RTTIType RTTI;
		unsigned IsDown;
		unsigned IsToDamage;
		unsigned IsInLimbo;
		unsigned IsActive;
		ObjectClass * Next;
		COORDINATE Center;
		int DamageCalls;
		int LastDamage;
		int LastDistance;
		WarheadType LastWarhead;
		TechnoClass * LastSource;
};

/* `TECHNO.H:51`'s `TechnoClass`, narrowed to the source pointer's type. */
class TechnoClass : public ObjectClass {
};

/* `CELL.H:46`'s `CellClass`, narrowed to the reached members. */
class CellClass {
	public:
		CellClass(void) : OccupierPtr(NULL), Overlay(OVERLAY_NONE), OverlayData(0),
			Owner(HOUSE_NONE), Land(LAND_CLEAR), RecalcCalls(0), RedrawCalls(0),
			WallUpdates(0) {}

		ObjectClass * Cell_Occupier(void) const;
		CellClass * Adjacent_Cell(FacingType face);
		CELL Cell_Number(void) const;
		int Reduce_Tiberium(int levels);
		int Reduce_Wall(int damage);
		int As_Target(void) const { return ((int)Cell_Number()); }
		void Recalc_Attributes(void) { RecalcCalls++; }
		void Redraw_Objects(void) { RedrawCalls++; }
		void Wall_Update(void) { WallUpdates++; }
		void Validate(void) const {}

		ObjectClass * OccupierPtr;
		OverlayType Overlay;
		unsigned char OverlayData;
		HousesType Owner;
		LandType Land;
		int RecalcCalls;
		int RedrawCalls;
		int WallUpdates;
};

/* `MAP.H:43`'s `MapClass`, narrowed to the cell array and its index. */
class MapClass {
	public:
		CellClass & operator[](int cell) { return (Cells[cell]); }
		int ID(CellClass const * cell) const { return ((int)(cell - &Cells[0])); }

		CellClass Cells[MAP_CELL_TOTAL];
};

/* `FUNCTION.H:958`, body verbatim. */
inline CELL CellClass::Cell_Number(void) const
{
	return((CELL)Map.ID(this));
}

/* `CELL.CPP:2509`, body verbatim. */
inline ObjectClass * CellClass::Cell_Occupier(void) const
{
	ObjectClass * ptr = OccupierPtr;

	while (ptr && !ptr->IsActive) {
		ptr = ptr->Next;
		((ObjectClass *&)OccupierPtr) = 0;
	}

	return(ptr);
}

/* `CELL.CPP:1815`, body verbatim over the narrowed cell list. */
inline CellClass * CellClass::Adjacent_Cell(FacingType face)
{
	Validate();
	if (face == FACING_NONE) {
		return(this);
	}

	if ((unsigned)face >= FACING_COUNT) {
		return(NULL);
	}

	CELL newcell = ::Adjacent_Cell(Cell_Number(), face);
	if ((unsigned)newcell >= MAP_CELL_TOTAL) {
		return(NULL);
	}

	return &Map[newcell];
}

/* `CELL.CPP:1483`, body verbatim. */
inline int CellClass::Reduce_Tiberium(int levels)
{
	Validate();
	int reducer = 0;

	if (levels && Land == LAND_TIBERIUM) {
		if (OverlayData > levels) {
			OverlayData -= levels;
			reducer = levels;
		} else {
			Overlay = OVERLAY_NONE;
			reducer = OverlayData;
			OverlayData = 0;
			Recalc_Attributes();
		}
	}
	return(reducer);
}

/* `CELL.CPP:1519`, body verbatim; the object/redraw side effects are the
** narrowed recorders above. */
inline int CellClass::Reduce_Wall(int damage)
{
	Validate();
	if (Overlay != OVERLAY_NONE) {
		bool destroyed = false;
		OverlayTypeClass const & wall = OverlayTypeClass::As_Reference(Overlay);

		if (wall.IsWall) {
			if (damage >= wall.DamagePoints) {
				destroyed = true;
			} else {
				destroyed = Random_Pick(0, wall.DamagePoints) < damage;
			}

			if (destroyed) {
				OverlayData+=16;
				if ((OverlayData>>4) >= wall.DamageLevels) {
					ObjectClass::Detach_This_From_All(As_Target());
					Owner = HOUSE_NONE;
					Overlay = OVERLAY_NONE;
					OverlayData = 0;
					Recalc_Attributes();
					Redraw_Objects();
					CellClass * ncell = Adjacent_Cell(FACING_N);
					if (ncell) ncell->Wall_Update();
					CellClass * wcell = Adjacent_Cell(FACING_W);
					if (wcell) wcell->Wall_Update();
					CellClass * scell = Adjacent_Cell(FACING_S);
					if (scell) scell->Wall_Update();
					CellClass * ecell = Adjacent_Cell(FACING_E);
					if (ecell) ecell->Wall_Update();
					return(true);
				}
			}
		}
	}
	return(false);
}

#endif
