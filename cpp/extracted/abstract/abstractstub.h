// The closure `abstract.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/ABSTRACT.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is **30 own live lines**. Its own
// bodies are `AbstractClass::Distance(TARGET)`, the `AbstractTypeClass`
// constructor, `Coord_Fixup`, `Full_Name`, `Get_Ownable`, and (under
// `CHEAT_KEYS`) `Debug_Dump`.
//
// The names it reaches from the umbrella are `AbstractClass` (the module),
// `AbstractTypeClass` (the second class the file defines), `RTTIType`,
// `TARGET`, `COORDINATE`, `CELL`, `Build_Target`, `As_Building`, `As_Coord`,
// `Distance` and `BuildingClass`/`BuildingTypeClass` (the building radius the
// target distance is adjusted by).
//
// The two `*Class` names the module owns stay in their shipped headers:
// `abstract.h` carries `AbstractClass` verbatim, and the `AbstractTypeClass`
// declaration below is `TYPE.H:50-95` verbatim because the umbrella was what
// supplied it. `BuildingClass`/`BuildingTypeClass` are de-virtualised here the
// way `checkboxstub.h` de-virtualises `ToggleClass`: only the members the
// distance adjustment reaches (`IsActive`, `Class`, `Width`, `Height`) are
// carried.
//
// The building type's two methods are shipped bodies, not guesses:
// `BDATA.CPP:3528-3542` and `BDATA.CPP:3560-3571` index the nine-entry
// `BSIZE_COUNT` tables by `Size` (`DEFINES.H:2976-2990`). Red Alert's
// `Height(bool bib=false)` is called with its default, so no bib is added.
//
// The distance itself is `COORD.CPP:121-133` -- the only shipped definition in
// the tree -- transcribed here over the shipped packed accessors
// (`INLINE.H:296-299`, `INLINE.H:318-321`).
//
// `As_Building`/`As_Coord` are `TARGET.CPP`'s object-model lookup. They are not
// this unit's arithmetic, so they are fixture lookups here -- the harness
// registers targets, coordinates and buildings, and both sides read the same
// registers. `As_Building` keeps the shipped `check_active` default, so an
// inactive building is invisible to `Distance` exactly as it is in the game.
//
// `Direction` is WWLIB's `Desired_Facing8`/`Desired_Facing256`, which the tree
// does not contain. It is not reached by the unit's own bodies, only by the
// inline wrappers `ABSTRACT.H:118-121`; the stub answers `DIR_N`
// deterministically (the same stand-in convention `coordstub.h` uses for
// `Random_Pick`).
#ifndef ABSTRACTSTUB_H
#define ABSTRACTSTUB_H

#include <stdint.h>
#include <cstring>

/* `DEFINES.H:543`, `:557` and `:587`. The Win32 `unsigned long` is four bytes
** and the shipped `TARGET` is a four-byte `long`; both are pinned to 32 bits
** here. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef int32_t TARGET;
typedef uint16_t LEPTON;

/* `FUNCTION.H:188-193`, verbatim. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `DEFINES.H:421-455`, verbatim. Red Alert has no `RTTI_ABSTRACTTYPE`; the
** type class answers its stored `RTTI` member. */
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

/* `DEFINES.H:1163-1194`, verbatim; `HOUSE_NONE` is the only value this unit's
** inline `Owner` passes. */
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

/* `DEFINES.H:844-853`, verbatim: `MOVE_OK` is 0. */
typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,

	MOVE_COUNT
} MoveType;

/* `DEFINES.H:3033-3046`, verbatim. */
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

/* `FACE.H:39-51`, verbatim: Red Alert's `DIR_MAX` is 255. */
typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=255
} DirType;

/* `DEFINES.H:1200-1220`'s house bit flags, verbatim. */
#define	HOUSEF_ENGLAND	(1L<<HOUSE_ENGLAND)
#define	HOUSEF_SPAIN	(1L<<HOUSE_SPAIN)
#define	HOUSEF_GREECE	(1L<<HOUSE_GREECE)
#define	HOUSEF_USSR		(1L<<HOUSE_USSR)
#define	HOUSEF_UKRAINE	(1L<<HOUSE_UKRAINE)
#define	HOUSEF_GERMANY	(1L<<HOUSE_GERMANY)
#define	HOUSEF_FRANCE	(1L<<HOUSE_FRANCE)
#define	HOUSEF_TURKEY	(1L<<HOUSE_TURKEY)
#define	HOUSEF_GOOD		(1L<<HOUSE_GOOD)
#define	HOUSEF_BAD		(1L<<HOUSE_BAD)
#define	HOUSEF_NEUTRAL	(1L<<HOUSE_NEUTRAL)
#define	HOUSEF_JP		(1L<<HOUSE_JP)
#define	HOUSEF_MULTI1	(1L<<HOUSE_MULTI1)
#define	HOUSEF_MULTI2	(1L<<HOUSE_MULTI2)
#define	HOUSEF_MULTI3	(1L<<HOUSE_MULTI3)
#define	HOUSEF_MULTI4	(1L<<HOUSE_MULTI4)
#define	HOUSEF_MULTI5	(1L<<HOUSE_MULTI5)
#define	HOUSEF_MULTI6	(1L<<HOUSE_MULTI6)
#define	HOUSEF_MULTI7	(1L<<HOUSE_MULTI7)
#define	HOUSEF_MULTI8	(1L<<HOUSE_MULTI8)
#define	HOUSEF_ALLIES	(HOUSEF_ENGLAND|HOUSEF_SPAIN|HOUSEF_GREECE|HOUSEF_GERMANY|HOUSEF_FRANCE|HOUSEF_TURKEY|HOUSEF_GOOD)
#define	HOUSEF_SOVIET	(HOUSEF_USSR|HOUSEF_UKRAINE|HOUSEF_BAD)
#define	HOUSEF_OTHERS	(HOUSEF_NEUTRAL|HOUSEF_JP|HOUSEF_MULTI1|HOUSEF_MULTI2|HOUSEF_MULTI3|HOUSEF_MULTI4|HOUSEF_MULTI5|HOUSEF_MULTI6|HOUSEF_MULTI7|HOUSEF_MULTI8)
#define	HOUSEF_NONE		0

/* `DEFINES.H:605-615`, the shipped bit-field target composition spelled
** arithmetically: exponent is the high byte, mantissa the low 24 bits. */
inline TARGET Build_Target(RTTIType kind, int value)
{
	return((TARGET)(((TARGET)kind << 24) | ((TARGET)value & 0x00FFFFFFu)));
}

/* `INLINE.H:296-299`, `:318-321`, `:336-339`, `:356-359`. */
inline LEPTON Coord_X(COORDINATE coord) {return((LEPTON)(coord & 0xFFFFu));}
inline LEPTON Coord_Y(COORDINATE coord) {return((LEPTON)(coord >> 16));}
inline int Cell_X(CELL cell) {return((int)(((unsigned)cell) & 0x3F));}
inline int Cell_Y(CELL cell) {return((int)(((unsigned)cell) >> 6));}

/* `COORD.CPP:69-77`, body verbatim over the shipped composite. */
inline CELL Coord_Cell(COORDINATE coord)
{
	unsigned char x = (unsigned char)((coord >> 8) & 0xFF);
	unsigned char y = (unsigned char)((coord >> 24) & 0xFF);
	return((CELL)(((y & 0x7F) << 7) | (x & 0x7F)));
}

/* `COORD.CPP:121-133`, body transcribed. */
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int	diff1, diff2;

	diff1 = Coord_Y(coord1) - Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Coord_X(coord1) - Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return(diff1 + ((unsigned)diff2 / 2));
	}
	return(diff2 + ((unsigned)diff1 / 2));
}

/* `DEFINES.H:2976-2990`, verbatim: the nine building sizes `Width`/`Height`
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

class BuildingClass;

/* `TYPE.H:723`, `:786-787`; the two members the distance adjustment reads. */
class BuildingTypeClass {
	public:
		BSizeType Size;

		int Width(void) const;
		int Height(bool bib=false) const;
};

/* The two members `AbstractClass::Distance` reads: `OBJECT.H`'s `IsActive` and
** `TYPE.H`'s `Class` pointer. */
class BuildingClass {
	public:
		unsigned IsActive;
		BuildingTypeClass const * Class;
};

BuildingClass * As_Building(TARGET target, bool check_active = true);
COORDINATE As_Coord(TARGET target);

/* `TYPE.H:50-95`, verbatim. The umbrella supplied this declaration; the
** module's own bodies define the constructor, `Coord_Fixup`, `Full_Name` and
** `Get_Ownable`. */
class AbstractTypeClass
{
	public:

		RTTIType RTTI;
		int ID;

		char IniName[24];
		int FullName;

		AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini);
		AbstractTypeClass(NoInitClass const & ) {};
		~AbstractTypeClass(void) {};

		RTTIType What_Am_I(void) const {return(RTTI);};
		TARGET As_Target(void) const {return(Build_Target(RTTI, ID));};

		virtual COORDINATE Coord_Fixup(COORDINATE coord) const;
		virtual int Full_Name(void) const;
		char const * Name(void) const {return(IniName);}
		void Set_Name(char const * buf) const {
			strncpy((char *)IniName, buf, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};
		virtual int Get_Ownable(void) const;

		void Code_Pointers(void) {}
		void Decode_Pointers(void) {}
};

/* The fixture register `As_Building`/`As_Coord` read. The harness owns it; the
** translation carries the same bodies so both sides compute from the same
** inputs. `*_Reset` clears it. */
extern "C" void CNC_AbstractCpp_World_Reset(void);
extern "C" void CNC_AbstractCpp_Set_Coord_Target(int slot, TARGET target, COORDINATE coord);
extern "C" void CNC_AbstractCpp_Set_Building_Target(int slot, TARGET target, int active, int size, COORDINATE coord);

#endif
