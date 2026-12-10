// The closure `REDALERT/EVENT.CPP` needs from the object model: the scalar
// typedefs and enums its constructors store (`DEFINES.H`), `SpecialClass`
// (`SPECIAL.H`), the target wrappers (`TARGET.H`), and the two globals its
// constructors read (`PlayerPtr->ID`, `::Frame`).
//
// `EVENT.CPP` is live (457 own live lines) but includes `function.h`, the
// umbrella over the whole game. `EventClass::Execute` is the unit's only
// object-model reach -- a 577-line dispatch into houses, technos, map,
// session, theme and dialogs -- and the pre-pass carves it out; it stays
// in the C++ core (the `cnc_profile` carve precedent). Everything
// translated is the twelve constructors and the two static tables.
//
// Only the reached slice of each dependency is carried, with shipped
// spellings and values:
//
//   * `CELL` / `COORDINATE` / `TARGET` -- shipped typedefs, with the
//     Win32 `long`s pinned to 32 bits (`COORDINATE`, `TARGET`);
//   * `RTTIType`, `MissionType`, `MPHType`, `HousesType` -- shipped enums
//     verbatim; `AnimType` / `SpeedType` are carried at their shipped
//     storage width with the values the harness drives (only stored here);
//   * `SpecialClass` -- the thirteen shipped bit fields plus the shipped
//     128-byte save/load padding (`SPECIAL.H:38-128`);
//   * `xTargetClass` / `TargetClass` -- the `TARGET_COMPOSITE` union
//     (little-endian branch) and the shipped inline constructors;
//   * `HouseClass` -- only the `ID` member the constructors read;
//   * `PlayerPtr` / `Frame` -- the shipped globals (`EXTERNS.H:177,316`),
//     defined on the Rust side (`lib.rs`) so both implementations read one
//     storage; `Frame`'s shipped `long` is pinned to `int32_t`.
#ifndef EVENTSTUB_H
#define EVENTSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>

/* `DEFINES.H:3631`. */
#define size_of(typ,id) sizeof(((typ*)0)->id)

/* `DEFINES.H:557,543,587` (width-pinned). */
typedef int16_t CELL;
typedef uint32_t COORDINATE;
typedef int32_t TARGET;

#define TARGET_MANTISSA 24
#define TARGET_EXPONENT 8
#define TARGET_NONE ((TARGET)0)

/* `DEFINES.H:594-602`, little-endian branch. */
typedef union {
	TARGET Target;
	struct {
		unsigned Mantissa:TARGET_MANTISSA;
		unsigned Exponent:TARGET_EXPONENT;
	} Sub;
} TARGET_COMPOSITE;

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

/* `DEFINES.H:1010-1039`, verbatim. */
typedef enum MissionType : char {
	MISSION_NONE=-1,
	MISSION_SLEEP,
	MISSION_ATTACK,
	MISSION_MOVE,
	MISSION_QMOVE,
	MISSION_RETREAT,
	MISSION_GUARD,
	MISSION_STICKY,
	MISSION_ENTER,
	MISSION_CAPTURE,
	MISSION_HARVEST,
	MISSION_GUARD_AREA,
	MISSION_RETURN,
	MISSION_STOP,
	MISSION_AMBUSH,
	MISSION_HUNT,
	MISSION_UNLOAD,
	MISSION_SABOTAGE,
	MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION,
	MISSION_REPAIR,
	MISSION_RESCUE,
	MISSION_MISSILE,
	MISSION_HARMLESS,
	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

/* `DEFINES.H:1150-1164`, verbatim. */
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0,
	MPH_VERY_SLOW=5,
	MPH_KINDA_SLOW=6,
	MPH_SLOW=8,
	MPH_SLOW_ISH=10,
	MPH_MEDIUM_SLOW=12,
	MPH_MEDIUM=18,
	MPH_MEDIUM_FAST=30,
	MPH_MEDIUM_FASTER=35,
	MPH_FAST=40,
	MPH_ROCKET=60,
	MPH_VERY_FAST=100,
	MPH_LIGHT_SPEED=255
} MPHType;

/* `DEFINES.H:1171-1195` (head verbatim; only the storage is reached). */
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
	HOUSE_MULTI4
} HousesType;

/* Shipped storage widths (`DEFINES.H:2245,3135`); values driven by the
   harness, only ever stored by the translated constructors. */
typedef enum AnimType : char {
	ANIM_NONE=0,
	ANIM_BEACON=1
} AnimType;

typedef enum SpeedType : char {
	SPEED_NONE=0,
	SPEED_SLOW=1,
	SPEED_FAST=2
} SpeedType;

/* `SPECIAL.H:38-128`: the shipped bit fields and padding, verbatim. */
class SpecialClass
{
	public:
		unsigned IsShadowGrow:1;
		unsigned IsSpeedBuild:1;
		unsigned IsFromInstall:1;
		unsigned IsCaptureTheFlag:1;
		unsigned IsInert:1;
		unsigned IsThreePoint:1;
		unsigned IsTGrowth:1;
		unsigned IsTSpread:1;
		unsigned IsFromWChat:1;
		unsigned UseMCVDeploy:1;
		unsigned IsMCVDeploy:1;
		unsigned IsEarlyWin:1;
		unsigned ModernBalance:1;
		unsigned char SaveLoadPadding[128];
};

/* The no-initialisation tag the shipped `TargetClass` carries. */
struct NoInitClass {};

/* `TARGET.H:99-151`'s reached slice. */
class xTargetClass
{
	protected:
		TARGET_COMPOSITE Target;

	public:
		TARGET As_TARGET(void) const {return(Target.Target);}
		unsigned Value(void) const {return(Target.Sub.Mantissa);};
		void Invalidate(void) {Target.Sub.Exponent = RTTI_NONE;Target.Sub.Mantissa = -1;}
		bool Is_Valid(void) const {return (Target.Sub.Exponent != RTTI_NONE);}
};

/* `TARGET.H:153-176`'s inline constructors, plus `TARGET.CPP:62-65`. */
class TargetClass : public xTargetClass
{
	public:
		TargetClass(void) {Invalidate();}
		TargetClass(NoInitClass const &) {}
		TargetClass(RTTIType rtti, int id) {
			Target.Sub.Exponent = rtti;
			Target.Sub.Mantissa = id;
		}
		TargetClass(CELL cell) {
			Target.Sub.Exponent = RTTI_CELL;
			Target.Sub.Mantissa = cell;
		}
		TargetClass(TARGET target) {
			Target.Target = target;
		}
};

/* Only the member the event constructors read. */
class HouseClass {
	public:
		unsigned int ID;
		HouseClass(void) : ID(0) {}
};

/* `EXTERNS.H:177,316`, width-pinned; defined in `rust/cnc_event/src/lib.rs`. */
extern int32_t Frame;
extern HouseClass *PlayerPtr;

#endif
