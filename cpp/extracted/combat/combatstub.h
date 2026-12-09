// The closure `combat.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/COMBAT.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines
// shipped`: 176 own live lines, and the class set is
// `['CellClass', 'ObjectClass', 'OverlayTypeClass', 'SmudgeClass',
// 'TechnoClass', 'WarheadTypeClass']`. All six are flattened here,
// de-virtualised the way `combatstub.h`'s Tiberian Dawn twin flattens its
// five:
//
//   * `ObjectClass` (`OBJECT.H:58`, over `ABSTRACT.H:42`) keeps only the
//     members the unit reads: `RTTI`, `IsDown`, `IsToDamage`, `IsInLimbo`,
//     `IsActive`, `Next`, and the two virtuals it calls, `What_Am_I`
//     (`ABSTRACT.H:105`) and `Center_Coord` (`OBJECT.H:178`), plus the
//     virtual `Take_Damage` (`OBJECT.H:238`). De-virtualised, `What_Am_I`
//     answers the stored `RTTI` and `Center_Coord` the stored `Center`; a
//     `Take_Damage` call is recorded. The shipped `SmartPtr` link is spelled
//     as the plain pointer it converts to.
//   * `TechnoClass` (`TECHNO.H:51`) is only the source pointer's type. It is
//     an empty `ObjectClass` so the shipped `object != source` comparison and
//     the `TechnoClass *` parameter keep their meaning.
//   * `CellClass` (`CELL.H:46`) is narrowed to the fields and methods the unit
//     reaches: `Cell_Occupier` (`CELL.H:240`, verbatim), `Adjacent_Cell`
//     (`CELL.CPP:2021`), `Reduce_Tiberium` (`CELL.CPP:1694`), `Reduce_Wall`
//     (`CELL.CPP:1732`), `Cell_Number` (`CELL.H:230`, derived from the array
//     address because the stub cell has no stored ID), and the
//     `TType`/`Overlay`/`OverlayData`/`Owner`/`Land` fields.
//     `Recalc_Attributes`, `Redraw_Objects` and `Wall_Update` keep call counts
//     instead of their display side effects, and `Map.Zone_Reset` likewise.
//   * `OverlayTypeClass` (`TYPE.H:1878`) keeps the fields the wall and
//     tiberium paths read: `IsWall`, `IsWooden`, `IsTiberium`, `IsCrushable`,
//     `DamagePoints`, `DamageLevels`, with `As_Reference` indexing the global
//     table.
//   * `WarheadTypeClass` (`WARHEAD.H:43`) keeps `SpreadFactor`, the three
//     destroyer flags, `Modifier[ARMOR_COUNT]` and `ExplosionSet`.
//   * `SmudgeClass` (`SMUDGE.H:57`) is the constructor `Wide_Area_Damage`
//     calls: it records the smudge type and coordinate. Its shipped
//     `operator new` is the static slot that keeps the C++ `new` expression
//     compiling; the translator boxes the expression on the Rust side, so the
//     constructor's record is the observable both halves compare.
//
// The globals are the shipped shapes: `Warheads` is the rules-loaded warhead
// heap (constructor defaults here; the harness configures the rows),
// `OverlayTypes` the overlay table, `Rule` (`RULES.CPP:222-263`:
// `MinDamage` 1, `MaxDamage` 1000, `BridgeStrength` 1000), `Special.IsInert`
// and the 128x128 `Map`.
//
// Helpers are the shipped bodies: `Coord_Cell` is `COORD.CPP:66`,
// `Distance` is `COORD.CPP:121`, `Cell_X`/`Cell_Y`/`XY_Cell`/`XY_Coord`/
// `Cell_Coord` are `INLINE.H`'s composites flattened to the identical
// arithmetic (little-endian `X:7`/`Y:7`), `Bound` is `JSHELL.H:174`, `min`
// and `max` are `JSHELL.H:142-164`, and `Adjacent_Cell` is `FUNCTION.H`'s
// table lookup over `CONST.CPP:379`. `Random_Pick` is an `IRandom` draw in
// the shipped build; it is a closure input here, answered deterministically
// with the low bound, exactly as the Tiberian Dawn stub answers it.
//
// `DEFINES.H:89,87` define `FIXIT_CSII` and `FIXIT_ANTS` unconditionally, so
// the shipped build has `WARHEAD_MECHANICAL` and the ants animations. Both are
// defined here so the reached enumerators keep the shipped numbering.
#ifndef COMBATSTUB_H
#define COMBATSTUB_H

#include <stddef.h>
#include <stdint.h>

#define FIXIT_CSII
#define FIXIT_ANTS

/* `DEFINES.H:529,543,557`, with the Win32 `unsigned long` pinned to 32 bits. */
typedef uint16_t LEPTON;
typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* `FIXED.H:81-206`, narrowed to the value and operators `COMBAT.CPP` reaches.
** The union is flattened to the little-endian word: `Fraction` is the low
** half, `Whole` the high half. */
class fixed
{
	public:
		static constexpr unsigned int PRECISION = 1 << 16;

		fixed(void) {}
		fixed(fixed const & rvalue) {Raw = rvalue.Raw;}
		fixed(int numerator, int denominator) {
			if (denominator == 0) {
				Raw = 0U;
			} else {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION) / denominator);
			}
		}
		fixed(int value) {Raw = (unsigned int)(unsigned short)value << 16;}

		operator unsigned (void) const {return(unsigned)(((unsigned long long)Raw+(PRECISION>>1)) / PRECISION);}
		fixed & operator *= (fixed const & rvalue) {Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw) / PRECISION);return(*this);}
		fixed & operator /= (fixed const & rvalue) {if (rvalue.Raw != 0U && rvalue.Raw != PRECISION) Raw = (unsigned int)((((unsigned long long)Raw * PRECISION)+(PRECISION>>1)) / rvalue.Raw);return(*this);}
		const fixed operator * (fixed const & rvalue) const { return fixed(*this) *= rvalue; }
		const int operator * (int rvalue) const { return fixed(*this) *= rvalue; }
		const fixed operator / (fixed const & rvalue) const { return fixed(*this) /= rvalue; }
		friend const int operator * (int lvalue, fixed const & rvalue) { return fixed(lvalue) * rvalue; }
		void Inverse(void) {*this = fixed(1) / *this;}
		friend const fixed Inverse(fixed const & value) {fixed temp = value;temp.Inverse();return(temp);}

		unsigned int Raw;
};

/* `DEFINES.H:421`'s `RTTIType : unsigned char`, complete so the numbering is
** the shipped one. This unit tests `RTTI_AIRCRAFT` (1) and `RTTI_BUILDING`
** (5). */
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

/* `DEFINES.H`'s `ArmorType : unsigned char`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,			// Vulnerable to SA and HE.
	ARMOR_WOOD,			// Vulnerable to HE and Fire.
	ARMOR_ALUMINUM,		// Vulnerable to AP and SA.
	ARMOR_STEEL,		// Vulnerable to AP.
	ARMOR_CONCRETE,		// Vulnerable to HE and AP.

	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

/* `DEFINES.H:2667-2683`, verbatim. The shipped build defines `FIXIT_CSII`
** (`DEFINES.H:89`), so `WARHEAD_MECHANICAL` is present and `WARHEAD_COUNT`
** is 9. */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,

	WARHEAD_SA,					// Small arms -- good against infantry.
	WARHEAD_HE,					//	High explosive -- good against buildings & infantry.
	WARHEAD_AP,					// Armor piercing -- good against armor.
	WARHEAD_FIRE,				// Incendiary -- Good against flammables.
	WARHEAD_HOLLOW_POINT,	// Sniper bullet type.
	WARHEAD_TESLA,				// Electrocution warhead for infantrymen
	WARHEAD_DOG,				// Slavering attack beast mauling infantryman
	WARHEAD_NUKE,				// Nuclear missile
#ifdef FIXIT_CSII
	WARHEAD_MECHANICAL,		// repair weapon for vehicles
#endif
	WARHEAD_COUNT,
	WARHEAD_FIRST=0
} WarheadType;

/* `DEFINES.H:3038`'s `FacingType : char`, verbatim. */
typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,			// North
	FACING_NE,			// North-East
	FACING_E,			// East
	FACING_SE,			// South-East
	FACING_S,			// South
	FACING_SW,			// South-West
	FACING_W,			// West
	FACING_NW,			// North-West

	FACING_COUNT,			// Total of 8 directions (0..7).
	FACING_FIRST=0
} FacingType;

/* `DEFINES.H:3048` leaves the postfix increment commented out, but
** `COMBAT.CPP:159` increments a `FacingType` in its cell sweep. The closure
** spells the only possible meaning, `(int)f + 1` narrowed back to the enum. */
inline FacingType operator++(FacingType & f, int)
{
	FacingType old = f;
	f = (FacingType)((int)f + 1);
	return (old);
}

/* `DEFINES.H:2926`'s `LandType : char`, verbatim. */
typedef enum LandType : char {
	LAND_CLEAR,		// "Clear" terrain.
	LAND_ROAD,		// Road terrain.
	LAND_WATER,		// Water.
	LAND_ROCK,		// Impassable rock.
	LAND_WALL,		// Wall (blocks movement).
	LAND_TIBERIUM,	// Tiberium field.
	LAND_BEACH,		//	Beach terrain.
	LAND_ROUGH,		// Rocky terrain.
	LAND_RIVER,		// Rocky riverbed.

	LAND_COUNT,
	LAND_NONE=-1,
	LAND_FIRST=0
} LandType;

/* `DEFINES.H:1522`'s `OverlayType : char`, verbatim. */
typedef enum OverlayType : char {
	OVERLAY_NONE=-1,
	OVERLAY_SANDBAG_WALL,	// Piled sandbags.
	OVERLAY_CYCLONE_WALL,	// Chain-link fence.
	OVERLAY_BRICK_WALL,		// Solid concrete wall.
	OVERLAY_BARBWIRE_WALL,	// Barbed-wire wall.
	OVERLAY_WOOD_WALL,		// Wooden fence.
	OVERLAY_GOLD1,
	OVERLAY_GOLD2,
	OVERLAY_GOLD3,
	OVERLAY_GOLD4,
	OVERLAY_GEMS1,
	OVERLAY_GEMS2,
	OVERLAY_GEMS3,
	OVERLAY_GEMS4,
	OVERLAY_V12,				// Haystacks
	OVERLAY_V13,				// Haystack
	OVERLAY_V14,				// Wheat field
	OVERLAY_V15,				// Fallow field
	OVERLAY_V16,				//	Corn field
	OVERLAY_V17,				// Celery field
	OVERLAY_V18,				// Potato field
	OVERLAY_FLAG_SPOT,		// Flag start location.
	OVERLAY_WOOD_CRATE,		// Wooden goodie crate.
	OVERLAY_STEEL_CRATE,		//	Steel goodie crate.
	OVERLAY_FENCE,				// New fangled fence.
	OVERLAY_WATER_CRATE,		//	Water goodie crate.

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

/* `DEFINES.H:1171`'s `HousesType : char`, verbatim. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,				//	Gold (unremapped)
	HOUSE_GREECE,				// LtBlue
	HOUSE_USSR,					// Red
	HOUSE_ENGLAND,				// Green
	HOUSE_UKRAINE,				// Orange
	HOUSE_GERMANY,				// Grey
	HOUSE_FRANCE,				// Blue
	HOUSE_TURKEY,				// Brown
	HOUSE_GOOD,					// Global Defense Initiative
	HOUSE_BAD,					// Brotherhood of Nod
	HOUSE_NEUTRAL,				// Civilians
	HOUSE_JP,					// Disaster Containment Team
	HOUSE_MULTI1,				// Multi-Player house #1
	HOUSE_MULTI2,				// Multi-Player house #2
	HOUSE_MULTI3,				// Multi-Player house #3
	HOUSE_MULTI4,				// Multi-Player house #4
	HOUSE_MULTI5,				// Multi-Player house #5
	HOUSE_MULTI6,				// Multi-Player house #6
	HOUSE_MULTI7,				// Multi-Player house #7
	HOUSE_MULTI8,				// Multi-Player house #8
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

/* `DEFINES.H:2216`'s `SmudgeType : char`, verbatim. */
typedef enum SmudgeType : char {
	SMUDGE_NONE=-1,
	SMUDGE_CRATER1,
	SMUDGE_CRATER2,
	SMUDGE_CRATER3,
	SMUDGE_CRATER4,
	SMUDGE_CRATER5,
	SMUDGE_CRATER6,
	SMUDGE_SCORCH1,
	SMUDGE_SCORCH2,
	SMUDGE_SCORCH3,
	SMUDGE_SCORCH4,
	SMUDGE_SCORCH5,
	SMUDGE_SCORCH6,
	SMUDGE_BIB1,
	SMUDGE_BIB2,
	SMUDGE_BIB3,

	SMUDGE_COUNT,
	SMUDGE_FIRST=0
} SmudgeType;

/* `DEFINES.H:2245`'s `AnimType : char`, verbatim. The shipped build defines
** `FIXIT_ANTS`, so the three ant deaths are present. */
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1,					// Large fireball explosion (bulges rightward).
	ANIM_FBALL_FADE,				// Fading fireball puff.
	ANIM_FRAG1,						// Medium fragment throwing explosion -- short decay.
	ANIM_VEH_HIT1,					//	Small fireball explosion (bulges rightward).
	ANIM_VEH_HIT2,					//	Small fragment throwing explosion -- pop & sparkles.
	ANIM_VEH_HIT3,					// Small fragment throwing explosion -- burn/exp mix.
	ANIM_ART_EXP1,					// Large fragment throwing explosion -- many sparkles.
	ANIM_NAPALM1,					// Small napalm burn.
	ANIM_NAPALM2,					// Medium napalm burn.
	ANIM_NAPALM3,					// Large napalm burn.
	ANIM_SMOKE_PUFF,				// Small rocket smoke trail puff.
	ANIM_PIFF,						// Machine gun impact piffs.
	ANIM_PIFFPIFF,					// Chaingun impact piffs.
	ANIM_FIRE_SMALL,				// Small flame animation.
	ANIM_FIRE_MED,					// Medium flame animation.
	ANIM_FIRE_MED2,				// Medium flame animation (oranger).
	ANIM_FIRE_TINY,				// Very tiny flames.
	ANIM_MUZZLE_FLASH,			// Big cannon flash (with translucency).
	ANIM_SMOKE_M,					// Smoke rising from ground.
	ANIM_BURN_SMALL,				// Small combustible fire effect (with trail off).
	ANIM_BURN_MED,					// Medium combustible fire effect (with trail off).
	ANIM_BURN_BIG,					// Large combustible fire effect (with trail off).
	ANIM_ON_FIRE_SMALL,			// Burning effect for buildings.
	ANIM_ON_FIRE_MED,				// Burning effect for buildings.
	ANIM_ON_FIRE_BIG,				// Burning effect for buildings.
	ANIM_SAM_N,
	ANIM_SAM_NE,
	ANIM_SAM_E,
	ANIM_SAM_SE,
	ANIM_SAM_S,
	ANIM_SAM_SW,
	ANIM_SAM_W,
	ANIM_SAM_NW,
	ANIM_GUN_N,
	ANIM_GUN_NE,
	ANIM_GUN_E,
	ANIM_GUN_SE,
	ANIM_GUN_S,
	ANIM_GUN_SW,
	ANIM_GUN_W,
	ANIM_GUN_NW,
	ANIM_LZ_SMOKE,
	ANIM_CRATE_DEVIATOR,			// Red finned missile.
	ANIM_CRATE_DOLLAR,			// Dollar sign.
	ANIM_CRATE_EARTH,				// Cracked Earth.
	ANIM_CRATE_EMPULSE,			// Plasma ball.
	ANIM_CRATE_INVUN,				// Orange sphere with green rings.
	ANIM_CRATE_MINE,				// Spiked mine.
	ANIM_CRATE_RAPID,				// Red skull.
	ANIM_CRATE_STEALTH,			// Cloaking sphere.
	ANIM_CRATE_MISSILE,			// Green finned missile.
	ANIM_MOVE_FLASH,
	ANIM_OILFIELD_BURN,
	ANIM_ELECT_DIE,				// Electrocution infantryman death from Tesla coil
	ANIM_PARACHUTE,				// Parachute (designed to be attached to object).
	ANIM_DOG_ELECT_DIE,			// Electrocution dog death from Tesla coil
	ANIM_CORPSE1,
	ANIM_CORPSE2,
	ANIM_CORPSE3,
	ANIM_SPUTDOOR,
	ANIM_ATOM_BLAST,
	ANIM_CHRONO_BOX,
	ANIM_GPS_BOX,
	ANIM_INVUL_BOX,
	ANIM_PARA_BOX,
	ANIM_SONAR_BOX,
	ANIM_TWINKLE1,
	ANIM_TWINKLE2,
	ANIM_TWINKLE3,
	ANIM_FLAK,
	ANIM_WATER_EXP1,
	ANIM_WATER_EXP2,
	ANIM_WATER_EXP3,
	ANIM_CRATE_ARMOR,
	ANIM_CRATE_SPEED,
	ANIM_CRATE_FPOWER,
	ANIM_CRATE_TQUAKE,
	ANIM_PARA_BOMB,
	ANIM_MINE_EXP1,
	ANIM_FLAG,
	ANIM_BEACON,

#ifdef FIXIT_ANTS
	ANIM_ANT1_DEATH,
	ANIM_ANT2_DEATH,
	ANIM_ANT3_DEATH,
#endif

	ANIM_FIRE_SMALL_VIRTUAL,			// Small flame animation.
	ANIM_FIRE_MED_VIRTUAL,				// Medium flame animation.
	ANIM_FIRE_MED2_VIRTUAL,				// Medium flame animation (oranger).
	ANIM_FIRE_TINY_VIRTUAL,				// Very tiny flames.
	ANIM_BEACON_VIRTUAL,		// Beacon (virtual).

	ANIM_COUNT,
	ANIM_FIRST=0
} AnimType;

inline AnimType operator++(AnimType &, int);

/* `DEFINES.H:1740`'s `TemplateType : unsigned short` has 403 members; the unit
** compares `TType` against the ten bridge spellings. Those ten are pinned to
** their shipped numbering; the rest of the enumeration is not reached. */
typedef enum TemplateType : unsigned short {
	TEMPLATE_BRIDGE1=131,
	TEMPLATE_BRIDGE2=133,
	TEMPLATE_BRIDGE1H=378,
	TEMPLATE_BRIDGE2H=379,
	TEMPLATE_BRIDGE_1A=235,
	TEMPLATE_BRIDGE_1B=236,
	TEMPLATE_BRIDGE_2A=238,
	TEMPLATE_BRIDGE_2B=239,
	TEMPLATE_BRIDGE_3A=241,
	TEMPLATE_BRIDGE_3B=242
} TemplateType;

/* `DEFINES.H:514-516`. */
#define MAP_CELL_W				128
#define MAP_CELL_H				128
#define MAP_CELL_TOTAL			(MAP_CELL_W*MAP_CELL_H)

/* `DISPLAY.H:40-52`. */
#define ICON_PIXEL_W	 		24
#define ICON_LEPTON_W			256
#define CELL_LEPTON_W			ICON_LEPTON_W
#define PIXEL_LEPTON_W			(ICON_LEPTON_W/ICON_PIXEL_W)

/* `MP.H:71`'s `ARRAY_SIZE`, with the element count pinned to `int`. The
** shipped 32-bit `size_t` is `unsigned int`, which the fixed-point multiply in
** `Combat_Anim` resolves through `operator * (int, fixed)`; on this host the
** 64-bit `size_t` makes that expression ambiguous with the built-in
** `unsigned long * unsigned int`. Only array bounds use it. */
#define ARRAY_SIZE(a)	((int)(sizeof(a)/sizeof(a[0])))

/* `DEFINES.H:688-692`'s zone-reset masks. */
#define MZONEF_NORMAL		(1<<1)
#define MZONEF_CRUSHER		(1<<2)
#define MZONEF_DESTROYER	(1<<3)
#define MZONEF_WATER		(1<<4)
#define MZONEF_ALL			(MZONEF_NORMAL|MZONEF_CRUSHER|MZONEF_DESTROYER|MZONEF_WATER)

/* `JSHELL.H:142-164`, verbatim. */
template<class T> inline T min(T value1, T value2)
{
	if (value1 < value2) {
		return(value1);
	}
	return(value2);
}

template<class T> inline T max(T value1, T value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}

/* `JSHELL.H:174`, verbatim. Unlike the Tiberian Dawn copy this one does not
** swap reordered limits; it clamps in the order given. */
template<class T> inline
T Bound(T original, T minval, T maxval)
{
	if (original < minval) return(minval);
	if (original > maxval) return(maxval);
	return(original);
}

/* `INLINE.H:296,316`: the two lepton halves of the little-endian coordinate. */
inline LEPTON Coord_X(COORDINATE coord)
{
	return((LEPTON)(coord & 0xFFFFU));
}

inline LEPTON Coord_Y(COORDINATE coord)
{
	return((LEPTON)(coord >> 16));
}

/* `COORD.CPP:66`, body verbatim over the flattened little-endian composite:
** `X.Cell` is bits 8..14, `Y.Cell` bits 24..30, and the 7-bit fields pack low
** X then high Y. */
inline CELL Coord_Cell(COORDINATE coord)
{
	int xcell = (int)((coord >> 8) & 0x7FU);
	int ycell = (int)((coord >> 24) & 0x7FU);
	return((CELL)(xcell | (ycell << 7)));
}

/* `INLINE.H:336,356`. */
inline int Cell_X(CELL cell)
{
	return((int)(((unsigned short)cell) & 0x7FU));
}

inline int Cell_Y(CELL cell)
{
	return((int)((((unsigned short)cell) >> 7) & 0x7FU));
}

/* `INLINE.H:224`. */
inline CELL XY_Cell(int x, int y)
{
	return((CELL)((x & 0x7F) | ((y & 0x7F) << 7)));
}

/* `INLINE.H:137`. */
inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	return((COORDINATE)((x & 0xFFFFU) | ((COORDINATE)(y & 0xFFFFU) << 16)));
}

/* `INLINE.H:449`: the cell centre, `CELL_LEPTON_W / 2` leptons in. The
** little-endian composite puts the cell number in the high byte and the
** lepton in the low byte. */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned short x = (unsigned short)((Cell_X(cell) << 8) | (CELL_LEPTON_W/2));
	unsigned short y = (unsigned short)((Cell_Y(cell) << 8) | (CELL_LEPTON_W/2));
	return((COORDINATE)x | ((COORDINATE)y << 16));
}

/* `COORD.CPP:121`, body verbatim. */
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

/* `CONST.CPP:379`'s `AdjacentCell`, verbatim. */
CELL const AdjacentCell[FACING_COUNT] = {
	-(MAP_CELL_W),				// North
	-(MAP_CELL_W-1),			// North East
	1,								// East
	MAP_CELL_W+1,				// South East
	MAP_CELL_W,					// South
	MAP_CELL_W-1,				// South West
	-1,							// West
	-(MAP_CELL_W+1)			// North West
};

/* `FUNCTION.H`'s table lookup. */
inline CELL Adjacent_Cell(CELL cell, FacingType dir)
{
	return((CELL)(cell + AdjacentCell[dir]));
}

/* `INLINE.H:952`'s `Random_Pick` template. The shipped body is an `IRandom`
** draw; it is a closure input here, answered deterministically with the low
** bound, as the Tiberian Dawn twin does. It stays a template so the smudge
** call keeps the `SmudgeType` result the shipped `SmudgeClass` constructor
** takes. */
template<class T> inline T Random_Pick(T low, T high)
{
	(void)high;
	return (low);
}

/* The closure's call counters. Each one stands in for a shipped side effect
** that is not this unit's body: the display updates, the zone rebuilds, the
** bridge destruction and the smudge placement. */
struct CombatCounters {
	int DetachCalls;
	int ZoneResets;
	int BridgeDestroys;
	int LastBridgeCell;
	int SmudgeCount;
	SmudgeType SmudgeTypeLog[64];
	COORDINATE SmudgeCoordLog[64];
};

extern CombatCounters CombatCount;

/* `FUNCTION.H:982`'s global; it records the call rather than detaching. */
inline void Detach_This_From_All(int target, bool all=true)
{
	(void)target;
	(void)all;
	CombatCount.DetachCalls++;
}

class CellClass;
class MapClass;
class TechnoClass;

/* `WARHEAD.H:43`, narrowed to the reached members. */
class WarheadTypeClass {
	public:
		static WarheadTypeClass * As_Pointer(WarheadType weapon);

		int SpreadFactor;
		bool IsWallDestroyer;
		bool IsWoodDestroyer;
		bool IsTiberiumDestroyer;
		fixed Modifier[ARMOR_COUNT];
		int ExplosionSet;
};

/* The rules-loaded warhead heap; the harness configures the rows. */
extern WarheadTypeClass Warheads[WARHEAD_COUNT];

inline WarheadTypeClass * WarheadTypeClass::As_Pointer(WarheadType weapon)
{
	if (weapon != WARHEAD_NONE) {
		return(&Warheads[(int)weapon]);
	}
	return(NULL);
}

/* `TYPE.H:1878`, narrowed to the wall and tiberium path. */
class OverlayTypeClass {
	public:
		unsigned IsWall;
		unsigned IsWooden;
		unsigned IsTiberium;
		unsigned IsCrushable;
		int DamageLevels;
		int DamagePoints;

		static OverlayTypeClass const & As_Reference(OverlayType type);
};

extern OverlayTypeClass OverlayTypes[OVERLAY_COUNT];

inline OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType type)
{
	return (OverlayTypes[(int)type]);
}

/* `RULES.H`'s three reached `RuleClass` fields, with the shipped defaults
** (`RULES.CPP:222-263`). */
class RuleClass {
	public:
		int MinDamage;
		int MaxDamage;
		int BridgeStrength;
};

/* `SPECIAL.H:38`, narrowed to the one flag this unit reads. */
class SpecialClass {
	public:
		unsigned IsInert;
};

extern RuleClass Rule;
extern SpecialClass Special;
extern MapClass Map;

/* `OBJECT.H:58`'s `ObjectClass` over `ABSTRACT.H:42`, de-virtualised. The bit
** fields are plain `unsigned`; `Take_Damage` records the shipped arguments
** instead of applying them. */
class ObjectClass {
	public:
		ObjectClass(void) : RTTI(RTTI_NONE), IsDown(0), IsToDamage(0), IsInLimbo(0),
			IsActive(0), Next(NULL), Center(0), DamageCalls(0), LastDamage(0),
			LastDistance(0), LastWarhead(WARHEAD_NONE), LastSource(NULL) {}

		RTTIType What_Am_I(void) const { return (RTTI); }
		COORDINATE Center_Coord(void) const { return (Center); }

		int Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source=0, bool forced=false)
		{
			(void)forced;
			DamageCalls++;
			LastDamage = damage;
			LastDistance = distance;
			LastWarhead = warhead;
			LastSource = source;
			return (0);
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

/* `SMUDGE.H:57`'s `SmudgeClass`, narrowed to the constructor that
** `Wide_Area_Damage` calls. `operator new` is the static slot that keeps the
** shipped `new` expression compiling; the translator boxes the expression on
** the Rust side, so the constructor's record is the observable. */
class SmudgeClass {
	public:
		SmudgeClass(void) {}
		static void * operator new(size_t) { return &Storage[CombatCount.SmudgeCount % 64]; }
		SmudgeClass(SmudgeType type, COORDINATE pos) {
			if (CombatCount.SmudgeCount < 64) {
				CombatCount.SmudgeTypeLog[CombatCount.SmudgeCount] = type;
				CombatCount.SmudgeCoordLog[CombatCount.SmudgeCount] = pos;
			}
			CombatCount.SmudgeCount++;
		}
		static SmudgeClass Storage[64];
};

/* `CELL.H:46`'s `CellClass`, narrowed to the reached members. */
class CellClass {
	public:
		CellClass(void) : TType((TemplateType)0), Overlay(OVERLAY_NONE), OverlayData(0),
			Owner(HOUSE_NONE), Land(LAND_CLEAR), OccupierPtr(NULL),
			RecalcCalls(0), RedrawCalls(0), WallUpdates(0) {}

		ObjectClass * Cell_Occupier(void) const { return(OccupierPtr); }
		CellClass * Adjacent_Cell(FacingType face);
		CELL Cell_Number(void) const;
		int Reduce_Tiberium(int levels);
		int Reduce_Wall(int damage);
		int As_Target(void) const { return((int)Cell_Number()); }
		void Recalc_Attributes(void) { RecalcCalls++; }
		void Redraw_Objects(void) { RedrawCalls++; }
		void Wall_Update(void) { WallUpdates++; }
		void Validate(void) const {}

		TemplateType TType;
		OverlayType Overlay;
		unsigned char OverlayData;
		HousesType Owner;
		LandType Land;
		ObjectClass * OccupierPtr;
		int RecalcCalls;
		int RedrawCalls;
		int WallUpdates;
};

/* `MAP.H:43`'s `MapClass`, narrowed to the cell array and the radar bounds. */
class MapClass {
	public:
		CellClass & operator[](int cell) { return (Cells[cell]); }
		int ID(CellClass const * cell) const { return ((int)(cell - &Cells[0])); }
		bool In_Radar(CELL cell) const;
		bool Destroy_Bridge_At(CELL cell);
		bool Zone_Reset(int method);

		CellClass Cells[MAP_CELL_TOTAL];
		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
};

/* `CELL.H:230`, spelled from the array address because the stub cell carries
** no stored ID. */
inline CELL CellClass::Cell_Number(void) const
{
	return((CELL)Map.ID(this));
}

/* `CELL.CPP:2021`, body verbatim. */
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

/* `CELL.CPP:1694`, body verbatim apart from the assert. */
inline int CellClass::Reduce_Tiberium(int levels)
{
	int reducer = 0;

	if (levels > 0 && Land == LAND_TIBERIUM) {
		if (OverlayData+1 > levels) {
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

/* `CELL.CPP:1732`, body verbatim apart from the assert; the display and zone
** side effects are the narrowed recorders above. */
inline int CellClass::Reduce_Wall(int damage)
{
	if (Overlay != OVERLAY_NONE) {
		bool destroyed = false;
		OverlayTypeClass const & wall = OverlayTypeClass::As_Reference(Overlay);

		if (wall.IsWall) {
			if (damage == -1 || damage >= wall.DamagePoints) {
				destroyed = true;
			} else {
				destroyed = Random_Pick(0, wall.DamagePoints) < damage;
			}

			if (destroyed) {
				OverlayData+=16;
				if (damage == -1 ||
					(OverlayData>>4) >= wall.DamageLevels ||
					((OverlayData>>4) == wall.DamageLevels-1 && (OverlayData & 0xF)==0)	) {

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
					Detach_This_From_All(As_Target());

					if (wall.IsCrushable) {
						Map.Zone_Reset(MZONEF_NORMAL);
					} else {
						Map.Zone_Reset(MZONEF_CRUSHER|MZONEF_NORMAL);
					}
					return(true);
				}
			}
		}
	}
	return(false);
}

/* `MAP.CPP:655`, body verbatim. */
inline bool MapClass::In_Radar(CELL cell) const
{
	if ((unsigned)cell > MAP_CELL_TOTAL) return(false);

	if ((unsigned)(Cell_X(cell) - MapCellX) >= (unsigned)MapCellWidth) return(false);

	if ((unsigned)(Cell_Y(cell) - MapCellY) >= (unsigned)MapCellHeight) return(false);

	return(true);
}

/* `MAP.CPP:1867` is the bridge-destruction body; the unit ignores its return
** value, so the closure records the call and the cell. */
inline bool MapClass::Destroy_Bridge_At(CELL cell)
{
	CombatCount.BridgeDestroys++;
	CombatCount.LastBridgeCell = (int)cell;
	return(true);
}

inline bool MapClass::Zone_Reset(int method)
{
	(void)method;
	CombatCount.ZoneResets++;
	return(true);
}

#endif
