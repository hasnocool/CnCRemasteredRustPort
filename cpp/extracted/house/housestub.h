#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `house.cpp` needs from the object model -- the Red Alert
// copy, adapted from the Tiberian Dawn `house_td` stub.
//
// `REDALERT/HOUSE.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model, plus `vortex.h` and `SidebarGlyphx.h`. Measured
// with `tools/measure_units.py --defines shipped REDALERT/HOUSE.CPP`:
// **3980 own live lines**, reaching HouseClass plus
// Building/Unit/Infantry/Aircraft/Vessel type classes, Techno/Foot/Drive
// objects, Team/Factory, Cell/Map, Sidebar, Trigger, Anim and Bullet.
// Everything foreign is de-virtualised here to the exact members the live
// bodies use, as recorders: methods answer fixed defaults (0 / false /
// null / HOUSE_NONE) on both sides of the differential harness, and fields
// carry the shipped widths.
//
// The shipped define the unit's guards read is restored here, verbatim
// from `DEFINES.H`: CHEAT_KEYS (line 154). The TD recorder defines
// USE_RA_AI / NEWMENU / BONUS_MISSIONS are retained for the copied stub
// surface; no RA house guard reads them.
#ifndef HOUSESTUB_H
#define HOUSESTUB_H

#define USE_RA_AI
#define CHEAT_KEYS
#ifndef DEMO
#define NEWMENU
#endif
#define BONUS_MISSIONS
#define FIXIT_ANTS
#define FIXIT_CSII
#define FIXIT_CARRIER

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include <type_traits>
#include <assert.h>
#include <new>

/* `DEFINES.H:1648-1651`, the Win32 widths. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef unsigned short TARGET;

/* `DEFINES.H` shipped constants the unit's own header and bodies spell. */
#define HOUSE_MAX 21
#define MPLAYER_NAME_MAX 12
#define TEAMTYPE_MAX 60
#define CONQUER_PATH_MAX 9
#define MAP_CELL_MAX_X_BITS 6
#define MAP_CELL_MAX_Y_BITS 6
#define MAP_CELL_W (1<<MAP_CELL_MAX_X_BITS)
#define MAP_CELL_H (1<<MAP_CELL_MAX_Y_BITS)
#define MAP_CELL_TOTAL (MAP_CELL_W*MAP_CELL_H)
#define REGION_WIDTH 4
#define REGION_HEIGHT 4
#define MAP_REGION_WIDTH (((MAP_CELL_W + (REGION_WIDTH -1)) / REGION_WIDTH)+2)
#define MAP_REGION_HEIGHT (((MAP_CELL_H + (REGION_HEIGHT -1)) / REGION_HEIGHT)+2)
#define MAP_TOTAL_REGIONS (MAP_REGION_WIDTH * MAP_REGION_HEIGHT)
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)
#define MAX_TEAM_MISSIONS 20
#define MAX_TEAM_CLASSCOUNT 5
#define COLUMNS 2

#define MAX_PLAYERS 6
#define MAX_MULTI_NAMES 8
#define MAX_MULTI_GAMES 4
#define UNIT_MAX 500
#define BUILDING_MAX 500
#define EACH_UNIT_MAX (UNIT_MAX/4)
#define EACH_BUILDING_MAX (BUILDING_MAX/4)
#define TOTAL_CRATE_TYPES 15
#define TARGET_NONE ((TARGET)0)
#define NUKE_GONE_TIME (14*TICKS_PER_MINUTE)
#define ION_CANNON_GONE_TIME (10*TICKS_PER_MINUTE)
#define AIR_CANNON_GONE_TIME (8*TICKS_PER_MINUTE)
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_LEPTON_W ICON_LEPTON_W
#define CELL_LEPTON_H ICON_LEPTON_H
#define TXT_AT_WAR 674
#define TXT_HAS_ALLIED 673
#define TXT_INSUFFICIENT_FUNDS 756
#define TXT_LOW_POWER 755
#define TXT_PLAYER_DEFEATED 298
#define TXT_UNKNOWN 691
#define STRUCTF_NONE 0L
#define STRUCTF_ADVANCED_POWER (1L << STRUCT_ADVANCED_POWER)
#define STRUCTF_REPAIR (1L << STRUCT_REPAIR)
#define STRUCTF_EYE (1L << STRUCT_EYE)
#define STRUCTF_TEMPLE (1L << STRUCT_TEMPLE)
#define STRUCTF_HAND (1L << STRUCT_HAND)
#define STRUCTF_BIO_LAB (1L << STRUCT_BIO_LAB)
#define STRUCTF_OBELISK (1L << STRUCT_OBELISK)
#define STRUCTF_ATOWER (1L << STRUCT_ATOWER)
#define STRUCTF_WEAP (1L << STRUCT_WEAP)
#define STRUCTF_GTOWER (1L << STRUCT_GTOWER)
#define STRUCTF_RADAR (1L << STRUCT_RADAR)
#define STRUCTF_TURRET (1L << STRUCT_TURRET)
#define STRUCTF_CIV1 (1L << STRUCT_CIV1)
#define STRUCTF_CIV2 (1L << STRUCT_CIV2)
#define STRUCTF_CIV3 (1L << STRUCT_CIV3)
#define STRUCTF_CONST (1L << STRUCT_CONST)
#define STRUCTF_REFINERY (1L << STRUCT_REFINERY)
#define STRUCTF_STORAGE (1L << STRUCT_STORAGE)
#define STRUCTF_HELIPAD (1L << STRUCT_HELIPAD)
#define STRUCTF_SAM (1L << STRUCT_SAM)
#define STRUCTF_AIRSTRIP (1L << STRUCT_AIRSTRIP)
#define STRUCTF_POWER (1L << STRUCT_POWER)
#define STRUCTF_HOSPITAL (1L << STRUCT_HOSPITAL)
#define STRUCTF_BARRACKS (1L << STRUCT_BARRACKS)
#define STRUCTF_TANKER (1L << STRUCT_TANKER)
#define STRUCTF_MISSION (1L << STRUCT_MISSION)
#define UNITF_HTANK (1L<<UNIT_HTANK)
#define UNITF_MTANK (1L<<UNIT_MTANK)
#define UNITF_LTANK (1L<<UNIT_LTANK)
#define UNITF_STANK (1L<<UNIT_STANK)
#define UNITF_FTANK (1L<<UNIT_FTANK)
#define UNITF_APC (1L<<UNIT_APC)
#define UNITF_MLRS (1L<<UNIT_MLRS)
#define UNITF_JEEP (1L<<UNIT_JEEP)
#define UNITF_BUGGY (1L<<UNIT_BUGGY)
#define UNITF_HARVESTER (1L<<UNIT_HARVESTER)
#define UNITF_ARTY (1L<<UNIT_ARTY)
#define UNITF_MSAM (1L<<UNIT_MSAM)
#define UNITF_HOVER (1L<<UNIT_HOVER)
#define UNITF_MHQ (1L<<UNIT_MHQ)
#define UNITF_GUNBOAT (1L<<UNIT_GUNBOAT)
#define UNITF_MCV (1L<<UNIT_MCV)
#define UNITF_BIKE (1L<<UNIT_BIKE)
#define UNITF_VICE (1L<<UNIT_VICE)
#define UNITF_TRIC (1L<<UNIT_TRIC)
#define UNITF_TREX (1L<<UNIT_TREX)
#define UNITF_RAPT (1L<<UNIT_RAPT)
#define UNITF_STEG (1L<<UNIT_STEG)
#define AIRCRAFTF_TRANSPORT (1L << AIRCRAFT_TRANSPORT)
#define AIRCRAFTF_A10 (1L << AIRCRAFT_A10)
#define AIRCRAFTF_HELICOPTER (1L << AIRCRAFT_HELICOPTER)
#define AIRCRAFTF_CARGO (1L << AIRCRAFT_CARGO)
#define AIRCRAFTF_ORCA (1L << AIRCRAFT_ORCA)


/* `DEBUG.H:55` and `DEFINES.H` text constants the shipped bodies spell. */
#define TXT_DEBUG_HOUSE 0x40f
#define TXT_COMPUTER 1023
#define TXT_POWER_TESLA 751
#define TXT_POWER_AAGUN 752
typedef enum WaypointType : unsigned char {
	WAYPT_HOME = 98,
	WAYPT_REINF,
	WAYPT_SPECIAL,
	WAYPT_COUNT
} WaypointType;
#define STRUCTF_ADVANCED_TECH (1L << STRUCT_ADVANCED_POWER)
#define STRUCTF_CHRONOSPHERE (1L << STRUCT_CHRONOSPHERE)
#define STRUCTF_SOVIET_TECH (1L << STRUCT_SOVIET_TECH)
#define STRUCTF_MSLO (1L << STRUCT_MSLO)
#define STRUCTF_IRON_CURTAIN (1L << STRUCT_IRON_CURTAIN)
#define STRUCTF_TENT (1L << STRUCT_TENT)
#define INFANTRYF_DOG (1L << INFANTRY_DOG)
typedef enum MZoneType : unsigned char {
	MZONE_NORMAL,
	MZONE_CRUSHER,
	MZONE_DESTROYER,
	MZONE_WATER,
	MZONE_COUNT,
	MZONE_FIRST=0
} MZoneType;
#define MZONEF_NORMAL (1<<MZONE_NORMAL)
#define MZONEF_CRUSHER (1<<MZONE_CRUSHER)
#define MZONEF_DESTROYER (1<<MZONE_DESTROYER)
#define MZONEF_WATER (1<<MZONE_WATER)
#define MZONEF_ALL (MZONEF_NORMAL|MZONEF_CRUSHER|MZONEF_DESTROYER|MZONEF_WATER)

/* `TARGET.H:43-82`, verbatim: the target encoding. */
typedef enum KindType : unsigned char {
	KIND_NONE,
	KIND_CELL,
	KIND_UNIT,
	KIND_INFANTRY,
	KIND_BUILDING,
	KIND_TERRAIN,
	KIND_AIRCRAFT,
	KIND_TEMPLATE,
	KIND_BULLET,
	KIND_ANIMATION,
	KIND_TRIGGER,
	KIND_TEAM,
	KIND_TEAMTYPE
} KindType;

#define TARGET_MANTISSA 12
#define TARGET_MANTISSA_MASK (~((~0) << TARGET_MANTISSA))

inline KindType Target_Kind(TARGET a)
{
	return((KindType)(((unsigned)a) >> TARGET_MANTISSA));
}

inline TARGET Build_Target(KindType kind, int value)
{
	return((TARGET)((((unsigned)kind) << TARGET_MANTISSA) | (unsigned)value));
}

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

typedef enum DiffType : unsigned char {
	DIFF_EASY,
	DIFF_NORMAL,
	DIFF_HARD,

	DIFF_COUNT,
	DIFF_FIRST=0
} DiffType;

typedef enum ProdFailType : unsigned char {
	PROD_OK,						// Production request successful.
	PROD_LIMIT,					// Failed with production capacity limit reached.
	PROD_ILLEGAL,				// Failed because of illegal request.
	PROD_CANT					// Failed because unable to comply (busy or occupied).
} ProdFailType;

typedef enum SpecialWeaponType : char {
	SPC_NONE=-1,
	SPC_SONAR_PULSE,			// Momentarily reveals submarines.
	SPC_NUCLEAR_BOMB,			//	Tactical nuclear weapon.
	SPC_CHRONOSPHERE,			// Paradox device, for teleportation
	SPC_PARA_BOMB,				// Parachute bomb delivery.
	SPC_PARA_INFANTRY,		// Parachute reinforcement delivery.
	SPC_SPY_MISSION,			// Spy plane to take photo recon mission.
	SPC_IRON_CURTAIN,			// Bestow invulnerability on a unit/building
	SPC_GPS,						// give allies free unjammable radar.

	SPC_COUNT,
	SPC_FIRST=0,
	SPC_ANY=1
} SpecialWeaponType;

typedef enum MissionType : char {
	MISSION_NONE=-1,

	MISSION_SLEEP,				// Do nothing whatsoever.
	MISSION_ATTACK,			// Attack nearest enemy.
	MISSION_MOVE,				// Guard location or unit.
	MISSION_QMOVE,				// A queue list movement mission.
	MISSION_RETREAT,			// Return home for R & R.
	MISSION_GUARD,				// Stay still.
	MISSION_STICKY,			// Stay still -- never recruit.
	MISSION_ENTER,				// Move into object cooperatively.
	MISSION_CAPTURE,			//	Move into in order to capture.
	MISSION_HARVEST,			// Hunt for and collect nearby Tiberium.
	MISSION_GUARD_AREA,		// Active guard of area.
	MISSION_RETURN,			// Head back to refinery.
	MISSION_STOP,				// Sit still.
	MISSION_AMBUSH,			// Wait until discovered.
	MISSION_HUNT,				// Active search and destroy.
	MISSION_UNLOAD,			// Search for and deliver cargo.
	MISSION_SABOTAGE,			//	Move into in order to destroy.
	MISSION_CONSTRUCTION,	// Building buildup operation.
	MISSION_DECONSTRUCTION,	// Building builddown operation.
	MISSION_REPAIR,			// Repair process mission.
	MISSION_RESCUE,
	MISSION_MISSILE,
	MISSION_HARMLESS,			// Sit around and don't appear like a threat.

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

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

typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,		//This is actually the red scheme used in the dialogs
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,

	PCOLOR_COUNT,
	PCOLOR_FIRST=0,
	PCOLOR_LAST=PCOLOR_COUNT-1
} PlayerColorType;

typedef enum StructType : char {
	STRUCT_NONE=-1,
	STRUCT_ADVANCED_TECH,
	STRUCT_IRON_CURTAIN,
	STRUCT_WEAP,
	STRUCT_CHRONOSPHERE,
	STRUCT_PILLBOX,
	STRUCT_CAMOPILLBOX,
	STRUCT_RADAR,
	STRUCT_GAP,
	STRUCT_TURRET,
	STRUCT_AAGUN,
	STRUCT_FLAME_TURRET,
	STRUCT_CONST,
	STRUCT_REFINERY,
	STRUCT_STORAGE,
	STRUCT_HELIPAD,
	STRUCT_SAM,
	STRUCT_AIRSTRIP,
	STRUCT_POWER,
	STRUCT_ADVANCED_POWER,
	STRUCT_SOVIET_TECH,
	STRUCT_HOSPITAL,
	STRUCT_BARRACKS,
	STRUCT_TENT,
	STRUCT_KENNEL,
	STRUCT_REPAIR,
	STRUCT_BIO_LAB,
	STRUCT_MISSION,
	STRUCT_SHIP_YARD,
	STRUCT_SUB_PEN,
	STRUCT_MSLO,
	STRUCT_FORWARD_COM,
	STRUCT_TESLA,

	/*
	**	All buildings that are never used as a prerequisite
	**	for construction, follow this point. Typically, this is
	**	limited to civilian structures. Also, the following
	**	buildings are NEVER used in the availability bit field
	**	record that each house maintains. i.e., STRUCTF_????
	**	bit checking will never occur with the following
	**	building types.
	*/
	STRUCT_FAKEWEAP,
	STRUCT_FAKECONST,
	STRUCT_FAKE_YARD,
	STRUCT_FAKE_PEN,
	STRUCT_FAKE_RADAR,

	STRUCT_SANDBAG_WALL,
	STRUCT_CYCLONE_WALL,
	STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL,
	STRUCT_WOOD_WALL,
	STRUCT_FENCE,

	STRUCT_AVMINE,
	STRUCT_APMINE,
	STRUCT_V01,
	STRUCT_V02,
	STRUCT_V03,
	STRUCT_V04,
	STRUCT_V05,
	STRUCT_V06,
	STRUCT_V07,
	STRUCT_V08,
	STRUCT_V09,
	STRUCT_V10,
	STRUCT_V11,
	STRUCT_V12,
	STRUCT_V13,
	STRUCT_V14,
	STRUCT_V15,
	STRUCT_V16,
	STRUCT_V17,
	STRUCT_V18,
	STRUCT_PUMP,
	STRUCT_V20,
	STRUCT_V21,
	STRUCT_V22,
	STRUCT_V23,
	STRUCT_V24,
	STRUCT_V25,
	STRUCT_V26,
	STRUCT_V27,
	STRUCT_V28,
	STRUCT_V29,
	STRUCT_V30,
	STRUCT_V31,
	STRUCT_V32,
	STRUCT_V33,
	STRUCT_V34,
	STRUCT_V35,
	STRUCT_V36,
	STRUCT_V37,
	STRUCT_BARREL,
	STRUCT_BARREL3,

	STRUCT_QUEEN,
	STRUCT_LARVA1,
	STRUCT_LARVA2,

	STRUCT_COUNT,
	STRUCT_FIRST=0
} StructType;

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

typedef enum InfantryType : char {
	INFANTRY_NONE=-1,
	INFANTRY_E1,				// Mini-gun armed.
	INFANTRY_E2,				// Grenade thrower.
	INFANTRY_E3,				// Rocket launcher.
	INFANTRY_E4,				// Flame thrower equipped.
	INFANTRY_RENOVATOR,		// Engineer.
	INFANTRY_TANYA,			// Saboteur.
	INFANTRY_SPY,				// Spy.
	INFANTRY_THIEF,			// Thief.
	INFANTRY_MEDIC,			// Field Medic.
	INFANTRY_GENERAL,			// Field Marshal.
	INFANTRY_DOG,				// Soviet attack dog

	INFANTRY_C1,				// Civilian
	INFANTRY_C2,				// Civilian
	INFANTRY_C3,				// Civilian
	INFANTRY_C4,				// Civilian
	INFANTRY_C5,				// Civilian
	INFANTRY_C6,				// Civilian
	INFANTRY_C7,				// Civilian
	INFANTRY_C8,				// Civilian
	INFANTRY_C9,				// Civilian
	INFANTRY_C10,				// Nikumba
	INFANTRY_EINSTEIN,		// Einstein
	INFANTRY_DELPHI,			// Agent "Delphi"
	INFANTRY_CHAN,				// Dr. Chan

// CounterStrike II only!
	INFANTRY_SHOCK,			// Shock Trooper
	INFANTRY_MECHANIC,

	INFANTRY_COUNT,
	INFANTRY_FIRST=0
,
	INFANTRY_RA_COUNT = INFANTRY_SHOCK
} InfantryType;

typedef enum UnitType : char {
	UNIT_NONE=-1,
	UNIT_HTANK,					// Mammoth tank.
	UNIT_MTANK,					// Heavy tank.
	UNIT_MTANK2,				// Medium tank.
	UNIT_LTANK,					// Light tank ('Bradly').
	UNIT_APC,					// APC.
	UNIT_MINELAYER,			// Mine-laying vehicle.
	UNIT_JEEP,					// 4x4 jeep replacement.
	UNIT_HARVESTER,			// Resource gathering vehicle.
	UNIT_ARTY,					// Artillery unit.
	UNIT_MRJ,					// Mobile Radar Jammer.
	UNIT_MGG,					// Mobile Gap Generator
	UNIT_MCV,					// Mobile construction vehicle.
	UNIT_V2_LAUNCHER,			// V2 rocket launcher.
	UNIT_TRUCK,					// Convoy truck

	UNIT_ANT1,					// Warrior ant.
	UNIT_ANT2,					// Warrior ant.
	UNIT_ANT3,					// Warrior ant.

// CS II ONLY!
	UNIT_CHRONOTANK,			// Chrono-shifting tank
	UNIT_TESLATANK,			// Tesla-equipped tank
	UNIT_MAD,					// Timequake tank
	UNIT_DEMOTRUCK,			// Jihad truck
	UNIT_PHASE,					// cloaking APC for special missions

	UNIT_COUNT,
	UNIT_FIRST=0
,
	UNIT_RA_COUNT = UNIT_CHRONOTANK
} UnitType;

typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT,			// Transport helicopter.
	AIRCRAFT_BADGER,				// Badger bomber.
	AIRCRAFT_U2,					// Photo recon plane.
	AIRCRAFT_MIG,					// Mig attack plane.
	AIRCRAFT_YAK,					// Yak attack plane.
	AIRCRAFT_LONGBOW,				// Apache gunship.
	AIRCRAFT_HIND,					// Soviet attach helicopter.

	AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1,
	AIRCRAFT_FIRST=0
} AircraftType;

typedef enum VesselType : char {
	VESSEL_NONE=-1,

	VESSEL_SS,						// Submarine
	VESSEL_DD,						// Medium weapon patrol craft
	VESSEL_CA,						// Heavy weapon patrol craft
	VESSEL_TRANSPORT,				// Unit transporter
	VESSEL_PT,						// Light weapon patrol craft
// CS II ONLY
	VESSEL_MISSILESUB,			// Missile-equipped submarine
	VESSEL_CARRIER,

	VESSEL_COUNT,
	VESSEL_FIRST=0
,
	VESSEL_RA_COUNT = VESSEL_MISSILESUB
} VesselType;

typedef enum QuarryType : unsigned char {
	QUARRY_NONE,

	QUARRY_ANYTHING,					// Attack any enemy (same as "hunt").
	QUARRY_BUILDINGS,					// Attack buildings (in general).
	QUARRY_HARVESTERS,				// Attack harvesters or refineries.
	QUARRY_INFANTRY,					// Attack infantry.
	QUARRY_VEHICLES,					// Attack combat vehicles.
	QUARRY_VESSELS,					// Attach ships.
	QUARRY_FACTORIES,					// Attack factories (all types).
	QUARRY_DEFENSE,					// Attack base defense buildings.
	QUARRY_THREAT,						// Attack enemies near friendly base.
	QUARRY_POWER,						// Attack power facilities.
	QUARRY_FAKES,						// Prefer to attack fake buildings.

	QUARRY_COUNT,
	QUARRY_FIRST=0
} QuarryType;

typedef enum RemapType : unsigned char {
	REMAP_NONE,
	REMAP_NORMAL,
	REMAP_ALTERNATE
} RemapType;

#define SPC_CHRONO2 (SPC_COUNT)


typedef enum RadarEnum : unsigned char
{
	RADAR_NONE,	// Radar map doesn't exist at all
	RADAR_OFF,	// Radar map is present, but displayed as off and non-interactive
	RADAR_ON	// Radar map is present, visible, and fully interactive
} RadarEnum;

typedef enum ArmorType : unsigned char {
	ARMOR_NONE,			// Vulnerable to SA and HE.
	ARMOR_WOOD,			// Vulnerable to HE and Fire.
	ARMOR_ALUMINUM,	// Vulnerable to AP and SA.
	ARMOR_STEEL,		// Vulnerable to AP.
	ARMOR_CONCRETE,	// Vulnerable to HE and AP.

	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

typedef enum VoxType : char {
	VOX_NONE=-1,
	VOX_ACCOMPLISHED,					//	mission accomplished
	VOX_FAIL,							//	your mission has failed
	VOX_NO_FACTORY,					//	unable to comply, building in progress
	VOX_CONSTRUCTION,					//	construction complete
	VOX_UNIT_READY,					// unit ready
	VOX_NEW_CONSTRUCT,				//	new construction options
	VOX_DEPLOY,							//	cannot deploy here
	VOX_STRUCTURE_DESTROYED,		// structure destroyed
	VOX_INSUFFICIENT_POWER,			// insufficient power
	VOX_NO_CASH,						//	insufficient funds
	VOX_CONTROL_EXIT,					//	battle control terminated
	VOX_REINFORCEMENTS,				//	reinforcements have arrived
	VOX_CANCELED,						//	canceled
	VOX_BUILDING,						//	building
	VOX_LOW_POWER,						//	low power
	VOX_NEED_MO_MONEY,				//	need more funds
	VOX_BASE_UNDER_ATTACK,			//	our base is under attack
	VOX_UNABLE_TO_BUILD,				//	unable to build more
	VOX_PRIMARY_SELECTED,			//	primary building selected
	VOX_MADTANK_DEPLOYED,			// M.A.D. Tank Deployed
	VOX_none3,
	VOX_none4,
	VOX_UNIT_LOST,						//	unit lost
	VOX_SELECT_TARGET,				// select target
	VOX_PREPARE,						//	enemy approaching
	VOX_NEED_MO_CAPACITY,			//	silos needed
	VOX_SUSPENDED,						//	on hold
	VOX_REPAIRING,						//	repairing
	VOX_none5,
	VOX_none6,
	VOX_AIRCRAFT_LOST,
	VOX_none7,
	VOX_ALLIED_FORCES_APPROACHING,
	VOX_ALLIED_APPROACHING,
	VOX_none8,
	VOX_none9,
	VOX_BUILDING_INFILTRATED,
	VOX_CHRONO_CHARGING,
	VOX_CHRONO_READY,
	VOX_CHRONO_TEST,
	VOX_HQ_UNDER_ATTACK,
	VOX_CENTER_DEACTIVATED,
	VOX_CONVOY_APPROACHING,
	VOX_CONVOY_UNIT_LOST,
	VOX_EXPLOSIVE_PLACED,
	VOX_MONEY_STOLEN,
	VOX_SHIP_LOST,
	VOX_SATALITE_LAUNCHED,
	VOX_SONAR_AVAILABLE,
	VOX_none10,
	VOX_SOVIET_FORCES_APPROACHING,
	VOX_SOVIET_REINFORCEMENTS,
	VOX_TRAINING,
	VOX_ABOMB_READY,
	VOX_ABOMB_LAUNCH,
	VOX_ALLIES_N,
	VOX_ALLIES_S,
	VOX_ALLIES_E,
	VOX_ALLIES_W,
	VOX_OBJECTIVE1,
	VOX_OBJECTIVE2,
	VOX_OBJECTIVE3,
	VOX_IRON_CHARGING,
	VOX_IRON_READY,
	VOX_RESCUED,
	VOX_OBJECTIVE_NOT,
	VOX_SIGNAL_N,
	VOX_SIGNAL_S,
	VOX_SIGNAL_E,
	VOX_SIGNAL_W,
	VOX_SPY_PLANE,
	VOX_FREED,
	VOX_UPGRADE_ARMOR,
	VOX_UPGRADE_FIREPOWER,
	VOX_UPGRADE_SPEED,
	VOX_MISSION_TIMER,
	VOX_UNIT_FULL,
	VOX_UNIT_REPAIRED,
	VOX_TIME_40,
	VOX_TIME_30,
	VOX_TIME_20,
	VOX_TIME_10,
	VOX_TIME_5,
	VOX_TIME_4,
	VOX_TIME_3,
	VOX_TIME_2,
	VOX_TIME_1,
	VOX_TIME_STOP,
	VOX_UNIT_SOLD,
	VOX_TIMER_STARTED,
	VOX_TARGET_RESCUED,
	VOX_TARGET_FREED,
	VOX_TANYA_RESCUED,
	VOX_STRUCTURE_SOLD,
	VOX_SOVIET_FORCES_FALLEN,
	VOX_SOVIET_SELECTED,
	VOX_SOVIET_EMPIRE_FALLEN,
	VOX_OPERATION_TERMINATED,
	VOX_OBJECTIVE_REACHED,
	VOX_OBJECTIVE_NOT_REACHED,
	VOX_OBJECTIVE_MET,
	VOX_MERCENARY_RESCUED,
	VOX_MERCENARY_FREED,
	VOX_KOSOYGEN_FREED,
	VOX_FLARE_DETECTED,
	VOX_COMMANDO_RESCUED,
	VOX_COMMANDO_FREED,
	VOX_BUILDING_IN_PROGRESS,
	VOX_ATOM_PREPPING,
	VOX_ALLIED_SELECTED,
	VOX_ABOMB_PREPPING,
	VOX_ATOM_LAUNCHED,
	VOX_ALLIED_FORCES_FALLEN,
	VOX_ABOMB_AVAILABLE,
	VOX_ALLIED_REINFORCEMENTS,
	VOX_SAVE1,
	VOX_LOAD1,

	VOX_COUNT,
	VOX_FIRST=0
} VoxType;

typedef enum SourceType : char {
	SOURCE_NONE=-1,				// No defined source (error condition).
	SOURCE_NORTH,					// From north edge.
	SOURCE_EAST,					// From east edge.
	SOURCE_SOUTH,					// From south edge.
	SOURCE_WEST,					// From west edge.
	SOURCE_AIR,						// Dropped by air (someplace).

	SOURCE_COUNT,
	SOURCE_FIRST=0
} SourceType;

typedef enum ZoneType : char {
	ZONE_CORE,			// Center of base.
	ZONE_NORTH,			// North section.
	ZONE_EAST,			// East section.
	ZONE_SOUTH,			// South section.
	ZONE_WEST,			// West section.

	ZONE_COUNT,
	ZONE_FIRST=0,
	ZONE_NONE=-1
} ZoneType;

typedef enum StateType : unsigned char {
	STATE_BUILDUP,			// Base is building up (defensive buildup stage).
	STATE_BROKE,			// Low on money, need cash or income source.
	STATE_THREATENED,		// Enemy units are designated to move close by.
	STATE_ATTACKED,		// Base is under direct attack.
	STATE_ENDGAME			//	Resistance is futile.
} StateType;

typedef enum UrgencyType : unsigned char {
	URGENCY_NONE,				// No action on this matter is needed or desired.
	URGENCY_LOW,				// Minimal attention requested.
	URGENCY_MEDIUM,			//	Normal attention requested.
	URGENCY_HIGH,				// High attention requested.
	URGENCY_CRITICAL,			// This matter must be addressed immediately.

	URGENCY_COUNT,
	URGENCY_FIRST=URGENCY_CRITICAL
} UrgencyType;

typedef enum FireErrorType : unsigned char{
	FIRE_OK,				// Weapon is allowed to fire.
	FIRE_AMMO,			// No ammo available to fire?
	FIRE_FACING,		// Not correctly facing target?
	FIRE_REARM,			// It is busy rearming?
	FIRE_ROTATING,		// Is it in process of rotating?
	FIRE_ILLEGAL,		// Is it targeting something illegal?
	FIRE_CANT,			// Is this unit one that cannot fire anything?
	FIRE_MOVING,		// Is it moving and not allowed to fire while moving?
	FIRE_RANGE,			// Is the target out of range?
	FIRE_CLOAKED,		// Is the shooter currently cloaked?
	FIRE_BUSY			// Is shooter currently doing something else?
} FireErrorType;

typedef enum MoveType : unsigned char {
	MOVE_OK, 				// No blockage.
	MOVE_CLOAK,				// A cloaked blocking enemy object.
	MOVE_MOVING_BLOCK,	// Blocked, but only temporarily.
	MOVE_DESTROYABLE,		// Enemy unit or building is blocking.
	MOVE_TEMP,  			// Blocked by friendly unit.
	MOVE_NO,					// Strictly prohibited terrain.

	MOVE_COUNT
} MoveType;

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

typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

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

typedef enum MarkType : unsigned char {
	MARK_UP,					//	Removed from the map.
	MARK_DOWN,				//	Placed on the map.
	MARK_CHANGE,			//	Altered in place on the map.
	MARK_CHANGE_REDRAW,	//	Redraw because of animation change.
	MARK_OVERLAP_DOWN,	// Mark overlap cells on the map
	MARK_OVERLAP_UP		// Clear overlap cells on the map
} MarkType;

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

typedef enum SpeedType : char {
	SPEED_NONE=-1,

	SPEED_FOOT,					// Bipedal.
	SPEED_TRACK,				// Tracked locomotion.
	SPEED_WHEEL,				// Balloon tires.
	SPEED_WINGED,				// Lifter's, 'thopters, and rockets.
	SPEED_FLOAT,				// Ships.

	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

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

	ANIM_ANT1_DEATH,
	ANIM_ANT2_DEATH,
	ANIM_ANT3_DEATH,

	ANIM_FIRE_SMALL_VIRTUAL,			// Small flame animation.
	ANIM_FIRE_MED_VIRTUAL,				// Medium flame animation.
	ANIM_FIRE_MED2_VIRTUAL,				// Medium flame animation (oranger).
	ANIM_FIRE_TINY_VIRTUAL,				// Very tiny flames.
	ANIM_BEACON_VIRTUAL,		// Beacon (virtual).

	ANIM_COUNT,
	ANIM_FIRST=0
} AnimType;

typedef enum BulletType : char {
	BULLET_NONE=-1,

	BULLET_INVISIBLE,
	BULLET_CANNON,
	BULLET_ACK,
	BULLET_TORPEDO,
	BULLET_FROG,
	BULLET_HEAT_SEEKER,
	BULLET_LASER_GUIDED,
	BULLET_LOBBED,
	BULLET_BOMBLET,
	BULLET_BALLISTIC,
	BULLET_PARACHUTE,
	BULLET_FIREBALL,
	BULLET_DOG,
	BULLET_CATAPULT,
	BULLET_AAMISSILE,
	BULLET_GPS_SATELLITE,
	BULLET_NUKE_UP,
	BULLET_NUKE_DOWN,

	BULLET_COUNT,
	BULLET_FIRST=0
} BulletType;

typedef enum TerrainType : char {
	TERRAIN_NONE=-1,
	TERRAIN_TREE1,
	TERRAIN_TREE2,
	TERRAIN_TREE3,
	TERRAIN_TREE4,
	TERRAIN_TREE5,
	TERRAIN_TREE6,
	TERRAIN_TREE7,
	TERRAIN_TREE8,
	TERRAIN_TREE9,
	TERRAIN_TREE10,
	TERRAIN_TREE11,
	TERRAIN_TREE12,
	TERRAIN_TREE13,
	TERRAIN_TREE14,
	TERRAIN_TREE15,
	TERRAIN_TREE16,
	TERRAIN_TREE17,
	TERRAIN_TREE18,
	TERRAIN_BLOSSOMTREE1,
	TERRAIN_BLOSSOMTREE2,
	TERRAIN_CLUMP1,
	TERRAIN_CLUMP2,
	TERRAIN_CLUMP3,
	TERRAIN_CLUMP4,
	TERRAIN_CLUMP5,
	TERRAIN_ROCK1,
	TERRAIN_ROCK2,
	TERRAIN_ROCK3,
	TERRAIN_ROCK4,
	TERRAIN_ROCK5,
	TERRAIN_ROCK6,
	TERRAIN_ROCK7,

	TERRAIN_COUNT,
	TERRAIN_FIRST=0
} TerrainType;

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

typedef enum TemplateType : unsigned char {
	TEMPLATE_CLEAR1,
	TEMPLATE_WATER,			// This must be the first non-clear template.
	TEMPLATE_WATER2,
	TEMPLATE_SHORE1,
	TEMPLATE_SHORE2,
	TEMPLATE_SHORE3,
	TEMPLATE_SHORE4,
	TEMPLATE_SHORE5,
	TEMPLATE_SHORE11,
	TEMPLATE_SHORE12,
	TEMPLATE_SHORE13,
	TEMPLATE_SHORE14,
	TEMPLATE_SHORE15,
	TEMPLATE_SLOPE1,
	TEMPLATE_SLOPE2,
	TEMPLATE_SLOPE3,
	TEMPLATE_SLOPE4,
	TEMPLATE_SLOPE5,
	TEMPLATE_SLOPE6,
	TEMPLATE_SLOPE7,
	TEMPLATE_SLOPE8,
	TEMPLATE_SLOPE9,
	TEMPLATE_SLOPE10,
	TEMPLATE_SLOPE11,
	TEMPLATE_SLOPE12,
	TEMPLATE_SLOPE13,
	TEMPLATE_SLOPE14,
	TEMPLATE_SLOPE15,
	TEMPLATE_SLOPE16,
	TEMPLATE_SLOPE17,
	TEMPLATE_SLOPE18,
	TEMPLATE_SLOPE19,
	TEMPLATE_SLOPE20,
	TEMPLATE_SLOPE21,
	TEMPLATE_SLOPE22,
	TEMPLATE_SLOPE23,
	TEMPLATE_SLOPE24,
	TEMPLATE_SLOPE25,
	TEMPLATE_SLOPE26,
	TEMPLATE_SLOPE27,
	TEMPLATE_SLOPE28,
	TEMPLATE_SLOPE29,
	TEMPLATE_SLOPE30,
	TEMPLATE_SLOPE31,
	TEMPLATE_SLOPE32,
	TEMPLATE_SLOPE33,
	TEMPLATE_SLOPE34,
	TEMPLATE_SLOPE35,
	TEMPLATE_SLOPE36,
	TEMPLATE_SLOPE37,
	TEMPLATE_SLOPE38,
	TEMPLATE_SHORE32,
	TEMPLATE_SHORE33,
	TEMPLATE_SHORE20,
	TEMPLATE_SHORE21,
	TEMPLATE_SHORE22,
	TEMPLATE_SHORE23,
	TEMPLATE_BRUSH1,
	TEMPLATE_BRUSH2,
	TEMPLATE_BRUSH3,
	TEMPLATE_BRUSH4,
	TEMPLATE_BRUSH5,
	TEMPLATE_BRUSH6,
	TEMPLATE_BRUSH7,
	TEMPLATE_BRUSH8,
	TEMPLATE_BRUSH9,
	TEMPLATE_BRUSH10,
	TEMPLATE_PATCH1,
	TEMPLATE_PATCH2,
	TEMPLATE_PATCH3,
	TEMPLATE_PATCH4,
	TEMPLATE_PATCH5,
	TEMPLATE_PATCH6,
	TEMPLATE_PATCH7,
	TEMPLATE_PATCH8,
	TEMPLATE_SHORE16,
	TEMPLATE_SHORE17,
	TEMPLATE_SHORE18,
	TEMPLATE_SHORE19,
	TEMPLATE_PATCH13,
	TEMPLATE_PATCH14,
	TEMPLATE_PATCH15,
	TEMPLATE_BOULDER1,
	TEMPLATE_BOULDER2,
	TEMPLATE_BOULDER3,
	TEMPLATE_BOULDER4,
	TEMPLATE_BOULDER5,
	TEMPLATE_BOULDER6,
	TEMPLATE_SHORE6,
	TEMPLATE_SHORE7,
	TEMPLATE_SHORE8,
	TEMPLATE_SHORE9,
	TEMPLATE_SHORE10,

	TEMPLATE_ROAD1,
	TEMPLATE_ROAD2,
	TEMPLATE_ROAD3,
	TEMPLATE_ROAD4,
	TEMPLATE_ROAD5,
	TEMPLATE_ROAD6,
	TEMPLATE_ROAD7,
	TEMPLATE_ROAD8,
	TEMPLATE_ROAD9,
	TEMPLATE_ROAD10,
	TEMPLATE_ROAD11,
	TEMPLATE_ROAD12,
	TEMPLATE_ROAD13,
	TEMPLATE_ROAD14,
	TEMPLATE_ROAD15,
	TEMPLATE_ROAD16,
	TEMPLATE_ROAD17,
	TEMPLATE_ROAD18,
	TEMPLATE_ROAD19,
	TEMPLATE_ROAD20,
	TEMPLATE_ROAD21,
	TEMPLATE_ROAD22,
	TEMPLATE_ROAD23,
	TEMPLATE_ROAD24,
	TEMPLATE_ROAD25,
	TEMPLATE_ROAD26,
	TEMPLATE_ROAD27,
	TEMPLATE_ROAD28,
	TEMPLATE_ROAD29,
	TEMPLATE_ROAD30,
	TEMPLATE_ROAD31,
	TEMPLATE_ROAD32,
	TEMPLATE_ROAD33,
	TEMPLATE_ROAD34,
	TEMPLATE_ROAD35,
	TEMPLATE_ROAD36,
	TEMPLATE_ROAD37,
	TEMPLATE_ROAD38,
	TEMPLATE_ROAD39,
	TEMPLATE_ROAD40,
	TEMPLATE_ROAD41,
	TEMPLATE_ROAD42,
	TEMPLATE_ROAD43,

	TEMPLATE_RIVER1,
	TEMPLATE_RIVER2,
	TEMPLATE_RIVER3,
	TEMPLATE_RIVER4,
	TEMPLATE_RIVER5,
	TEMPLATE_RIVER6,
	TEMPLATE_RIVER7,
	TEMPLATE_RIVER8,
	TEMPLATE_RIVER9,
	TEMPLATE_RIVER10,
	TEMPLATE_RIVER11,
	TEMPLATE_RIVER12,
	TEMPLATE_RIVER13,

	TEMPLATE_RIVER14,
	TEMPLATE_RIVER15,
	TEMPLATE_RIVER16,
	TEMPLATE_RIVER17,
	TEMPLATE_RIVER18,
	TEMPLATE_RIVER19,
	TEMPLATE_RIVER20,
	TEMPLATE_RIVER21,
	TEMPLATE_RIVER22,
	TEMPLATE_RIVER23,
	TEMPLATE_RIVER24,
	TEMPLATE_RIVER25,
	TEMPLATE_FORD1,
	TEMPLATE_FORD2,
	TEMPLATE_FALLS1,
	TEMPLATE_FALLS2,

	TEMPLATE_BRIDGE1,
	TEMPLATE_BRIDGE1D,
	TEMPLATE_BRIDGE2,
	TEMPLATE_BRIDGE2D,
	TEMPLATE_BRIDGE3,
	TEMPLATE_BRIDGE3D,
	TEMPLATE_BRIDGE4,
	TEMPLATE_BRIDGE4D,

	TEMPLATE_SHORE24,
	TEMPLATE_SHORE25,
	TEMPLATE_SHORE26,
	TEMPLATE_SHORE27,
	TEMPLATE_SHORE28,
	TEMPLATE_SHORE29,
	TEMPLATE_SHORE30,
	TEMPLATE_SHORE31,

	TEMPLATE_PATCH16,
	TEMPLATE_PATCH17,
	TEMPLATE_PATCH18,
	TEMPLATE_PATCH19,
	TEMPLATE_PATCH20,

	TEMPLATE_SHORE34,
	TEMPLATE_SHORE35,
	TEMPLATE_SHORE36,
	TEMPLATE_SHORE37,
	TEMPLATE_SHORE38,
	TEMPLATE_SHORE39,
	TEMPLATE_SHORE40,
	TEMPLATE_SHORE41,
	TEMPLATE_SHORE42,
	TEMPLATE_SHORE43,
	TEMPLATE_SHORE44,
	TEMPLATE_SHORE45,

	TEMPLATE_SHORE46,
	TEMPLATE_SHORE47,
	TEMPLATE_SHORE48,
	TEMPLATE_SHORE49,
	TEMPLATE_SHORE50,
	TEMPLATE_SHORE51,
	TEMPLATE_SHORE52,
	TEMPLATE_SHORE53,
	TEMPLATE_SHORE54,
	TEMPLATE_SHORE55,
	TEMPLATE_SHORE56,
	TEMPLATE_SHORE57,
	TEMPLATE_SHORE58,
	TEMPLATE_SHORE59,
	TEMPLATE_SHORE60,
	TEMPLATE_SHORE61,

	TEMPLATE_SHORE62,
	TEMPLATE_SHORE63,

	TEMPLATE_COUNT,
	TEMPLATE_NONE=255,
	TEMPLATE_FIRST=0
} TemplateType;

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
	WARHEAD_MECHANICAL,		// repair weapon for vehicles
	WARHEAD_COUNT,
	WARHEAD_FIRST=0
} WarheadType;

typedef enum WeaponType : char {
	WEAPON_NONE=-1,

	WEAPON_COLT45,
	WEAPON_ACK_ACK,
	WEAPON_VULCAN,
	WEAPON_MAVERICK,
	WEAPON_CAMERA,
	WEAPON_FIREBALL,
	WEAPON_RIFLE,
	WEAPON_CHAIN_GUN,
	WEAPON_PISTOL,
	WEAPON_M16,
	WEAPON_DRAGON,
	WEAPON_HELLFIRE,
	WEAPON_GRENADE,
	WEAPON_75MM,
	WEAPON_90MM,
	WEAPON_105MM,
	WEAPON_120MM,
	WEAPON_TURRET_GUN,
	WEAPON_MAMMOTH_TUSK,
	WEAPON_155MM,
	WEAPON_M60MG,
	WEAPON_NAPALM,
	WEAPON_TESLA_ZAP,
	WEAPON_NIKE,
	WEAPON_8INCH,
	WEAPON_STINGER,
	WEAPON_TORPEDO,
	WEAPON_2INCH,
	WEAPON_DEPTH_CHARGE,
	WEAPON_PARA_BOMB,
	WEAPON_DOGJAW,
	WEAPON_HEAL,
	WEAPON_SCUD,
	WEAPON_FLAMER,
	WEAPON_REDEYE,

	WEAPON_MANDIBLE,

	WEAPON_PORTATESLA,
	WEAPON_GOODWRENCH,
	WEAPON_SUBSCUD,
	WEAPON_TTANKZAP,
	WEAPON_APTUSK,
	WEAPON_DEMOCHARGE,
	WEAPON_CARRIER,


	WEAPON_COUNT,
	WEAPON_FIRST=0
} WeaponType;

typedef enum VisualType : unsigned char{
	VISUAL_NORMAL,				// Completely visible -- normal.
	VISUAL_INDISTINCT,		// The edges shimmer and become indistinct.
	VISUAL_DARKEN,				// Color and texture is muted along with shimmering.
	VISUAL_SHADOWY,			// Body is translucent in addition to shimmering.
	VISUAL_RIPPLE,				// Just a ripple (true predator effect).
	VISUAL_HIDDEN				// Nothing at all is visible.
} VisualType;

typedef enum CloakType : unsigned char {
	UNCLOAKED,			// Completely visible (normal state).
	CLOAKING,			// In process of cloaking.
	CLOAKED,				// Completely cloaked (invisible).
	UNCLOAKING			// In process of uncloaking.
} CloakType;

typedef enum DirType {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,		// Direction of harvester while unloading.
	DIR_SW_X2=(5<<5)-16,		// Direction of harvester while unloading.
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=255
} DirType;
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0,
	MPH_VERY_SLOW=5,				//	2
	MPH_KINDA_SLOW=6,				//	3
	MPH_SLOW=8,						//	4
	MPH_SLOW_ISH=10,				// 5
	MPH_MEDIUM_SLOW=12,			// 6
	MPH_MEDIUM=18,					// 9
	MPH_MEDIUM_FAST=30,			// 12
	MPH_MEDIUM_FASTER=35,		// 14
	MPH_FAST=40,					// 16
	MPH_ROCKET=60,					// 24
	MPH_VERY_FAST=100,			// 40
	MPH_LIGHT_SPEED=255			// 100
} MPHType;
typedef enum RadioMessageType : unsigned char {
	RADIO_STATIC,				// "hisssss" -- non-message
	RADIO_ROGER,				// "Roger."
	RADIO_HELLO,				// "Come in. I wish to talk."
	RADIO_OVER_OUT,			// "Something came up, bye."
	RADIO_PICK_UP,				// "Please pick me up."
	RADIO_ATTACH,				// "Attach to transport."
	RADIO_DELIVERY,			// "I've got a delivery for you."
	RADIO_HOLD_STILL,			// "I'm performing load/unload maneuver. Be careful."
	RADIO_UNLOADED,			// "I'm clear."
	RADIO_UNLOAD,				// "You are clear to unload. Please start driving off now."
	RADIO_NEGATIVE,			// "Am unable to comply."
	RADIO_BUILDING,			// "I'm starting construction now... act busy."
	RADIO_COMPLETE,			// "I've finished construction. You are free."
	RADIO_REDRAW,				// "Oops, sorry. I might have bumped you a little."
	RADIO_DOCKING,				// "I'm trying to load up now."
	RADIO_CAN_LOAD,			// "May I become a passenger?"
	RADIO_ARE_REFINERY,		// "Are you a refinery ready to take shipment?"
	RADIO_TRYING_TO_LOAD,	// "Are you trying to become a passenger?"
	RADIO_MOVE_HERE,			// "Move to location X."
	RADIO_NEED_TO_MOVE,		// "Do you need to move somewhere?"
	RADIO_YEA_NOW_WHAT,		// "All right already. Now what?"
	RADIO_IM_IN,				// "I'm a passenger now."
	RADIO_BACKUP_NOW,			// "Begin backup into refinery now."
	RADIO_RUN_AWAY,			// "Run away! Run away!"
	RADIO_TETHER,				// "Establish tether contact."
	RADIO_UNTETHER,			// "Break tether contact."
	RADIO_REPAIR,				// "Repair one step."
	RADIO_PREPARED,			// "Are you prepared to fight?"
	RADIO_ATTACK_THIS,		// "Attack this target please."
	RADIO_RELOAD,				// "Reload one step please."
	RADIO_CANT,					// "Circumstances prevent success."
	RADIO_ALL_DONE,			// "I have completed the task."
	RADIO_NEED_REPAIR,		// "Are you in need of service depot work?"
	RADIO_ON_DEPOT,			// "Are you sitting on a service depot?"

	RADIO_COUNT
} RadioMessageType;
typedef enum DoType : char {
	DO_NOTHING=-1,				// Not performing any choreographed sequence.
	DO_STAND_READY=0,
	DO_STAND_GUARD,
	DO_PRONE,
	DO_WALK,
	DO_FIRE_WEAPON,
	DO_LIE_DOWN,
	DO_CRAWL,
	DO_GET_UP,
	DO_FIRE_PRONE,
	DO_IDLE1,
	DO_IDLE2,
	DO_GUN_DEATH,
	DO_EXPLOSION_DEATH,
	DO_EXPLOSION2_DEATH,
	DO_GRENADE_DEATH,
	DO_FIRE_DEATH,
	DO_GESTURE1,
	DO_SALUTE1,
	DO_GESTURE2,
	DO_SALUTE2,
	DO_DOG_MAUL,

	DO_COUNT,
	DO_FIRST=0
} DoType;

typedef enum CrateType : unsigned char {
	CRATE_MONEY,
	CRATE_UNIT,
	CRATE_PARA_BOMB,
	CRATE_HEAL_BASE,
	CRATE_CLOAK,
	CRATE_EXPLOSION,
	CRATE_NAPALM,
	CRATE_SQUAD,
	CRATE_DARKNESS,
	CRATE_REVEAL,
	CRATE_SONAR,
	CRATE_ARMOR,
	CRATE_SPEED,
	CRATE_FIREPOWER,
	CRATE_ICBM,
	CRATE_TIMEQUAKE,
	CRATE_INVULN,
	CRATE_VORTEX,

	CRATE_COUNT,
	CRATE_FIRST=0
} CrateType;

typedef enum TeamMissionType : char {
	TMISSION_NONE=-1,
	TMISSION_ATTACK,					// Attack specified quarry type.
	TMISSION_ATT_WAYPT,				// Attack specified waypoint
	TMISSION_FORMATION,				// Change formation of team.
	TMISSION_MOVE,						// moves to waypoint specified.
	TMISSION_MOVECELL,				// moves to cell # specified.
	TMISSION_GUARD,					// works like an infantry's guard mission
	TMISSION_LOOP,						// loop back to start of mission list
	TMISSION_ATTACKTARCOM,			// attack tarcom
	TMISSION_UNLOAD,					// Unload at current location.
	TMISSION_DEPLOY,					// Deploy mobile building type.
	TMISSION_HOUND_DOG,				// Follow nearest friendly unit.
	TMISSION_DO,						// Do guard, sticky, area guard (mission sticks on this).
	TMISSION_SET_GLOBAL,				// Set global variable.
	TMISSION_INVULNERABLE,			// Magical invulnerability.
	TMISSION_LOAD,						// Load onto transport member of team.
	TMISSION_SPY,						// Spy enter the building at specified waypoint
	TMISSION_PATROL,					// Move but look for enemies as well.

	TMISSION_COUNT,
	TMISSION_FIRST=0
} TeamMissionType;

typedef enum BStateType : char {
	BSTATE_NONE=-1,
	BSTATE_CONSTRUCTION,		// Construction animation.
	BSTATE_IDLE,				// Idle animation.
	BSTATE_ACTIVE,				// Animation when building is "doing its thing".
	BSTATE_FULL,				// Special alternate active state.
	BSTATE_AUX1,				// Auxiliary animation.
	BSTATE_AUX2,				// Auxiliary animation.

	BSTATE_COUNT
} BStateType;


/* `DEFINES.H:2503-2511`, verbatim (the enum is named `GameType`). */
typedef enum GameEnum {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_SKIRMISH,
	GAME_TEN,
	GAME_MPATH,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum VocType : short {
	VOC_NONE=-1,

	VOC_GIRL_OKAY,			// "okay"
	VOC_GIRL_YEAH,			// "yeah?"
	VOC_GUY_OKAY,			//	"okay"
	VOC_GUY_YEAH,			// "yeah?"

	VOC_MINELAY1,			// mine layer sound
	VOC_ACKNOWL,			//	"acknowledged"
	VOC_AFFIRM,				//	"affirmative"
	VOC_AWAIT,				//	"awaiting orders"
	VOC_ENG_AFFIRM,		// Engineer: "affirmative"
	VOC_ENG_ENG,			// Engineer: "engineering"
	VOC_NO_PROB,			//	"not a problem"
	VOC_READY,				//	"ready and waiting"
	VOC_REPORT,				//	"reporting"
	VOC_RIGHT_AWAY,		//	"right away sir"
	VOC_ROGER,				//	"roger"
	VOC_UGOTIT,				//	"you got it"
	VOC_VEHIC,				//	"vehicle reporting"
	VOC_YESSIR,				//	"yes sir"

	VOC_SCREAM1,			//	short infantry scream
	VOC_SCREAM3,			//	short infantry scream
	VOC_SCREAM4,			//	short infantry scream
	VOC_SCREAM5,			//	short infantry scream
	VOC_SCREAM6,			//	short infantry scream
	VOC_SCREAM7,			//	short infantry scream
	VOC_SCREAM10,			//	short infantry scream
	VOC_SCREAM11,			//	short infantry scream
	VOC_YELL1,				//	long infantry scream

	VOC_CHRONO,				//	Chronosphere sound.
	VOC_CANNON1,			// Cannon sound (medium).
	VOC_CANNON2,			// Cannon sound (short).
	VOC_IRON1,
	VOC_ENG_MOVEOUT,		// Engineer: "movin' out"
	VOC_SONAR,				// sonar pulse
	VOC_SANDBAG,			// sand bag crunch
	VOC_MINEBLOW,
	VOC_CHUTE1,				// wind swoosh sound
	VOC_DOG_BARK,			// dog bark
	VOC_DOG_WHINE,			// dog whine
	VOC_DOG_GROWL2,		// strong dog growl
	VOC_FIRE_LAUNCH,		// fireball launch sound
	VOC_FIRE_EXPLODE,		// fireball explode sound
	VOC_GRENADE_TOSS,		// grenade toss
	VOC_GUN_5,				// 5 round gun burst (slow).
	VOC_GUN_7,				// 7 round gun burst (fast).
	VOC_ENG_YES,			// Engineer: "yes sir"
	VOC_GUN_RIFLE,			// Rifle shot.
	VOC_HEAL,				// Healing effect.
	VOC_DOOR,				// Hyrdrolic door.
	VOC_INVULNERABLE,		// Invulnerability effect.
	VOC_KABOOM1,			// Long explosion (muffled).
	VOC_KABOOM12,			// Very long explosion (muffled).
	VOC_KABOOM15,			// Very long explosion (muffled).
	VOC_SPLASH,				// Water splash
	VOC_KABOOM22,			// Long explosion (sharp).
	VOC_AACANON3,			// AA-Cannon
	VOC_TANYA_DIE,			// Tanya: scream
	VOC_GUN_5F,				// 5 round gun burst (fast).
	VOC_MISSILE_1,			// Missile with high tech effect.
	VOC_MISSILE_2,			// Long missile launch.
	VOC_MISSILE_3,			// Short missile launch.
	VOC_x6,
	VOC_GUN_5R,				// 5 round gun burst (rattles).
	VOC_BEEP,				// Generic beep sound.
	VOC_CLICK,				//	Generic click sound.
	VOC_SILENCER,			// Silencer.
	VOC_CANNON6,			// Long muffled cannon shot.
	VOC_CANNON7,			// Sharp mechanical cannon fire.
	VOC_TORPEDO,			// Torpedo launch.
	VOC_CANNON8,			// Sharp cannon fire.
	VOC_TESLA_POWER_UP,	// Hum charge up.
	VOC_TESLA_ZAP,			// Tesla zap effect.
	VOC_SQUISH,				// Squish effect.
	VOC_SCOLD,				// Scold bleep.
	VOC_RADAR_ON,			// Powering up electronics.
	VOC_RADAR_OFF,			// B movie power down effect.
	VOC_PLACE_BUILDING_DOWN,	// Building slam down sound.
	VOC_KABOOM30,			// Short explosion (HE).
	VOC_KABOOM25,			// Short growling explosion.
	VOC_x7,
	VOC_DOG_HURT,			//	Dog whine.
	VOC_DOG_YES,			// Dog 'yes sir'.
	VOC_CRUMBLE,			// Building crumble.
	VOC_MONEY_UP,			// Rising money tick.
	VOC_MONEY_DOWN,		// Falling money tick.
	VOC_CONSTRUCTION,		// Building construction sound.
	VOC_GAME_CLOSED,		// Long bleep.
	VOC_INCOMING_MESSAGE,	// Soft happy warble.
	VOC_SYS_ERROR,			// Sharp soft warble.
	VOC_OPTIONS_CHANGED,	// Mid range soft warble.
	VOC_GAME_FORMING,		// Long warble.
	VOC_PLAYER_LEFT,		// Chirp sequence.
	VOC_PLAYER_JOINED,	// Reverse chirp sequence.
	VOC_DEPTH_CHARGE,		// Distant explosion sound.
	VOC_CASHTURN,			// Airbrake.

	VOC_TANYA_CHEW,		// Tanya: "Chew on this"
	VOC_TANYA_ROCK,		// Tanya: "Let's rock"
	VOC_TANYA_LAUGH,		// Tanya: "ha ha ha"
	VOC_TANYA_SHAKE,		// Tanya: "Shake it baby"
	VOC_TANYA_CHING,		// Tanya: "Cha Ching"
	VOC_TANYA_GOT,			// Tanya: "That's all you got"
	VOC_TANYA_KISS,		// Tanya: "Kiss it bye bye"
	VOC_TANYA_THERE,		// Tanya: "I'm there"
	VOC_TANYA_GIVE,		// Tanya: "Give it to me"
	VOC_TANYA_YEA,			// Tanya: "Yea?"
	VOC_TANYA_YES,			// Tanya: "Yes sir?"
	VOC_TANYA_WHATS,		// Tanya: "What's up."
	VOC_WALLKILL2,			// Crushing wall sound.
	VOC_x8,
	VOC_TRIPLE_SHOT,		// Three quick shots in succession.
	VOC_SUBSHOW,			// Submarine surfacing.
	VOC_E_AH,				// Einstein "ah"
	VOC_E_OK,				// Einstein "ok"
	VOC_E_YES,				// Einstein "yes"
	VOC_TRIP_MINE,			// mine explosion sound

	VOC_SPY_COMMANDER,	// Spy: "commander?"
	VOC_SPY_YESSIR,		// Spy: "yes sir"
	VOC_SPY_INDEED,		// Spy: "indeed"
	VOC_SPY_ONWAY,			// Spy: "on my way"
	VOC_SPY_KING,			// Spy: "for king and country"
	VOC_MED_REPORTING,	// Medic: "reporting"
	VOC_MED_YESSIR,		// Medic: "yes sir"
	VOC_MED_AFFIRM,		// Medic: "affirmative"
	VOC_MED_MOVEOUT,		// Medic: "movin' out"
	VOC_BEEP_SELECT,		// map selection beep

	VOC_THIEF_YEA,			// Thief: "yea?"

	VOC_ANTDIE,
	VOC_ANTBITE,
	VOC_x9,
	VOC_x10,

	VOC_THIEF_MOVEOUT,	// Thief: "movin' out"
	VOC_THIEF_OKAY,		// Thief: "ok"
	VOC_x11,
	VOC_THIEF_WHAT,		// Thief: "what"
	VOC_THIEF_AFFIRM,		// Thief: "affirmative"

	VOC_STAVCMDR,
	VOC_STAVCRSE,
	VOC_STAVYES,
	VOC_STAVMOV,
	VOC_BUZZY1,
	VOC_RAMBO1,
	VOC_RAMBO2,
	VOC_RAMBO3,

	VOC_MECHYES1,
	VOC_MECHHOWDY1,
	VOC_MECHRISE1,
	VOC_MECHHUH1,
	VOC_MECHHEAR1,
	VOC_MECHLAFF1,
	VOC_MECHBOSS1,
	VOC_MECHYEEHAW1,
	VOC_MECHHOTDIG1,
	VOC_MECHWRENCH1,
	VOC_STBURN1,
	VOC_STCHRGE1,
	VOC_STCRISP1,
	VOC_STDANCE1,
	VOC_STJUICE1,
	VOC_STJUMP1,
	VOC_STLIGHT1,
	VOC_STPOWER1,
	VOC_STSHOCK1,
	VOC_STYES1,

	VOC_CHRONOTANK1,
	VOC_MECH_FIXIT1,
	VOC_MAD_CHARGE,
	VOC_MAD_EXPLODE,
	VOC_SHOCK_TROOP1,

	VOC_BEACON,

	VOC_COUNT,
	VOC_FIRST=0
} VocType;

typedef enum TextPrintType : unsigned short {
	TPF_LASTPOINT		=0x0000,		// Use previous font point value.
	TPF_6POINT			=0x0001,		// Use 6 point font.
	TPF_8POINT			=0x0002,		// Use 8 point font.
	TPF_3POINT			=0x0003,		// Use 3 point font.
	TPF_LED				=0x0004,		// Use LED font.
	TPF_VCR				=0x0005,		// Use VCR font.
	TPF_6PT_GRAD		=0x0006,		// Use 6 point gradient font.
	TPF_MAP				=0x0007,		// Font used for popup help text.
	TPF_METAL12			=0x0008,    // Use 12 point tab font
	TPF_EFNT				=0x0009,		// Use scenario editor font.
	TPF_TYPE				=0x000A,		// Use teletype font
	TPF_SCORE			=0x000B,		// Use score screen font.
	TPF_LASTSHADOW		=0x0000,		// Use previous font palette.
	TPF_NOSHADOW		=0x0010,		// Don't have any shadow.
	TPF_DROPSHADOW		=0x0020,		//	Use a simple drop shadow.
	TPF_FULLSHADOW		=0x0040,		// Use a full outline shadow.
	TPF_LIGHTSHADOW	=0x0080,		// Use engraved drop 'shadow' color.
	TPF_CENTER			=0x0100,		// Center about the X axis.
	TPF_RIGHT			=0x0200,		// Right justify text.
	TPF_MEDIUM_COLOR	=0x1000,		// Use medium color for all text gradient
	TPF_BRIGHT_COLOR	=0x2000,		// Use bright color for all text gradient
	TPF_USE_GRAD_PAL	=0x4000		// Use a gradient palette based on fore color
} TextPrintType;

typedef enum StrategyType : unsigned char {
	STRATEGY_BUILD_POWER,			// Power is low, build more.
	STRATEGY_BUILD_DEFENSE,			// Defense needs boosting.
	STRATEGY_BUILD_INCOME,			// Income is low or in jeopardy, raise it.
	STRATEGY_FIRE_SALE,				// Situation hopeless, sell and attack.
	STRATEGY_BUILD_ENGINEER,		// An engineer is needed.
	STRATEGY_BUILD_OFFENSE,			// Offensive weapons are needed.
	STRATEGY_RAISE_MONEY,			// Money is low, emergency raise cash.
	STRATEGY_RAISE_POWER,			// Money is low, raise power by selling.
	STRATEGY_LOWER_POWER,			// Too much power, sell power plants.
	STRATEGY_ATTACK,					// General charge the enemy attack logic.

	STRATEGY_COUNT,
	STRATEGY_FIRST=STRATEGY_BUILD_POWER
} StrategyType;

/* `TRIGGER.H:40`'s `EventType`, verbatim. */
typedef enum EventType : char  {
	EVENT_NONE=-1,
	EVENT_PLAYER_ENTERED,
	EVENT_CELLFIRST = EVENT_PLAYER_ENTERED,
	EVENT_DISCOVERED,
	EVENT_OBJECTFIRST = EVENT_DISCOVERED,
	EVENT_ATTACKED,
	EVENT_DESTROYED,
	EVENT_ANY,
	EVENT_HOUSE_DISCOVERED,
	EVENT_HOUSEFIRST = EVENT_HOUSE_DISCOVERED,
	EVENT_UNITS_DESTROYED,
	EVENT_BUILDINGS_DESTROYED,
	EVENT_ALL_DESTROYED,
	EVENT_CREDITS,
	EVENT_TIME,
	EVENT_NBUILDINGS_DESTROYED,
	EVENT_NUNITS_DESTROYED,
	EVENT_NOFACTORIES,
	EVENT_EVAC_CIVILIAN,
	EVENT_BUILD,
	EVENT_COUNT,
	EVENT_FIRST=0
} EventType;

typedef enum TEventType : unsigned char {
	TEVENT_NONE,
	TEVENT_PLAYER_ENTERED,					// player enters this square
	TEVENT_SPIED,								// Spied by.
	TEVENT_THIEVED,							// Thieved by (raided or stolen vehicle).
	TEVENT_DISCOVERED,						// player discovers this object
	TEVENT_HOUSE_DISCOVERED,				// House has been discovered.
	TEVENT_ATTACKED,							// player attacks this object
	TEVENT_DESTROYED,							// player destroys this object
	TEVENT_ANY,									// Any object event will cause the trigger.
	TEVENT_UNITS_DESTROYED,					// all house's units destroyed
	TEVENT_BUILDINGS_DESTROYED,			// all house's buildings destroyed
	TEVENT_ALL_DESTROYED,					// all house's units & buildings destroyed
	TEVENT_CREDITS,							// house reaches this many credits
	TEVENT_TIME,								// Scenario elapsed time from start.
	TEVENT_MISSION_TIMER_EXPIRED,			// Pre expired mission timer.
	TEVENT_NBUILDINGS_DESTROYED,			// Number of buildings destroyed.
	TEVENT_NUNITS_DESTROYED,				// Number of units destroyed.
	TEVENT_NOFACTORIES,						// No factories left.
	TEVENT_EVAC_CIVILIAN,					// Civilian has been evacuated.
	TEVENT_BUILD,								// Specified building has been built.
	TEVENT_BUILD_UNIT,						// Specified unit has been built.
	TEVENT_BUILD_INFANTRY,					// Specified infantry has been built.
	TEVENT_BUILD_AIRCRAFT,					// Specified aircraft has been built.
	TEVENT_LEAVES_MAP,						// Specified team member leaves map.
	TEVENT_ENTERS_ZONE,						// Enters same zone as waypoint 'x'.
	TEVENT_CROSS_HORIZONTAL,				// Crosses horizontal trigger line.
	TEVENT_CROSS_VERTICAL,					// Crosses vertical trigger line.
	TEVENT_GLOBAL_SET,						// If specified global has been set.
	TEVENT_GLOBAL_CLEAR,						// If specified global has been cleared.
	TEVENT_FAKES_DESTROYED,					// If all fake structures are gone.
	TEVENT_LOW_POWER,							// When power drops below 100%.
	TEVENT_ALL_BRIDGES_DESTROYED,			// All bridges destroyed.
	TEVENT_BUILDING_EXISTS,					// Check for building existing.

	TEVENT_COUNT,
	TEVENT_FIRST=0
} TEventType;


/* Postfix increment/decrement for the shipped enums (`DEFINES.H` spells
** these beside each enumeration; the live bodies loop with them). */
inline HousesType & operator ++ (HousesType & value, int) { value = (HousesType)((int)value + 1); return(value); }
inline StructType & operator ++ (StructType & value, int) { value = (StructType)((int)value + 1); return(value); }
inline UnitType & operator ++ (UnitType & value, int) { value = (UnitType)((int)value + 1); return(value); }
inline InfantryType & operator ++ (InfantryType & value, int) { value = (InfantryType)((int)value + 1); return(value); }
inline AircraftType & operator ++ (AircraftType & value, int) { value = (AircraftType)((int)value + 1); return(value); }
inline ZoneType & operator ++ (ZoneType & value, int) { value = (ZoneType)((int)value + 1); return(value); }
inline UrgencyType & operator ++ (UrgencyType & value, int) { value = (UrgencyType)((int)value + 1); return(value); }
inline FacingType & operator ++ (FacingType & value, int) { value = (FacingType)((int)value + 1); return(value); }
inline FacingType & operator -- (FacingType & value, int) { value = (FacingType)((int)value - 1); return(value); }
inline UrgencyType & operator -- (UrgencyType & value, int) { value = (UrgencyType)((int)value - 1); return(value); }
inline StrategyType & operator ++ (StrategyType & value, int) { value = (StrategyType)((int)value + 1); return(value); }
inline DiffType & operator ++ (DiffType & value, int) { value = (DiffType)((int)value + 1); return(value); }
inline VesselType & operator ++ (VesselType & value, int) { value = (VesselType)((int)value + 1); return(value); }
inline SpecialWeaponType & operator ++ (SpecialWeaponType & value, int) { value = (SpecialWeaponType)((int)value + 1); return(value); }


/* `NOINIT.H`'s tag type, verbatim shape. */
class NoInitClass {
	public:
		NoInitClass(void) {};
};

/* `PIPE.H`/`STRAW.H` stream tags the shipped header spells. */
class Pipe;
class Straw;

/* `FIXED.H:81`, narrowed to the reached surface: 16.16 fixed point with
** the shipped constructors, conversions and comparisons. */
class fixed {
	static const unsigned int PRECISION = 1 << 16;
	public:
		fixed(void) { Data.Raw = 0; }
		fixed(fixed const & rvalue) { Data.Raw = rvalue.Data.Raw; }
		fixed(int numerator, int denominator) { Data.Raw = denominator == 0 ? 0U : (unsigned int)(((unsigned long long)(unsigned int)numerator << 16) / (unsigned int)denominator); }
		fixed(int value) { Data.Composite.Fraction = 0U; Data.Composite.Whole = (unsigned short)value; }
		fixed(unsigned int value) { Data.Composite.Fraction = 0U; Data.Composite.Whole = (unsigned short)value; }
		fixed(float value) { value += 1.0f/(PRECISION<<1); Data.Composite.Fraction = (unsigned short)((value - (unsigned short)value) * PRECISION); Data.Composite.Whole = (unsigned short)value; }
		fixed(double value) { float v = (float)value; v += 1.0f/(PRECISION<<1); Data.Composite.Fraction = (unsigned short)((v - (unsigned short)v) * PRECISION); Data.Composite.Whole = (unsigned short)v; }
		operator unsigned (void) const { return(unsigned)(((unsigned long long)Data.Raw+(PRECISION>>1)) / PRECISION); }
		fixed & operator *= (fixed const & rvalue) { Data.Raw = (unsigned int)(((unsigned long long)Data.Raw * rvalue.Data.Raw) / PRECISION); return(*this); }
		fixed & operator *= (int rvalue) { Data.Raw *= (unsigned int)rvalue; return(*this); }
		fixed & operator /= (fixed const & rvalue) { if (rvalue.Data.Raw != 0U && rvalue.Data.Raw != PRECISION) Data.Raw = (unsigned int)((((unsigned long long)Data.Raw * PRECISION)+(PRECISION>>1)) / rvalue.Data.Raw); return(*this); }
		fixed & operator /= (int rvalue) { if (rvalue) Data.Raw /= (unsigned int)rvalue; return(*this); }
		fixed & operator += (fixed const & rvalue) { Data.Raw += rvalue.Data.Raw; return(*this); }
		fixed & operator -= (fixed const & rvalue) { Data.Raw -= rvalue.Data.Raw; return(*this); }
		const fixed operator * (fixed const & rvalue) const { fixed t(*this); t *= rvalue; return(t); }
		const int operator * (int rvalue) const { fixed t(*this); t *= rvalue; return((int)t); }
		const fixed operator / (fixed const & rvalue) const { fixed t(*this); t /= rvalue; return(t); }
		const int operator / (int rvalue) const { fixed t(*this); t /= rvalue; return((int)t); }
		const fixed operator + (fixed const & rvalue) const { fixed t(*this); t += rvalue; return(t); }
		const fixed operator - (fixed const & rvalue) const { fixed t(*this); t -= rvalue; return(t); }
		fixed & operator >>= (unsigned rvalue) { Data.Raw >>= rvalue; return(*this); }
		fixed & operator <<= (unsigned rvalue) { Data.Raw <<= rvalue; return(*this); }
		const fixed operator >> (unsigned rvalue) const { fixed t(*this); t >>= rvalue; return(t); }
		const fixed operator << (unsigned rvalue) const { fixed t(*this); t <<= rvalue; return(t); }
		bool operator == (fixed const & rvalue) const { return(Data.Raw == rvalue.Data.Raw); }
		bool operator != (fixed const & rvalue) const { return(Data.Raw != rvalue.Data.Raw); }
		bool operator < (fixed const & rvalue) const { return(Data.Raw < rvalue.Data.Raw); }
		bool operator > (fixed const & rvalue) const { return(Data.Raw > rvalue.Data.Raw); }
		bool operator <= (fixed const & rvalue) const { return(Data.Raw <= rvalue.Data.Raw); }
		bool operator >= (fixed const & rvalue) const { return(Data.Raw >= rvalue.Data.Raw); }
		bool operator ! (void) const { return(Data.Raw == 0U); }
		bool operator < (int rvalue) const { return(Data.Raw < ((unsigned int)rvalue*PRECISION)); }
		bool operator > (int rvalue) const { return(Data.Raw > ((unsigned int)rvalue*PRECISION)); }
		bool operator <= (int rvalue) const { return(Data.Raw <= ((unsigned int)rvalue*PRECISION)); }
		bool operator >= (int rvalue) const { return(Data.Raw >= ((unsigned int)rvalue*PRECISION)); }
		bool operator == (int rvalue) const { return(Data.Raw == ((unsigned int)rvalue*PRECISION)); }
		bool operator != (int rvalue) const { return(Data.Raw != ((unsigned int)rvalue*PRECISION)); }
		friend const int operator * (int lvalue, fixed const & rvalue) { return(fixed(lvalue) * rvalue); }
		friend const int operator / (int lvalue, fixed const & rvalue) { return(fixed(lvalue) / rvalue); }
		friend const int operator + (int lvalue, fixed const & rvalue) { return(fixed(lvalue) + rvalue); }
		friend const int operator - (int lvalue, fixed const & rvalue) { return(fixed(lvalue) - rvalue); }
		friend bool operator < (unsigned lvalue, fixed const & rvalue) { return(fixed(lvalue) < rvalue); }
		friend bool operator > (unsigned lvalue, fixed const & rvalue) { return(fixed(lvalue) > rvalue); }
		friend bool operator <= (unsigned lvalue, fixed const & rvalue) { return(fixed(lvalue) <= rvalue); }
		friend bool operator >= (unsigned lvalue, fixed const & rvalue) { return(fixed(lvalue) >= rvalue); }
		friend bool operator == (unsigned lvalue, fixed const & rvalue) { return(fixed(lvalue) == rvalue); }
		friend bool operator != (unsigned lvalue, fixed const & rvalue) { return(fixed(lvalue) != rvalue); }
		friend int operator *= (int & lvalue, fixed const & rvalue) { lvalue = lvalue * rvalue; return(lvalue); }
		friend int operator /= (int & lvalue, fixed const & rvalue) { lvalue = lvalue / rvalue; return(lvalue); }
		friend int operator += (int & lvalue, fixed const & rvalue) { lvalue = lvalue + rvalue; return(lvalue); }
		friend int operator -= (int & lvalue, fixed const & rvalue) { lvalue = lvalue - rvalue; return(lvalue); }
		void Round_Up(void) { Data.Raw += (PRECISION-1U); Data.Composite.Fraction = 0U; }
		void Round_Down(void) { Data.Composite.Fraction = 0U; }
		void Round(void) { if (Data.Composite.Fraction >= (PRECISION>>1)) Round_Up(); else Round_Down(); }
		static const fixed _1_2;
		static const fixed _1_3;
		static const fixed _1_4;
		static const fixed _3_4;
		static const fixed _2_3;
		union {
			unsigned int Raw;
			struct { unsigned short Fraction; unsigned short Whole; } Composite;
		} Data;
};

/* `CCPTR.H:45`'s smart pointer, narrowed to a stored pointer. */
template<class T> class CCPtr {
	public:
		CCPtr(void) : Ptr(0) {};
		CCPtr(NoInitClass const & ) : Ptr(0) {};
		CCPtr(T * ptr) : Ptr(ptr) {};
		CCPtr & operator =(T * ptr) { Ptr = ptr; return(*this); };
		CCPtr & operator =(CCPtr const & other) { Ptr = other.Ptr; return(*this); };
		T * operator ->(void) { return(Ptr); };
		T const * operator ->(void) const { return(Ptr); };
		T & operator *(void) { return(*Ptr); };
		T const & operator *(void) const { return(*Ptr); };
		operator T *(void) { return(Ptr); };
		operator T const *(void) const { return(Ptr); };
		bool operator ==(T * ptr) const { return(Ptr == ptr); };
		bool operator !=(T * ptr) const { return(Ptr != ptr); };
		T * Ptr;
};

/* `FTIMER.H`'s frame timer tag and countdown timer, narrowed to the
** stored-delay surface the shipped house bodies spell (assignment,
** comparison to zero, conversion to long). */
class FrameTimerClass {
	public:
		FrameTimerClass(void) {};
		FrameTimerClass(NoInitClass const & ) {};
		static cnc_ulong Get_Frame(void) { return(0); }
};

template<class T> class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0) : DelayTime(set), WasStarted(false) {};
		CDTimerClass(NoInitClass const & ) : DelayTime(0), WasStarted(false) {};
		operator cnc_ulong(void) const { return(DelayTime); };
		CDTimerClass & operator =(cnc_ulong set) { DelayTime = set; return(*this); };
		CDTimerClass & operator =(CDTimerClass const & other) { DelayTime = other.DelayTime; WasStarted = other.WasStarted; return(*this); };
		bool operator ==(cnc_ulong value) const { return(DelayTime == value); };
		bool operator !=(cnc_ulong value) const { return(DelayTime != value); };
		bool operator ==(int value) const { return(DelayTime == (cnc_ulong)value); };
		bool operator !=(int value) const { return(DelayTime != (cnc_ulong)value); };
		cnc_ulong Value(void) const { return(DelayTime); };
		cnc_ulong operator ()(void) const { return(DelayTime); };
		void Set_Delay(cnc_ulong set) { DelayTime = set; };
		cnc_ulong Get_Delay(void) const { return(DelayTime); };
		void Start(void) { WasStarted = true; };
		void Stop(void) {};
		bool Is_Active(void) const { return(WasStarted); };
		bool Was_Started(void) const { return(WasStarted); };
		cnc_ulong DelayTime;
		bool WasStarted;
};

int IRandom(int min, int max);
inline bool Percent_Chance(int percent) { return(IRandom(0, 99) < percent); }
inline fixed Round_Up(fixed const & value) { fixed temp = value; temp.Round_Up(); return(temp); }

/* Forward declarations for every foreign class the shipped header names. */
class HouseClass;
class HouseTypeClass;
class ObjectClass;
class TechnoClass;
class FootClass;
class BuildingClass;
class UnitClass;
class InfantryClass;
class AircraftClass;
class VesselClass;
class AnimClass;
class BulletClass;
class TeamClass;
class TeamTypeClass;
class TriggerClass;
class FactoryClass;
class CellClass;
class MapClass;
class SidebarClass;
class FileClass;
class CCINIClass;
class MonoClass;
class UnitTrackerClass;
class TechnoTypeClass;
class BuildingTypeClass;
class UnitTypeClass;
class InfantryTypeClass;
class AircraftTypeClass;
class VesselTypeClass;
class WeaponTypeClass;
class AnimTypeClass;
class BulletTypeClass;
class OverlayTypeClass;
class ObjectTypeClass;
class AbstractTypeClass;
class AbstractClass;


/* `VORTEX.H:46`'s `ChronalVortexClass`, narrowed to the reached surface. */
class ChronalVortexClass {
	public:
		ChronalVortexClass(void) : Active(0) {};
		bool Is_Active(void) const { return(Active != 0); };
		void Appear(COORDINATE coordinate) { (void)coordinate; Active = 1; };
		void Disappear(void) { Active = 0; };
		void AI(void) {};
		int Active;
};
extern ChronalVortexClass ChronalVortex;

extern cnc_long Frame;

/* `FTIMER.H:43-87`, verbatim bodies against the shipped frame clock. */
class TCountDownTimerClass {
	public:
		TCountDownTimerClass(cnc_long set=0) { Set(set); };
		~TCountDownTimerClass(void) {}
		operator cnc_long(void) const {return Time();};
		void Set(cnc_long set) { Started = Frame; DelayTime = set; };
		void Clear(void) { Started = -1; DelayTime = 0; };
		cnc_long Get_Start(void) const { return(Started); };
		cnc_long Get_Delay(void) const { return(DelayTime); };
		bool Active(void) const { return(Started != -1); };
		int Expired(void) const {return (Time() == 0);};
		cnc_long Time(void) const {
			cnc_long remain = DelayTime - (Frame-Started);
			if (remain < 0) remain = 0;
			return(remain);
		};
		cnc_long Started;
		cnc_long DelayTime;
};

/* `SUPER.H:40-85` (Red Alert), narrowed to the reached surface. */
class SuperClass {
	public:
		SuperClass(NoInitClass const & x) : Control(x) {};
		SuperClass(void) : Control(NoInitClass()) {};
		SuperClass(int recharge, bool powered, VoxType charging=VOX_NONE, VoxType ready=VOX_NONE, VoxType impatient=VOX_NONE, VoxType suspend=VOX_NONE);
		bool Suspend(bool on);
		bool Enable(bool onetime = false, bool player=false, bool quiet=false);
		void Forced_Charge(bool player=false);
		bool AI(bool player=false);
		bool Remove(bool forced=false);
		void Impatient_Click(void) const;
		int Anim_Stage(void) const;
		bool Discharged(bool player);
		bool Is_Ready(void) const {return(IsReady);};
		bool Is_Present(void) const {return(IsPresent);};
		bool Is_One_Time(void) const {return(IsOneTime && IsPresent);};
		bool Is_Powered(void) const {return(IsPowered);};
		int Get_Recharge_Time(void) const { return(RechargeTime); };
		enum { ANIMATION_STAGES=54 };
		unsigned IsPowered:1;
		unsigned IsPresent:1;
		unsigned IsOneTime:1;
		unsigned IsReady:1;
		unsigned IsSuspended:1;
		CDTimerClass<FrameTimerClass> Control;
		int OldStage;
		int SuspendTime;
		VoxType VoxRecharge;
		VoxType VoxCharging;
		VoxType VoxImpatient;
		VoxType VoxSuspend;
		int RechargeTime;
};

/* `CREDITS.H:44-68`, narrowed. */
class CreditClass {
	public:
		CreditClass(void);
		void Update(bool forced=false, bool redraw=false);
		void Graphic_Logic(bool forced=false);
		void AI(bool forced=false, HouseClass *player_ptr = 0, bool logic_only = false);
		cnc_long Credits;
		cnc_long Current;
		unsigned IsToRedraw:1;
		unsigned IsUp:1;
		unsigned IsAudible:1;
	private:
		int Countdown;
};

/* `REGION.H:39`, narrowed to the reached field. */
class RegionClass {
	public:
		RegionClass(void) : Threat(0) {};
		cnc_long Threat;
		void Clear(void) { Threat = 0; };
		void Adjust_Threat(int threat, bool negative);
};

/* `WWFILE.H:54`, de-virtualised to the in-memory stream (the `base_td`
** narrowing): the shipped short-read/short-write contract. */
class FileClass {
	public:
		unsigned char * Data;
		int32_t DataSize;
		int32_t Length;
		int32_t Position;
		FileClass(void) : Data(0), DataSize(0), Length(0), Position(0) {};
		int32_t Read(void * buffer, int32_t size) {
			int32_t avail = Length - Position;
			if (avail < 0) avail = 0;
			if (size > avail) size = avail;
			if (size > 0 && Data) memcpy(buffer, Data + Position, (size_t)size);
			Position += size;
			return(size);
		};
		int32_t Write(void const * buffer, int32_t size) {
			if (!Data || size < 0 || Position < 0) return(0);
			if (Position + size > DataSize) return(0);
			if (size > 0) memcpy(Data + Position, buffer, (size_t)size);
			Position += size;
			if (Position > Length) Length = Position;
			return(size);
		};
};

/* `CCINI.H`'s INI reader, narrowed to the reached surface. */
class CCINIClass {
	public:
		void Clear(void);
		void Clear(char const * section);
		int Get_Owners(char const * section, char const * key, int def);
		void Put_Owners(char const * section, char const * key, int value);
		SourceType Get_SourceType(char const * section, char const * key, SourceType def);
		void Put_SourceType(char const * section, char const * key, SourceType value);
		int Get_Int(char const * section, char const * key, int def);
		bool Get_Bool(char const * section, char const * key, bool def);
		char const * Get_String(char const * section, char const * key, char const * def);
		void Put_Int(char const * section, char const * key, int value);
		void Put_Bool(char const * section, char const * key, bool value);
		void Put_String(char const * section, char const * key, char const * value);
};

/* `MONO.H`'s debug display, narrowed to the one reached call. */
class MonoClass {
	public:
		enum { NORMAL=0, INVERSE=1 };
		void Print(char const * fmt, ...);
		void Printf(char const * fmt, ...);
		void Set_Cursor(int x, int y);
		void Fill_Attrib(int x, int y, int width, int height, int attrib);
		void Clear(void) {}
		void Hide(void) {}
		void Show(void) {}
};

/* `FACING.H:44`, narrowed to the two stored directions and the reached
** conversions. */
class FacingClass {
	public:
		FacingClass(void) : CurrentFacing((DirType)0), DesiredFacing((DirType)0) {};
		FacingClass(DirType dir) {CurrentFacing = DesiredFacing = dir;};
		operator DirType(void) const {return CurrentFacing;};
		DirType Current(void) const {return CurrentFacing;};
		DirType Desired(void) const {return DesiredFacing;};
		int Set_Desired(DirType facing) { DesiredFacing = facing; return(0); };
		int Set_Current(DirType facing) { CurrentFacing = facing; return(0); };
		void Set(DirType facing) { Set_Current(facing); Set_Desired(facing); };
		DirType Get(void) const { return CurrentFacing; }
		int Is_Rotating(void) const {return (DesiredFacing != CurrentFacing);};
		int Difference(void) const {return (signed char)(*((unsigned char*)&DesiredFacing) - *((unsigned char*)&CurrentFacing));};
		int Difference(DirType facing) const {return (signed char)(*((signed char*)&facing) - *((signed char*)&CurrentFacing));};
		int Rotation_Adjust(int rate);
		DirType CurrentFacing;
		DirType DesiredFacing;
};

/* `STAGE.H`'s stage counter, narrowed to its three stored fields. */
class StageClass {
	public:
		StageClass(void) : Stage(0), StageTimer(0), Rate(0) {};
		unsigned short Stage;
		unsigned char StageTimer;
		unsigned char Rate;
};

/* `DO.H`'s per-state control rows, narrowed to opaque storage. */
struct DoInfoStruct {
	int Field[4];
};
struct DoStruct {
	int Field[4];
};
typedef enum AnimControlType : char {
	ANIMCONTROL_NONE=-1,
	ANIMCONTROL_FIRST,
	ANIMCONTROL_COUNT
} AnimControlType;

typedef enum FormationType : unsigned char {
	FORMATION_NONE,
	FORMATION_LINE,
	FORMATION_COLUMN,
	FORMATION_DIAMOND,
	FORMATION_KEG,
	FORMATION_COUNT,
	FORMATION_FIRST=0
} FormationType;

typedef int WAYPOINT;

/* `TEAMTYPE.H`'s mission row (Red Alert). */
class TeamMissionClass {
	public:
		TeamMissionClass(void) : Mission(TMISSION_NONE) {};
		TeamMissionType Mission;
		union {
			FormationType Formation;
			QuarryType Quarry;
			MissionType Mission;
			int Value;
		} Data;
};

class TeamMemberClass {
	public:
		TeamMemberClass(void) : Quantity(0), Class(0) {};
		int Quantity;
		TechnoTypeClass const * Class;
};

/* `ABSTRACT.H:46`, narrowed to the reached fields. `RTTI`/`Id` are the
** recorder's observation of the shipped virtual `What_Am_I` answer. */
class AbstractClass {
	public:
		AbstractClass(void) : Coord(0), IsActive(0), IsRecentlyCreated(0), RTTI(RTTI_NONE), Id(0) {};
		RTTIType What_Am_I(void) const { return(RTTI); };
		virtual HousesType Owner(void) const {return HOUSE_NONE;};
		COORDINATE Coord;
		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;
		unsigned char SaveLoadPadding[8];
		RTTIType RTTI;
		int Id;
};

/* `OBJECT.H:58`, de-virtualised. */
class ObjectClass : public AbstractClass {
	public:
		bool Is_Techno(void) const { return(false); };
	public:
		ObjectClass(void) : Next(0), Trigger(0), Strength(0) {};
		COORDINATE Center_Coord(void) const;
		TARGET As_Target(void) const;
		bool Unlimbo(COORDINATE coord);
		bool Unlimbo(COORDINATE coord, DirType dir);
		static void Detach_This_From_All(TARGET target, bool all);
		bool IsInLimboFlag(void) const { return(IsInLimbo); };
		unsigned IsDown:1;
		unsigned IsToDamage:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
		unsigned IsSelected:1;
		unsigned short IsSelectedMask;
		unsigned IsAnimAttached:1;
		ObjectClass * Next;
		TriggerClass * Trigger;
		short Strength;
		unsigned char SaveLoadPadding[16];
};

/* `MISSION.H:45`, narrowed. */
class MissionClass : public ObjectClass {
	public:
		MissionClass(void) : Mission(MISSION_NONE), SuspendedMission(MISSION_NONE), MissionQueue(MISSION_NONE), Status(0) {};
		void Assign_Mission(MissionType mission);
		MissionType Mission;
		MissionType SuspendedMission;
		MissionType MissionQueue;
		char Status;
		TCountDownTimerClass Timer;
};

/* `RADIO.H:51`, narrowed. */
class RadioClass : public MissionClass {
	public:
		RadioClass(void) : LastMessage((RadioMessageType)0), Radio(0) {};
		RadioMessageType LastMessage;
		RadioClass * Radio;
};

/* `TECHNO.H:51`, de-virtualised and flattened over its Radio/Mission/Object
** bases plus the reached Flasher fields. */
class TechnoClass : public RadioClass {
	public:
		TechnoClass(void) : ArchiveTarget(0), House(0), Cloak((CloakType)0), TarCom(0), SuspendedTarCom(0), Arm(0), Ammo(0), LineCount(0), LineFrame(0), LineMaxFrames(0), PurchasePrice(0), IsDiscoveredByPlayerMask(0), ClassOf(0) {};
		HousesType Owner(void) const;
		TechnoClass * As_Techno(void) const { return((TechnoClass *)this); };
		BuildingClass * As_Building(void) const;
		UnitClass * As_Unit(void) const;
		bool Is_Weapon_Equipped(void) const;
		bool Is_Foot(void) const { return(false); };
		void Mark(MarkType mark);
		int IronCurtainCountDown;
		void Assign_Target(TARGET target);
		int Cost_Of(void) const;
		void Take_Damage(int damage, int distance, WarheadType warhead, TechnoClass * source = 0, bool force = false);
		TechnoTypeClass const & Class_Of(void) const { return(*ClassOf); };
		TechnoTypeClass const * Techno_Type_Class(void) const { return(ClassOf); };
		TechnoClass * Who_Can_Build_Me(bool must_have_frame, bool must_have_power);
		int Transmit_Message(RadioMessageType message, TechnoClass * source);
		int Transmit_Message(RadioMessageType message);
		void Scatter(COORDINATE where, bool force, bool follow);
		int Anti_Air(void) const;
		int Anti_Armor(void) const;
		int Anti_Infantry(void) const;
		bool Exit_Object(TechnoClass * techno);
		short const * Occupy_List(bool standing) const;
		TechnoTypeClass const * ClassOf;
		unsigned IsTickedOff:1;
		unsigned IsCloakable:1;
		unsigned IsLeader:1;
		unsigned IsALoaner:1;
		unsigned IsLocked:1;
		unsigned IsInRecoilState:1;
		unsigned IsTethered:1;
		unsigned IsOwnedByPlayer:1;
		unsigned IsDiscoveredByPlayer:1;
		unsigned IsDiscoveredByComputer:1;
		unsigned IsALemon:1;
		unsigned IsSecondShot:1;
		TARGET ArchiveTarget;
		HouseClass * House;
		CloakType Cloak;
		StageClass CloakingDevice;
		TARGET TarCom;
		TARGET SuspendedTarCom;
		FacingClass PrimaryFacing;
		unsigned char Arm;
		int Ammo;
		int Lines[3][5];
		int LineCount;
		int LineFrame;
		int LineMaxFrames;
		int PurchasePrice;
		unsigned int IsDiscoveredByPlayerMask;
		unsigned FlashCount:7;
		unsigned IsBlushing:1;
		unsigned int FlashCountPerPlayer[HOUSE_COUNT];
		unsigned char SaveLoadPadding[16];
};

/* `FOOT.H:51`, de-virtualised. */
class FootClass : public TechnoClass {
		bool Is_Foot(void) const { return(true); };
	public:
		FootClass(void) : Speed(0), NavCom(0), SuspendedNavCom(0), Team(0), Group(0), Member(0), TryTryAgain(0), HeadToCoord(0) {};
		void Scatter(COORDINATE where, bool force, bool follow);
		unsigned IsInitiated:1;
		unsigned IsNewNavCom:1;
		unsigned IsPlanningToLook:1;
		unsigned IsDeploying:1;
		unsigned IsFiring:1;
		unsigned IsRotating:1;
		unsigned IsDriving:1;
		unsigned IsUnloading:1;
		unsigned char Speed;
		TARGET NavCom;
		TARGET SuspendedNavCom;
		TeamClass * Team;
		unsigned char Group;
		FootClass * Member;
		FacingType Path[CONQUER_PATH_MAX];
		TCountDownTimerClass PathDelay;
		int TryTryAgain;
		TCountDownTimerClass BaseAttackTimer;
		COORDINATE HeadToCoord;
		unsigned char SaveLoadPadding[16];
};

/* `TURRET.H:40` / `DRIVE.H`'s `DriveClass`, narrowed. */
class DriveClass : public FootClass {
	public:
		DriveClass(void) : Class(0), SimLeptonX(0), SimLeptonY(0), Tiberium(0), SpeedAccum(0), TrackNumber(0), TrackIndex(0) {};
		UnitTypeClass const * Class;
		short SimLeptonX;
		short SimLeptonY;
		unsigned char Tiberium;
		unsigned IsHarvesting:1;
		unsigned IsReturning:1;
		unsigned IsTurretLockedDown:1;
		unsigned IsOnShortTrack:1;
		unsigned char SpeedAccum;
		char TrackNumber;
		char TrackIndex;
		CELL MoebiusCell;
		int MoebiusCountDown;
		unsigned IsMoebius:1;
		bool Teleport_To(CELL cell);
};

class TurretClass : public DriveClass {
	public:
		TCountDownTimerClass Reload;
		FacingClass SecondaryFacing;
};

/* `TARCOM.H`'s `TarComClass : TurretClass`, narrowed to no added fields. */
class TarComClass : public TurretClass {
};

/* `UNIT.H:50`, de-virtualised. */
class UnitClass : public TarComClass {
	public:
		UnitClass(void) : Flagged(HOUSE_NONE), TiberiumUnloadRefinery(0) { RTTI = RTTI_UNIT; };
		UnitClass(UnitType type, HousesType house);
		bool Enter_Idle_Mode(void);
		bool Exit_Object(void);
		bool operator==(UnitType type) const;
		void Mark(MarkType mark);
		bool Flag_Attach(HousesType house);
		bool Flag_Remove(void);
		HousesType Flagged;
		TCountDownTimerClass HarvestTimer;
		BuildingClass* TiberiumUnloadRefinery;
		unsigned char SaveLoadPadding[28];
		bool Is_Recruitable(HouseClass const * house) const;
		bool operator!=(UnitType type) const;
};

/* `INFANTRY.H:49`, de-virtualised. */
class InfantryClass : public FootClass {
	public:
		InfantryClass(void) : Class(0), Doing((DoType)0), StopDriverFrame(0), Fear(0) { RTTI = RTTI_INFANTRY; };
		bool operator==(InfantryType type) const;
		InfantryTypeClass const * Class;
		DoType Doing;
		TCountDownTimerClass Comment;
		unsigned IsTechnician:1;
		unsigned IsStoked:1;
		unsigned IsProne:1;
		unsigned IsBoxing:1;
		cnc_long StopDriverFrame;
		unsigned char Fear;
		unsigned char SaveLoadPadding[32];
		bool Is_Recruitable(HouseClass const * house) const;
		void Mark(MarkType mark);
};

/* `AIRCRAFT.H:43`, de-virtualised over Foot plus the reached Fly fields. */
class AircraftClass : public FootClass {
	public:
		AircraftClass(void) : Class(0), Jitter(0), Altitude(0), AttacksRemaining(0), ReinforcementStart(0), SpeedAccum(0), SpeedAdd((MPHType)0) { RTTI = RTTI_AIRCRAFT; };
		bool operator==(AircraftType type) const;
		AircraftTypeClass const * Class;
		FacingClass SecondaryFacing;
		unsigned IsLanding:1;
		unsigned IsTakingOff:1;
		unsigned IsHoming:1;
		unsigned IsHovering:1;
		unsigned char Jitter;
		int Altitude;
		TCountDownTimerClass SightTimer;
		char AttacksRemaining;
		cnc_long ReinforcementStart;
		unsigned SpeedAccum;
		MPHType SpeedAdd;
		unsigned char SaveLoadPadding[28];
};
/* `VESSEL.H:44`'s `VesselClass`, narrowed. */
class VesselClass : public DriveClass {
	public:
		VesselClass(void) : Class(0), Flagged(HOUSE_NONE), PulseCountDown(0) {};
		bool Flag_Attach(HousesType house);
		bool Flag_Remove(void);
		void Mark(MarkType mark);
		bool Is_Recruitable(HouseClass const * house) const;
		void Do_Uncloak(void);
		bool operator==(VesselType type) const;
		bool operator!=(VesselType type) const;
		VesselTypeClass const * Class;
		HousesType Flagged;
		int PulseCountDown;
};


/* `BUILDING.H:55`, de-virtualised. */
class BuildingClass : public TechnoClass {
	public:
		BuildingClass(void) : Class(0), Factory(0), ActLike(HOUSE_NONE), BState((BStateType)0), QueueBState((BStateType)0), WhoLastHurtMe(HOUSE_NONE), WhomToRepay(0), LastStrength(0) { RTTI = RTTI_BUILDING; };
		bool Sell_Back(int flag);
		bool operator==(StructType type) const;
		bool operator!=(StructType type) const;
		void Begin_Mode(BStateType bstate);
		int Spied_By(void) const { return(0); };
		int Anti_Air(void) const;
		int Anti_Armor(void) const;
		int Anti_Infantry(void) const;
		void Mark(MarkType mark);
		int Value(void) const;
		bool Commence(void);
		int Health_Ratio(void) const;
		bool Passes_Proximity_Check(CELL cell);
		void Update_Specials(void);
		void Update_Buildables(void);
		void Wall_Update(void);
		bool Is_Building(void) const { return(true); };
		BuildingTypeClass const * Class;
		FactoryClass * Factory;
		HousesType ActLike;
		unsigned IsReadyToCommence:1;
		unsigned IsRepairing:1;
		unsigned IsWrenchVisible:1;
		unsigned IsGoingToBlow:1;
		unsigned IsSurvivorless:1;
		unsigned IsCharging:1;
		unsigned IsCharged:1;
		unsigned IsCaptured:1;
		unsigned HasFired:1;
		unsigned IsJammed:1;
		TCountDownTimerClass CountDown;
		BStateType BState;
		BStateType QueueBState;
		HousesType WhoLastHurtMe;
		TARGET WhomToRepay;
		int LastStrength;
		TCountDownTimerClass PlacementDelay;
		unsigned char SaveLoadPadding[32];
};

/* `ANIM.H:45`, de-virtualised over Object. */
class AnimClass : public ObjectClass {
	public:
		AnimClass(void) : Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0) { RTTI = RTTI_ANIM; };
		AnimClass(AnimType type, COORDINATE coord);
		void Set_Owner(HousesType house);
		ObjectClass * Object;
		TARGET SortTarget;
		HousesType OwnerHouse;
		char Loops;
		unsigned IsToDelete:1;
		unsigned IsBrandNew:1;
		unsigned IsAlternate:1;
		unsigned IsInvisible:1;
		unsigned VisibleFlags;
		AnimTypeClass const * Class;
		unsigned char Delay;
		unsigned char Accum;
		AnimClass * VirtualAnim;
		unsigned long long KillTime;
		unsigned char SaveLoadPadding[24];
};

/* `BULLET.H:43`, de-virtualised over Object. */
class BulletClass : public ObjectClass {
	public:
		BulletClass(void) : Class(0), Payback(0), Altitude(0), Riser(0), TarCom(0) { RTTI = RTTI_BULLET; };
		BulletClass(BulletType type);
		void Assign_Target(TARGET target);
		BulletTypeClass const * Class;
		TechnoClass * Payback;
		FacingClass PrimaryFacing;
		unsigned IsInaccurate:1;
		unsigned IsToAnimate:1;
		int Altitude;
		signed char Riser;
		TARGET TarCom;
		unsigned IsLocked:1;
		unsigned char SaveLoadPadding[32];
		BulletClass(BulletType id, TARGET target, TechnoClass * payback, int strength, WarheadType warhead, int speed);
};

/* `FACTORY.H:40`, de-virtualised over its Stage fields. */
class FactoryClass {
	public:
		FactoryClass(void) : Balance(0), OriginalBalance(0), Object(0), SpecialItem(0), House(0) {};
		bool Abandon(void);
		bool Completed(void);
		bool Has_Completed(void);
		bool Is_Building(void) const {return(false);};
		bool Set(TechnoTypeClass const & object, HouseClass & house);
		bool Set(int const & type, HouseClass & house);
		bool Start(void);
		bool Suspend(void);
		int Completion(void);
		TechnoClass * Get_Object(void) const;
		int Get_Special_Item(void) const;
		void AI(void);
		void Set(TechnoClass & object);
		bool Is_Blocked(void) {return IsBlocked;};
		void Set_Is_Blocked(bool set) {IsBlocked = set;};
		int Cost_Per_Tick(void);
		void Force_Complete(void);
		unsigned IsActive:1;
		unsigned IsSuspended:1;
		unsigned IsDifferent:1;
		unsigned IsBlocked:1;
		int Balance;
		int OriginalBalance;
		TechnoClass * Object;
		int SpecialItem;
		HouseClass * House;
		unsigned short Stage;
		unsigned char StageTimer;
		unsigned char Rate;
		unsigned char SaveLoadPadding[32];
		int ID;
};

/* `TEAM.H:49`, de-virtualised over Abstract. */
class TeamClass : public AbstractClass {
	public:
		TeamClass(void) : Class(0), House(0), Center(0), ObjectiveCenter(0), MissionTarget(0), Target(0), Total(0), Risk(0), CurrentMission(0), Member(0) { RTTI = RTTI_TEAM; };
		void Remove(UnitClass * unit);
		void Remove(InfantryClass * infantry);
		void Remove(AircraftClass * aircraft);
		void Remove(VesselClass * vessel);
		void Assign_Mission(MissionType mission, TARGET target);
		TeamTypeClass const * Class;
		HouseClass * const House;
		unsigned IsForcedActive:1;
		unsigned IsHasBeen:1;
		unsigned IsFullStrength:1;
		unsigned IsUnderStrength:1;
		unsigned IsReforming:1;
		unsigned IsLagging:1;
		unsigned IsAltered:1;
		unsigned JustAltered:1;
		unsigned IsMoving:1;
		unsigned IsNextMission:1;
		unsigned Suspended:1;
		CELL Center;
		CELL ObjectiveCenter;
		TARGET MissionTarget;
		TARGET Target;
		int Total;
		int Risk;
		TCountDownTimerClass SuspendTimer;
		int CurrentMission;
		TCountDownTimerClass TimeOut;
		FootClass * Member;
		unsigned char SaveLoadPadding[32];
};

class TriggerTypeClass {
	public:
		TriggerTypeClass(void) : House(HOUSE_NONE) {};
		HousesType House;
};

/* `TRIGGER.H:77`'s foreign face: the reached field and the `Spring` the
** house AI fires. */
class TriggerClass {
	public:
		TriggerClass(void) : House(HOUSE_NONE), Event(EVENT_NONE), Action((char)0) {};
		bool Spring(TEventType event=TEVENT_ANY, ObjectClass * object=0, CELL cell=0, bool forced=false);
		TriggerTypeClass const * Class;
		HousesType House;
		EventType Event;
		char Action;
		char Name[20];
};

/* `TYPE.H:232`'s `AbstractTypeClass`, narrowed. */
class AbstractTypeClass {
	public:
		AbstractTypeClass(void) : Name(0), RTTI(RTTI_NONE) {};
		char const * Graphic_Name(void) const { return(""); };
		RTTIType What_Am_I(void) const { return(RTTI); };
		char IniName[9];
		int Name;
		RTTIType RTTI;
};

/* `TYPE.H`'s `ObjectTypeClass`, narrowed. */
class ObjectTypeClass : public AbstractTypeClass {
	public:
		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsFlammable:1;
		unsigned IsSentient:1;
		ArmorType Armor;
		unsigned short MaxStrength;
		void const * ImageData;
		void const * RadarIcon;
		int Get_Ownable(void) const { return(0); };
};

/* `TYPE.H`'s `TechnoTypeClass`, narrowed. */
class TechnoTypeClass : public ObjectTypeClass {
	public:
		bool Who_Can_Build_Me(HousesType house, bool must_have_frame, bool must_have_power) const;
		bool Legal_Placement(CELL cell) const;
		int Cost_Of(void) const { return(Cost); };
		unsigned IsLeader:1;
		unsigned IsScanner:1;
		unsigned IsNominal:1;
		unsigned IsTheater:1;
		unsigned IsTurretEquipped:1;
		unsigned IsTwoShooter:1;
		unsigned IsRepairable:1;
		unsigned IsBuildable:1;
		unsigned IsCrew:1;
		unsigned IsTransporter:1;
		int SightRange;
		int Cost;
		unsigned char Scenario;
		unsigned char Level;
		cnc_long Pre;
		int Risk;
		int Reward;
		MPHType MaxSpeed;
		int MaxAmmo;
		unsigned short Ownable;
		void const * CameoData;
		WeaponType Primary;
		WeaponType Secondary;
		int ID;
		StructType Prerequisite;
		int Get_Ownable(void) const { return(Ownable); };
};

/* `TYPE.H:587`'s `BuildingTypeClass`, narrowed. */
class BuildingTypeClass : public TechnoTypeClass {
	public:
		static StructType From_Name(char const * name);
		static BuildingTypeClass const & As_Reference(StructType type);
		ObjectClass * Create_One_Of(HouseClass * house) const;
		unsigned IsBibbed:1;
		unsigned IsWall:1;
		unsigned IsFactory:1;
		unsigned IsSimpleDamage:1;
		unsigned IsSturdy:1;
		unsigned IsCaptureable:1;
		unsigned IsRegulated:1;
		unsigned IsUnsellable:1;
		RTTIType ToBuild;
		COORDINATE ExitPoint;
		short const *ExitList;
		StructType Type;
		cnc_ulong CanEnter;
		DirType StartFace;
		unsigned Capacity;
		int Power;
		int Drain;
		BSizeType Size;
		AnimControlType Anims[BSTATE_COUNT];
		short const *OccupyList;
		short const *OverlapList;
		void const * BuildupData;
		int Raw_Cost(void) const;
};

/* `TYPE.H`'s `UnitTypeClass`, narrowed. */
class UnitTypeClass : public TechnoTypeClass {
	public:
		static UnitType From_Name(char const * name);
		static UnitTypeClass const & As_Reference(UnitType type);
		ObjectClass * Create_One_Of(HouseClass * house) const;
		unsigned IsCrateGoodie:1;
		unsigned IsPieceOfEight:1;
		unsigned IsCrusher:1;
		unsigned IsToHarvest:1;
		unsigned IsChunkyShape:1;
		unsigned IsRadarEquipped:1;
		unsigned IsFireAnim:1;
		unsigned IsLockTurret:1;
		unsigned IsTracked:1;
		unsigned IsGigundo:1;
		unsigned IsCloakable:1;
		unsigned IsAnimating:1;
		UnitType Type;
		SpeedType Speed;
		unsigned char ROT;
		signed char TurretOffset;
		MissionType Mission;
		AnimType Explosion;
		int MaxSize;
		WeaponTypeClass const * PrimaryWeapon;
};

/* `TYPE.H`'s `InfantryTypeClass`, narrowed. */
class InfantryTypeClass : public TechnoTypeClass {
	public:
		static InfantryType From_Name(char const * name);
		static InfantryTypeClass const & As_Reference(InfantryType type);
		ObjectClass * Create_One_Of(HouseClass * house) const;
		unsigned IsFemale:1;
		unsigned IsCrawling:1;
		unsigned IsCapture:1;
		unsigned IsFraidyCat:1;
		unsigned IsCivilian:1;
		unsigned IsAvoidingTiberium:1;
		InfantryType Type;
		DoInfoStruct DoControls[DO_COUNT];
		char FireLaunch;
		char ProneLaunch;
};

/* `TYPE.H`'s `AircraftTypeClass`, narrowed. */
class AircraftTypeClass : public TechnoTypeClass {
	public:
		static AircraftType From_Name(char const * name);
		static AircraftTypeClass const & As_Reference(AircraftType type);
		ObjectClass * Create_One_Of(HouseClass * house) const;
		unsigned IsFixedWing:1;
		unsigned IsLandable:1;
		unsigned IsRotorEquipped:1;
		unsigned IsRotorCustom:1;
		AircraftType Type;
		unsigned char ROT;
		MissionType Mission;
		int Max_Passengers(void) const { return(0); };
};
/* `TYPE.H:1024`'s `VesselTypeClass`, narrowed. */
class VesselTypeClass : public TechnoTypeClass {
	public:
		static VesselType From_Name(char const * name);
		static VesselTypeClass const & As_Reference(VesselType type);
		ObjectClass * Create_One_Of(HouseClass * house) const;
		unsigned IsPieceOfEight:1;
		VesselType Type;
		signed char TurretOffset;
		MissionType Mission;
};


/* `TYPE.H`'s `AnimTypeClass`, narrowed. */
class AnimTypeClass : public ObjectTypeClass {
	public:
		AnimType Type;
};

/* `TYPE.H`'s `BulletTypeClass`, narrowed. */
class BulletTypeClass : public ObjectTypeClass {
	public:
		BulletType Type;
};

/* `TYPE.H:1832`'s `OverlayTypeClass`, narrowed. */
class OverlayTypeClass : public ObjectTypeClass {
	public:
		static OverlayType From_Name(char const * name);
		static OverlayTypeClass const & As_Reference(OverlayType type);
		unsigned IsWall:1;
		OverlayType Type;
		int FullName;
		LandType Land;
		int DamageLevels;
		int DamagePoints;
};

/* `TYPE.H:137`'s `HouseTypeClass`, narrowed. */
class HouseTypeClass {
	public:
		char const * Name(void) const { return(IniName ? IniName : ""); };
		static HousesType From_Name(char const * name);
		static HouseTypeClass const & As_Reference(HousesType house);
		HousesType House;
		char const *IniName;
		int FullName;
		char Suffix[4];
		unsigned Lemon;
		unsigned char Color;
		unsigned char BrightColor;
		unsigned char const * RemapTable;
		PlayerColorType RemapColor;
		char Prefix;
		fixed FirepowerBias;
		fixed GroundspeedBias;
		fixed AirspeedBias;
		fixed ArmorBias;
		fixed ROFBias;
		fixed CostBias;
		fixed BuildSpeedBias;
};

/* `TEAMTYPE.H:81`, narrowed. */
class TeamTypeClass : public AbstractTypeClass {
	public:
		static TeamTypeClass *As_Pointer(char *name);
		static TeamTypeClass const * Suggested_New_Team(HouseClass * house, cnc_ulong ascan, cnc_ulong uscan, cnc_ulong iscan, cnc_ulong vscan, bool alertcheck);
		TeamClass * Create_One_Of(void) const;
		void Destroy_All_Of(void) const;
		unsigned IsActive:1;
		unsigned IsRoundAbout:1;
		unsigned IsLearning:1;
		unsigned IsSuicide:1;
		unsigned IsAutocreate:1;
		unsigned IsMercenary:1;
		unsigned IsPrebuilt:1;
		unsigned IsReinforcable:1;
		unsigned IsTransient:1;
		int RecruitPriority;
		unsigned char InitNum;
		unsigned char MaxAllowed;
		unsigned char Fear;
		HousesType House;
		int MissionCount;
		TeamMissionClass MissionList[MAX_TEAM_MISSIONS];
		TeamMemberClass Members[MAX_TEAM_CLASSCOUNT];
		WAYPOINT Origin;
		unsigned char ClassCount;
		TechnoTypeClass const * Class[MAX_TEAM_CLASSCOUNT];
		unsigned char DesiredNum[MAX_TEAM_CLASSCOUNT];
		unsigned char SaveLoadPadding[32];
};

/* `UTRACKER.H`'s `UnitTrackerClass`, narrowed to the reached surface. */
class UnitTrackerClass {
	public:
		UnitTrackerClass(void) : UnitTotals(0), UnitCount(0), InNetworkFormat(0) {};
		UnitTrackerClass(int count) : UnitTotals(0), UnitCount(count), InNetworkFormat(0) {};
		void Increment_Unit_Total(int id);
		void Increment_Captured_Unit_Total(int id);
		cnc_long *UnitTotals;
		int UnitCount;
		int InNetworkFormat;
};

/* `VECTOR.H:125`'s `DynamicVectorClass<T>`, narrowed to the reached
** surface: a fixed 1024-slot inline array (the shipped vector grows). */
template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ActiveCount(0) {};
		int Add(T const & object) {
			if (ActiveCount >= 1024) return(-1);
			Items[ActiveCount] = object;
			return(ActiveCount++);
		};
		int Count(void) const { return(ActiveCount); };
		void Clear(void) { ActiveCount = 0; };
		void Free_All(void) { ActiveCount = 0; };
		T & Ptr(int index) { return(Items[index]); };
		T const & Ptr(int index) const { return(Items[index]); };
		T * Raw_Ptr(int index) { return(&Items[index]); };
		T const * Raw_Ptr(int index) const { return(&Items[index]); };
		int ID(void const * object) const {
			for (int i = 0; i < ActiveCount; i++) if ((void const *)&Items[i] == object) return(i);
			return(-1);
		};
		T * Allocate(void) {
			if (ActiveCount >= 1024) return(0);
			void * mem = malloc(sizeof(typename std::remove_pointer<T>::type));
			Items[ActiveCount] = (T)mem;
			ActiveCount++;
			return((T *)mem);
		};
		void Free(T object) {
			for (int i = 0; i < ActiveCount; i++) if (Items[i] == object) { Items[i] = Items[ActiveCount - 1]; ActiveCount--; return; }
		};
		void Delete(int index) { if (index >= 0 && index < ActiveCount) { for (int i = index; i + 1 < ActiveCount; i++) Items[i] = Items[i+1]; ActiveCount--; } };
		void Delete(T const & object) { for (int i = 0; i < ActiveCount; i++) if (Items[i] == object) { Delete(i); return; } };
		T & operator[](int index) { return(Items[index]); };
		T const & operator[](int index) const { return(Items[index]); };
	private:
		T Items[1024];
		int ActiveCount;
};

/* `HEAP.H`'s `TFixedIHeapClass<T>`, narrowed to the reached surface. */
template<class T> class TFixedIHeapClass {
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {};
		T * Alloc(void) {
			if (ActiveCount >= 64) return(0);
			T * slot = (T *)(Storage + ActiveCount * sizeof(T));
			ActiveCount++;
			return(slot);
		};
		void Free(T * ptr) { (void)ptr; };
		int Count(void) const { return(ActiveCount); };
		void Clear(void) { ActiveCount = 0; };
		void Set_Heap(int size) { (void)size; };
		int Save(Pipe & file) const;
		int Load(Straw & file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
		void Free_All(void) { ActiveCount = 0; };
		T * Ptr(int index) { return((T *)(Storage + index * sizeof(T))); };
		T const * Ptr(int index) const { return((T const *)(Storage + index * sizeof(T))); };
	private:
		unsigned char Storage[64 * 64];
		int ActiveCount;
};

/* `SIDEBAR.H:42`'s `SidebarClass`, narrowed; `MapClass` derives from it in
** the shipped tree, which is how `Map.SidebarClass::Column` is spelled. */
class SidebarClass {
	public:
		SidebarClass(void) : SideX(0), SideY(0), SideBarWidth(0), SideWidth(0), SideHeight(0), TopHeight(0), MaxVisible(0), ButtonOneWidth(0), ButtonTwoWidth(0), ButtonThreeWidth(0), ButtonHeight(0), IsSidebarActive(0), IsToRedraw(0), IsRepairActive(0), IsUpgradeActive(0), IsDemolishActive(0) {
			Column[0].IsToRedraw = 0;
			Column[1].IsToRedraw = 0;
		};
		struct SidebarColumn {
			void Flag_To_Redraw(void) { IsToRedraw = 1; };
			unsigned IsToRedraw:1;
		};
		int SideX;
		int SideY;
		int SideBarWidth;
		int SideWidth;
		int SideHeight;
		int TopHeight;
		int MaxVisible;
		int ButtonOneWidth;
		int ButtonTwoWidth;
		int ButtonThreeWidth;
		int ButtonHeight;
		SidebarColumn Column[COLUMNS];
		unsigned IsSidebarActive:1;
		unsigned IsToRedraw:1;
		unsigned IsRepairActive:1;
		unsigned IsUpgradeActive:1;
		unsigned IsDemolishActive:1;
};

/* `CELL.H:46`, narrowed to the reached fields and methods. */
class CellClass {
	public:
		CellClass(void) : TType((TemplateType)0), TIcon(0), Overlay((OverlayType)0), OverlayData(0), Smudge((SmudgeType)0), SmudgeData(0), Owner(HOUSE_NONE), InfType(HOUSE_NONE), OccupierPtr(0), IsMappedByPlayerMask(0), IsVisibleByPlayerMask(0), Land((LandType)0), OverrideLand((LandType)0), CTFFlag(0) {
			Overlapper[0] = 0; Overlapper[1] = 0; Overlapper[2] = 0;
			Flag.Occupy.Center = 0; Flag.Occupy.NW = 0; Flag.Occupy.NE = 0; Flag.Occupy.SW = 0; Flag.Occupy.SE = 0; Flag.Occupy.Vehicle = 0; Flag.Occupy.Monolith = 0; Flag.Occupy.Building = 0;
		};
		bool Is_Spot_Free(int spot_index) const {return (!(Flag.Composite & (1 << spot_index))); };
		bool Flag_Place(HousesType house);
		bool Flag_Remove(void);
		void Flag_Update(void);
		void Flag_Create(void);
		void Flag_Destroy(void);
		TechnoClass * Cell_Techno(void) const;
		BuildingClass * Cell_Building(void) const;
		void Wall_Update(void);
		CellClass * Adjacent_Cell(FacingType facing);
		void Redraw_Objects(void);
		void Recalc_Attributes(void);
		unsigned IsPlot:1;
		unsigned IsCursorHere:1;
		unsigned IsMapped:1;
		unsigned IsVisible:1;
		unsigned IsTrigger:1;
		unsigned IsWaypoint:1;
		unsigned IsRadarCursor:1;
		unsigned IsFlagged:1;
		TemplateType TType;
		unsigned char TIcon;
		OverlayType Overlay;
		unsigned char OverlayData;
		SmudgeType Smudge;
		unsigned char SmudgeData;
		HousesType Owner;
		HousesType InfType;
		ObjectClass *OccupierPtr;
		ObjectClass *Overlapper[3];
		unsigned int IsMappedByPlayerMask;
		unsigned int IsVisibleByPlayerMask;
		union {
			struct {
				unsigned Center:1;
				unsigned NW:1;
				unsigned NE:1;
				unsigned SW:1;
				unsigned SE:1;
				unsigned Vehicle:1;
				unsigned Monolith:1;
				unsigned Building:1;
			} Occupy;
			unsigned char Composite;
		} Flag;
		LandType Land;
		LandType OverrideLand;
		AnimClass* CTFFlag;
		unsigned char SaveLoadPadding[28];
		MoveType Zones[MZONE_COUNT];
		TechnoClass * Cell_Techno(int x, int y) const;
};

/* `MAP.H:43`'s `MapClass`, de-virtualised over `SidebarClass` and narrowed
** to the reached surface. */
class MapClass : public SidebarClass {
	public:
		MapClass(void) : MapCellX(0), MapCellY(0), MapCellWidth(0), MapCellHeight(0), TotalValue(0), XSize(0), YSize(0), Size(0), TiberiumGrowthCount(0), TiberiumSpreadCount(0), TiberiumScan(0), PendingObjectPtr(0), PendingObject(0), PendingHouse(HOUSE_NONE), IsTargettingMode(SPC_NONE), IsSellMode(0) {
			for (int i = 0; i < 4096; i++) Cells[i] = CellClass();
		};
		CellClass & operator[](CELL cell) { return(Cells[(unsigned short)cell]); };
		CellClass const & operator[](CELL cell) const { return(Cells[(unsigned short)cell]); };
		CellClass & operator[](int cell) { return(Cells[cell]); };
		CellClass const & operator[](int cell) const { return(Cells[cell]); };
		int Add(TechnoClass * techno, CELL cell, bool head);
		int Add(TechnoClass * techno, COORDINATE coord, bool head);
		bool In_Radar(void) const;
		bool In_Radar(CELL cell) const;
		bool In_Radar(COORDINATE coord) const;
		void Flag_To_Redraw(bool redraw = true);
		void Recalc(void);
		bool Radar_Activate(int houseid);
		void Add(RTTIType type, int id);
		void Set_Cursor_Shape(int shape);
		void Set_Cursor_Shape(short const * list);
		void Set_Cursor_Pos(COORDINATE coord);
		bool Is_Radar_Active(void) const;
		bool Is_Radar_Existing(void) const;
		bool Is_Radar_Activating(void) const;
		void Sell_Mode_Control(int mode);
		void Repair_Mode_Control(int mode);
		void Factory_Link(int factory, RTTIType type, int id);
		void Abandon_Production(RTTIType type, int factory);
		void Flag_Cell(CELL cell);
		COORDINATE Nearby_Location(COORDINATE coord, bool force);
		COORDINATE Nearby_Location(CELL cell);
		bool Passes_Proximity_Check(TechnoTypeClass const * type, HousesType house, short const * list, CELL cell);
		bool Legal_Placement(COORDINATE coord, TechnoTypeClass const * type);
		void Recalculate_Placement_Distances(void);
		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		cnc_long TotalValue;
		int XSize;
		int YSize;
		int Size;
		CELL TiberiumGrowth[50];
		int TiberiumGrowthCount;
		CELL TiberiumSpread[50];
		int TiberiumSpreadCount;
		CELL TiberiumScan;
		unsigned IsForwardScan:1;
		TechnoClass * PendingObjectPtr;
		TechnoTypeClass const * PendingObject;
		HousesType PendingHouse;
		SpecialWeaponType IsTargettingMode;
		unsigned IsSellMode:1;
		unsigned char FadingLight[256];
		CellClass Cells[4096];
		unsigned char SaveLoadPadding[1024];
		int TacPixelX;
		int TacPixelY;
		void Zone_Reset(int flags);
		void Sight_From(CELL cell, int range, HouseClass * house, bool safemargin);
		void Set_Jammed(HouseClass * house, bool jammed);
		void Radar_Pixel(CELL cell);
		void Flash_Power(void);
		void Flash_Money(void);
		void All_To_Look(HouseClass * house);
		void Activate_Pulse(void);
		void Shroud_The_Map(HouseClass * house);
		COORDINATE Nearby_Location(CELL cell, SpeedType speed, MoveType zones, MZoneType mzone);
		COORDINATE Nearby_Location(CELL cell, SpeedType speed, int zones, MZoneType mzone, bool force);
};

/* `RULES.H:39`'s `DifficultyClass`, verbatim fields. */
class DifficultyClass {
	public:
		DifficultyClass(void) : FirepowerBias(0), GroundspeedBias(0), AirspeedBias(0), ArmorBias(0), ROFBias(0), CostBias(0), BuildSpeedBias(0), RepairDelay(0), BuildDelay(0), IsBuildSlowdown(0), IsWallDestroyer(0), IsContentScan(0) {};
		fixed FirepowerBias;
		fixed GroundspeedBias;
		fixed AirspeedBias;
		fixed ArmorBias;
		fixed ROFBias;
		fixed CostBias;
		fixed BuildSpeedBias;
		fixed RepairDelay;
		fixed BuildDelay;
		unsigned IsBuildSlowdown:1;
		unsigned IsWallDestroyer:1;
		unsigned IsContentScan:1;
};

/* `RULES.H:60`'s `RulesClass`, narrowed to the fields the house AI reads. */
class RulesClass {
	public:
		RulesClass(void) : BaseSizeAdd(0), PowerSurplus(0), AttackInterval(0), PowerEmergencyFraction(0), RefineryLimit(0), RefineryRatio(0), BarracksLimit(0), BarracksRatio(0), WarLimit(0), WarRatio(0), DefenseLimit(0), DefenseRatio(0), AALimit(0), AARatio(0), TeslaLimit(0), TeslaRatio(0), HelipadLimit(0), HelipadRatio(0), AirstripLimit(0), AirstripRatio(0), MaxIQ(0), IQProduction(0), IQAircraft(0), IQHarvester(0), InfantryReserve(0), InfantryBaseMult(0), IsComputerParanoid(false), AllowSuperWeapons(false) {};
		int BaseSizeAdd;
		int PowerSurplus;
		fixed AttackInterval;
		fixed PowerEmergencyFraction;
		int RefineryLimit;
		fixed RefineryRatio;
		int BarracksLimit;
		fixed BarracksRatio;
		int WarLimit;
		fixed WarRatio;
		int DefenseLimit;
		fixed DefenseRatio;
		int AALimit;
		fixed AARatio;
		int TeslaLimit;
		fixed TeslaRatio;
		int HelipadLimit;
		fixed HelipadRatio;
		int AirstripLimit;
		fixed AirstripRatio;
		int MaxIQ;
		int IQProduction;
		int IQAircraft;
		int IQHarvester;
		int InfantryReserve;
		int InfantryBaseMult;
		bool IsComputerParanoid;
		bool AllowSuperWeapons;
				fixed AttackDelay;
		fixed TurboBoost;
		int BadgerBombCount;
		int BuildingMax;
		int InfantryMax;
		int UnitMax;
		int VesselMax;
		fixed ChronoDuration;
		int ChronoTechLevel;
		fixed ChronoTime;
		int GPSTechLevel;
		fixed GPSTime;
		fixed IronCurtainDuration;
		fixed IronCurtainTime;
		fixed NukeTime;
		fixed ParaBombTime;
		int ParaBombTechLevel;
		fixed ParaInfantryTime;
		int ParaInfantryTechLevel;
		fixed SonarTime;
		fixed SpyTime;
		int SpyPlaneTechLevel;
		fixed GameSpeedBias;
		fixed VortexChance;
		fixed QuakeChance;
		fixed SavourDelay;
		fixed AutocreateTime;
		int MessageDelay;
		int DamageDelay;
		int SpeakDelay;
		int TeamDelay;
		int ConditionYellow;
		int RefundPercent;
		bool IsAllyReveal;
		int IQSuperWeapons;
DifficultyClass Diff[DIFF_COUNT];
};

/* `SESSION.H`'s score row (Red Alert), narrowed. */
typedef struct {
	char Name[MPLAYER_NAME_MAX];
	int Wins;
	int Kills[MAX_MULTI_GAMES];
	int Color;
} MPlayerScoreType;

class MessagesClass {
	public:
		void Add_Message(char const * message, int color, int flags, int duration, int x, int y);
		void Add_Message(char const * player, int id, char const * text, int color, int flags, int duration);
};

class SessionPlayerClass {
	public:
		SessionPlayerClass(void) : ID(HOUSE_NONE) {};
		HousesType ID;
		char Name[MPLAYER_NAME_MAX];
		struct { HousesType ID; } Player;
};

/* `SESSION.H`'s `SessionClass`, narrowed to the reached fields. */
class SessionClass {
	public:
		SessionClass(void) : Type(GAME_NORMAL), ColorIdx(PCOLOR_NONE), ObiWan(0), MaxPlayers(0), NumPlayers(0), NumScores(0), Winner(0), CurGame(0) {};
		GameType Type;
		PlayerColorType ColorIdx;
		int ObiWan;
		int MaxPlayers;
		int NumPlayers;
		int NumScores;
		int Winner;
		int CurGame;
		MPlayerScoreType Score[MAX_MULTI_NAMES];
		DynamicVectorClass<SessionPlayerClass *> Players;
		MessagesClass Messages;
};

/* `SCENARIO.H`'s `ScenarioClass`, narrowed to the reached fields. */
class ScenarioClass {
	public:
		ScenarioClass(void) : Scenario(0), CDifficulty(DIFF_NORMAL), IsNoSpyPlane(0) {};
		void Do_BW_Fade(void);
		cnc_long Scenario;
		DiffType CDifficulty;
		unsigned IsNoSpyPlane:1;
		bool GlobalFlags[30];
		CDTimerClass<FrameTimerClass> AutoSonarTimer;
		CELL Waypoint[WAYPT_COUNT];
};

class KeyboardClass {
	public:
		KeyboardClass(void) : MouseQX(0), MouseQY(0) {};
		int MouseQX;
		int MouseQY;
};
extern KeyboardClass * Keyboard;
extern bool TimeQuake;
extern bool NewUnitsEnabled;
extern bool OverrideNewUnitsEnabled;
extern fixed ChronoTankDuration;
extern bool RunningAsDLL;
extern DynamicVectorClass<ObjectClass *> CurrentObject;
struct ColorRemapStub { unsigned char const * RemapTable; };
extern ColorRemapStub ColorRemaps[PCOLOR_COUNT];
extern char const * const QuarryName[QUARRY_COUNT];
void Detach_This_From_All(TARGET target, bool all);
TriggerClass * As_Trigger(TARGET target);
ObjectClass * As_Object(TARGET target);
bool Is_Target_Trigger(TARGET target);
void Do_Reinforcements(TeamTypeClass const * teamtype);
extern MapClass Map;
extern DynamicVectorClass<HouseClass *> Houses;
extern HouseClass * PlayerPtr;
extern unsigned BuildLevel;
extern int ScenarioInit;
extern RulesClass Rule;
extern SessionClass Session;
extern ScenarioClass Scen;
extern DynamicVectorClass<TeamClass *> Teams;
extern DynamicVectorClass<TriggerClass *> Triggers;
extern DynamicVectorClass<BuildingClass *> Buildings;
extern DynamicVectorClass<UnitClass *> Units;
extern DynamicVectorClass<InfantryClass *> Infantry;
extern DynamicVectorClass<AircraftClass *> Aircraft;
extern DynamicVectorClass<VesselClass *> Vessels;
extern GameType GameToPlay;
extern bool Debug_Cheat;
extern bool Debug_Flag;
extern bool IsV107;
extern bool PlayerWins;
extern bool PlayerLoses;
extern int EndCountDown;
extern int AreThingiesEnabled;
extern int MPlayerTColors[MAX_PLAYERS];
extern unsigned char MPlayerID[MAX_PLAYERS];
extern HousesType MPlayerHouses[MAX_PLAYERS];
extern char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
extern char MPlayerName[MPLAYER_NAME_MAX];
extern int MPlayerMax;
extern int MPlayerCount;
extern int MPlayerUnitCount;
extern int MPlayerObiWan;
extern int MPlayerNumScores;
extern int MPlayerWinner;
extern int MPlayerCurGame;
extern DynamicVectorClass<FactoryClass> Factories;
extern DynamicVectorClass<TriggerClass *> HouseTriggers[HOUSE_COUNT];
extern DynamicVectorClass<ObjectClass *> Logic;

extern MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];

class GameOptionsClass {
	public:
		int Normalize_Delay(int delay);
};
extern GameOptionsClass Options;

class SpecialClass {
	public:
		SpecialClass(void) : IsJurassic(0), IsCaptureTheFlag(0), IsVisceroids(0), IsEarlyWin(0) {};
		unsigned IsJurassic:1;
		unsigned IsCaptureTheFlag:1;
		unsigned IsVisceroids:1;
		unsigned IsEarlyWin:1;
		bool ModernBalance;
};
extern SpecialClass Special;

class IPXManagerClass {
	public:
		int Num_Connections(void);
		int Connection_ID(int index);
		void Delete_Connection(int id);
};
extern IPXManagerClass Ipx;

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass HidPage;

extern unsigned char const RemapRed[256];
extern unsigned char const RemapLtBlue[256];
extern unsigned char const RemapGreen[256];
extern unsigned char const RemapGold[256];
extern unsigned char const RemapBlue[256];
extern unsigned char const RemapOrange[256];

class BaseNodeClass {
	public:
		BaseNodeClass(void) : Type(STRUCT_NONE), Coord(0) {};
		StructType Type;
		COORDINATE Coord;
};
class BaseClass {
	public:
		BaseClass(void) : House(HOUSE_NONE) {};
		BaseNodeClass * Next_Buildable(void);
		HousesType House;
};
extern BaseClass Base;

extern MessagesClass Messages;
extern DynamicVectorClass<AnimClass *> Anims;
extern DynamicVectorClass<BulletClass *> Bullets;

extern TFixedIHeapClass<HouseTypeClass> HouseTypes;
extern TFixedIHeapClass<TriggerTypeClass> TriggerTypes;
extern BuildingTypeClass BuildingTypes[STRUCT_COUNT];
extern UnitTypeClass UnitTypes[UNIT_COUNT];
extern InfantryTypeClass InfantryTypes[INFANTRY_COUNT];
extern AircraftTypeClass AircraftTypes[AIRCRAFT_COUNT];
extern VesselTypeClass VesselTypes[VESSEL_COUNT];
extern DynamicVectorClass<TeamTypeClass *> TeamTypes;
extern OverlayTypeClass OverlayTypes[OVERLAY_COUNT];

/* Coordinate helpers (`DEFINES.H` / `MISC.H` inline spellings). */
inline int Coord_X(COORDINATE coord) { return((coord >> 16) & 0xFFFF); };
inline int Coord_Y(COORDINATE coord) { return((coord >> 0) & 0xFFFF); };
inline int Cell_X(CELL cell) { return(((unsigned short)cell) & 0x3F); };
inline int Cell_Y(CELL cell) { return((((unsigned short)cell) >> 6) & 0x3F); };
inline CELL XY_Cell(int x, int y) { return((CELL)(((y & 0x3F) << 6) | (x & 0x3F))); };
inline COORDINATE XY_Coord(int x, int y) { return(((COORDINATE)(x & 0xFFFF) << 16) | (COORDINATE)(y & 0xFFFF)); };
inline COORDINATE Cell_Coord(CELL cell) { return(XY_Coord(Cell_X(cell), Cell_Y(cell))); };
inline CELL Coord_Cell(COORDINATE coord)
{
	uint32_t value = coord;
	return((CELL)(((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)));
}
inline COORDINATE Coord_Move(COORDINATE coord, int x, int y) { return(XY_Coord(Coord_X(coord) + x, Coord_Y(coord) + y)); };
COORDINATE Coord_Scatter(COORDINATE coord, int scatter, bool follow);
inline int Cell_To_Lepton(CELL cell) { return((int)cell); };
int Distance(COORDINATE from, COORDINATE to);
DirType Direction(COORDINATE from, COORDINATE to);
DirType Facing_Dir(int facing);

/* Free-function recorders the shipped bodies spell. */
void Speak(VoxType vox);
void Speak(VoxType vox, HouseClass * house, COORDINATE coord);
void Speak(VoxType vox, HouseClass * house);
char const * Text_String(int string);
TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);
bool Scan_Place_Object(ObjectClass * object, CELL cell);
void Unselect_All(void);
bool Target_Legal(TARGET target);
void On_Achievement_Event(HouseClass * house, char const * event, char const * value);
template<class T> inline T Random_Pick(T low, T high) { (void)high; return(low); }
inline int Random_Pick(int low, int high) { (void)high; return(low); }
TARGET As_Target(CELL cell);
TARGET As_Target(COORDINATE coord);
TechnoClass * As_Techno(TARGET target);
UnitClass * As_Unit(TARGET target);
CELL As_Cell(TARGET target);
void Sound_Effect(int sound);
void Sound_Effect(int sound, COORDINATE coord);
void Validate_Error(char const * name);
int IRandom(int min, int max);
int Normalize_Delay(int delay);
unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal);
int Bound(int value, int low, int high);
COORDINATE Nearby_Location(COORDINATE coord, bool force);
int Explosion_Damage(COORDINATE coord, int damage, HouseClass * source, WarheadType warhead);
int MPlayerID_To_ColorIndex(int id);
void Logic_Switch_Player_Context(HouseClass * house);
void On_Message(char const * text, float x, long long y);
void On_Ping(HouseClass const * house, COORDINATE coord);
void On_Defeated_Message(char const * text, float timeout);
void Recalculate_Placement_Distances(void);
void Sidebar_Glyphx_Add(RTTIType type, int id, HouseClass * house);
void Sidebar_Glyphx_Factory_Link(int factory, RTTIType type, int id, HouseClass * house);
void Sidebar_Glyphx_Abandon_Production(RTTIType type, int factory, HouseClass * house);
bool Create_Air_Reinforcement(HouseClass * house, AircraftType aircraft, int strike, MissionType mission, TARGET target, TARGET dest);
bool Create_Special_Reinforcement(HouseClass * house, TechnoTypeClass const * type, HouseClass * source);
char const * Get_SourceType(SourceType source);
SourceType Source_From_Name(char const * name);
char const * Name_From_Source(SourceType source);
int stricmp(char const * a, char const * b);
int WWGetPrivateProfileInt(char const * section, char const * entry, int def, char * profile);
char * WWGetPrivateProfileString(char const * section, char const * entry, char const * def, char * retbuffer, int retlen, char * profile);
bool WWWritePrivateProfileInt(char const * section, char const * entry, int value, char * profile);
bool WWWritePrivateProfileString(char const * section, char const * entry, char const * string, char * profile);
void Text_Print(char const * string, int x, int y);

#define ARRAY_SIZE(array) (sizeof(array) / sizeof(array[0]))
#define min(a,b) ((a) < (b) ? (a) : (b))
#define max(a,b) ((a) > (b) ? (a) : (b))
#define MIN(a,b) ((a) < (b) ? (a) : (b))
#define MAX(a,b) ((a) > (b) ? (a) : (b))


/* The type-table slots (`TYPE.H`'s `As_Reference` bodies). */
inline BuildingTypeClass const & BuildingTypeClass::As_Reference(StructType type)
{
	return(BuildingTypes[(int)type]);
}
inline UnitTypeClass const & UnitTypeClass::As_Reference(UnitType type)
{
	return(UnitTypes[(int)type]);
}
inline InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType type)
{
	return(InfantryTypes[(int)type]);
}
inline AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType type)
{
	return(AircraftTypes[(int)type]);
}
inline VesselTypeClass const & VesselTypeClass::As_Reference(VesselType type)
{
	return(VesselTypes[type]);
}
inline HouseTypeClass const & HouseTypeClass::As_Reference(HousesType house)
{
	return(*HouseTypes.Ptr(house));
}
inline bool BuildingClass::operator==(StructType type) const { return(Class && Class->Type == type); }
inline bool UnitClass::operator==(UnitType type) const { return(Class && Class->Type == type); }
inline bool InfantryClass::operator==(InfantryType type) const { return(Class && Class->Type == type); }
inline bool AircraftClass::operator==(AircraftType type) const { return(Class && Class->Type == type); }
inline OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType type)
{
	return(OverlayTypes[(int)type]);
}

#endif
