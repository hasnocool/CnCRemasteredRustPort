#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `abstract.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/ABSTRACT.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is **27 own live lines** and the
// names it reaches are `AbstractClass` (the module), `AbstractTypeClass` (the
// second class the file defines), `BuildingClass`/`BuildingTypeClass` (the
// building radius the distance is adjusted by), `TARGET`, `COORDINATE`,
// `As_Building`, `As_Coord`, `Distance` and `RTTIType`.
//
// The two `*Class` names the module owns stay in their shipped headers:
// `abstract.h` carries `AbstractClass` verbatim, and the `AbstractTypeClass`
// declaration below is `TYPE.H:232-268` verbatim because the umbrella was what
// supplied it. `BuildingClass`/`BuildingTypeClass` are de-virtualised here the
// way `checkboxstub.h` de-virtualises `ToggleClass`: only the constructor state
// and the two members the distance adjustment reaches (`IsActive`, `Class`,
// `Width`, `Height`) are carried.
//
// The building type's two methods are shipped bodies, not guesses:
// `BDATA.CPP:4702-4717` and `BDATA.CPP:4733-4748` index the nine-entry
// `BSIZE_COUNT` tables by `Size` (`DEFINES.H:2015-2030`).
//
// The distance itself has no live C++ body in the tree. `FUNCTION.H:861-908`
// declares `Distance_Coord` and carries its MASM `#pragma aux` inside
// `#if (0)`, and the only C spelling is the `#ifdef NEVER` fallback directly
// below it. That fallback is transcribed here, over the shipped packed-byte
// accessors (`Coord_X`/`Coord_Y`, `FUNCTION.H:745-746`), because it is the only
// definition the shipped source contains.
//
// `As_Building`/`As_Coord` are `TARGET.CPP:372-378` / `TARGET.CPP:448-482`:
// the object-model lookup. They are not this unit's arithmetic, so they are
// fixture lookups here -- the harness registers targets, coordinates and
// buildings, and both sides read the same registers. `As_Building` keeps the
// shipped `check_active` default, so an inactive building is invisible to
// `Distance` exactly as it is in the game.
//
// `Direction` is WWLIB's `Desired_Facing8`/`Desired_Facing256`, which the tree
// does not contain. It is not reached by the unit's own bodies, only by the
// inline wrappers `ABSTRACT.H:92-96`; the stub answers `DIR_N` deterministically
// (the same stand-in convention `coordstub.h` uses for `Random_Pick`).
//
// The shutdown hack is de-virtualised too. `AbstractClass::Delete_This` reads
// the object's first word, deletes the object, and writes the word back. The
// shipped `delete this` cannot run here (the object comes from the game's
// arrays, not from `new`), so the pre-pass spells the deletion as the closure
// hook `CNC_Abstract_Destruct`, which records the call and overwrites the first
// word with a sentinel; the surrounding read/restore body stays the module's.
#ifndef ABSTRACTSTUB_H
#define ABSTRACTSTUB_H

#include <stdint.h>
#include <cstring>

/* `DEFINES.H:1648-1651`. The Win32 `unsigned long` is four bytes and is pinned
** to 32 bits here; `TARGET` and `CELL` are the shipped widths. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t TARGET;

/* `DEFINES.H:193-220`, verbatim. `RTTI_ABSTRACTTYPE` is the eleventh
** enumerator, so 10. */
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

/* `DEFINES.H:655-670`, verbatim; `HOUSE_NONE` is the only value this unit's
** inline `Owner` passes. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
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

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `DEFINES.H:332-341`, verbatim: `MOVE_OK` is 0. */
typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,

	MOVE_COUNT
} MoveType;

/* `DEFINES.H`'s cell facings. Only `FACING_NONE` is named by this unit's
** header; the enumerators are the shipped ones. */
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

/* `DEFINES.H:2118`'s Tiberian Dawn `DirType`; `DIR_MAX` is 254 here, not Red
** Alert's 255. */
typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,
	DIR_SW_X2=(5<<5)-16,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=254
} DirType;

/* `WWSTD.H`'s word spellings; the shipped accessors below use them. */
#define LOW_WORD(a) ((unsigned short)((cnc_long)(a) & 0x0000FFFFL))
#define HIGH_WORD(a) ((cnc_ulong)(a) >> 16)
#define MAKE_LONG(a,b) (((cnc_long)(a) << 16) | (cnc_long)((b)&0x0000FFFFL))

/* `FUNCTION.H:745-748`, body verbatim. */
inline int Coord_X(COORDINATE coord) {return (short)(LOW_WORD(coord));}
inline int Coord_Y(COORDINATE coord) {return (short)(HIGH_WORD(coord));}
inline int Cell_X(CELL cell) {return (int)(((unsigned)cell) & 0x3F);}
inline int Cell_Y(CELL cell) {return (int)(((unsigned)cell) >> 6);}

/* `FUNCTION.H:199`'s commented C spelling of the MASM `Coord_Cell`; it is the
** only in-tree body for the conversion the header's cell overloads use. */
inline CELL Coord_Cell(COORDINATE coord)
{
	return (CELL)(((*(((unsigned short *)&coord)+1) & 0xFF00) >> 2) | *(((unsigned char *)&coord)+1));
}

/* The `#ifdef NEVER` fallback at `FUNCTION.H:896-911`, transcribed. The live
** `Distance_Coord` is the `#if (0)` MASM `#pragma aux` and has no body. */
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int	diff1, diff2;

	diff1 = Coord_Y(coord1) - Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Coord_X(coord1) - Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return(diff1 + (diff2>>1));
	}
	return(diff2 + (diff1>>1));
}

/* `FUNCTION.H:928-946`, body verbatim. */
inline int Distance(CELL coord1, CELL coord2)
{
	int	diff1, diff2;

	diff1 = Cell_Y(coord1) - Cell_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Cell_X(coord1) - Cell_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return(diff1 + (diff2>>1));
	}
	return(diff2 + (diff1>>1));
}

/* `DEFINES.H:1648` and `DEFINES.H:1649` say `COORDINATE` is `unsigned long`
** and `CELL` is `signed short`; the `Distance` bodies above are the shipped
** arithmetic over those widths. */

/* `DEFINES.H:2015-2030`, verbatim: the nine building sizes `Width`/`Height`
** index. */
typedef enum BSizeType : char {
	BSIZE_NONE=-1,
	BSIZE_11=0,
	BSIZE_21,
	BSIZE_12,
	BSIZE_22,
	BSIZE_23,
	BSIZE_32,
	BSIZE_33,
	BSIZE_42,
	BSIZE_55,

	BSIZE_COUNT
} BSizeType;

/* `FUNCTION.H:716`'s declaration; the closure fixture supplies the body. */
class BuildingClass;

/* `BDATA.CPP:4702-4717` / `BDATA.CPP:4733-4748`, bodies verbatim over
** `DEFINES.H:2015-2030`'s nine sizes. */
class BuildingTypeClass {
	public:
		int Size;

		int Width(void) const;
		int Height(void) const;
};

/* The two members `AbstractClass::Distance` reads: `OBJECT.H`'s `IsActive` and
** `BUILDING.H:58`'s `Class` pointer. */
class BuildingClass {
	public:
		unsigned IsActive;
		BuildingTypeClass const * Class;
};

BuildingClass * As_Building(TARGET target, bool check_active = true);
COORDINATE As_Coord(TARGET target);

/* `TYPE.H:232-268`, verbatim. The umbrella supplied this declaration; the
** module's own bodies define the four virtuals and the constructor. */
class AbstractTypeClass
{
	public:

		/*
		**	This is the internal control name of the object. This name does
		**	not change regardless of language specified. This is the name
		**	used in scenario control files and for other text based unique
		**	identification purposes.
		*/
		char IniName[9];

		/*
		**	The translated (language specific) text name number of this object.
		**	This number is used to fetch the object's name from the language
		**	text file. Whenever the name of the object needs to be displayed,
		**	this is used to determine the text string.
		*/
		int Name;

		AbstractTypeClass(void) {};
		AbstractTypeClass(int name, char const * ini);
		virtual RTTIType  What_Am_I(void) const;

		virtual COORDINATE  Coord_Fixup(COORDINATE coord) const;
		virtual int  Full_Name(void) const;
		void  Set_Name(char const *buf) const
		{
			strncpy((char *)IniName, buf, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};
		virtual unsigned short  Get_Ownable(void) const;
};

/* The de-virtualised spelling of the shipped `delete this` inside
** `AbstractClass::Delete_This`. The hook is defined in `abstractstub.cpp`. */
void CNC_Abstract_Destruct(void * object);

/* The fixture register `As_Building`/`As_Coord` read. The harness owns it; the
** translation carries the same bodies so both sides compute from the same
** inputs. `*_Reset` clears it and the destruct recorder. */
extern "C" void CNC_AbstractCpp_World_Reset(void);
extern "C" void CNC_AbstractCpp_Set_Coord_Target(int slot, TARGET target, COORDINATE coord);
extern "C" void CNC_AbstractCpp_Set_Building_Target(int slot, TARGET target, int active, int size, COORDINATE coord);
extern "C" int CNC_AbstractCpp_Destruct_Calls(void);
extern "C" void CNC_AbstractCpp_Destruct_Reset(void);

#endif
