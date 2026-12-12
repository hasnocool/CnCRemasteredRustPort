#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `house.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/HOUSE.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model, plus `SidebarGlyphx.h` and `defines.h`. Measured
// with `tools/measure_units.py --defines shipped TIBERIANDAWN/HOUSE.CPP`:
// **3592 own live lines**, reaching HouseClass plus Building/Unit/Infantry/
// Aircraft/Vessel type classes, Techno/Foot objects, Team/Factory, Cell/Map,
// Sidebar, Trigger, Anim and Bullet. Everything foreign is de-virtualised
// here to the exact members the live bodies use, as recorders: methods answer
// fixed defaults (0 / false / null / HOUSE_NONE) on both sides of the
// differential harness, and fields carry the shipped widths.
//
// The shipped defines the unit's guards read are restored here, verbatim
// from `DEFINES.H`: USE_RA_AI (line 58), CHEAT_KEYS (line 88), NEWMENU
// (lines 70-75, DEMO undefined in the shipped set), BONUS_MISSIONS (65).
#ifndef CELLSTUB_H
#define CELLSTUB_H
#define SORTDRAW
#define FIXIT_CSII 1
#define FIXIT_ANTS 1

#define USE_RA_AI
#define CHEAT_KEYS
#ifndef DEMO
#define NEWMENU
#endif
#define BONUS_MISSIONS

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include <type_traits>
#include <assert.h>

template<class T> inline void swap(T & value1, T & value2) { T temp = value1; value1 = value2; value2 = temp; }

/* `DEFINES.H:1648-1651`, the Win32 widths. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef unsigned short TARGET;
typedef int KeyNumType;
inline CELL Coord_Cell(COORDINATE coord);
inline COORDINATE Cell_Coord(CELL cell);

/* `DEFINES.H` shipped constants the unit's own header and bodies spell. */
#define HOUSE_MAX (HOUSE_COUNT+1)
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
#define TXT_E1 72
#define TXT_TECHNICIAN 306
#define TXT_DEBUG_INFANTRY 0x40a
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
	DIFF_FIRST = 0
} DiffType;

typedef enum ProdFailType : unsigned char {
	PROD_OK,						//	Production request successful.
	PROD_LIMIT,					//	Failed with production capacity limit reached.
	PROD_ILLEGAL,				//	Failed because of illegal request.
	PROD_CANT,					//	Faile because unable to comply (busy or occupied).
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

#ifdef FIXIT_ANTS
	STRUCT_QUEEN,
	STRUCT_LARVA1,
	STRUCT_LARVA2,
#endif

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

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
// CounterStrike II only!
	INFANTRY_SHOCK,			// Shock Trooper
	INFANTRY_MECHANIC,
#endif

	INFANTRY_COUNT,
	INFANTRY_FIRST=0
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
,
	INFANTRY_RA_COUNT = INFANTRY_SHOCK
#endif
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

#ifdef FIXIT_ANTS
	UNIT_ANT1,					// Warrior ant.
	UNIT_ANT2,					// Warrior ant.
	UNIT_ANT3,					// Warrior ant.
#endif

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
// CS II ONLY!
	UNIT_CHRONOTANK,			// Chrono-shifting tank
	UNIT_TESLATANK,			// Tesla-equipped tank
	UNIT_MAD,					// Timequake tank
	UNIT_DEMOTRUCK,			// Jihad truck
#ifdef FIXIT_PHASETRANSPORT	//	checked - ajw 9/28/98
	UNIT_PHASE,					// cloaking APC for special missions
#endif
#endif

	UNIT_COUNT,
	UNIT_FIRST=0
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
,
	UNIT_RA_COUNT = UNIT_CHRONOTANK
#endif
} UnitType;

typedef enum VesselType : char {
	VESSEL_NONE=-1,

	VESSEL_SS,						// Submarine
	VESSEL_DD,						// Medium weapon patrol craft
	VESSEL_CA,						// Heavy weapon patrol craft
	VESSEL_TRANSPORT,				// Unit transporter
	VESSEL_PT,						// Light weapon patrol craft
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
// CS II ONLY
	VESSEL_MISSILESUB,			// Missile-equipped submarine
#endif
#ifdef FIXIT_CARRIER	//	checked - ajw 9/28/98
	VESSEL_CARRIER,
#endif

	VESSEL_COUNT,
	VESSEL_FIRST=0
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
,
	VESSEL_RA_COUNT = VESSEL_MISSILESUB
#endif
} VesselType;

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

	ARMOR_COUNT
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
#ifdef ENGLISH
	VOX_MADTANK_DEPLOYED,			// M.A.D. Tank Deployed
#else
	VOX_none3,
#endif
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
	SOURCE_FIRST=0,

	SOURCE_NORTH=SOURCE_FIRST,	// From north edge.
	SOURCE_EAST,					// From east edge.
	SOURCE_SOUTH,					// From south edge.
	SOURCE_WEST,					// From west edge.
	SOURCE_SHIPPING,				// Shipping lane.
	SOURCE_BEACH,					// Selects beach to land upon.
	SOURCE_AIR,						// Dropped by air (someplace).
	SOURCE_VISIBLE,				// Dropped where player can see.
	SOURCE_ENEMYBASE,				// Dropped at enemy base.
	SOURCE_HOMEBASE,				// Dropped at friendly base.
	SOURCE_OCEAN,					// Enters from ocean map edge.

	SOURCE_COUNT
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

typedef enum FireErrorType : unsigned char {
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
	LAND_ROUGH,		//	Rocky terrain.
	LAND_RIVER,		//	Rocky riverbed.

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
extern TheaterType LastTheater;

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

	SPEED_FOOT=0,					// Bipedal.
	SPEED_TRACK,				// Tracked locomotion.
	SPEED_HARVESTER,			// Harvester speed rating.
	SPEED_WHEEL,				// Balloon tires.
	SPEED_WINGED,				// Lifter's, 'thopters, and rockets.
	SPEED_HOVER,				// Typical hovercraft logic.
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

typedef enum TemplateType : unsigned short {
	TEMPLATE_CLEAR1,
	TEMPLATE_WATER,			// This must be the first non-clear template.
	TEMPLATE_WATER2,
	TEMPLATE_SHORE01,
	TEMPLATE_SHORE02,
	TEMPLATE_SHORE03,
	TEMPLATE_SHORE04,
	TEMPLATE_SHORE05,
	TEMPLATE_SHORE06,
	TEMPLATE_SHORE07,
	TEMPLATE_SHORE08,
	TEMPLATE_SHORE09,
	TEMPLATE_SHORE10,
	TEMPLATE_SHORE11,
	TEMPLATE_SHORE12,
	TEMPLATE_SHORE13,
	TEMPLATE_SHORE14,
	TEMPLATE_SHORE15,
	TEMPLATE_SHORE16,
	TEMPLATE_SHORE17,
	TEMPLATE_SHORE18,
	TEMPLATE_SHORE19,
	TEMPLATE_SHORE20,
	TEMPLATE_SHORE21,
	TEMPLATE_SHORE22,
	TEMPLATE_SHORE23,
	TEMPLATE_SHORE24,
	TEMPLATE_SHORE25,
	TEMPLATE_SHORE26,
	TEMPLATE_SHORE27,
	TEMPLATE_SHORE28,
	TEMPLATE_SHORE29,
	TEMPLATE_SHORE30,
	TEMPLATE_SHORE31,
	TEMPLATE_SHORE32,
	TEMPLATE_SHORE33,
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
	TEMPLATE_SHORECLIFF01,
	TEMPLATE_SHORECLIFF02,
	TEMPLATE_SHORECLIFF03,
	TEMPLATE_SHORECLIFF04,
	TEMPLATE_SHORECLIFF05,
	TEMPLATE_SHORECLIFF06,
	TEMPLATE_SHORECLIFF07,
	TEMPLATE_SHORECLIFF08,
	TEMPLATE_SHORECLIFF09,
	TEMPLATE_SHORECLIFF10,
	TEMPLATE_SHORECLIFF11,
	TEMPLATE_SHORECLIFF12,
	TEMPLATE_SHORECLIFF13,
	TEMPLATE_SHORECLIFF14,
	TEMPLATE_SHORECLIFF15,
	TEMPLATE_SHORECLIFF16,
	TEMPLATE_SHORECLIFF17,
	TEMPLATE_SHORECLIFF18,
	TEMPLATE_SHORECLIFF19,
	TEMPLATE_SHORECLIFF20,
	TEMPLATE_SHORECLIFF21,
	TEMPLATE_SHORECLIFF22,
	TEMPLATE_SHORECLIFF23,
	TEMPLATE_SHORECLIFF24,
	TEMPLATE_SHORECLIFF25,
	TEMPLATE_SHORECLIFF26,
	TEMPLATE_SHORECLIFF27,
	TEMPLATE_SHORECLIFF28,
	TEMPLATE_SHORECLIFF29,
	TEMPLATE_SHORECLIFF30,
	TEMPLATE_SHORECLIFF31,
	TEMPLATE_SHORECLIFF32,
	TEMPLATE_SHORECLIFF33,
	TEMPLATE_SHORECLIFF34,
	TEMPLATE_SHORECLIFF35,
	TEMPLATE_SHORECLIFF36,
	TEMPLATE_SHORECLIFF37,
	TEMPLATE_SHORECLIFF38,
	TEMPLATE_BOULDER1,
	TEMPLATE_BOULDER2,
	TEMPLATE_BOULDER3,
	TEMPLATE_BOULDER4,
	TEMPLATE_BOULDER5,
	TEMPLATE_BOULDER6,
	TEMPLATE_PATCH01,
	TEMPLATE_PATCH02,
	TEMPLATE_PATCH03,
	TEMPLATE_PATCH04,
	TEMPLATE_PATCH07,
	TEMPLATE_PATCH08,
	TEMPLATE_PATCH13,
	TEMPLATE_PATCH14,
	TEMPLATE_PATCH15,
	TEMPLATE_RIVER01,
	TEMPLATE_RIVER02,
	TEMPLATE_RIVER03,
	TEMPLATE_RIVER04,
	TEMPLATE_RIVER05,
	TEMPLATE_RIVER06,
	TEMPLATE_RIVER07,
	TEMPLATE_RIVER08,
	TEMPLATE_RIVER09,
	TEMPLATE_RIVER10,
	TEMPLATE_RIVER11,
	TEMPLATE_RIVER12,
	TEMPLATE_RIVER13,
	TEMPLATE_FALLS1,
	TEMPLATE_FALLS1A,
	TEMPLATE_FALLS2,
	TEMPLATE_FALLS2A,
	TEMPLATE_FORD1,
	TEMPLATE_FORD2,
	TEMPLATE_BRIDGE1,
	TEMPLATE_BRIDGE1D,
	TEMPLATE_BRIDGE2,
	TEMPLATE_BRIDGE2D,
	TEMPLATE_SLOPE01,
	TEMPLATE_SLOPE02,
	TEMPLATE_SLOPE03,
	TEMPLATE_SLOPE04,
	TEMPLATE_SLOPE05,
	TEMPLATE_SLOPE06,
	TEMPLATE_SLOPE07,
	TEMPLATE_SLOPE08,
	TEMPLATE_SLOPE09,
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
	TEMPLATE_ROAD01,
	TEMPLATE_ROAD02,
	TEMPLATE_ROAD03,
	TEMPLATE_ROAD04,
	TEMPLATE_ROAD05,
	TEMPLATE_ROAD06,
	TEMPLATE_ROAD07,
	TEMPLATE_ROAD08,
	TEMPLATE_ROAD09,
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
	TEMPLATE_ROUGH01,
	TEMPLATE_ROUGH02,
	TEMPLATE_ROUGH03,
	TEMPLATE_ROUGH04,
	TEMPLATE_ROUGH05,
	TEMPLATE_ROUGH06,
	TEMPLATE_ROUGH07,
	TEMPLATE_ROUGH08,
	TEMPLATE_ROUGH09,
	TEMPLATE_ROUGH10,
	TEMPLATE_ROUGH11,
	TEMPLATE_ROAD44,
	TEMPLATE_ROAD45,
	TEMPLATE_RIVER14,
	TEMPLATE_RIVER15,
	TEMPLATE_RIVERCLIFF01,
	TEMPLATE_RIVERCLIFF02,
	TEMPLATE_RIVERCLIFF03,
	TEMPLATE_RIVERCLIFF04,
	TEMPLATE_BRIDGE_1A,
	TEMPLATE_BRIDGE_1B,
	TEMPLATE_BRIDGE_1C,
	TEMPLATE_BRIDGE_2A,
	TEMPLATE_BRIDGE_2B,
	TEMPLATE_BRIDGE_2C,
	TEMPLATE_BRIDGE_3A,
	TEMPLATE_BRIDGE_3B,
	TEMPLATE_BRIDGE_3C,
	TEMPLATE_BRIDGE_3D,
	TEMPLATE_BRIDGE_3E,
	TEMPLATE_BRIDGE_3F,
	TEMPLATE_F01,
	TEMPLATE_F02,
	TEMPLATE_F03,
	TEMPLATE_F04,
	TEMPLATE_F05,
	TEMPLATE_F06,

	// Custom interior pieces.
	TEMPLATE_ARRO0001,
	TEMPLATE_ARRO0002,
	TEMPLATE_ARRO0003,
	TEMPLATE_ARRO0004,
	TEMPLATE_ARRO0005,
	TEMPLATE_ARRO0006,
	TEMPLATE_ARRO0007,
	TEMPLATE_ARRO0008,
	TEMPLATE_ARRO0009,
	TEMPLATE_ARRO0010,
	TEMPLATE_ARRO0011,
	TEMPLATE_ARRO0012,
	TEMPLATE_ARRO0013,
	TEMPLATE_ARRO0014,
	TEMPLATE_ARRO0015,
	TEMPLATE_FLOR0001,
	TEMPLATE_FLOR0002,
	TEMPLATE_FLOR0003,
	TEMPLATE_FLOR0004,
	TEMPLATE_FLOR0005,
	TEMPLATE_FLOR0006,
	TEMPLATE_FLOR0007,
	TEMPLATE_GFLR0001,
	TEMPLATE_GFLR0002,
	TEMPLATE_GFLR0003,
	TEMPLATE_GFLR0004,
	TEMPLATE_GFLR0005,
	TEMPLATE_GSTR0001,
	TEMPLATE_GSTR0002,
	TEMPLATE_GSTR0003,
	TEMPLATE_GSTR0004,
	TEMPLATE_GSTR0005,
	TEMPLATE_GSTR0006,
	TEMPLATE_GSTR0007,
	TEMPLATE_GSTR0008,
	TEMPLATE_GSTR0009,
	TEMPLATE_GSTR0010,
	TEMPLATE_GSTR0011,
	TEMPLATE_LWAL0001,
	TEMPLATE_LWAL0002,
	TEMPLATE_LWAL0003,
	TEMPLATE_LWAL0004,
	TEMPLATE_LWAL0005,
	TEMPLATE_LWAL0006,
	TEMPLATE_LWAL0007,
	TEMPLATE_LWAL0008,
	TEMPLATE_LWAL0009,
	TEMPLATE_LWAL0010,
	TEMPLATE_LWAL0011,
	TEMPLATE_LWAL0012,
	TEMPLATE_LWAL0013,
	TEMPLATE_LWAL0014,
	TEMPLATE_LWAL0015,
	TEMPLATE_LWAL0016,
	TEMPLATE_LWAL0017,
	TEMPLATE_LWAL0018,
	TEMPLATE_LWAL0019,
	TEMPLATE_LWAL0020,
	TEMPLATE_LWAL0021,
	TEMPLATE_LWAL0022,
	TEMPLATE_LWAL0023,
	TEMPLATE_LWAL0024,
	TEMPLATE_LWAL0025,
	TEMPLATE_LWAL0026,
	TEMPLATE_LWAL0027,
	TEMPLATE_STRP0001,
	TEMPLATE_STRP0002,
	TEMPLATE_STRP0003,
	TEMPLATE_STRP0004,
	TEMPLATE_STRP0005,
	TEMPLATE_STRP0006,
	TEMPLATE_STRP0007,
	TEMPLATE_STRP0008,
	TEMPLATE_STRP0009,
	TEMPLATE_STRP0010,
	TEMPLATE_STRP0011,
	TEMPLATE_WALL0001,
	TEMPLATE_WALL0002,
	TEMPLATE_WALL0003,
	TEMPLATE_WALL0004,
	TEMPLATE_WALL0005,
	TEMPLATE_WALL0006,
	TEMPLATE_WALL0007,
	TEMPLATE_WALL0008,
	TEMPLATE_WALL0009,
	TEMPLATE_WALL0010,
	TEMPLATE_WALL0011,
	TEMPLATE_WALL0012,
	TEMPLATE_WALL0013,
	TEMPLATE_WALL0014,
	TEMPLATE_WALL0015,
	TEMPLATE_WALL0016,
	TEMPLATE_WALL0017,
	TEMPLATE_WALL0018,
	TEMPLATE_WALL0019,
	TEMPLATE_WALL0020,
	TEMPLATE_WALL0021,
	TEMPLATE_WALL0022,
	TEMPLATE_WALL0023,
	TEMPLATE_WALL0024,
	TEMPLATE_WALL0025,
	TEMPLATE_WALL0026,
	TEMPLATE_WALL0027,
	TEMPLATE_WALL0028,
	TEMPLATE_WALL0029,
	TEMPLATE_WALL0030,
	TEMPLATE_WALL0031,
	TEMPLATE_WALL0032,
	TEMPLATE_WALL0033,
	TEMPLATE_WALL0034,
	TEMPLATE_WALL0035,
	TEMPLATE_WALL0036,
	TEMPLATE_WALL0037,
	TEMPLATE_WALL0038,
	TEMPLATE_WALL0039,
	TEMPLATE_WALL0040,
	TEMPLATE_WALL0041,
	TEMPLATE_WALL0042,
	TEMPLATE_WALL0043,
	TEMPLATE_WALL0044,
	TEMPLATE_WALL0045,
	TEMPLATE_WALL0046,
	TEMPLATE_WALL0047,
	TEMPLATE_WALL0048,
	TEMPLATE_WALL0049,
	TEMPLATE_BRIDGE1H,
	TEMPLATE_BRIDGE2H,
	TEMPLATE_BRIDGE_1AX,
	TEMPLATE_BRIDGE_2AX,
	TEMPLATE_BRIDGE1X,
	TEMPLATE_BRIDGE2X,

	TEMPLATE_XTRA0001,
	TEMPLATE_XTRA0002,
	TEMPLATE_XTRA0003,
	TEMPLATE_XTRA0004,
	TEMPLATE_XTRA0005,
	TEMPLATE_XTRA0006,
	TEMPLATE_XTRA0007,
	TEMPLATE_XTRA0008,
	TEMPLATE_XTRA0009,
	TEMPLATE_XTRA0010,
	TEMPLATE_XTRA0011,
	TEMPLATE_XTRA0012,
	TEMPLATE_XTRA0013,
	TEMPLATE_XTRA0014,
	TEMPLATE_XTRA0015,
	TEMPLATE_XTRA0016,

#ifdef FIXIT_ANTS
	TEMPLATE_HILL01,
#endif


	TEMPLATE_COUNT,
	TEMPLATE_NONE=65535,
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
#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
	WARHEAD_MECHANICAL,		// repair weapon for vehicles
#endif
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

#ifdef FIXIT_ANTS
	WEAPON_MANDIBLE,
#endif

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
	WEAPON_PORTATESLA,
	WEAPON_GOODWRENCH,
	WEAPON_SUBSCUD,
	WEAPON_TTANKZAP,
	WEAPON_APTUSK,
	WEAPON_DEMOCHARGE,
#endif
#ifdef FIXIT_CARRIER	//	checked - ajw 9/28/98
	WEAPON_CARRIER,
#endif


	WEAPON_COUNT,
	WEAPON_FIRST=0
} WeaponType;

typedef enum VisualType : unsigned char {
	VISUAL_NORMAL,				// Completely visible -- normal.
	VISUAL_INDISTINCT,		// The edges shimmer and become indistinct.
	VISUAL_DARKEN,				// Color and texture is muted along with shimmering.
	VISUAL_SHADOWY,			// Body is translucent in addition to shimmering.
	VISUAL_RIPPLE,				// Just a ripple (true predator effect).
	VISUAL_HIDDEN,				// Nothing at all is visible.
} VisualType;

typedef enum CloakType : unsigned char {
	UNCLOAKED,			// Completely visible (normal state).
	CLOAKING,			// In process of claoking.
	CLOAKED,				// Completely cloaked (invisible).
	UNCLOAKING			// In process of uncloaking.
} CloakType;

typedef enum DirType : unsigned char {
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
	DIR_MAX=254
} DirType;
typedef enum MPHType: unsigned char {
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

typedef unsigned short LEPTON;
typedef enum MZoneType : unsigned char {
	MZONE_NORMAL,				// Normal terrestrial objects (can't crush walls).
	MZONE_CRUSHER,				// Can crush crushable wall types.
	MZONE_DESTROYER,			// Can destroy walls.
	MZONE_WATER,				//	Water based objects.

	MZONE_COUNT,
	MZONE_FIRST=0
} MZoneType;

#define MZONEF_NORMAL (1<<MZONE_NORMAL)
#define MZONEF_CRUSHER (1<<MZONE_CRUSHER)
#define MZONEF_DESTROYER (1<<MZONE_DESTROYER)
#define MZONEF_WATER (1<<MZONE_WATER)
#define MZONEF_ALL (MZONEF_NORMAL|MZONEF_CRUSHER|MZONEF_DESTROYER|MZONEF_WATER)

typedef enum RemapType : unsigned char {
	REMAP_NONE,
	REMAP_NORMAL,
	REMAP_ALTERNATE
} RemapType;

typedef enum ActionType : unsigned char {
	ACTION_NONE,			// Either undefined action or "do nothing".
	ACTION_MOVE,			// Can move there or at least try to.
	ACTION_NOMOVE,			// Special case for movable object, but illegal mouse position.
	ACTION_ENTER,			// Special case for infantry->APC or vehicle->Repair facility.
	ACTION_SELF,			// Self select special case.
	ACTION_ATTACK,			// Can attack or fire upon it in some fashion.
	ACTION_HARVEST,		// Special harvest mode.
	ACTION_SELECT,			// Would change selection to specified object.
	ACTION_TOGGLE_SELECT,// Toggles select state of the object.
	ACTION_CAPTURE,		// The unit will try to capture the object.
	ACTION_REPAIR,			// The target object should be repaired.
	ACTION_SELL,			// The target building should be sold back.
	ACTION_SELL_UNIT,		// The target unit should be sold back.
	ACTION_NO_SELL,  		// No sell or no repair.
	ACTION_NO_REPAIR,		// No sell or no repair.
	ACTION_SABOTAGE,		// The unit will try to sabotage/destroy the object.
	ACTION_PARA_BOMB,		// Parachute bomb strike.
	ACTION_PARA_INFANTRY,// Parachute infantry strike.
	ACTION_PARA_SABOTEUR,// Parachute saboteur strike.
	ACTION_NUKE_BOMB,		// That target object should be blasted.
	ACTION_AIR_STRIKE,	// That target object should be blasted.
	ACTION_CHRONOSPHERE,	// That target object should be teleported.
	ACTION_CHRONO2,		// Teleport it to the given coordinates now.
	ACTION_IRON_CURTAIN,	// That target object should be invulnerable.
	ACTION_SPY_MISSION,	// Photo recon mission.
	ACTION_GUARD_AREA,	// Guard the area/object clicked on.
	ACTION_HEAL,			// Heal the infantryman clicked on.
	ACTION_DAMAGE,			// Enter and damage building.
	ACTION_GREPAIR,		// Enter and complete repair building.
	ACTION_NO_DEPLOY,
	ACTION_NO_ENTER,
	ACTION_NO_GREPAIR,
	ACTION_TOGGLE_PRIMARY,	// Toggle the primary status of the factory.

	ACTION_COUNT
} ActionType;

typedef enum ThreatType : unsigned short {
	THREAT_NORMAL=0x0000,		// Any distance threat scan?
	THREAT_RANGE=0x0001,			// Limit scan to weapon range?
	THREAT_AREA=0x0002,			// Limit scan to general area (twice weapon range)?
	THREAT_AIR=0x0004,			// Scan for air units?
	THREAT_INFANTRY=0x0008,		// Scan for infantry units?
	THREAT_VEHICLES=0x0010,		// Scan for vehicles?
	THREAT_BUILDINGS=0x0020,	// Scan for buildings?
	THREAT_TIBERIUM=0x0040,		// Limit scan to Tiberium processing objects?
	THREAT_BOATS=0x0080,			// Scan for gunboats?
	THREAT_CIVILIANS=0x0100,	// Consider civilians to be primary target?
	THREAT_CAPTURE=0x0200,		// Consider capturable buildings only?
	THREAT_FAKES=0x0400,			// Consider fake buildings a greater target?
	THREAT_POWER=0x0800,			// Consider power generating facilities a greater target?
	THREAT_FACTORIES=0x1000,	// Consider factories a greater target?
	THREAT_BASE_DEFENSE=0x2000,	// Consider base defense buildings a greater target?
} ThreatType;
inline ThreatType operator|(ThreatType a, ThreatType b) { return((ThreatType)((int)a | (int)b)); };
inline ThreatType operator&(ThreatType a, ThreatType b) { return((ThreatType)((int)a & (int)b)); };
inline ThreatType operator&(ThreatType a, int b) { return((ThreatType)((int)a & b)); };
inline ThreatType operator|(ThreatType a, int b) { return((ThreatType)((int)a | b)); };

typedef enum ResultType : unsigned char {
	RESULT_NONE,				// No damage was taken by the target.
	RESULT_LIGHT,				// Some damage was taken, but no state change occurred.
	RESULT_HALF,				// Damaged to below half strength (only returned on transition).
	RESULT_MAJOR,				// Damaged down to 1 hit point.
	RESULT_DESTROYED			// Damaged to complete destruction.
} ResultType;

typedef enum PCPType : unsigned char {
	PCP_ROTATION,			// When sitting in place and performing rotations.
	PCP_DURING,				// While moving between two cells.
	PCP_END,					// When the 'center' of a cell is reached during movement.
} PCPType;

typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,				// Full screen window.
	WINDOW_ERROR,				// Library error window.
	WINDOW_TACTICAL,			// Tactical map window.
	WINDOW_MENU,				// Main selection menu.
	WINDOW_SIDEBAR,			// Sidebar (buildable list) window.
	WINDOW_EDITOR,				// Scenario editor window.
	WINDOW_PARTIAL,			// Partial object draw sub-window.
	WINDOW_CUSTOM,				// Window that can be altered depending on circumstances
	WINDOW_VIRTUAL				// Window that is used when we want to capture rendering information without actually rendering. ST - 1/15/2019 3:03PM
} WindowNumberType;

typedef struct {
	COORDINATE Center;
	int Distance;
} FireDataType;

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
	DO_NOTHING=-1,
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
typedef enum FearType : unsigned char {
	FEAR_NONE=0,
	FEAR_ANXIOUS=10,
	FEAR_SCARED=100,
	FEAR_PANIC=200,
	FEAR_MAXIMUM=255
} FearType;
inline FearType & operator--(FearType & value, int) { value = (FearType)((int)value - 1); return(value); }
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
typedef enum GameEnum : unsigned char {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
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

#ifdef FIXIT_ANTS
	VOC_ANTDIE,
	VOC_ANTBITE,
#else
	VOC_x9,
	VOC_x10,
#endif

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

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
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

#endif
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
	TPF_MAP				=0x0007,		// Use 6 point gradient font.
	TPF_GREEN12			=0x0008,		// Use green tab font
	TPF_GREEN12_GRAD	=0x0009,		// Use graduated green tab font
	TPF_METAL12			=0x0008,
	TPF_EFNT				=0x0009,
	TPF_TYPE				=0x000A,
	TPF_SCORE				=0x000B,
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
inline TextPrintType operator|(TextPrintType a, TextPrintType b) { return((TextPrintType)(((unsigned short)a) | ((unsigned short)b))); }
inline TextPrintType operator&(TextPrintType a, TextPrintType b) { return((TextPrintType)(((unsigned short)a) & ((unsigned short)b))); }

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
inline FacingType operator+(FacingType a, FacingType b) { return((FacingType)((int)a + (int)b)); }
inline FacingType operator+(FacingType a, int b) { return((FacingType)((int)a + b)); }
inline FacingType & operator -- (FacingType & value, int) { value = (FacingType)((int)value - 1); return(value); }
inline UrgencyType & operator -- (UrgencyType & value, int) { value = (UrgencyType)((int)value - 1); return(value); }
inline StrategyType & operator ++ (StrategyType & value, int) { value = (StrategyType)((int)value + 1); return(value); }
inline DiffType & operator ++ (DiffType & value, int) { value = (DiffType)((int)value + 1); return(value); }

/* Forward declarations for every foreign class the shipped header names. */
/* `FTIMER.H`'s NoInitClass tag. */
struct NoInitClass { public: void operator()(void) const {} };

/* `FIXED.H`, verbatim class (RA). */
class fixed
{
	static constexpr unsigned int PRECISION = 1 << 16;

	public:
		// The default constructor must not touch the data members in any way.
		fixed(void) {}

		// Copy constructor
		fixed(fixed const & rvalue) {Data.Raw = rvalue.Data.Raw;}

		// Convenient constructor if numerator and denominator components are known.
		fixed(int numerator, int denominator);

		// Conversion constructor to get fixed point from integer.
		fixed(int value) {Data.Composite.Fraction = 0U;Data.Composite.Whole = (unsigned short)value;}
		fixed(unsigned int value) {Data.Composite.Fraction = 0U;Data.Composite.Whole = (unsigned short)value;}

		// Conversion constructor to get fixed point from floating-point.
		fixed(float value) {value += 1.0f/(PRECISION<<1);Data.Composite.Fraction = (unsigned short)((value - (unsigned short)value) * PRECISION);Data.Composite.Whole = (unsigned short)value;}

		// Constructor if ASCII image of number is known.
		fixed(char const * ascii);

		// Convert to integer when implicitly required.
		operator unsigned (void) const {return(unsigned)(((unsigned __int64)Data.Raw+(PRECISION>>1)) / PRECISION);}

		/*
		**	The standard operators as they apply to in-place operation.
		*/
		fixed & operator *= (fixed const & rvalue) {Data.Raw = (unsigned int)(((unsigned __int64)Data.Raw * rvalue.Data.Raw) / PRECISION);return(*this);}
		fixed & operator *= (int rvalue) {Data.Raw *= (unsigned int)rvalue;return(*this);}
		fixed & operator /= (fixed const & rvalue) {if (rvalue.Data.Raw != 0U && rvalue.Data.Raw != PRECISION) Data.Raw = (unsigned int)((((unsigned __int64)Data.Raw * PRECISION)+(PRECISION>>1)) / rvalue.Data.Raw);return(*this);}
		fixed & operator /= (int rvalue) {if (rvalue) Data.Raw /= (unsigned int)rvalue;return(*this);}
		fixed & operator += (fixed const & rvalue) {Data.Raw += rvalue.Data.Raw;return(*this);}
		fixed & operator -= (fixed const & rvalue) {Data.Raw -= rvalue.Data.Raw;return(*this);}

		/*
		**	The standard "My Dear Aunt Sally" operators. The integer versions of multiply
		**	and divide are more efficient than using the fixed point counterparts.
		*/
		const fixed operator * (fixed const & rvalue) const { return fixed(*this) *= rvalue; }
		const int operator * (int rvalue) const { return fixed(*this) *= rvalue; }
		const fixed operator / (fixed const & rvalue) const { return fixed(*this) /= rvalue; }
		const int operator / (int rvalue) const { return fixed(*this) /= rvalue; }
		const fixed operator + (fixed const & rvalue) const { return fixed(*this) += rvalue; }
		const int operator + (int rvalue) const { return fixed(*this) += rvalue; }
		const fixed operator - (fixed const & rvalue) const { return fixed(*this) -= rvalue; }
		const int operator - (int rvalue) const { return fixed(*this) -= rvalue; }

		/*
		**	The Shift operators are more efficient than using multiplies or divides by power-of-2 numbers.
		*/
		fixed & operator >>= (unsigned rvalue) {Data.Raw >>= rvalue;return(*this);}
		fixed & operator <<= (unsigned rvalue) {Data.Raw <<= rvalue;return(*this);}
		const fixed operator >> (unsigned rvalue) const {return fixed(*this) >>= rvalue;}
		const fixed operator << (unsigned rvalue) const {return fixed(*this) <<= rvalue;}

		/*
		**	The full set of comparison operators.
		*/
		bool operator == (fixed const & rvalue) const {return(Data.Raw == rvalue.Data.Raw);}
		bool operator != (fixed const & rvalue) const {return(Data.Raw != rvalue.Data.Raw);}
		bool operator < (fixed const & rvalue) const {return(Data.Raw < rvalue.Data.Raw);}
		bool operator > (fixed const & rvalue) const {return(Data.Raw > rvalue.Data.Raw);}
		bool operator <= (fixed const & rvalue) const {return(Data.Raw <= rvalue.Data.Raw);}
		bool operator >= (fixed const & rvalue) const {return(Data.Raw >= rvalue.Data.Raw);}
		bool operator ! (void) const {return(Data.Raw == 0U);}

		/*
		**	Comparison to integers requires consideration of fractional component.
		*/
		bool operator < (int rvalue) const {return(Data.Raw < ((unsigned int)rvalue*PRECISION));}
		bool operator > (int rvalue) const {return(Data.Raw > ((unsigned int)rvalue*PRECISION));}
		bool operator <= (int rvalue) const {return(Data.Raw <= ((unsigned int)rvalue*PRECISION));}
		bool operator >= (int rvalue) const {return(Data.Raw >= ((unsigned int)rvalue*PRECISION));}
		bool operator == (int rvalue) const {return(Data.Raw == ((unsigned int)rvalue*PRECISION));}
		bool operator != (int rvalue) const {return(Data.Raw != ((unsigned int)rvalue*PRECISION));}

		/*
		**	Friend functions to handle the alternate positioning of fixed and integer parameters.
		*/
		friend const int operator * (int lvalue, fixed const & rvalue) { return fixed(lvalue) * rvalue; }
		friend const int operator / (int lvalue, fixed const & rvalue) { return fixed(lvalue) / rvalue; }
		friend const int operator + (int lvalue, fixed const & rvalue) { return fixed(lvalue) + rvalue; }
		friend const int operator - (int lvalue, fixed const & rvalue) { return fixed(lvalue) - rvalue; }
		friend bool operator < (unsigned lvalue, fixed const & rvalue) { return fixed(lvalue) < rvalue; }
		friend bool operator > (unsigned lvalue, fixed const & rvalue) { return fixed(lvalue) > rvalue; }
		friend bool operator <= (unsigned lvalue, fixed const & rvalue) { return fixed(lvalue) <= rvalue; }
		friend bool operator >= (unsigned lvalue, fixed const & rvalue) { return fixed(lvalue) >= rvalue; }
		friend bool operator == (unsigned lvalue, fixed const & rvalue) { return fixed(lvalue) == rvalue; }
		friend bool operator != (unsigned lvalue, fixed const & rvalue) { return fixed(lvalue) != rvalue; }
		friend int operator *= (int & lvalue, fixed const & rvalue) { lvalue = lvalue * rvalue; return(lvalue); }
		friend int operator /= (int & lvalue, fixed const & rvalue) { lvalue = lvalue / rvalue; return(lvalue); }
		friend int operator += (int & lvalue, fixed const & rvalue) { lvalue = lvalue + rvalue; return(lvalue); }
		friend int operator -= (int & lvalue, fixed const & rvalue) { lvalue = lvalue - rvalue; return(lvalue); }

		/*
		**	Helper functions to handle simple and common operations on fixed point numbers.
		*/
		void Round_Up(void) {Data.Raw += (PRECISION-1U);Data.Composite.Fraction = 0U;}
		void Round_Down(void) {Data.Composite.Fraction = 0U;}
		void Round(void) {if (Data.Composite.Fraction >= PRECISION>>1) Round_Up();Round_Down();}
		void Saturate(unsigned capvalue) {if (Data.Raw > (capvalue*PRECISION)) Data.Raw = capvalue*PRECISION;}
		void Saturate(fixed const & capvalue) {if (*this > capvalue) *this = capvalue;}
		void Sub_Saturate(unsigned capvalue) {if (Data.Raw >= (capvalue*PRECISION)) Data.Raw = (capvalue*PRECISION)-1U;}
		void Sub_Saturate(fixed const & capvalue) {if (*this >= capvalue) Data.Raw = capvalue.Data.Raw-1U;}
		void Inverse(void) {*this = fixed(1) / *this;}

		/*
		**	Friend helper functions that work in the typical C fashion of passing the object to
		**	be processed as a parameter to the function.
		*/
		friend const fixed Round_Up(fixed const & value) {fixed temp = value; temp.Round_Up();return(temp);}
		friend const fixed Round_Down(fixed const & value) {fixed temp = value; temp.Round_Down();return(temp);}
		friend const fixed Round(fixed const & value) {fixed temp = value; temp.Round();return(temp);}
		friend const fixed Saturate(fixed const & value, unsigned capvalue) {fixed temp = value;temp.Saturate(capvalue);return(temp);}
		friend const fixed Saturate(fixed const & value, fixed const & capvalue) {fixed temp = value;temp.Saturate(capvalue);return(temp);}
		friend const fixed Sub_Saturate(fixed const & value, unsigned capvalue) {fixed temp = value;temp.Sub_Saturate(capvalue);return(temp);}
		friend const fixed Sub_Saturate(fixed const & value, fixed const & capvalue) {fixed temp = value;temp.Sub_Saturate(capvalue);return(temp);}
		friend const fixed Inverse(fixed const & value) {fixed temp = value;temp.Inverse();return(temp);}

		/*
		**	Conversion of the fixed point number into an ASCII string.
		*/
		int To_ASCII(char * buffer, int maxlen=-1) const;
		char const * As_ASCII(void) const;

		/*
		**	Helper constants that provide some convenient fixed point values.
		*/
		static const fixed _1_2;
		static const fixed _1_3;
		static const fixed _1_4;
		static const fixed _3_4;
		static const fixed _2_3;

	private:
		union {
			struct {
#ifdef BIG_ENDIAN
				unsigned short Whole;
				unsigned short Fraction;
#else
				unsigned short Fraction;
				unsigned short Whole;
#endif
			} Composite;
			unsigned int Raw;
		} Data;
};

class HouseClass;
class HouseTypeClass;
class ObjectClass;
class TechnoClass;
class FootClass;
class BuildingClass;
class UnitClass;
class InfantryClass;
class AircraftClass;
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
class AnimTypeClass;
class BulletTypeClass;
class OverlayTypeClass;
class ObjectTypeClass;
class WeaponTypeClass;
class WarheadTypeClass;
class VesselTypeClass;
class VesselClass;
class AbstractTypeClass;
class AbstractClass;

inline COORDINATE Coord_Move(COORDINATE coord, DirType dir, int distance) { (void)dir; (void)distance; return(coord); };
COORDINATE As_Coord(TARGET target);
inline int Lepton_To_Cell(int lepton) { return(lepton >> 8); };
inline int Distance(int x1, int y1, int x2, int y2) { int dx=x1-x2; int dy=y1-y2; return(dx*dx+dy*dy); };
bool Percent_Chance(int percent);
template<class T> inline T Sim_Random_Pick(T low, T high) { (void)high; return(low); }
DirType Desired_Facing8(int x1, int y1, int x2, int y2);
void Unselect_All_Players(void);
extern bool Debug_Unshroud;
extern bool Debug_Map;
extern bool Debug_Icon;
extern bool Debug_Threat;
extern bool TimeQuake;
extern int FontXSpacing;
extern bool IsTheaterShape;
extern int CellCount;
extern bool AllowVoice;
extern int TargetScan;
#define BENCH_EVAL_CELL 1
#define BENCH_EVAL_WALL 2
#define BENCH_GREATEST_THREAT 3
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


/* `FTIMER.H`'s FrameTimerClass + CDTimerClass, narrowed to the shipped
** countdown semantics against the Frame clock. */
class FrameTimerClass {
	public:
		FrameTimerClass(void) {};
		cnc_ulong operator()(void) const { return((cnc_ulong)Frame); };
		operator cnc_ulong(void) const { return((cnc_ulong)Frame); };
};
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0) : DelayTime(set), Started((cnc_ulong)Frame), WasStarted(false) {};
		CDTimerClass(NoInitClass const &) : DelayTime(0), Started(0), WasStarted(false) {};
		cnc_ulong Value(void) const {
			cnc_ulong remain = DelayTime;
			if (Started != 0xFFFFFFFFU) {
				cnc_ulong value = (cnc_ulong)Frame - Started;
				if (value < remain) return(remain - value);
				return(0);
			}
			return(remain);
		};
		operator cnc_ulong(void) const { return(Value()); };
		cnc_ulong operator()(void) const { return(Value()); };
		CDTimerClass & operator=(cnc_ulong set) { DelayTime = set; Started = (cnc_ulong)Frame; WasStarted = true; return(*this); };
		void Stop(void) { Started = 0xFFFFFFFFU; WasStarted = true; };
		void Start(void) { Started = (cnc_ulong)Frame; WasStarted = true; };
		bool Is_Active(void) const { return(Started != 0xFFFFFFFFU); };
		bool Was_Started(void) const { return(WasStarted); };
		cnc_ulong DelayTime;
		cnc_ulong Started;
		bool WasStarted;
};

/* `CCPTR.H:45`, narrowed to the reached pointer behaviour over a stored
** raw pointer. */
template<class T>
class CCPtr {
	public:
		CCPtr(void) : Ptr(0) {};
		CCPtr(NoInitClass const &) : Ptr(0) {};
		CCPtr(T * ptr) : Ptr(ptr) {};
		operator T * (void) const { return(Ptr); };
		T & operator * (void) const { return(*Ptr); };
		T * operator -> (void) const { return(Ptr); };
		bool Is_Valid(void) const { return(Ptr != 0); };
		bool operator == (CCPtr<T> const & rvalue) const { return(Ptr == rvalue.Ptr); };
		bool operator != (CCPtr<T> const & rvalue) const { return(Ptr != rvalue.Ptr); };
		bool operator == (T * rvalue) const { return(Ptr == rvalue); };
		bool operator != (T * rvalue) const { return(Ptr != rvalue); };
		CCPtr<T> & operator = (T * ptr) { Ptr = ptr; return(*this); };
		CCPtr<T> & operator = (CCPtr<T> const & rvalue) { Ptr = rvalue.Ptr; return(*this); };
		cnc_long Raw(void) const { return((cnc_long)Ptr); };
		void Set_Raw(cnc_long value) { Ptr = (T *)value; };
		T * Ptr;
};
template<class T> bool operator == (T * lvalue, CCPtr<T> const & rvalue) { return(lvalue == (T *)rvalue); }
template<class T> bool operator != (T * lvalue, CCPtr<T> const & rvalue) { return(lvalue != (T *)rvalue); }
template<class T> bool operator == (CCPtr<T> const & lvalue, T * rvalue) { return((T *)lvalue == rvalue); }
template<class T> bool operator != (CCPtr<T> const & lvalue, T * rvalue) { return((T *)lvalue != rvalue); }

/* `SUPER.H:40-85`, narrowed to the reached surface. */
class SuperClass {
	public:
		SuperClass(int recharge=0, VoxType charging=VOX_NONE, VoxType ready=VOX_NONE, VoxType impatient=VOX_NONE, VoxType suspend=VOX_NONE);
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
		int Get_Recharge_Time(void) const { return(RechargeTime); };
		enum { ANIMATION_STAGES=102 };
		unsigned IsPresent:1;
		unsigned IsOneTime:1;
		unsigned IsReady:1;
		unsigned IsSuspended:1;
		TCountDownTimerClass Control;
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
		int Entry_Count(char const * section);
		char const * Get_Entry(char const * section, int index);
		void Clear(char const * section);
		int Get_Int(char const * section, char const * key, int def);
		bool Get_Bool(char const * section, char const * key, bool def);
		char const * Get_String(char const * section, char const * key, char const * def);
		void Put_Int(char const * section, char const * key, int value);
		void Put_Bool(char const * section, char const * key, bool value);
		void Put_String(char const * section, char const * key, char const * value);
		bool Is_Present(char const * section);
		int Get_Lepton(char const * section, char const * key, int def);
		WeaponType Get_WeaponType(char const * section, char const * key, WeaponType def);
		ArmorType Get_ArmorType(char const * section, char const * key, ArmorType def);
		cnc_long Get_Buildings(char const * section, char const * key, cnc_long def);
		cnc_long Get_Owners(char const * section, char const * key, cnc_long def);
		char const * Get_String(char const * section, char const * key, char const * def, char * buffer, int size);
};

/* `MONO.H`'s debug display, narrowed to the one reached call. */
class MonoClass {
	public:
		enum MonoAttribs { NORMAL=0, INVERSE=1 };
		void Print(char const * fmt, ...);
		void Printf(char const * fmt, ...);
		void Set_Cursor(int x, int y);
		void Fill_Attrib(int x, int y, int width, int height, int attrib);
};

/* `FACING.H:44`, narrowed to the two stored directions and the reached
** conversions. */
class FacingClass {
	public:
		FacingClass(void) : CurrentFacing((DirType)0), DesiredFacing((DirType)0) {};
		FacingClass(NoInitClass const &) : CurrentFacing((DirType)0), DesiredFacing((DirType)0) {};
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





/* `CREW.H`, narrowed. */
class CrewClass {
	public:
		CrewClass(void) : Kills(0) {};
		CrewClass(NoInitClass const &) {};
		int Made_A_Kill(void) { Kills++; return(Kills); };
		unsigned short Kills;
};

/* `DO.H`'s per-state control rows, narrowed to opaque storage. */
struct DoInfoStruct {
	int Frame;
	unsigned char Count;
	unsigned char Jump;
};
struct DoStruct {
	unsigned Interrupt:1;
	unsigned IsMobile:1;
	unsigned RandomStart:1;
	unsigned char Rate;
};
typedef enum AnimControlType : char {
	ANIMCONTROL_NONE=-1,
	ANIMCONTROL_FIRST,
	ANIMCONTROL_COUNT
} AnimControlType;

/* `TEAMTYPE.H:70-76`'s mission row. */
typedef struct {
	MissionType Mission;
	int Param1;
	int Param2;
	int Param3;
} TeamMissionStruct;

/* `ABSTRACT.H:46`, narrowed to the reached fields. `RTTI`/`Id` are the
** recorder's observation of the shipped virtual `What_Am_I` answer. */
class AbstractClass {
	public:
		int Distance(AbstractClass const * other) const;
		int ID;
		void Set_Active(void) { IsActive = 1; IsRecentlyCreated = 1; };
		AbstractClass(void) : Coord(0), IsActive(0), IsRecentlyCreated(0), RTTI(RTTI_NONE), Id(0), ID(0) {};
		AbstractClass(RTTIType rtti, int id) : Coord(0), IsActive(0), IsRecentlyCreated(0), RTTI(rtti), Id(id), ID(id) {};
		AbstractClass(NoInitClass const &) : Coord(0), IsActive(0), IsRecentlyCreated(0), RTTI(RTTI_NONE), Id(0), ID(0) {};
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
typedef enum LayerType : unsigned char { LAYER_GROUND, LAYER_AIR, LAYER_COUNT } LayerType;
class ObjectClass : public AbstractClass {
	public:
		int Distance(AbstractClass const * other) const;
		bool Revealed(HouseClass * house);
		void Draw_It(int x, int y, WindowNumberType window);
		void Do_Shimmer(void);
		bool Mark(MarkType mark);
		void Record_The_Kill(TechnoClass * source);
		ObjectClass(void) : Next(0), Trigger(0), Strength(0), StoredType(0) {};
		ObjectClass(RTTIType rtti, int id) : AbstractClass(rtti, id), Next(0), Trigger(0), Strength(0), StoredType(0) {};
		ObjectClass(NoInitClass const & x) : AbstractClass(x), Next(0), Trigger(0), Strength(0), StoredType(0) {};
		ObjectTypeClass const & Class_Of(void) const;
		bool Is_Infantry(void) const {return(RTTI == RTTI_INFANTRY);};
		bool Is_Foot(void) const {return(RTTI == RTTI_INFANTRY || RTTI == RTTI_UNIT || RTTI == RTTI_VESSEL || RTTI == RTTI_AIRCRAFT);};
		bool Is_Techno(void) const {return(RTTI == RTTI_BUILDING || RTTI == RTTI_UNIT || RTTI == RTTI_INFANTRY || RTTI == RTTI_VESSEL || RTTI == RTTI_AIRCRAFT);};
		fixed Health_Ratio(void) const;
		bool Can_Capture(void) const;
		ResultType Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced);
		bool Can_Player_Fire(void) const;
		bool Can_Player_Move(void) const;
		COORDINATE Target_Coord(void) const;
		COORDINATE Docking_Coord(void) const;
		COORDINATE Render_Coord(void) const;
		COORDINATE Sort_Y(void) const;
		short const * Occupy_List(bool standing) const;
		short const * Overlap_List(bool redraw) const;
		bool Limbo(void);
		int Weapon_Range(int which) const;
		int Can_Enter_Cell(CELL cell) const;
		int Distance(TechnoClass const * target) const;
		int Distance(ObjectClass const * target) const;
		int Distance(COORDINATE coord) const;
		LayerType In_Which_Layer(void) const;
		void Detach_All(bool all=true);
		void Scatter(COORDINATE where, bool force, bool follow);
		void Scatter(COORDINATE where, bool force);
		bool Is_Selected_By_Player(void) const;
		ObjectTypeClass const * StoredType;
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
		unsigned int IsSelectedMask;
		unsigned IsFalling:1;
		int Riser;
		int Height;
		unsigned IsAnimAttached:1;
		ObjectClass * Next;
		CCPtr<TriggerClass> Trigger;
		short Strength;
		unsigned char SaveLoadPadding[16];
};

/* `STAGE.H`, narrowed to the shipped surface. */
class StageClass : public ObjectClass {
	public:
		StageClass(void) : ObjectClass(), Stage(0), Timer(0), Rate(0) {};
		StageClass(NoInitClass const & x) : ObjectClass(x), Timer(x) {};
		int Fetch_Stage(void) const {return((int)Stage);};
		int Fetch_Rate(void) const {return(Rate);};
		void Set_Stage(int stage) {Stage = (unsigned)stage;};
		void Set_Rate(int rate) {Timer = (cnc_ulong)rate; Rate = rate;};
		void AI(void) {};
		bool About_To_Change(void) const {return(Timer == 0 && Rate != 0);};
		bool Graphic_Logic(void) {
			if (About_To_Change()) { Stage++; Timer = (cnc_ulong)Rate; return(true); }
			return(false);
		};
		operator cnc_ulong(void) const {return((cnc_ulong)Stage);};
		unsigned Stage;
		CDTimerClass<FrameTimerClass> Timer;
		int Rate;
};

/* `MISSION.H:45`, narrowed. */
class MissionClass : public StageClass {
	public:
		static char const * Mission_Name(MissionType order);
		static MissionType Mission_From_Name(char const * name);
		MissionClass(void) : Mission(MISSION_NONE), SuspendedMission(MISSION_NONE), MissionQueue(MISSION_NONE), Status(0) {};
		MissionClass(RTTIType rtti, int id) : StageClass(), Mission(MISSION_NONE), SuspendedMission(MISSION_NONE), MissionQueue(MISSION_NONE), Status(0) {};
		MissionClass(NoInitClass const & x) : StageClass(x) {};
		void Set_Mission(MissionType mission);
		MissionType Get_Mission(void) const;
		bool Commence(void);
		void AI(void);
		void Shorten_Mission_Timer(void) {Timer = 0;};
		void Assign_Mission(MissionType mission);
		MissionType Mission;
		MissionType SuspendedMission;
		MissionType MissionQueue;
		char Status;
		CDTimerClass<FrameTimerClass> Timer;
};

/* `CARGO.H`, narrowed. */
class FootClass;
class CargoClass : public MissionClass {
	public:
		CargoClass(void) : MissionClass(), Quantity(0), CargoHold(0) {};
		CargoClass(NoInitClass const & x) : MissionClass(x) {};
		void AI(void) {};
		int How_Many(void) const {return Quantity;};
		bool Is_Something_Attached(void) const {return(CargoHold != 0);};
		FootClass * Attached_Object(void) const;
		FootClass * Detach_Object(void);
		void Attach(FootClass * object);
		unsigned char Quantity;
		FootClass * CargoHold;
};

/* `FLASHER.H`, narrowed. */
class FlasherClass : public CargoClass {
	public:
		FlasherClass(void) : CargoClass(), FlashCount(0), IsBlushing(0) { for (int i = 0; i < HOUSE_COUNT; ++i) FlashCountPerPlayer[i] = 0; };
		FlasherClass(NoInitClass const & x) : CargoClass(x) {};
		unsigned int Get_Flashing_Flags(void) const;
		bool Process(void);
		unsigned FlashCount:7;
		unsigned IsBlushing:1;
		unsigned int FlashCountPerPlayer[HOUSE_COUNT];
};

/* `DOOR.H`, narrowed. */
class DoorClass : public FlasherClass {
	public:
		DoorClass(void) : FlasherClass(), Stages(0), State(IS_CLOSED), IsToRedraw(0) {};
		DoorClass(NoInitClass const & x) : FlasherClass(x), Control(x) {};
		bool Time_To_Redraw(void) {return(IsToRedraw != 0);};
		void Clear_Redraw_Flag(void) {IsToRedraw = 0;};
		void AI(void);
		int Door_Stage(void) const;
		bool Open_Door(int rate, int stages);
		bool Close_Door(int rate, int stages);
		bool Is_Door_Open(void) const {return(State == IS_OPEN);};
		bool Is_Door_Closed(void) const {return(State == IS_CLOSED);};
		bool Is_Door_Opening(void) const {return(State == IS_OPENING);};
		bool Is_Door_Closing(void) const {return(State == IS_CLOSING);};
		bool Is_Ready_To_Open(void) const;
		StageClass Control;
		unsigned char Stages;
		enum { IS_CLOSED, IS_OPENING, IS_OPEN, IS_CLOSING } State;
		unsigned IsToRedraw:1;
};

/* `RADIO.H:51`, narrowed. */
class RadioClass : public DoorClass {
	public:
		RadioClass(void) : LastMessage((RadioMessageType)0), Radio(0) {};
		RadioClass(RTTIType rtti, int id) : DoorClass(), LastMessage((RadioMessageType)0), Radio(0) {};
		RadioClass(NoInitClass const & x) : DoorClass(x) {};
		bool In_Radio_Contact(void) const {return(Radio != 0);};
		void Radio_Off(void) {Radio = 0;};
		TechnoClass * Contact_With_Whom(void) const {return((TechnoClass *)Radio);};
		RadioMessageType Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param);
		bool Revealed(HouseClass * house);
		bool Mark(MarkType mark);
		void Debug_Dump(MonoClass * mono) const;
		bool Select(bool allow_mixed);
		void Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom);
		bool Restore_Mission(void);
		void Detach(TARGET target, bool all);
		RadioMessageType Transmit_Message(RadioMessageType message, cnc_long & param, RadioClass * to);
		RadioMessageType Transmit_Message(RadioMessageType message, RadioClass * to);
		RadioMessageType Transmit_Message(RadioMessageType message);
		bool Limbo(void);
		RadioMessageType LastMessage;
		RadioClass * Radio;
};


/* `STRAW.H` / `PIPE.H`, narrowed recorders for UnitClass::Load/Save. */
class Straw {
	public:
		Straw(void) {};
		template<typename T> T Get(void) { return(T()); };
		void Get(void * ptr, int size) { (void)ptr; (void)size; };
		int Read(void * ptr, int size) { (void)ptr; (void)size; return(size); };
};
class Pipe {
	public:
		Pipe(void) {};
		template<typename T> void Put(T const & value) { (void)value; };
		void Put(void const * ptr, int size) { (void)ptr; (void)size; };
		int Write(void const * ptr, int size) { (void)ptr; (void)size; return(size); };
};

/* `PATH.H`'s `PathType`, narrowed. */
struct PathType {
	COORDINATE Coord;
	int Data;
	PathType(void) : Coord(0), Data(0) {};
};

/* `TECHNO.H`'s `TechnoClass`, de-virtualised over the RA Radio chain
** (Radio/Door/Flasher/Cargo/Stage flattened by the stub chain). */
class TechnoClass : public RadioClass {
	public:
		void Unselect(void);
		static TechnoClass * As_Techno(TARGET target, bool check_active = true);
		static BuildingClass * As_Building(TARGET target, bool check_active = true);
		TechnoClass(void) : Crew(), IsUseless(0), IsTickedOff(0), IsCloakable(0), IsLeader(0), IsALoaner(0), IsLocked(0), IsInRecoilState(0), IsTethered(0), IsOwnedByPlayer(0), IsDiscoveredByPlayer(0), IsDiscoveredByComputer(0), IsALemon(0), IsSecondShot(0), ArmorBias(), FirepowerBias(), IdleTimer(), IronCurtainCountDown(), SpiedBy(0), ArchiveTarget(0), House(0), Cloak((CloakType)0), CloakingDevice(), CloakDelay(), TarCom(0), SuspendedTarCom(0), PrimaryFacing(), Arm(), Ammo(0), ElectricZapDelay(0), ElectricZapTarget(0), ElectricZapWhich(0), PurchasePrice(0), IsDiscoveredByPlayerMask(0) {};
		TechnoClass(RTTIType rtti, int id, HousesType house);
		TechnoClass(NoInitClass const & x) : RadioClass(x), Crew(x), IdleTimer(x), IronCurtainCountDown(x), House(x), CloakDelay(x), PrimaryFacing(x), Arm(x) {};
		bool Is_Allowed_To_Retaliate(TechnoClass const * source) const;
		bool Can_Teleport_Here(CELL cell) const;
		bool Is_In_Same_Zone(CELL cell) const;
		bool Is_Players_Army(void) const;
		int Combat_Damage(int which = -1) const;
		bool Is_Ready_To_Cloak(void) const;
		int How_Many_Survivors(void) const;
		DirType Turret_Facing(void) const { return(PrimaryFacing.Current()); };
		CELL Nearby_Location(TechnoClass const * from = 0, int locationmod = 0) const;
		TechnoTypeClass * Techno_Type_Class(void) const;
		bool Is_Visible_On_Radar(void) const;
		int Anti_Air(void) const;
		int Anti_Armor(void) const;
		int Anti_Infantry(void) const;
		int What_Weapon_Should_I_Use(TARGET target) const;
		ActionType What_Action(CELL cell) const;
		ActionType What_Action(ObjectClass const * target) const;
		BuildingClass * Find_Docking_Bay(StructType b, bool friendly) const;
		CELL Find_Exit_Cell(TechnoClass const * techno) const;
		FireDataType Fire_Data(int which) const;
		COORDINATE Fire_Coord(int which) const;
		DirType Desired_Load_Dir(ObjectClass * object, CELL & moveto) const;
		DirType Fire_Direction(void) const;
		HousesType Owner(void) const;
		InfantryType Crew_Type(void) const;
		bool Can_Player_Fire(void) const;
		bool Can_Player_Move(void) const;
		bool Is_Allowed_To_Recloak(void) const;
		bool Can_Repair(void) const;
		bool Is_Weapon_Equipped(void) const;
		fixed Tiberium_Load(void) const;
		int Pip_Count(void) const;
		int Rearm_Delay(bool second = true, int which = 0) const;
		int Refund_Amount(void) const;
		int Risk(void) const;
		int Threat_Range(int control) const;
		int Value(void) const;
		int Get_Ownable(void) const;
		void Clicked_As_Target(HousesType house, int count = 7);
		bool Select(bool allow_mixed = false);
		void Response_Select(void);
		void Response_Move(void);
		void Response_Attack(void);
		void Player_Assign_Mission(MissionType order, TARGET target = TARGET_NONE, TARGET destination = TARGET_NONE);
		fixed Area_Modify(CELL cell) const;
		int Made_A_Kill(void) { return(Crew.Made_A_Kill()); };
		void Base_Is_Attacked(TechnoClass const * enemy);
		void Kill_Cargo(TechnoClass * source);
		void Record_The_Kill(TechnoClass * source);
		bool Target_Something_Nearby(ThreatType threat = THREAT_NORMAL);
		void Stun(void);
		bool In_Range(COORDINATE coord, int which = 0) const;
		bool In_Range(TARGET target, int which = 0, bool reciprocal_check = true) const;
		bool In_Range(ObjectClass const * target, int which = 0, bool reciprocal_check = true) const;
		FireErrorType Can_Fire(TARGET target, int which = 0) const;
		TARGET Greatest_Threat(ThreatType threat) const;
		void Assign_Target(TARGET target);
		void Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom);
		bool Restore_Mission(void);
		BulletClass * Fire_At(TARGET target, int which = 0);
		int Weapon_Range(int which) const;
		bool Captured(HouseClass * newowner);
		ResultType Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source = 0, bool forced = false);
		bool Evaluate_Cell(ThreatType method, int mask, CELL cell, int range, TechnoClass const ** object, int & value, int zone = 0) const;
		bool Evaluate_Object(ThreatType method, int mask, int range, TechnoClass const * object, int & value, int zone = -1) const;
		int Evaluate_Just_Cell(CELL cell) const;
		bool Electric_Zap(COORDINATE target_coord, int which, WindowNumberType window, COORDINATE source_coord = 0, unsigned char * remap = 0) const;
		bool Is_Cloaked(HousesType house, bool check_invisible = false) const;
		bool Is_Cloaked(HouseClass const * house, bool check_invisible = false) const;
		bool Is_Cloaked(ObjectClass const * object, bool check_invisible = false) const;
		void Renovate(void);
		void AI(void);
		bool Revealed(HouseClass * house);
		RadioMessageType Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param);
		void Cloaking_AI(void);
		void Debug_Dump(MonoClass * mono) const;
		void Code_Pointers(void);
		void Decode_Pointers(void);
		void const * Remap_Table(void) const;
		VisualType Visual_Character(bool raw = false) const;
		void Techno_Draw_Object(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, DirType rotation = DIR_N, int scale = 0x0100) const;
		void Techno_Draw_Object_Virtual(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, DirType rotation = DIR_N, int scale = 0x0100, char const * shape_name = 0) const;
		void Draw_It(int x, int y, WindowNumberType window) const;
		void const * Get_Image_Data(void) const;
		void Draw_Pips(int x, int y, WindowNumberType window) const;
		void Hidden(void);
		bool Mark(MarkType mark = MARK_CHANGE);
		int Exit_Object(TechnoClass * techno);
		void Do_Uncloak(void);
		void Do_Cloak(void);
		void Do_Shimmer(void);
		bool Is_Ready_To_Random_Animate(void) const;
		bool Random_Animate(void) { return(false); };
		void Assign_Destination(TARGET target);
		void Per_Cell_Process(PCPType why);
		void Enter_Idle_Mode(bool initial = false);
		void Look(bool incremental = false);
		bool Unlimbo(COORDINATE coord, DirType facing = DIR_N);
		void Detach(TARGET target, bool all);
		bool Is_Discovered_By_Player(HouseClass * player = 0) const;
		void Set_Discovered_By_Player(HouseClass * player = 0);
		void Clear_Discovered_By_Players(void);
		bool Is_Owned_By_Player(HouseClass * player = 0) const;
		unsigned Spied_By(void) const;
		TechnoClass * As_Techno(void) const { return((TechnoClass *)this); };
		CrewClass Crew;
		unsigned IsUseless:1;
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
		fixed ArmorBias;
		fixed FirepowerBias;
		CDTimerClass<FrameTimerClass> IdleTimer;
		CDTimerClass<FrameTimerClass> IronCurtainCountDown;
		unsigned SpiedBy;
		TARGET ArchiveTarget;
		CCPtr<HouseClass> House;
		CloakType Cloak;
		StageClass CloakingDevice;
		CDTimerClass<FrameTimerClass> CloakDelay;
		TARGET TarCom;
		TARGET SuspendedTarCom;
		FacingClass PrimaryFacing;
		CDTimerClass<FrameTimerClass> Arm;
		int Ammo;
		int ElectricZapDelay;
		COORDINATE ElectricZapTarget;
		int ElectricZapWhich;
		int PurchasePrice;
		unsigned int IsDiscoveredByPlayerMask;
		unsigned char SaveLoadPadding[16];
		static int const BodyShape[32];
};

/* `FOOT.H`'s `FootClass`, de-virtualised over Techno. */
class FootClass : public TechnoClass {
	public:
		FootClass(void) : TechnoClass(), IsScanLimited(0), IsInitiated(0), IsNewNavCom(0), IsPlanningToLook(0), IsDeploying(0), IsFiring(0), IsRotating(0), IsDriving(0), IsUnloading(0), IsFormationMove(0), IsNavQueueLoop(0), IsScattering(0), IsMovingOntoBridge(0), Speed(0), SpeedBias(), XFormOffset(0), YFormOffset(0), NavCom(0), SuspendedNavCom(0), Team(0), Group(0), Member(0), PathDelay(), TryTryAgain(0), BaseAttackTimer(), FormationSpeed((SpeedType)0), FormationMaxSpeed((MPHType)0), HeadToCoord(0) {};
		FootClass(RTTIType rtti, int id, HousesType house);
		FootClass(NoInitClass const & x) : TechnoClass(x), Team(x), PathDelay(x), BaseAttackTimer(x) {};
		bool Basic_Path(void);
		RadioMessageType Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param);
		bool Can_Demolish(void) const;
		bool Is_Recruitable(HouseClass const * house = 0) const;
		bool Is_On_Priority_Mission(void) const;
		COORDINATE Sort_Y(void) const;
		COORDINATE Likely_Coord(void) const;
		COORDINATE Head_To_Coord(void) const { return(HeadToCoord); };
		bool Start_Driver(COORDINATE & headto);
		bool Stop_Driver(void);
		bool Paradrop(COORDINATE coord);
		void Assign_Destination(TARGET target);
		bool Is_Allowed_To_Leave_Map(void) const;
		bool Unlimbo(COORDINATE coord, DirType dir = DIR_N);
		bool Mark(MarkType mark = MARK_CHANGE);
		void Active_Click_With(ActionType action, ObjectClass * object);
		void Active_Click_With(ActionType action, CELL cell);
		void Stun(void);
		ResultType Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source = 0, bool forced = false);
		void Death_Announcement(TechnoClass const * source = 0) const;
		void AI(void);
		void Sell_Back(int control);
		int Offload_Tiberium_Bail(void);
		TARGET Greatest_Threat(ThreatType method) const;
		void Detach(TARGET target, bool all);
		void Detach_All(bool all = true);
		int Mission_Retreat(void);
		int Mission_Enter(void);
		int Mission_Move(void);
		int Mission_Capture(void);
		int Mission_Attack(void);
		int Mission_Guard(void);
		int Mission_Hunt(void);
		int Mission_Guard_Area(void);
		void Debug_Dump(MonoClass * mono) const;
		void Handle_Navigation_List(void);
		void Queue_Navigation_List(TARGET target);
		void Clear_Navigation_List(void);
		void Per_Cell_Process(PCPType why);
		void Approach_Target(void);
		void Fixup_Path(PathType * path) {};
		void Set_Speed(int speed);
		MoveType Can_Enter_Cell(CELL cell, FacingType from = FACING_NONE) const;
		int Optimize_Moves(PathType * path, MoveType threshhold);
		void Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom);
		bool Restore_Mission(void);
		CELL Adjust_Dest(CELL cell) const;
		void Code_Pointers(void);
		void Decode_Pointers(void);
		CELL Safety_Point(CELL src, CELL dst, int start, int max);
		int Rescue_Mission(TARGET tarcom);
		unsigned IsScanLimited:1;
		unsigned IsInitiated:1;
		unsigned IsNewNavCom:1;
		unsigned IsPlanningToLook:1;
		unsigned IsDeploying:1;
		unsigned IsFiring:1;
		unsigned IsRotating:1;
		unsigned IsDriving:1;
		unsigned IsUnloading:1;
		unsigned IsFormationMove:1;
		unsigned IsNavQueueLoop:1;
		unsigned IsScattering:1;
		unsigned IsMovingOntoBridge:1;
		int Speed;
		fixed SpeedBias;
		int XFormOffset;
		int YFormOffset;
		TARGET NavCom;
		TARGET SuspendedNavCom;
		TARGET NavQueue[10];
		CCPtr<TeamClass> Team;
		unsigned char Group;
		FootClass * Member;
		FacingType Path[CONQUER_PATH_MAX];
		MoveType PathThreshhold;
		CDTimerClass<FrameTimerClass> PathDelay;
		enum { PATH_RETRY = 10 };
		int TryTryAgain;
		CDTimerClass<FrameTimerClass> BaseAttackTimer;
		SpeedType FormationSpeed;
		MPHType FormationMaxSpeed;
		COORDINATE HeadToCoord;
		unsigned char SaveLoadPadding[16];
};

/* `DRIVE.H`'s `DriveClass`, de-virtualised over Foot. */
class DriveClass : public FootClass {
	public:
		DriveClass(void) : FootClass(), IsHarvesting(0), IsMoebius(0), MoebiusCountDown(), MoebiusCell(0), IsTurretLockedDown(0), IsOnShortTrack(0), SpeedAccum(0), TrackNumber(0), TrackIndex(0) {};
		DriveClass(RTTIType rtti, int id, HousesType house);
		DriveClass(NoInitClass const & x) : FootClass(x), MoebiusCountDown(x) {};
		bool Teleport_To(CELL cell);
		void Response_Select(void);
		void Response_Move(void);
		void Response_Attack(void);
		void Scatter(COORDINATE threat, bool forced = false, bool nokidding = false);
		bool Limbo(void);
		void Do_Turn(DirType dir);
		void Overrun_Square(CELL cell, bool threaten = true) {};
		void Assign_Destination(TARGET target);
		void Per_Cell_Process(PCPType why);
		bool Ok_To_Move(DirType facing) const;
		void AI(void);
		void Debug_Dump(MonoClass * mono) const;
		void Force_Track(int track, COORDINATE coord);
		bool Stop_Driver(void);
		void Mark_Track(COORDINATE headto, MarkType type);
		enum DriveClassEnum { BACKUP_INTO_REFINERY = 64, OUT_OF_REFINERY, OUT_OF_WEAPON_FACTORY };
		unsigned IsHarvesting:1;
		unsigned IsMoebius:1;
		CDTimerClass<FrameTimerClass> MoebiusCountDown;
		CELL MoebiusCell;
		unsigned IsTurretLockedDown:1;
		unsigned IsOnShortTrack:1;
		int SpeedAccum;
		int TrackNumber;
		int TrackIndex;
};



/* `UNIT.H`'s `UnitClass`, de-virtualised recorder (RA shape): the surface
** the infantry bodies reach through casts (IsDriving/NavCom via Foot,
** type comparison, Class/Flagged fields). */
class UnitClass : public DriveClass {
	public:
		UnitClass(void) : Class(0), Flagged(HOUSE_NONE) { RTTI = RTTI_UNIT; };
		UnitClass(UnitType type, HousesType house);
		bool operator==(UnitType type) const;
		bool operator!=(UnitType type) const;
		CCPtr<UnitTypeClass> Class;
		HousesType Flagged;
		unsigned char SaveLoadPadding[16];
};

/* `BUILDING.H`'s `BuildingClass`, de-virtualised recorder (RA shape). */
class BuildingClass : public TechnoClass {
	public:
		unsigned IsToRebuild:1;
		unsigned IsToRepair:1;
		operator StructType(void) const;
		BuildingClass(void) : Class(0), Factory(0), ActLike(HOUSE_NONE), BState(0), QueueBState(0), WhoLastHurtMe(HOUSE_NONE), WhomToRepay(0), LastStrength(0) { RTTI = RTTI_BUILDING; };
		BuildingClass(StructType type, HousesType house);
		bool Sell_Back(int flag);
		bool operator==(StructType type) const;
		bool operator!=(StructType type) const;
		COORDINATE Nearby_Location(TechnoClass * techno) const;
		int Anti_Air(void) const;
		int Anti_Armor(void) const;
		int Anti_Infantry(void) const;
		bool Mark(MarkType mark);
		int Value(void) const;
		bool Commence(void);
		bool Repair(bool forced);
		bool Passes_Proximity_Check(CELL cell);
		void Update_Specials(void);
		void Update_Buildables(void);
		void Wall_Update(void);
		bool Is_Building(void) const { return(true); };
		bool Unlimbo(COORDINATE coord);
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
		CDTimerClass<FrameTimerClass> CountDown;
		int BState;
		int QueueBState;
		HousesType WhoLastHurtMe;
		TARGET WhomToRepay;
		int LastStrength;
		CDTimerClass<FrameTimerClass> PlacementDelay;
		unsigned char SaveLoadPadding[32];
};

/* `OVERLAY.H`'s `OverlayClass`, recorder narrowed. */
class OverlayClass : public ObjectClass {
	public:
		OverlayClass(void) : Type(OVERLAY_NONE) {};
		OverlayClass(OverlayType type, CELL cell, HousesType house) : Type(type) { (void)cell; (void)house; };
		OverlayClass(OverlayType type, CELL cell) : Type(type) { (void)cell; };
		OverlayType Type;
};

/* `ANIM.H:45`, de-virtualised over Object. */
class AnimClass : public ObjectClass {
	public:
		AnimClass(void) : Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0) { RTTI = RTTI_ANIM; };
		AnimClass(AnimType type, COORDINATE coord);
		operator AnimType(void) const;
		void Set_Owner(HousesType house);
		void Attach_To(TechnoClass * techno);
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
		BulletClass(BulletType type, TARGET target, TechnoClass * source, int damage, WarheadType warhead, int speed);
		void AI(void);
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
};

/* `TEAM.H:49`, de-virtualised over Abstract. */
class TeamClass : public AbstractClass {
	public:
		unsigned IsLeaveMap:1;
		TeamClass(void) : Class(0), House(0), Center(0), ObjectiveCenter(0), MissionTarget(0), Target(0), Total(0), Risk(0), CurrentMission(0), Member(0) { RTTI = RTTI_TEAM; };
		void Remove(UnitClass * unit);
		void Remove(InfantryClass * infantry);
		void Remove(AircraftClass * aircraft);
		void Assign_Mission(MissionType mission, TARGET target);
		static void Suspend_Teams(int priority, HouseClass * house);
		TeamTypeClass const * Class;
		HouseClass * const House;
		unsigned IsForcedActive:1;
		unsigned IsHasBeen:1;
		unsigned IsFullStrength:1;
		unsigned IsUnderStrength:1;
		unsigned IsReforming:1;
		unsigned IsLagging:1;
		unsigned IsAltered:1;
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

/* `TRIGGER.H:77`'s foreign face: the reached field and the `Spring` the
** house AI fires. */
class TriggerTypeClass;
class SmudgeTypeClass;
class TriggerClass {
	public:
		char IniName[24];
		int AttachCount;
		TriggerTypeClass const * Class;
		TriggerClass(void) : House(HOUSE_NONE), Event(EVENT_NONE), Action((char)0) {};
		bool Spring(HouseClass * house);
		bool Spring(TEventType event, ObjectClass * object);
		bool Spring(EventType event, HousesType house);
		bool Spring(EventType event, HousesType house, int value);
		HousesType House;
		EventType Event;
		char Action;
		char Name[20];
};

/* `TYPE.H:232`'s `AbstractTypeClass`, narrowed. */
class AbstractTypeClass {
	public:
		AbstractTypeClass(void) : RTTI(RTTI_NONE), ID(0), FullName(0) { IniName[0] = '\0'; };
		AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini);
		AbstractTypeClass(NoInitClass const &) : RTTI(RTTI_NONE), ID(0), FullName(0) {};
		RTTIType What_Am_I(void) const { return(RTTI); };
		char const * Name(void) const {return(IniName);};
		void Set_Name(char const * buf) const { strncpy((char *)IniName, buf, sizeof(IniName)); ((char &)IniName[sizeof(IniName)-1]) = '\0'; };
		int Get_Ownable(void) const;
		RTTIType RTTI;
		int ID;
		char IniName[24];
		int FullName;
};


/* `TYPE.H`'s `ObjectTypeClass`, narrowed (RA shape). */
class ObjectTypeClass : public AbstractTypeClass {
	public:
		ObjectTypeClass(void) : IsCrushable(0), IsStealthy(0), IsSelectable(0), IsLegalTarget(0), IsInsignificant(0), IsImmune(0), IsFlammable(0), IsSentient(0), IsFootprint(0), Armor(ARMOR_NONE), MaxStrength(0), ImageData(0), DimensionData(0), RadarIcon(0) { GraphicName[0] = '\0'; };
		ObjectTypeClass(NoInitClass const & x) : AbstractTypeClass(x) {};
		ObjectTypeClass(RTTIType rtti, int id, bool is_sentient, bool is_stealthy, bool is_selectable, bool is_legal_target, bool is_insignificant, bool is_immune, bool is_footprint, int fullname, char const * name);
		bool Is_Foot(void) const {return(RTTI == RTTI_INFANTRYTYPE || RTTI == RTTI_UNITTYPE || RTTI == RTTI_VESSELTYPE || RTTI == RTTI_AIRCRAFTTYPE);};
		char const * Graphic_Name(void) const {if (GraphicName[0] != '\0') return(GraphicName); return(Name());}
		void Dimensions(int & width, int & height) const;
		short const * Occupy_List(bool placement) const;
		short const * Overlap_List(void) const;
		virtual int Max_Pips(void) const;
		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsFlammable:1;
		unsigned IsSentient:1;
		unsigned IsFootprint:1;
		char GraphicName[16];
		ArmorType Armor;
		unsigned short MaxStrength;
		void const * ImageData;
		void * DimensionData;
		void const * RadarIcon;
		static void const * SelectShapes;
		static void const * PipShapes;
};

/* `TYPE.H`'s `TechnoTypeClass`, narrowed (RA shape); the bodies in
** `techno.cpp` define its ctor and query methods. */
class TechnoTypeClass : public ObjectTypeClass {
	public:
		TechnoTypeClass(void) {};
		TechnoTypeClass(NoInitClass const & x) : ObjectTypeClass(x) {};
		TechnoTypeClass(RTTIType rtti, int id, int name, char const * ininame, RemapType remap, int verticaloffset, int primaryoffset, int primarylateral, int secondaryoffset, int secondarylateral, bool is_nominal, bool is_stealthy, bool is_selectable, bool is_legal_target, bool is_insignificant, bool is_immune, bool is_theater, bool is_turret_equipped, bool is_remappable, bool is_footprint, int rotation, SpeedType speed, int horizontaloffset=0);
		bool Who_Can_Build_Me(HousesType house, bool must_have_frame, bool must_have_power) const;
		int Legal_Placement(CELL cell) const;
		bool Is_Two_Shooter(void) const;
		int Raw_Cost(void) const;
		int Get_Ownable(void) const;
		int Time_To_Build(HousesType house) const;
		int Cost_Of(void) const;
		void const * Get_Cameo_Data(void) const;
		int Repair_Cost(void) const;
		int Repair_Step(void) const;
		bool Read_INI(CCINIClass & ini);
		int Max_Passengers(void) const {return(MaxPassengers);};
		RemapType Remap;
		unsigned IsDoubleOwned:1;
		unsigned IsInvisible:1;
		unsigned IsLeader:1;
		unsigned IsScanner:1;
		unsigned IsNominal:1;
		unsigned IsTheater:1;
		unsigned IsTurretEquipped:1;
		unsigned IsRepairable:1;
		unsigned IsCrew:1;
		unsigned IsRemappable:1;
		unsigned IsCloakable:1;
		unsigned IsSelfHealing:1;
		unsigned IsExploding:1;
		unsigned IsTwoShooter:1;
		unsigned IsBuildable:1;
		unsigned IsTransporter:1;
		MZoneType MZone;
		LEPTON ThreatRange;
		int MaxPassengers;
		int SightRange;
		int Cost;
		unsigned Level;
		cnc_long Prerequisite;
		int Risk;
		int Reward;
		MPHType MaxSpeed;
		SpeedType Speed;
		int MaxAmmo;
		cnc_long Ownable;
		void const * CameoData;
		int Rotation;
		int ROT;
		WeaponTypeClass const * PrimaryWeapon;
		WeaponTypeClass const * SecondaryWeapon;
		int HorizontalOffset;
		int VerticalOffset;
		int PrimaryOffset;
		int PrimaryLateral;
		int SecondaryOffset;
		int SecondaryLateral;
		int Points;
		unsigned char Scenario;
		static void const * WakeShapes;
		static void const * TurretShapes;
		static void const * SamShapes;
		static void const * MGunShapes;
};


/* `TYPE.H:587`'s `BuildingTypeClass`, narrowed. */
class BuildingTypeClass : public TechnoTypeClass {
	public:
		bool Flush_For_Placement(CELL cell, HouseClass * house) const;
		static StructType From_Name(char const * name);
		static BuildingTypeClass const & As_Reference(StructType type);
		ObjectClass * Create_One_Of(HouseClass * house) const;
		int Width(void) const;
		int Height(void) const;
		unsigned IsBibbed:1;
		unsigned IsFake:1;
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
};

/* `TYPE.H`'s `UnitTypeClass`, narrowed. */
class UnitTypeClass : public TechnoTypeClass {
	public:
		unsigned IsGapper:1;
		unsigned IsNoFireWhileMoving:1;
		static const int Harvester_Load_List[9];
		static const int Harvester_Dump_List[22];
		static const int Harvester_Load_Count;
		void Turret_Adjust(DirType dir, int & x, int & y) const;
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
};

/* `TYPE.H`'s `InfantryTypeClass`, narrowed. */
typedef enum PipEnum : unsigned char { PIP_EMPTY, PIP_FULL, PIP_COMMANDO, PIP_ENGINEER, PIP_MEDIC, PIP_PRIMARY, PIP_PRI, PIP_NUMBERS, PIP_LETTERF, PIP_DECOY, PIP_COUNT } PipEnum;
class InfantryTypeClass : public TechnoTypeClass {
	public:
		static InfantryType From_Name(char const * name);
		static InfantryTypeClass const & As_Reference(InfantryType type);
		ObjectClass * Create_One_Of(HouseClass * house) const;
		bool Create_And_Place(CELL cell, HousesType house = HOUSE_NONE) const;
		int Full_Name(void) const;
		unsigned IsFemale:1;
		unsigned IsCrawling:1;
		unsigned IsCapture:1;
		unsigned IsFraidyCat:1;
		unsigned IsCivilian:1;
		unsigned IsAvoidingTiberium:1;
		unsigned IsDog:1;
		unsigned IsBomber:1;
		unsigned IsRemapOverride:1;
		void const * OverrideRemap;
		PipEnum Pip;
		unsigned IsEngineer:1;
		InfantryType Type;
		DoInfoStruct DoControls[DO_COUNT];
		DoInfoStruct DoControlsVirtual[DO_COUNT];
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
};

/* `TYPE.H`'s `VesselTypeClass`, narrowed (RA). */
class VesselTypeClass : public TechnoTypeClass {
	public:
		static VesselType From_Name(char const * name);
		VesselType Type;
		unsigned IsSub:1;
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
		unsigned IsAntiGround:1;
		unsigned IsAntiAircraft:1;
		unsigned IsDropping:1;
		unsigned IsSubSurface:1;
		unsigned IsInaccurate:1;
		int ROT;
};

/* `TYPE.H:1832`'s `OverlayTypeClass`, narrowed. */
class OverlayTypeClass : public ObjectTypeClass {
	public:
		ObjectClass * Create_One_Of(HouseClass * house) const;
		void Create_And_Place(CELL cell) const;
		void Draw_It(int x, int y, int frame) const;
		void const * Get_Image_Data(void) const { return(ImageData); }
		unsigned IsTheater:1;
		unsigned IsCrate:1;
		static OverlayType From_Name(char const * name);
		static OverlayTypeClass const & As_Reference(OverlayType type);
		unsigned IsWall:1;
		unsigned IsWooden:1;
		OverlayType Type;
		int FullName;
		LandType Land;
		int DamageLevels;
		int DamagePoints;
};

/* `TYPE.H:137`'s `HouseTypeClass`, narrowed. */
class HouseTypeClass {
	public:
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
		float FirepowerBias;
		float GroundspeedBias;
		float AirspeedBias;
		float ArmorBias;
		float ROFBias;
		float CostBias;
		float BuildSpeedBias;
};

/* `TEAMTYPE.H:81`, narrowed. */
class TeamTypeClass : public AbstractTypeClass {
	public:
		static TeamTypeClass *As_Pointer(char *name);
		static TeamTypeClass const * Suggested_New_Team(HouseClass * house, cnc_ulong uscan, cnc_ulong iscan, bool alertcheck);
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
		TeamMissionStruct MissionList[MAX_TEAM_MISSIONS];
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
		void Increment_Unit_Total(int id, int total);
		void Increment_Unit_Total(int id);
		void Increment_Captured_Unit_Total(int id);
		void Increment_Captured_Unit_Total(int id, int total);
		cnc_long *UnitTotals;
		int UnitCount;
		int InNetworkFormat;
};

/* `VECTOR.H:125`'s `DynamicVectorClass<T>`, narrowed to the reached
** surface: a fixed 1024-slot inline array (the shipped vector grows). */
template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ActiveCount(0) {};
		DynamicVectorClass(int count) : ActiveCount(0) { (void)count; };
		void Delete_All(void) { ActiveCount = 0; };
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
		void * Alloc(void) { if (ActiveCount >= 1024) return(0); void * mem = malloc(sizeof(typename std::remove_pointer<T>::type)); Items[ActiveCount] = (T)mem; ActiveCount++; return(mem); };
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
		void Free_All(void) { ActiveCount = 0; };
		T & operator[](int index) { return(*(T *)(Storage + index * sizeof(T))); };
		T const & operator[](int index) const { return(*(T const *)(Storage + index * sizeof(T))); };
		T * Ptr(int index) { return((T *)(Storage + index * sizeof(T))); };
		T const * Ptr(int index) const { return((T const *)(Storage + index * sizeof(T))); };
	private:
		unsigned char Storage[64 * 512];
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
/* `MAP.H:43`'s `MapClass`, de-virtualised over `SidebarClass` and narrowed
** to the reached surface. */
class RadarClass : public SidebarClass {
	public:
		void Flag_To_Redraw(bool redraw=true);
};
class MapClass : public RadarClass {
	public:
		void Constrained_Look(COORDINATE coord, LEPTON distance, HouseClass * house);
		bool Jam_Cell(CELL cell, HouseClass * house);
		bool UnJam_Cell(CELL cell, HouseClass * house);
		void Map_Cell(CELL cell, HouseClass * house);
		MapClass(void) : MapCellX(0), MapCellY(0), MapCellWidth(0), MapCellHeight(0), TotalValue(0), XSize(0), YSize(0), Size(0), TiberiumGrowthCount(0), TiberiumSpreadCount(0), TiberiumScan(0), PendingObjectPtr(0), PendingObject(0), PendingHouse(HOUSE_NONE), IsTargettingMode(0), IsSellMode(0), Cells(0), ZoneCell(0), ZoneOffset(0) {};
		CellClass * Ensure_Cells(void);
		CellClass & operator[](CELL cell);
		CellClass const & operator[](CELL cell) const;
		CellClass & operator[](int cell);
		CellClass & operator[](COORDINATE coord);
		CellClass const & operator[](COORDINATE coord) const;
		void Sight_From(CELL cell, int range, HouseClass * house, bool friendly);
		void AI(void);
		void AI(KeyNumType input, int dummy1, int dummy2);
		bool Is_Player_Names(void) const;
		char const * Player_Names(int index) const;
		void const * UnitShadow;
		void const * UnitShadowAir;
		bool Coord_To_Pixel(COORDINATE coord, int & x, int & y) const;
		int TacPixelX;
		bool ProximityCheck;
		int TacPixelY;
		CellClass const & operator[](int cell) const;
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
		COORDINATE Nearby_Location(CELL cell, SpeedType speed, int zone, MZoneType mzone, bool force, int locationmod);
		CELL Nearby_Location(CELL cell, SpeedType speed);
		void Radar_Pixel(CELL cell);
		int Cell_Region(CELL cell);
		void Remove_Crate(CELL cell);
		void Zone_Reset(int flags);
		void Place_Random_Crate(void);
		void Shroud_The_Map(HouseClass * house);
		bool In_View(CELL cell);
		bool Is_Cell_Flagged(CELL cell);
		CELL ID(CellClass const * cell) const;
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
		unsigned IsTargettingMode:1;
		unsigned IsSellMode:1;
		unsigned char FadingLight[256];
		unsigned char FadingShade;
		struct LayerList { int Count(void) const { return(0); }; ObjectClass const * operator[](int index) const { (void)index; return(0); }; } Layer[8];
		CellClass * Cells;
		CELL ZoneCell;
		int ZoneOffset;
		RadarClass Column[2];
		unsigned char SaveLoadPadding[1024];
};

/* `RULES.H:39`'s `DifficultyClass`, verbatim fields. */
class DifficultyClass {
	public:
		DifficultyClass(void) : FirepowerBias(0), GroundspeedBias(0), AirspeedBias(0), ArmorBias(0), ROFBias(0), CostBias(0), BuildSpeedBias(0), RepairDelay(0), BuildDelay(0), IsBuildSlowdown(0), IsWallDestroyer(0), IsContentScan(0) {};
		float FirepowerBias;
		float GroundspeedBias;
		float AirspeedBias;
		float ArmorBias;
		float ROFBias;
		float CostBias;
		float BuildSpeedBias;
		float RepairDelay;
		float BuildDelay;
		unsigned IsBuildSlowdown:1;
		unsigned IsWallDestroyer:1;
		unsigned IsWoodDestroyer:1;
		unsigned IsContentScan:1;
};


/* `WARHEAD.H`'s `WarheadTypeClass`, narrowed (RA). */
class WarheadTypeClass {
	public:
		static WarheadTypeClass const * As_Pointer(WarheadType warhead);
		WarheadTypeClass(void) : ID(0), SpreadFactor(0), IsWallDestroyer(0), InfantryDeath(0), IsOrganic(0) { for (int i = 0; i < 16; i++) Modifier[i] = 0; };
		int ID;
		int Modifier[16];
		int SpreadFactor;
		unsigned IsWallDestroyer:1;
		unsigned IsWoodDestroyer:1;
		unsigned IsHE:1;
		int Damage;
		int InfantryDeath;
		unsigned IsOrganic:1;
};

/* `WEAPON.H`'s `WeaponTypeClass`, narrowed (RA). */
class WeaponTypeClass {
	public:
		ThreatType Allowed_Threats(void) const;
		bool Is_Wall_Destroyer(void) const;
		WeaponTypeClass(void) : ID(0), Attack(0), Range(0), ROF(0), Bullet(0), WarheadPtr(0) {};
		static WeaponTypeClass * As_Pointer(WeaponType weapon);
		int ID;
		int Attack;
		int Range;
		int ROF;
		BulletTypeClass const * Bullet;
		WarheadTypeClass const * WarheadPtr;
		unsigned IsSupressed:1;
		unsigned IsTurboBoosted:1;
		unsigned IsElectric:1;
		int MaxSpeed;
		AnimType Anim;
		int Sound;
		int Burst;
};

/* `HOUSE.H`'s `HouseClass`, narrowed to the surface `techno.cpp` reaches:
** fixed answers on both sides of the harness, stored bias fields. */
class HouseClass {
	public:
		cnc_ulong ActiveBScan;
		cnc_ulong ActiveUScan;
		cnc_ulong UScan;
		cnc_long Capacity;
		cnc_long Tiberium;
		CELL FlagHome;
		unsigned IsStarted:1;
		unsigned IsTiberiumShort:1;
		unsigned IsBaseBuilding:1;
		unsigned HarvestedCredits;
		void Harvested(unsigned tiberium);
		bool Flag_Attach(CELL cell, bool set_home = false);
		bool Flag_Attach(UnitClass * object, bool set_home = false);
		bool Flag_Remove(TARGET target, bool set_home = false);
		bool Flag_To_Die(void);
		void Check_Pertinent_Structures(void);
		HouseClass(void) : RTTI(RTTI_HOUSETYPE), ID(-1), ActLike(HOUSE_NONE), Enemy(HOUSE_NONE), IsHuman(0), IsPlayerControl(0), IsDiscovered(0), IsActive(0), IsQueuedMovementToggle(0), FirepowerBias(1), GroundspeedBias(1), AirspeedBias(1), ArmorBias(1), ROFBias(1), CostBias(1), BuildSpeedBias(1), IQ(0), Difficulty(DIFF_NORMAL), Class(0), PointTotal(0), UnitsLost(0), BuildingsLost(0), UnitToTeleport(0), WhoLastHurtMe(HOUSE_NONE), BScan(0), Power(0), Drain(0) {
			for (int i = 0; i < HOUSE_COUNT; i++) { UnitsKilled[i] = 0; BuildingsKilled[i] = 0; }
			DestroyedBuildings = 0; DestroyedUnits = 0; DestroyedInfantry = 0; DestroyedAircraft = 0;
			Control.TechLevel = 0;
		};
		static HouseClass * As_Pointer(HousesType house);
		operator HousesType(void) const;
		bool Is_Ally(HouseClass const * house) const;
		bool Is_Ally(TechnoClass const * techno) const;
		bool Is_Ally(ObjectClass const * object) const;
		bool Is_Ally(HousesType house) const;
		cnc_long Available_Money(void) const;
		void Refund_Money(unsigned money);
		void Spend_Money(unsigned money);
		ZoneType Which_Zone(TechnoClass const * techno) const;
		unsigned IsDefeated:1;
		void Adjust_Threat(int region, int threat_value);
		int QuantityU(int index) const;
		int QuantityI(int index) const;
		int QuantityA(int index) const;
		int QuantityV(int index) const;
		int QuantityB(int index) const;
		void Tracking_Remove(TechnoClass * techno);
		void Tracking_Add(TechnoClass * techno);
		void const * Remap_Table(bool blushing, RemapType remap) const;
		void const * Remap_Table(void) const;
		int Power_Fraction(void) const;
		int Get_Quantity(StructType btype) const;
		int Factory_Count(RTTIType type) const;
		RTTIType RTTI;
		int ID;
		HousesType ActLike;
		HousesType Enemy;
		unsigned IsHuman:1;
		unsigned IsPlayerControl:1;
		unsigned IsDiscovered:1;
		unsigned IsActive:1;
		unsigned IsQueuedMovementToggle:1;
		fixed FirepowerBias;
		fixed GroundspeedBias;
		fixed AirspeedBias;
		fixed ArmorBias;
		fixed ROFBias;
		fixed CostBias;
		fixed BuildSpeedBias;
		int IQ;
		DiffType Difficulty;
		HouseTypeClass * Class;
		int PointTotal;
		int UnitsLost;
		int BuildingsLost;
		int UnitsKilled[HOUSE_COUNT];
		int BuildingsKilled[HOUSE_COUNT];
		UnitTrackerClass * DestroyedBuildings;
		UnitTrackerClass * DestroyedUnits;
		UnitTrackerClass * DestroyedInfantry;
		UnitTrackerClass * DestroyedAircraft;
		TARGET UnitToTeleport;
		HousesType WhoLastHurtMe;
		int BScan;
		unsigned IsThieved:1;
		int RadarSpied;
		cnc_ulong IScan;
		cnc_ulong ActiveIScan;
		TARGET ToCapture;
		SuperClass SuperWeapon[SPC_COUNT];
		cnc_long Power;
		cnc_long Drain;
		unsigned IsVisionary:1;
		unsigned IsGPSActive:1;
		unsigned CurUnits;
		unsigned CurBuildings;
		unsigned CurInfantry;
		unsigned CurAircraft;
		UnitTrackerClass * TotalCrates;
		PlayerColorType RemapColor;
		struct HouseControl { int TechLevel; } Control;
};

typedef enum CrateType : char {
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

/* `RULES.H:60`'s `RulesClass`, narrowed to the fields the house AI reads. */
class RulesClass {
	public:
		int AVMineDamage;
		int APMineDamage;
		int BridgeStrength;
		int CloseEnoughDistance;
		fixed ProneDamageBias;
		fixed C4Delay;
		fixed RandomAnimateTime;
		MPHType Incoming;
		unsigned IsScatter:1;
		int CrushDistance;
		int GemValue;
		int GoldValue;
		int IQCrush;
		int IQGuardArea;
		int OreDumpRate;
		int TiberiumLongScan;
		int TiberiumShortScan;
		unsigned IsAutoCrush:1;
		unsigned IsExplosiveHarvester:1;
		unsigned IsMineAware:1;
		RulesClass(void) : BaseSizeAdd(0), PowerSurplus(0), AttackInterval(0), PowerEmergencyFraction(0), RefineryLimit(0), RefineryRatio(0), BarracksLimit(0), BarracksRatio(0), WarLimit(0), WarRatio(0), DefenseLimit(0), DefenseRatio(0), AALimit(0), AARatio(0), TeslaLimit(0), TeslaRatio(0), HelipadLimit(0), HelipadRatio(0), AirstripLimit(0), AirstripRatio(0), MaxIQ(0), IQProduction(0), IQAircraft(0), IQHarvester(0), InfantryReserve(0), InfantryBaseMult(0), IsComputerParanoid(false), AllowSuperWeapons(false) {};
		int BaseSizeAdd;
		int PowerSurplus;
		int AttackInterval;
		unsigned short PowerEmergencyFraction;
		int RefineryLimit;
		unsigned short RefineryRatio;
		int BarracksLimit;
		unsigned short BarracksRatio;
		int WarLimit;
		unsigned short WarRatio;
		int DefenseLimit;
		unsigned short DefenseRatio;
		int AALimit;
		unsigned short AARatio;
		int TeslaLimit;
		unsigned short TeslaRatio;
		int HelipadLimit;
		unsigned short HelipadRatio;
		int AirstripLimit;
		unsigned short AirstripRatio;
		int MaxIQ;
		int IQProduction;
		int IQAircraft;
		int IQHarvester;
		int InfantryReserve;
		int InfantryBaseMult;
		bool IsComputerParanoid;
		bool AllowSuperWeapons;
		int CloakDelay;
		int BailCount;
		fixed ConditionGreen;
		fixed ConditionYellow;
		fixed ConditionRed;
		int RepairRate;
		int BaseDefenseDelay;
		bool IsTreeTarget;
		bool IsSmartDefense;
		int IQContentScan;
		int SupressRadius;
		fixed NervousBias;
		int TurboBoost;
		int ExplosionSpread;
		int SuspendPriority;
		int RefundPercent;
		int URepairStep;
		int URepairPercent;
		int RepairStep;
		int RepairPercent;
		enum eHealthBarDisplayMode { HB_DAMAGED=0, HB_ALWAYS, HB_SELECTED } HealthBarDisplayMode;
		enum eResourceBarDisplayMode { RB_SELECTED=0, RB_ALWAYS } ResourceBarDisplayMode;
		fixed BuildSpeedBias;
		int CrateRadius;
		int IQScatter;
		int SoloCrateMoney;
		UnitType UnitCrateType;
		CrateType SilverCrate;
		CrateType WoodCrate;
		CrateType WaterCrate;
		unsigned IsMPCrates:1;
		unsigned IsTGrowth:1;
		unsigned IsTSpread:1;
		DifficultyClass Diff[DIFF_COUNT];
};

/* `SESSION.H`'s `SessionClass`, narrowed to the reached field. */
class SessionClass {
	public:
		struct SessionPlayerRecorder { struct Inner { HousesType ID; }; Inner Player; };
		DynamicVectorClass<SessionPlayerRecorder *> Players;
		struct GameOptionsRecorder { int ScenarioIndex; int Bases; int Credits; int Tiberium; int Goodies; int Ghosts; int UnitCount; int AIPlayers; } Options;
		SessionClass(void) : Type(GAME_NORMAL) {};
		GameType Type;
};

typedef enum WaypointEnum : unsigned char {
	WAYPT_HOME = 98,
	WAYPT_REINF,
	WAYPT_SPECIAL,
	WAYPT_COUNT
} WaypointType;

/* `SCENARIO.H`'s `ScenarioClass`, narrowed to the reached field. */
class ScenarioClass {
	public:
		unsigned IsTruckCrate:1;
		ScenarioClass(void) : Scenario(0) {};
		cnc_long Scenario;
		int Waypoint[101];
		int FadeTimer;
		bool IsFadingColor;
		bool IsFadingBW;
};

bool Is_Target_Object(TARGET target);
ObjectClass * As_Object(TARGET target);
TechnoClass * As_Techno(TARGET target);
UnitClass * As_Unit(TARGET target);
BuildingClass * As_Building(TARGET target);
InfantryClass * As_Infantry(TARGET target);
AircraftClass * As_Aircraft(TARGET target);
VesselClass * As_Vessel(TARGET target);
CELL As_Cell(TARGET target);
bool Target_Legal(TARGET target);
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void const * buffer, int x, int y, int width, int height) { (void)buffer; (void)x; (void)y; (void)width; (void)height; };
		void Remap(int x, int y, int width, int height, unsigned char shade) { (void)x; (void)y; (void)width; (void)height; (void)shade; };
		void Draw_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; };
		void Draw_Line(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; };
		void const * Get_Graphic_Buffer(void) const { return(0); };
		int Get_XPos(void) const { return(0); };
		int Get_YPos(void) const { return(0); };
		void Fill_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; };
};
class GraphicBufferClass;
extern GraphicBufferClass * LogicPage;
extern int WindowList[8][8];
#define WINDOWX 0
#define WINDOWY 1
#define WINDOWWIDTH 2
#define WINDOWHEIGHT 3
#define BLACK 0
#define WHITE 15
#define RED 4
#define YELLOW 14
#define TBLACK 0
#define LTGREEN 10
#define BENCH_EVAL_OBJECT 0
inline void BStart(int bench) { (void)bench; };
inline void BEnd(int bench) { (void)bench; };
struct MissionControlEntry { unsigned IsNoThreat:1; unsigned IsZombie:1; unsigned IsRecruitable:1; unsigned IsRetaliate:1; unsigned IsParalyzed:1; unsigned IsScatter:1; int Rate; int Normal_Delay(void) const { return(TICKS_PER_MINUTE * Rate); }; };
extern MissionControlEntry MissionControl[64];
COORDINATE As_Coord(TARGET target);
extern int SpecialDialog;
extern void const * LightningShapes;
#define VOC_SUBSHOW 1
#define VOC_IRON1 2
#define SPC_CHRONO2 1
#define GRAYFADETIME 10
#define KN_LALT 1
#define KN_LCTRL 2
#define KN_LSHIFT 3
#define KN_RMOUSE 4
#define MAX_TEAMS 8
extern bool FormMove;
extern SpeedType FormSpeed;
extern MPHType FormMaxSpeed;
struct TeamFormDataStruct { SpeedType TeamSpeed[8]; MPHType TeamMaxSpeed[8]; };
extern TeamFormDataStruct TeamFormData[32];
TARGET TargetClass(TechnoClass * techno);
void Queue_Mission(TARGET target, MissionType mission, TARGET tarcom, TARGET destination, SpeedType speed, MPHType maxspeed);
void Queue_Mission(TARGET target, MissionType mission, TARGET tarcom, TARGET destination);
class DisplayClass {
	public:
		static DisplayClass * Instance(void);
		static void const * FadingRed;
		static void const * UnitShadow;
		static void const * TransIconset;
		struct LayerRecorder { int Count(void) const { return(0); }; ObjectClass * operator[](int index) const { (void)index; return(0); }; };
		static LayerRecorder Layer[8];
};
extern DisplayClass * Display;
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char RemapTable[256];
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;
extern RemapControlType ColorRemaps[PCOLOR_COUNT];
extern RemapControlType GreyScheme;
extern RemapControlType MetalScheme;
void Disable_Uncompressed_Shapes(void);
void Enable_Uncompressed_Shapes(void);
inline int Lepton_To_Pixel(int lepton) { return(lepton); };
bool Can_Enter_Cell(TechnoClass const * techno, CELL cell);
AnimType Combat_Anim(int damage, WarheadType warhead, LandType land);
void Wide_Area_Damage(COORDINATE coord, int radius, int damage, TechnoClass * source, WarheadType warhead);
void CC_Draw_Pip(int x, int y, PipEnum pip);
void CC_Draw_Pip(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags);
extern DynamicVectorClass<ObjectClass *> CurrentObject;
#define SHAPE_PREDATOR 8
#define SHAPE_GHOST 16
#define SHAPE_FADING 1
#define SHAPE_CENTER 2
#define SHAPE_WIN_REL 4
FacingType Dir_Facing(DirType dir);
bool Is_Target_Aircraft(TARGET target);
bool Is_Target_Cell(TARGET target);
bool Is_Target_Unit(TARGET target);
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, unsigned char * remap);
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags);
void CC_Draw_Shape(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow, DirType rotation, int scale);
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags);
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow);
void CC_Draw_Shape(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, unsigned char * remap);
void CC_Draw_Shape(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, unsigned char shade, DirType rotation, int scale);
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow, DirType rotation, int scale);
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, unsigned char shade, DirType rotation, int scale);
void CC_Draw_Shape(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, unsigned char shade, DirType rotation, int scale);
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow, DirType rotation, int scale);
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, unsigned char shade, DirType rotation, int scale);
#define SDLG_NONE 0
#define SPC_NONE 0
#define HOUSEF_SOVIET 1
#define HOUSEF_ALLIES 2
#define VERSION_RED_ALERT_104 104
#define VERSION_RED_ALERT_107 107
extern int PlayingAgainstVersion;
extern bool NewUnitsEnabled;
#define REFRESH_EOL (-1)

inline int Coord_X(COORDINATE coord);
inline int Coord_Y(COORDINATE coord);
inline COORDINATE XY_Coord(int x, int y);
inline COORDINATE Coord_Cell(CELL cell);
inline DirType Direction(TARGET target);
/* ---- RA coordinate/facing helpers (INLINE.H, recorder forms) ---- */
#ifndef ICON_PIXEL_W
#define ICON_PIXEL_W 256
#endif
#ifndef ICON_PIXEL_H
#define ICON_PIXEL_H 256
#endif
#define VOC_BUZZY1 135
#define VOC_MAD_CHARGE 160
#define VOC_MAD_EXPLODE 161
#define VOC_MINELAY1 4
#define VOC_PLACE_BUILDING_DOWN 75
#define VOC_SANDBAG 33
#define VOC_SQUISH 71
#define VOC_WALLKILL2 106
#define TXT_DEBUG_VEHICLE 1033
#define BENCH_PCP 8
#define LAND_RIVER 8
static unsigned char const Facing32_[256] = {
	0,0,0,0,0,1,1,1,1,1,1,1,1,1,2,2,2,2,2,2,2,2,3,3,3,3,3,3,3,3,3,3,
	3,4,4,4,4,4,4,5,5,5,5,5,5,5,6,6,6,6,6,6,6,7,7,7,7,7,7,7,8,8,8,8,
	8,8,8,9,9,9,9,9,9,9,10,10,10,10,10,10,10,11,11,11,11,11,11,11,12,12,12,12,12,12,12,12,
	13,13,13,13,13,13,13,13,14,14,14,14,14,14,14,14,14,15,15,15,15,15,15,15,15,15,16,16,16,16,16,16,
	16,16,16,16,16,17,17,17,17,17,17,17,17,17,18,18,18,18,18,18,18,18,18,19,19,19,19,19,19,19,19,19,
	19,20,20,20,20,20,20,21,21,21,21,21,21,21,22,22,22,22,22,22,22,23,23,23,23,23,23,23,24,24,24,24,
	24,24,24,25,25,25,25,25,25,25,26,26,26,26,26,26,26,27,27,27,27,27,27,27,28,28,28,28,28,28,28,28,
	29,29,29,29,29,29,29,29,30,30,30,30,30,30,30,30,30,31,31,31,31,31,31,31,31,31,0,0,0,0,0,0
};
inline int Dir_To_32(DirType facing) { return Facing32_[(unsigned char)facing]; };
inline LEPTON Pixel_To_Lepton(int pixel) { return (LEPTON)(((pixel * ICON_LEPTON_W) + (ICON_PIXEL_W / 2) - ((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_PIXEL_W); };
inline COORDINATE Coord_Add(COORDINATE coord1, COORDINATE coord2) {
	int x = (int)(short)((coord1 >> 16) & 0xFFFF) + (int)(short)((coord2 >> 16) & 0xFFFF);
	int y = (int)(short)(coord1 & 0xFFFF) + (int)(short)(coord2 & 0xFFFF);
	return (COORDINATE)(((unsigned short)x << 16) | (unsigned short)y);
};
inline COORDINATE Coord_Snap(COORDINATE coord) { return (coord & 0xFF00FF00) | 0x00800080; };
inline COORDINATE Coord_Whole(COORDINATE coord) { return(coord & 0xFF00FF00); };
inline COORDINATE Coord_Fraction(COORDINATE coord) { return(coord & 0x00FF00FF); };
extern COORDINATE const StoppingCoordAbs[5];
inline COORDINATE XYP_Coord(int x, int y) { return XY_Coord(Pixel_To_Lepton(x), Pixel_To_Lepton(y)); };
static COORDINATE const AdjacentCoord_[8] = { 0xFF000000, 0xFF000100, 0x00000100, 0x01000100, 0x01000000, 0x0100FF00, 0x0000FF00, 0xFF00FF00 };
inline COORDINATE Adjacent_Cell(COORDINATE coord, FacingType dir) { return (Coord_Snap(Coord_Add(AdjacentCoord_[(int)dir & 0x07], coord))); };
inline DirType Direction256(COORDINATE coord1, COORDINATE coord2) {
	int dx = Coord_X(coord2) - Coord_X(coord1);
	int dy = Coord_Y(coord2) - Coord_Y(coord1);
	if (dx == 0 && dy == 0) return (DirType)0;
	if (dx >= 0 && dy >= 0) return (DirType)(dx >= dy ? 64 : 32);
	if (dx < 0 && dy >= 0) return (DirType)(dx <= -dy ? 96 : 32);
	if (dx < 0 && dy < 0) return (DirType)(dx <= dy ? 96 : 160);
	return (DirType)(dx >= -dy ? 64 : 160);
};
inline DirType Direction(COORDINATE coord1, COORDINATE coord2) { return Direction256(coord1, coord2); };
inline DirType Direction8(COORDINATE coord1, COORDINATE coord2) { return Desired_Facing8(Coord_X(coord1), Coord_Y(coord1), Coord_X(coord2), Coord_Y(coord2)); };
inline DirType Direction(CELL cell1, CELL cell2) { return Direction256(Coord_Cell(cell1), Coord_Cell(cell2)); };
inline DirType Direction(TARGET target) { TechnoClass * t = As_Techno(target); return t ? Direction256(0, t->Coord) : (DirType)0; };
inline DirType Direction(ObjectClass const * object) { return object ? Direction256(0, object->Coord) : (DirType)0; };
inline CELL Adjacent_Cell(CELL cell, DirType dir) { return Coord_Cell(Adjacent_Cell(Coord_Cell(cell), (FacingType)(((int)dir >> 5) & 0x07))); };
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed) { (void)base; (void)fixed; return(0); };
void On_Special_Weapon_Targetting(HouseClass * house, bool mode);
void * Get_Image_Data(void);
int Get_Build_Frame_Height(void const * shapefile);
void CC_Draw_Shape(ObjectClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow, DirType rotation, int scale, HousesType house);
TriggerClass * Find_Or_Make(TriggerTypeClass * type);

inline DirType operator+(DirType a, DirType b) { return (DirType)(((int)a + (int)b) & 0xFF); };
template<typename T> static T ABS(T v) { return v < 0 ? -v : v; };
void Shake_The_Screen(int intensity, COORDINATE coord);
void * Get_Image_Data(void const * shapefile, int shapenum);
int Get_Build_Frame_Height(void const * shapefile, int shapenum);
struct Rect;
short const * Coord_Spillage_List(COORDINATE coord, int radius);
short const * Coord_Spillage_List(COORDINATE coord, Rect const & rect, bool nocenter = true);
struct Rect {
	int X; int Y; int W; int H;
	Rect(void) : X(0), Y(0), W(0), H(0) {};
	Rect(int x, int y, int w, int h) : X(x), Y(y), W(w), H(h) {};
	bool Is_Valid(void) const { return(W != 0 || H != 0); }
};
struct GroundTypeRecorder {
	struct GroundEntry { fixed Cost[16]; bool Build; GroundEntry(void) : Build(false) { for (int i = 0; i < 16; i++) Cost[i] = fixed(0); }; };
	GroundEntry Entries[16];
	GroundEntry & operator[](int index) { return(Entries[index]); };
	GroundEntry const & operator[](int index) const { return(Entries[index]); };
};
extern GroundTypeRecorder Ground;
extern bool GameActive;
extern bool IsTanyaDead;
extern bool MPSuperWeaponDisable;
extern bool PendingTimeQuake;
extern TARGET TimeQuakeCenter;
extern int QuakeDelay;
extern fixed ChronoTankDuration;
class MFCD {
	public:
		static void const * Retrieve(char const * name);
};
class TriggerTypeClass {
	public:
		int Type;
		char IniName[24];
		TriggerTypeClass(void) : Type(0) { IniName[0] = '\0'; };
		static TriggerTypeClass * From_Name(char const * name);
};
class SmudgeTypeClass {
	public:
		int Type;
		unsigned IsBib:1;
		SmudgeTypeClass(void) : Type(0), IsBib(0) {};
		static SmudgeTypeClass const & As_Reference(SmudgeType type);
		void Draw_It(int x, int y, int frame) const;
};

extern int CrateShares[CRATE_COUNT];
extern int CrateData[CRATE_COUNT];
extern AnimType CrateAnims[CRATE_COUNT];

/* `TYPE.H`'s `TemplateTypeClass`, narrowed to the cell surface. */
class TemplateTypeClass : public ObjectTypeClass {
	public:
		static TemplateTypeClass const & As_Reference(TemplateType type);
		LandType Land_Type(int icon) const;
		void const * Get_Image_Data(void) const { return(ImageData); }
		TemplateType Type;
		unsigned char Theater;
		unsigned char Width;
		unsigned char Height;
		char const * IniName;
		LandType Land;
};
extern TemplateTypeClass TemplateTypes[TEMPLATE_COUNT];

/* `VESSEL.H`'s `VesselClass`, recorder narrowed (cell only casts). */
class VesselTypeClass;
class VesselClass : public DriveClass {
	public:
		VesselClass(void) : Class(0) { RTTI = RTTI_VESSEL; };
		VesselTypeClass const * Class;
};

class TerrainTypeClass {
	public:
		unsigned IsFlammable:1;
		TerrainTypeClass(void) : IsFlammable(0) {};
};
class TerrainClass : public ObjectClass {
	public:
		TerrainClass(void) : Class(0) {};
		TerrainTypeClass const * Class;
};

/* `INFANTRY.H`'s `InfantryClass`, recorder narrowed (cell only casts). */
class InfantryClass : public FootClass {
	public:
		InfantryClass(void) : Class(0) { RTTI = RTTI_INFANTRY; };
		InfantryTypeClass const * Class;
		unsigned char SaveLoadPadding[32];
};

/* `VORTEX.H`'s `ChronalVortexClass`, recorder. */
class ChronalVortexClass {
	public:
		ChronalVortexClass(void) : Active(false), Position(0), Range(0), Speed(0), Damage(0) {};
		bool Is_Active(void) const { return(Active); };
		void Appear(COORDINATE coordinate);
		void Set_Target(ObjectClass * target);
		bool Active;
		COORDINATE Position;
		int Range;
		int Speed;
		int Damage;
};
extern ChronalVortexClass ChronalVortex;
extern int const GroundColor[LAND_COUNT];
extern int const SnowColor[LAND_COUNT];
extern bool Debug_Passable;
extern CELL CurrentCell;
extern CELL const AdjacentCell[8];
CELL Adjacent_Cell(CELL cell, FacingType dir);
void Fancy_Text_Print(char const * text, unsigned x, unsigned y, RemapControlType * fore, unsigned back, TextPrintType flag, ...);
void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore, unsigned back, TextPrintType flag, ...);
inline COORDINATE Coord_Mid(COORDINATE coord1, COORDINATE coord2) { return(XY_Coord((Coord_X(coord1) + Coord_X(coord2)) >> 1, (Coord_Y(coord1) + Coord_Y(coord2)) >> 1)); }
COORDINATE Coord_Scatter(COORDINATE coord, int scatter);
#define CELL_PIXEL_W 24
#define CELL_PIXEL_H 24
#define BENCH_CELL 10
#define BENCH_OBJECTS 11

void Detach_This_From_All(TARGET target, bool all = false);
#define TIMER_SECOND 60
#define TIMER_MINUTE (TIMER_SECOND*60)
class ScoreClass {
	public:
		ScoreClass(void) : ElapsedTime(0) {};
		cnc_ulong ElapsedTime;
};
extern ScoreClass Score;
inline CrateType & operator++(CrateType & n) { n = (CrateType)(((int)n) + 1); return(n); }
inline CrateType operator++(CrateType & n, int) { CrateType old = n; n = (CrateType)(((int)n) + 1); return(old); }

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

typedef struct {
	char Name[MPLAYER_NAME_MAX];
	int Wins;
	int Kills[MAX_MULTI_GAMES];
	int Color;
} MPlayerScoreType;
extern MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];

class KeyboardClass {
	public:
		bool Down(unsigned short key) const { (void)key; return(false); };
};
extern KeyboardClass * Keyboard;
class GameOptionsClass {
	public:
		int Normalize_Delay(int delay);
		KeyNumType KeyForceMove1;
		KeyNumType KeyForceMove2;
		GameOptionsClass(void) : KeyForceMove1(0), KeyForceMove2(0) {};
};
extern GameOptionsClass Options;

class SpecialClass {
	public:
		SpecialClass(void) : IsJurassic(0), IsCaptureTheFlag(0), IsVisceroids(0), IsEarlyWin(0) {};
		unsigned IsJurassic:1;
		unsigned IsCaptureTheFlag:1;
		unsigned IsVisceroids:1;
		unsigned IsEarlyWin:1;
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
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
		void Draw_Rect(int x1, int y1, int x2, int y2, int color);
		void Draw_Stamp(void const * shapefile, int shapenum, int x, int y, void const * fadingdata, WindowNumberType window);
		void Remap(int x1, int y1, int x2, int y2, void const * remap);
};
extern GraphicBufferClass HiddenPage;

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
		BaseNodeClass * Next_Buildable(void);
};
extern BaseClass Base;

class MessagesClass {
	public:
		void Add_Message(char const * message, int color, int flags, int duration, int x, int y);
};
extern MessagesClass Messages;
extern DynamicVectorClass<AnimClass *> Anims;
extern DynamicVectorClass<BulletClass *> Bullets;

extern HouseTypeClass HouseTypes[HOUSE_COUNT];
extern BuildingTypeClass BuildingTypes[STRUCT_COUNT];
extern TFixedIHeapClass<UnitTypeClass> UnitTypes;
extern TFixedIHeapClass<InfantryTypeClass> InfantryTypes;
extern AircraftTypeClass AircraftTypes[AIRCRAFT_COUNT];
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
inline CELL Coord_Cell(COORDINATE coord) { uint32_t value = coord; return((CELL)(((value >> 8) & 0xFF) | ((value >> 26) & 0x3F))); };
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
inline int Sound_Effect(VocType voc, fixed volume = fixed(1), int variation = 1, signed short panvalue = 0, HousesType house = HOUSE_NONE) { (void)voc; (void)volume; (void)variation; (void)panvalue; (void)house; return(0); }
inline void Sound_Effect(VocType voc, COORDINATE coord, int variation = 1, HousesType house = HOUSE_NONE) { (void)voc; (void)coord; (void)variation; (void)house; }
void Validate_Error(char const * name);
int IRandom(int min, int max);
int Normalize_Delay(int delay);
unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal);
int Bound(int value, int low, int high);
COORDINATE Nearby_Location(COORDINATE coord, bool force);
void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead);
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
inline HouseTypeClass const & HouseTypeClass::As_Reference(HousesType house)
{
	return(HouseTypes[(int)house]);
}
inline OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType type)
{
	return(OverlayTypes[(int)type]);
}

#endif
