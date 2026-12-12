#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Bounded stub-routing attempt for `TIBERIANDAWN/DLLInterface.cpp` (4543 own
// live lines, shipped defines; Lane H2), extended in the dllinterface_td
// unblock wave.
//
// The umbrella route walls at `rawfile.h:269 INVALID_HANDLE_VALUE`
// (cpp2rust abort, Lane H1). This stub routes `function.h` away from the
// umbrella and supplies, in order:
//   1. the scalar/COM surface pinned from the shipped headers (win32shim
//      windows.h types, INVALID_HANDLE_VALUE, SAFEARRAY/HRESULT, CELL/
//      COORDINATE, the scenario/house enums, SHAPE_BUFFER_SIZE,
//      MAP_MAX_CELL_*);
//   2. the shipped `DLLInterface.h` interface surface verbatim (all CNC*
//      structs and request/callback enums, `#pragma pack(1)` included),
//      with only the version include inlined (`CNC_DLL_API_VERSION 0x102`
//      from DLLInterfaceVersion.h) and the MAP_MAX_CELL_* defines dropped
//      (already pinned above from the same header's else-branch);
//   3. the reached `DEFINES.H` enum blocks verbatim (RTTIType,
//      SpecialWeaponType, ThemeType, ActionType, PlayerColorType,
//      LayerType, StructType, OverlayType, InfantryType, UnitType,
//      AircraftType, WeaponType, FacingType, DirType, VocType, VoxType,
//      WindowNumberType, GameEnum) plus the MAP_CELL_*/MAX_PLAYERS/
//      MPLAYER_NAME_MAX/TARGET/KIND constants and the FUNCTION.H inline
//      coordinate helpers (TD 6-bit XY_Cell packing), DISPLAY.H pixel
//      constants, KEYBOARD.H KN_* values and SHAPE.H shape flags;
//   4. the reached EXTERNS.H scalar globals with shipped types;
//   5. forward declarations for the game-core classes the body names
//      (definitions are added per-class as the reached member surface is
//      modelled; see the class section below).
// Provenance for every pinned value is asserted by
// tools/prepare_dllinterface_td.py.
#ifndef DLLINTERFACE_STUB_TD_H
#define DLLINTERFACE_STUB_TD_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>
#include <type_traits>

#ifndef INVALID_HANDLE_VALUE
#define INVALID_HANDLE_VALUE ((void *)-1)
#endif

#define _MAX_PATH 260
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define SHAPE_BUFFER_SIZE 131072L
#define REFRESH_EOL 32767
#define MAP_MAX_CELL_WIDTH 128
#define MAP_MAX_CELL_HEIGHT 128

/* `DEFINES.H` map geometry: 6-bit cell coordinates, 64x64 cells. */
#define MAP_CELL_MAX_X_BITS 6
#define MAP_CELL_MAX_Y_BITS 6
#define MAP_CELL_W (1<<MAP_CELL_MAX_X_BITS)
#define MAP_CELL_H (1<<MAP_CELL_MAX_Y_BITS)
#define MAP_CELL_TOTAL (MAP_CELL_W*MAP_CELL_H)
#define MAX_PLAYERS 6
#define MPLAYER_NAME_MAX 12
#define WAYPT_COUNT 100

/* `DISPLAY.H` pixel/lepton geometry. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H

/* Win32 word packing used by the FUNCTION.H coordinate helpers. */
#ifndef MAKE_LONG
#define MAKE_LONG(l, h) ((cnc_ulong)(((unsigned short)(l)) | (((cnc_ulong)(unsigned short)(h)) << 16)))
#endif
#ifndef LOW_WORD
#define LOW_WORD(l) ((unsigned short)(l))
#endif
#ifndef HIGH_WORD
#define HIGH_WORD(l) ((unsigned short)(((cnc_ulong)(l)) >> 16))
#endif

typedef short CELL;
typedef unsigned int COORDINATE;

/* `DEFINES.H` TARGET + `TARGET.H` KindType. */
typedef unsigned short TARGET;
#define TARGET_MANTISSA 12
#define TARGET_MANTISSA_MASK (~((~0)<<TARGET_MANTISSA))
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
#define TARGET_NONE ((TARGET)0)

/* `WIN32LIB/KEYBOARD.H` reached KN_* values (KA_* over WWKEY_VK_BIT 0x400). */
#define WWKEY_VK_BIT 0x400
#define WWKEY_RLS_BIT 0x800
enum KeyNumConstants {
	KN_NONE = 0,
	KN_LMOUSE = 0x01 | WWKEY_VK_BIT,
	KN_RMOUSE = 0x02 | WWKEY_VK_BIT,
	KN_RLSE_BIT = WWKEY_RLS_BIT
};
typedef int KeyNumType;

/* `WIN32LIB/SHAPE.H` shape drawing flags (reached subset, shipped values). */
enum ShapeFlagConstants {
	SHAPE_NORMAL = 0x0000,
	SHAPE_HORZ_REV = 0x0001,
	SHAPE_VERT_REV = 0x0002,
	SHAPE_SCALING = 0x0004,
	SHAPE_VIEWPORT_REL = 0x0010,
	SHAPE_WIN_REL = 0x0010,
	SHAPE_CENTER = 0x0020,
	SHAPE_BOTTOM = 0x0040,
	SHAPE_FADING = 0x0100,
	SHAPE_PREDATOR = 0x0200,
	SHAPE_COMPACT = 0x0400,
	SHAPE_PRIORITY = 0x0800,
	SHAPE_GHOST = 0x1000,
	SHAPE_SHADOW = 0x2000,
	SHAPE_PARTIAL = 0x4000,
	SHAPE_COLOR = 0x8000
};

/* `AUDIO.H` ContextType: the TU forward-declares it and stores it in
   SoundEffectNameStruct; the shipped enumerators are not reached. */
enum ContextType {
	CONTEXT_NONE = 0,
	CONTEXT_GAME,
	CONTEXT_MENU
};

typedef int HousesType;
enum {
	HOUSE_NONE = -1,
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
	HOUSE_FIRST = HOUSE_GOOD
};

typedef enum ScenarioPlayerEnum : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_GDI,
	SCEN_PLAYER_NOD,
	SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

typedef enum ScenarioDirEnum : char {
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST,
	SCEN_DIR_WEST,
	SCEN_DIR_COUNT,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarEnum : char {
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A,
	SCEN_VAR_B,
	SCEN_VAR_C,
	SCEN_VAR_D,
	SCEN_VAR_COUNT,
	SCEN_VAR_LOSE,
	SCEN_VAR_FIRST = 0
} ScenarioVarType;

/* `DEFINES.H` reached enum blocks, verbatim. */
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

typedef enum SpecialWeaponType : unsigned char {
	SPC_NONE,
	SPC_ION_CANNON,			//	Partical beam from satalite (Akira effect).
	SPC_NUCLEAR_BOMB,			//	Tactical nuclear weapon.
	SPC_AIR_STRIKE				//	Conventional air strike.
} SpecialWeaponType;

typedef enum ThemeType : char {
	THEME_PICK_ANOTHER=-2,
	THEME_NONE=-1,
	THEME_AIRSTRIKE,
	THEME_80MX,
	THEME_CHRG,
	THEME_CREP,
	THEME_DRIL,
	THEME_DRON,
	THEME_FIST,
	THEME_RECON,
	THEME_VOICE,
	THEME_HEAVYG,
	THEME_J1,
	THEME_JDI_V2,
	THEME_RADIO,
	THEME_RAIN,
	THEME_AOI,							// Act On Instinct
	THEME_CCTHANG,						//	C&C Thang
	THEME_DIE,							//	Die!!
	THEME_FWP,							//	Fight, Win, Prevail
	THEME_IND,							//	Industrial
	THEME_IND2,							//	Industrial2
	THEME_JUSTDOIT,					//	Just Do It!
	THEME_LINEFIRE,					//	In The Line Of Fire
	THEME_MARCH,						//	March To Your Doom
	THEME_MECHMAN,						// Mechanical Man
	THEME_NOMERCY,						//	No Mercy
	THEME_OTP,							//	On The Prowl
	THEME_PRP,							//	Prepare For Battle
	THEME_ROUT,							//	Reaching Out
	THEME_HEART,						//
	THEME_STOPTHEM,					//	Stop Them
	THEME_TROUBLE,						//	Looks Like Trouble
	THEME_WARFARE,						//	Warfare
	THEME_BFEARED,						//	Enemies To Be Feared
	THEME_IAM,							// I Am
	THEME_WIN1,							//	Great Shot!
	THEME_MAP1,							// Map subliminal techno "theme".
	THEME_VALKYRIE,					// Ride of the valkyries.

	THEME_COUNT,
	THEME_LAST=THEME_BFEARED,
	THEME_FIRST=0
} ThemeType;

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
	ACTION_ION,				// That target object should be blasted.
	ACTION_NUKE_BOMB,		// That target object should be blasted.
	ACTION_AIR_STRIKE,	// That target object should be blasted.
	ACTION_GUARD_AREA,	// Guard the area/object clicked on.
	ACTION_TOGGLE_PRIMARY,	// Toggle the primary status of the factory.
	ACTION_NO_DEPLOY,

	ACTION_COUNT
} ActionType;

typedef enum PlayerColorType : char {
	REMAP_NONE = -1,
	REMAP_GOLD,
	REMAP_FIRST=REMAP_GOLD,
	REMAP_LTBLUE,
	REMAP_RED,
	REMAP_GREEN,
	REMAP_ORANGE,
	REMAP_BLUE,
	REMAP_LAST=REMAP_BLUE,

	REMAP_COUNT
} PlayerColorType;

typedef enum LayerType : char {
	LAYER_NONE=-1,
	LAYER_GROUND,		// Touching the ground type object (units & buildings).
	LAYER_AIR,			// Flying above the ground (explosions & flames).
	LAYER_TOP,			// Topmost layer (aircraft & bullets).

	LAYER_COUNT,
	LAYER_FIRST=0
} LayerType;

typedef int StructType;
enum {
	STRUCT_NONE=-1,
	STRUCT_WEAP,
	STRUCT_GTOWER,
	STRUCT_ATOWER,
	STRUCT_OBELISK,
	STRUCT_RADAR,
	STRUCT_TURRET,
	STRUCT_CONST,
	STRUCT_REFINERY,
	STRUCT_STORAGE,
	STRUCT_HELIPAD,
	STRUCT_SAM,
	STRUCT_AIRSTRIP,
	STRUCT_POWER,
	STRUCT_ADVANCED_POWER,
	STRUCT_HOSPITAL,
	STRUCT_BARRACKS,
	STRUCT_TANKER,
	STRUCT_REPAIR,
	STRUCT_BIO_LAB,
	STRUCT_HAND,
	STRUCT_TEMPLE,
	STRUCT_EYE,
	STRUCT_MISSION,

	/*
	**	All buildings that are never used as a prerequisite
	**	for construction, follow this point. Typically, this is
	**	limited to civilian structures.
	*/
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
#ifdef OBSOLETE
	STRUCT_ROAD,
#endif
	STRUCT_SANDBAG_WALL,
	STRUCT_CYCLONE_WALL,
	STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL,
	STRUCT_WOOD_WALL,

	STRUCT_COUNT,
	STRUCT_FIRST=0
};

typedef enum OverlayType : char {
	OVERLAY_NONE=-1,
	OVERLAY_CONCRETE,			// Concrete.
	OVERLAY_SANDBAG_WALL,	// Piled sandbags.
	OVERLAY_CYCLONE_WALL,	// Chain-link fence.
	OVERLAY_BRICK_WALL,		// Solid concrete wall.
	OVERLAY_BARBWIRE_WALL,	// Barbed-wire wall.
	OVERLAY_WOOD_WALL,		// Wooden fence.
	OVERLAY_TIBERIUM1,		// Tiberium patch.
	OVERLAY_TIBERIUM2,		// Tiberium patch.
	OVERLAY_TIBERIUM3,		// Tiberium patch.
	OVERLAY_TIBERIUM4,		// Tiberium patch.
	OVERLAY_TIBERIUM5,		// Tiberium patch.
	OVERLAY_TIBERIUM6,		// Tiberium patch.
	OVERLAY_TIBERIUM7,		// Tiberium patch.
	OVERLAY_TIBERIUM8,		// Tiberium patch.
	OVERLAY_TIBERIUM9,		// Tiberium patch.
	OVERLAY_TIBERIUM10,		// Tiberium patch.
	OVERLAY_TIBERIUM11,		// Tiberium patch.
	OVERLAY_TIBERIUM12,		// Tiberium patch.
	OVERLAY_ROAD,				// Road/concrete piece.
	OVERLAY_SQUISH,			// Squish mark for overran infantry.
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

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

typedef int InfantryType;
enum {
	INFANTRY_NONE=-1,
	INFANTRY_E1,				// Mini-gun armed.
	INFANTRY_E2,				// Grenade thrower.
	INFANTRY_E3,				// Rocket launcher.
	INFANTRY_E4,				// Flame thrower equipped.
	INFANTRY_E5,				// Chemical thrower equipped.
	INFANTRY_E7,				// Engineer.
	INFANTRY_RAMBO,			// Commando.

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
	INFANTRY_MOEBIUS,			// Dr. Moebius
	INFANTRY_DELPHI,			// Agent "Delphi"
	INFANTRY_CHAN,				// Dr. Chan

	INFANTRY_COUNT,
	INFANTRY_FIRST=0
};

typedef int UnitType;
enum {
	UNIT_NONE=-1,
	UNIT_HTANK,					// Heavy tank (Mammoth).
	UNIT_MTANK,					// Medium tank (M1).
	UNIT_LTANK,					// Light tank ('Bradly').
	UNIT_STANK,					// Stealth tank (Romulan).
	UNIT_FTANK,					// Flame thrower tank.
	UNIT_VICE,					// Visceroid
	UNIT_APC,					// APC.
	UNIT_MLRS,					// MLRS rocket launcher.
	UNIT_JEEP,					// 4x4 jeep replacement.
	UNIT_BUGGY,					// Rat patrol dune buggy type.
	UNIT_HARVESTER,			// Resource gathering vehicle.
	UNIT_ARTY,					// Artillery unit.
	UNIT_MSAM,					// Anti-Aircraft vehicle.
	UNIT_HOVER,					// Hovercraft.
	UNIT_MHQ,					// Mobile Head Quarters.
	UNIT_GUNBOAT,				// Gunboat
	UNIT_MCV,					// Mobile construction vehicle.
	UNIT_BIKE,					// Nod recon motor-bike.
	UNIT_TRIC,					// Triceratops
	UNIT_TREX,					//	Tyranosaurus Rex
	UNIT_RAPT,					//	Velociraptor
	UNIT_STEG,					//	Stegasaurus

#ifdef PETROGLYPH_EXAMPLE_MOD
	UNIT_NUKE_TANK,			// Mammoth with a nuke
#endif

	UNIT_COUNT,
	UNIT_FIRST=0
};

typedef int AircraftType;
enum {
	AIRCRAFT_TRANSPORT,			// Transport helicopter.
	AIRCRAFT_A10,					// Ground attack plane.
	AIRCRAFT_HELICOPTER,			// Apache gunship.
	AIRCRAFT_CARGO,				// Cargo plane.
	AIRCRAFT_ORCA,					// Nod attack helicopter.

	AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1,
	AIRCRAFT_FIRST=0
};

typedef enum WeaponType : char {
	WEAPON_NONE=-1,

	WEAPON_RIFLE,
	WEAPON_CHAIN_GUN,
	WEAPON_PISTOL,
	WEAPON_M16,
	WEAPON_DRAGON,
	WEAPON_FLAMETHROWER,
	WEAPON_FLAME_TONGUE,
	WEAPON_CHEMSPRAY,
	WEAPON_GRENADE,
	WEAPON_75MM,
	WEAPON_105MM,
	WEAPON_120MM,
	WEAPON_TURRET_GUN,
	WEAPON_MAMMOTH_TUSK,
	WEAPON_MLRS,
	WEAPON_155MM,
	WEAPON_M60MG,
	WEAPON_TOMAHAWK,
	WEAPON_TOW_TWO,
	WEAPON_NAPALM,
	WEAPON_OBELISK_LASER,
	WEAPON_NIKE,
	WEAPON_HONEST_JOHN,
	WEAPON_STEG,
	WEAPON_TREX,

#ifdef PETROGLYPH_EXAMPLE_MOD
	WEAPON_NUKE_LOB,
#endif PETROGLYPH_EXAMPLE_MOD

	WEAPON_COUNT
} WeaponType;

typedef int FacingType;
enum {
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
};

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

typedef enum VocType : char{
	VOC_NONE=-1,

	VOC_RAMBO_PRESENT,//	"I've got a present for	ya"
	VOC_RAMBO_CMON,	//	"c'mon"
	VOC_RAMBO_UGOTIT,	//	"you got it"
	VOC_RAMBO_COMIN,	//	"keep 'em commin'"
	VOC_RAMBO_LAUGH,	//	"hahaha"
	VOC_RAMBO_LEFTY,	//	"that was left handed"
	VOC_RAMBO_NOPROB,	//	"no problem"
//	VOC_RAMBO_OHSH,	//	"oh shiiiiii...."
	VOC_RAMBO_ONIT,	//	"I'm on it"
	VOC_RAMBO_YELL,	//	"ahhhhhhh"
	VOC_RAMBO_ROCK,	//	"time to rock and roll"
	VOC_RAMBO_TUFF,	//	"real tuff guy"
	VOC_RAMBO_YEA,		//	"yea"
	VOC_RAMBO_YES,		//	"yes"
	VOC_RAMBO_YO,		//	"yo"

	VOC_GIRL_OKAY,		// "okay"
	VOC_GIRL_YEAH,		// "yeah?"
	VOC_GUY_OKAY,		//	"okay"
	VOC_GUY_YEAH,		// "yeah?"

	VOC_2DANGER,		//	"negative, too dangerous"
	VOC_ACKNOWL,		//	"acknowledged"
	VOC_AFFIRM,			//	"affirmative"
	VOC_AWAIT,			//	"awaiting orders"
//	VOC_BACKUP,			//	"send backup"
//	VOC_HELP,			//	"send help"
	VOC_MOVEOUT,		//	"movin' out"
	VOC_NEGATIVE,		//	"negative"
	VOC_NO_PROB,		//	"not a problem"
	VOC_READY,			//	"ready and waiting"
	VOC_REPORT,			//	"reporting"
	VOC_RIGHT_AWAY,	//	"right away sir"
	VOC_ROGER,			//	"roger"
//	VOC_SIR,				//	"sir?"
//	VOC_SQUAD,			//	"squad reporting"
//	VOC_PRACTICE,		//	"target practice"
	VOC_UGOTIT,			//	"you got it"
	VOC_UNIT,			//	"unit reporting"
	VOC_VEHIC,			//	"vehicle reporting"
	VOC_YESSIR,			//	"yes sir"

	VOC_BAZOOKA,		//	Gunfire
	VOC_BLEEP,			//	Clean metal bing
	VOC_BOMB1,			//	Crunchy parachute bomb type explosion
	VOC_BUTTON,			//	Dungeon Master button click
	VOC_RADAR_ON,		//	Elecronic static with beeps
	VOC_CONSTRUCTION,	//	construction sounds
	VOC_CRUMBLE,		//	muffled crumble sound
	VOC_FLAMER1,		//	flame thrower
	VOC_RIFLE,			//	rifle shot
	VOC_M60,				//	machine gun burst -- 6 rounds
	VOC_GUN20,			//	bat hitting heavy metal door
	VOC_M60A,			//	medium machine gun burst
	VOC_MINI,			//	mini gun burst
	VOC_RELOAD,			//	gun clip reload
	VOC_SLAM,			//	metal plates slamming together
	VOC_HVYGUN10,		//	loud sharp cannon
	VOC_ION_CANNON,	//	partical beam
	VOC_MGUN11,			//	alternate tripple burst
	VOC_MGUN2,			//	M-16 tripple burst
	VOC_NUKE_FIRE,		//	long missile sound
	VOC_NUKE_EXPLODE,	//	long but not loud explosion
	VOC_LASER,			//	humming laser beam
	VOC_LASER_POWER,	//	warming up sound of laser beam
	VOC_RADAR_OFF,		//	doom door slide
	VOC_SNIPER,			//	silenced rifle fire
	VOC_ROCKET1,		//	rocket launch variation #1
	VOC_ROCKET2,		//	rocket launch variation #2
	VOC_MOTOR,			//	dentists drill
	VOC_SCOLD,			//	cannot perform action feedback tone
	VOC_SIDEBAR_OPEN,	//	xylophone clink
	VOC_SIDEBAR_CLOSE,//	xylophone clink
	VOC_SQUISH2,		//	crushing infantry
	VOC_TANK1,			//	sharp tank fire with recoil
	VOC_TANK2,			//	sharp tank fire
	VOC_TANK3,			//	sharp tank fire
	VOC_TANK4,			//	big gun tank fire
	VOC_UP,				//	credits counting up
	VOC_DOWN,			//	credits counting down
	VOC_TARGET,			//	target sound
	VOC_SONAR,			//	sonar echo
	VOC_TOSS,			//	air swish
	VOC_CLOAK,			//	stealth tank
	VOC_BURN,			//	burning crackle
	VOC_TURRET,			//	muffled gunfire
	VOC_XPLOBIG4,		//	very long muffled explosion
	VOC_XPLOBIG6,		//	very long muffled explosion
	VOC_XPLOBIG7,		//	very long muffled explosion
	VOC_XPLODE,			//	long soft muffled explosion
	VOC_XPLOS,			//	short crunchy explosion
	VOC_XPLOSML2,		//	muffled mechanical explosion

	VOC_SCREAM1,		//	short infantry scream
	VOC_SCREAM3,		//	short infantry scream
	VOC_SCREAM4,		//	short infantry scream
	VOC_SCREAM5,		//	short infantry scream
	VOC_SCREAM6,		//	short infantry scream
	VOC_SCREAM7,		//	short infantry scream
	VOC_SCREAM10,		//	short infantry scream
	VOC_SCREAM11,		//	short infantry scream
	VOC_SCREAM12,		//	short infantry scream
	VOC_YELL1,			//	long infantry scream

	VOC_YES,				//	"Yes?"
	VOC_COMMANDER,		//	"Commander?"
	VOC_HELLO,			//	"Hello?"
	VOC_HMMM,			//	"Hmmm?"
//	VOC_PROCEED1,		//	"I will proceed, post haste."
//	VOC_PROCEED2,		//	"I will proceed, at once."
//	VOC_PROCEED3,		//	"I will proceed, immediately."
//	VOC_EXCELLENT1,	//	"That is an excellent plan."
//	VOC_EXCELLENT2,	//	"Yes, that is an excellent plan."
	VOC_EXCELLENT3,	//	"A wonderful plan."
//	VOC_EXCELLENT4,	//	"Asounding plan of action commander."
//	VOC_EXCELLENT5,	//	"Remarkable contrivance."
	VOC_OF_COURSE,		//	"Of course."
	VOC_YESYES,			//	"Yes yes yes."
	VOC_QUIP1,			//	"Mind the Tiberium."
//	VOC_QUIP2,			//	"A most remarkable  Metasequoia Glyptostroboides."
	VOC_THANKS,			//	"Thank you."

	VOC_CASHTURN,		// Sound of money being piled up.
	VOC_BLEEPY3,		// Clean computer bleep sound.

	VOC_DINOMOUT,		// Movin' out in dino-speak.
	VOC_DINOYES,		// Yes Sir in dino-speak.
	VOC_DINOATK1,		// Dino attack sound.
	VOC_DINODIE1,		// Dino die sound.

	VOC_BEACON,			// Beacon sound.

#ifdef PETROGLYPH_EXAMPLE_MOD
	VOC_NUKE_LOB,		// Modded unit firing sound
#endif

	VOC_COUNT,
	VOC_BUILD_SELECT=VOC_TARGET,
	VOC_FIRST=0
} VocType;

typedef enum VoxType : char{
	VOX_NONE=-1,
	VOX_ACCOMPLISHED,					//	mission accomplished
	VOX_FAIL,							//	your mission has failed
	VOX_NO_FACTORY,					//	unable to comply, building in progress
	VOX_CONSTRUCTION,					//	construction complete
	VOX_UNIT_READY,					// unit ready
	VOX_NEW_CONSTRUCT,				//	new construction options
	VOX_DEPLOY,							//	cannot deploy here
	VOX_DEAD_GDI,						//	GDI unit destroyed
	VOX_DEAD_NOD,						//	Nod unit destroyed
	VOX_DEAD_CIV,						//	civilian killed
//	VOX_AFFIRMATIVE,					//	affirmative
//	VOX_NEGATIVE,						//	negative
//	VOX_UPGRADE_UNIT,					//	upgrade complete, new unit available
//	VOX_UPGRADE_STRUCT,				//	upgrade complete, new structure available
	VOX_NO_CASH,						//	insufficient funds
	VOX_CONTROL_EXIT,					//	battle control terminated
	VOX_REINFORCEMENTS,				//	reinforcements have arrived
	VOX_CANCELED,						//	canceled
	VOX_BUILDING,						//	building
	VOX_LOW_POWER,						//	low power
	VOX_NO_POWER,						//	insufficient power
	VOX_NEED_MO_MONEY,				//	need more funds
	VOX_BASE_UNDER_ATTACK,			//	our base is under attack
	VOX_INCOMING_MISSILE,			//	incoming missile
	VOX_ENEMY_PLANES,					//	enemy planes approaching
	VOX_INCOMING_NUKE,				//	nuclear warhead approaching - "NUKE1"
//	VOX_RADIATION_OK,					//	radiation levels are acceptable
//	VOX_RADIATION_FATAL,				//	radiation levels are fatal
	VOX_UNABLE_TO_BUILD,				//	unable to build more
	VOX_PRIMARY_SELECTED,			//	primary building selected
//	VOX_REPAIRS_COMPLETE,			//	repairs completed
	VOX_NOD_CAPTURED,					//	Nod building captured
	VOX_GDI_CAPTURED,					//	GDI building captured
//	VOX_STRUCTURE_SOLD,				//	structure sold
	VOX_ION_CHARGING,					//	ion cannon charging
	VOX_ION_READY,						//	ion cannon ready
	VOX_NUKE_AVAILABLE,				//	nuclear weapon available
	VOX_NUKE_LAUNCHED,				//	nuclear weapon launched - "NUKLNCH1"
	VOX_UNIT_LOST,						//	unit lost
	VOX_STRUCTURE_LOST,				// structure lost
	VOX_NEED_HARVESTER,				// need harvester
	VOX_SELECT_TARGET,				// select target
	VOX_AIRSTRIKE_READY,				// airstrike ready
	VOX_NOT_READY,						//	not ready
	VOX_TRANSPORT_SIGHTED,			// Nod transport sighted
	VOX_TRANSPORT_LOADED,			// Nod transport loaded
	VOX_PREPARE,						//	enemy approaching
	VOX_NEED_MO_CAPACITY,			//	silos needed
	VOX_SUSPENDED,						//	on hold
	VOX_REPAIRING,						//	repairing
	VOX_ENEMY_STRUCTURE,				//	enemy structure destroyed
	VOX_GDI_STRUCTURE,				//	GDI structure destroyed
	VOX_NOD_STRUCTURE,				//	NOD structure destroyed
	VOX_ENEMY_UNIT,					// Enemy unit destroyed.
//	VOX_GOLD_UNIT,						//	gold unit destroyed
//	VOX_GOLD_STRUCTURE,				//	gold structure destroyed
//	VOX_GOLD_ONLINE,					//	gold player online
//	VOX_GOLD_OFFLINE,					//	gold player has departed
//	VOX_GOLD_LOST,						//	gold player destroyed
//	VOX_GOLD_WON,						//	gold player is victorious
//	VOX_RED_UNIT,						//	red unit destroyed
//	VOX_RED_STRUCTURE,				//	red structure destroyed
//	VOX_RED_ONLINE,					//	red player online
//	VOX_RED_OFFLINE,					//	red player has departed
//	VOX_RED_LOST,						//	red player destroyed
//	VOX_RED_WON,						//	red player is victorious
//	VOX_GREY_UNIT,						//	grey unit destroyed
//	VOX_GREY_STRUCTURE,				//	grey structure destroyed
//	VOX_GREY_ONLINE,					//	grey player online
//	VOX_GREY_OFFLINE,					//	grey player has departed
//	VOX_GREY_LOST,						//	grey player destroyed
//	VOX_GREY_WON,						//	grey player is victorious
//	VOX_ORANGE_UNIT,					//	orange unit destroyed
//	VOX_ORANGE_STRUCTURE,			//	orange structure destroyed
//	VOX_ORANGE_ONLINE,				//	orange player online
//	VOX_ORANGE_OFFLINE,				//	orange player has departed
//	VOX_ORANGE_LOST,					//	orange player destroyed
//	VOX_ORANGE_WON,					//	orange player is victorious
//	VOX_GREEN_UNIT,					//	green unit destroyed
//	VOX_GREEN_STRUCTURE,				//	green structure destroyed
//	VOX_GREEN_ONLINE,					//	green player online
//	VOX_GREEN_OFFLINE,				//	green player has departed
//	VOX_GREEN_LOST,					//	green player destroyed
//	VOX_GREEN_WON,						//	green player is victorious
//	VOX_BLUE_UNIT,						//	blue unit destroyed
//	VOX_BLUE_STRUCTURE,				//	blue structure destroyed
//	VOX_BLUE_ONLINE,					//	blue player online
//	VOX_BLUE_OFFLINE,					//	blue player has departed
//	VOX_BLUE_LOST,						//	blue player destroyed
//	VOX_BLUE_WON,						//	blue player is victorious

	VOX_COUNT,
//	VOX_MULTI_UNIT			= VOX_GOLD_UNIT,
//	VOX_MULTI_STRUCTURE	= VOX_GOLD_STRUCTURE,
//	VOX_MULTI_ONLINE		= VOX_GOLD_ONLINE,
//	VOX_MULTI_OFFLINE		= VOX_GOLD_OFFLINE,
//	VOX_MULTI_LOST			= VOX_GOLD_LOST,
//	VOX_MULTI_WON			= VOX_GOLD_WON,

	VOX_FIRST=0
} VoxType;

typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,				// Full screen window.
	WINDOW_ERROR,				// Library error window.
	WINDOW_TACTICAL,			// Tactical map window.
	WINDOW_MENU,				// Main selection menu.
	WINDOW_SIDEBAR,			// Sidebar (buildable list) window.
	WINDOW_EDITOR,				// Scenario editor window.
	WINDOW_CUSTOM,				// Window that can be altered depending on circumstances
	WINDOW_VIRTUAL				// Window that is used when we want to capture rendering information without actually rendering. ST - 1/15/2019 3:03PM
} WindowNumberType;

typedef enum GameEnum : unsigned char {
	GAME_NORMAL,			// not multiplayer
	GAME_MODEM,				// modem game
	GAME_NULL_MODEM,		// NULL-modem
	GAME_IPX,				// IPX Network game
	GAME_INTERNET,			// WInsock game
	GAME_GLYPHX_MULTIPLAYER		// Multiplayer game controlled by the GLYPHX engine. ST - 3/12/2019 10:04AM
} GameType;

/* `DEFINES.H` second reached enum batch, verbatim. */
typedef enum BulletType : char {
	BULLET_NONE=-1,
	BULLET_SNIPER,			// Sniper bullet.
	BULLET_BULLET,			// Small arms
	BULLET_APDS,			// Armor piercing projectile.
	BULLET_HE,			 	// High explosive shell.
	BULLET_SSM,				// Surface to surface small missile type.
	BULLET_SSM2,			// MLRS missile.
	BULLET_SAM,				// Fast homing anti-aircraft missile.
	BULLET_TOW,				// TOW anti-vehicle short range missile.
	BULLET_FLAME,			// Flame thrower flame.
	BULLET_CHEMSPRAY,		// Chemical weapon spray.
	BULLET_NAPALM,			// Napalm bomblet.
	BULLET_GRENADE,		// Hand tossed grenade.
	BULLET_LASER,			// Laser beam from obelisk
	BULLET_NUKE_UP,  		// Nuclear Missile on its way down
	BULLET_NUKE_DOWN,		// Nuclear Missile on its way up
	BULLET_HONEST_JOHN,	// SSM with napalm warhead.
	BULLET_SPREADFIRE,	// Chain gun bullets.
	BULLET_HEADBUTT,		// Stegosaurus, Triceratops head butt
	BULLET_TREXBITE,		// Tyrannosaurus Rex's bite - especially bad for infantry

#ifdef PETROGLYPH_EXAMPLE_MOD
	BULLET_NUKE_LOB,		// Nuke projectile
#endif //PETROGLYPH_EXAMPLE_MOD

	BULLET_COUNT,
	BULLET_FIRST=0
} BulletType;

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

typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1=0,					// Large fireball explosion (bulges rightward).
	ANIM_GRENADE,					// Genade (dirt type) explosion.
	ANIM_FRAG1,						// Medium fragment throwing explosion -- short decay.
	ANIM_FRAG2,						// Medium fragment throwing explosion -- long decay.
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
	ANIM_FLAME_N,					// Flame thrower firing north.
	ANIM_FLAME_NE,					//	Flame thrower firing north east.
	ANIM_FLAME_E,					// Flame thrower firing east.
	ANIM_FLAME_SE,					// Flame thrower firing south east.
	ANIM_FLAME_S,					// Flame thrower firing south.
	ANIM_FLAME_SW,					// Flame thrower firing south west.
	ANIM_FLAME_W,					// Flame thrower firing west.
	ANIM_FLAME_NW,					// Flame thrower firing north west.
	ANIM_CHEM_N,					// Chem sprayer firing north.
	ANIM_CHEM_NE,					//	Chem sprayer firing north east.
	ANIM_CHEM_E,					// Chem sprayer firing east.
	ANIM_CHEM_SE,					// Chem sprayer firing south east.
	ANIM_CHEM_S,					// Chem sprayer firing south.
	ANIM_CHEM_SW,					// Chem sprayer firing south west.
	ANIM_CHEM_W,					// Chem sprayer firing west.
	ANIM_CHEM_NW,					// Chem sprayer firing north west.
	ANIM_FIRE_SMALL,				// Small flame animation.
	ANIM_FIRE_MED,					// Medium flame animation.
	ANIM_FIRE_MED2,				// Medium flame animation (oranger).
	ANIM_FIRE_TINY,				// Very tiny flames.
	ANIM_MUZZLE_FLASH,			// Big cannon flash (with translucency).
#ifdef NEVER
	ANIM_E1_ROT_FIRE,				// Infantry decay animations.
	ANIM_E1_ROT_GRENADE,
	ANIM_E1_ROT_GUN,
	ANIM_E1_ROT_EXP,
	ANIM_E2_ROT_FIRE,
	ANIM_E2_ROT_GRENADE,
	ANIM_E2_ROT_GUN,
	ANIM_E2_ROT_EXP,
	ANIM_E3_ROT_FIRE,
	ANIM_E3_ROT_GRENADE,
	ANIM_E3_ROT_GUN,
	ANIM_E3_ROT_EXP,
	ANIM_E4_ROT_FIRE,
	ANIM_E4_ROT_GRENADE,
	ANIM_E4_ROT_GUN,
	ANIM_E4_ROT_EXP,
#endif
	ANIM_SMOKE_M,					// Smoke rising from ground.
	ANIM_BURN_SMALL,				// Small combustable fire effect (with trail off).
	ANIM_BURN_MED,					// Medium combustable fire effect (with trail off).
	ANIM_BURN_BIG,					// Large combustable fire effect (with trail off).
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
	ANIM_ION_CANNON,
	ANIM_ATOM_BLAST,
	ANIM_CRATE_DEVIATOR,			// Red finned missile.
	ANIM_CRATE_DOLLAR,			// Dollar sign.
	ANIM_CRATE_EARTH,				// Cracked Earth.
	ANIM_CRATE_EMPULSE,			// Plasma ball.
	ANIM_CRATE_INVUN,				// Orange sphere with green rings.
	ANIM_CRATE_MINE,				// Spiked mine.
	ANIM_CRATE_RAPID,				// Red skull.
	ANIM_CRATE_STEALTH,			// Cloaking sphere.
	ANIM_CRATE_MISSILE,			// Green finned missile.
	ANIM_ATOM_DOOR,
	ANIM_MOVE_FLASH,
	ANIM_OILFIELD_BURN,
	ANIM_TRIC_DIE,
	ANIM_TREX_DIE,
	ANIM_STEG_DIE,
	ANIM_RAPT_DIE,
	ANIM_CHEM_BALL,				// Chemical warrior explosion.
	ANIM_FLAG,					// CTF flag.
	ANIM_BEACON,				// Beacon.

	ANIM_FIRE_SMALL_VIRTUAL,		// Small flame animation (virtual).
	ANIM_FIRE_MED_VIRTUAL,			// Medium flame animation (virtual).
	ANIM_FIRE_MED2_VIRTUAL,			// Medium flame animation (oranger) (virtual).
	ANIM_FIRE_TINY_VIRTUAL,			// Very tiny flames (virtual).
	ANIM_BEACON_VIRTUAL,			// Beacon (virtual).

	ANIM_COUNT,
	ANIM_FIRST=0
} AnimType;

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

typedef enum CloakType : unsigned char {
	UNCLOAKED,			// Completely visible (normal state).
	CLOAKING,			// In process of claoking.
	CLOAKED,				// Completely cloaked (invisible).
	UNCLOAKING			// In process of uncloaking.
} CloakType;

typedef enum MissionType : char {
	MISSION_NONE=-1,

	MISSION_SLEEP,				// Do nothing whatsoever.
	MISSION_ATTACK,			// Attack nearest enemy.
	MISSION_MOVE,				// Guard location or unit.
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
	MISSION_TIMED_HUNT,		// Wait a while, then go into HUNT (multiplayer AI)
	MISSION_UNLOAD,			// Search for and deliver cargo.
	MISSION_SABOTAGE,			//	Move into in order to destroy.
	MISSION_CONSTRUCTION,	// Building buildup operation.
	MISSION_DECONSTRUCTION,	// Building builddown operation.
	MISSION_REPAIR,			// Repair process mission.
	MISSION_RESCUE,
	MISSION_MISSILE,

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

typedef enum WarheadType : char{
	WARHEAD_NONE=-1,

	WARHEAD_SA,					// Small arms -- good against infantry.
	WARHEAD_HE,					//	High explosive -- good against buildings & infantry.
	WARHEAD_AP,					// Amor piercing -- good against armor.
	WARHEAD_FIRE,				// Incendiary -- Good against flammables.
	WARHEAD_LASER,				// Light Amplification of Stimulated Emission of Radiation.
	WARHEAD_PB,					// Particle beam (neutron beam).
	WARHEAD_FIST,				// punching in hand-to-hand combat
	WARHEAD_FOOT,				// kicking in hand-to-hand combat
	WARHEAD_HOLLOW_POINT,	// Sniper bullet type.
	WARHEAD_SPORE,				// Spores from blossom tree - affect infantry only
	WARHEAD_HEADBUTT,			// Other dinosaurs butt into people
	WARHEAD_FEEDME,			// T-Rex eats people, hurts vehicles/buildings

	WARHEAD_COUNT
} WarheadType;

typedef enum LandType : unsigned char {
	LAND_CLEAR,		// "Clear" terrain.
	LAND_ROAD,		// Road terrain.
	LAND_WATER,		// Water.
	LAND_ROCK,		// Impassable rock.
	LAND_WALL,		// Wall (blocks movement).
	LAND_TIBERIUM,	// Tiberium field.
	LAND_BEACH,		//	Beach terrain.

	LAND_COUNT
} LandType;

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

typedef enum RadarEnum : unsigned char
{
	RADAR_NONE,	// Radar map doesn't exist at all
	RADAR_OFF,	// Radar map is present, but displayed as off and non-interactive
	RADAR_ON	// Radar map is present, visible, and fully interactive
} RadarEnum;

typedef enum ResultType : unsigned char {
	RESULT_NONE,				// No damage was taken by the target.
	RESULT_LIGHT,				// Some damage was taken, but no state change occurred.
	RESULT_HALF,				// Damaged to below half strength (only returned on transition).
	RESULT_MAJOR,				// Damaged down to 1 hit point.
	RESULT_DESTROYED,			// Damaged to complete destruction.
} ResultType;

/* `DEFINES.H` TemplateType, verbatim. */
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

/* Shipped `DLLInterface.h` interface surface, verbatim apart from the
   inlined version define and the dropped MAP_MAX_CELL_* defines. */
//
// TiberianDawn.DLL and RedAlert.dll and corresponding source code is free
// software: you can redistribute it and/or modify it under the terms of
// the GNU General Public License as published by the Free Software Foundation,
// either version 3 of the License, or (at your option) any later version.

// TiberianDawn.DLL and RedAlert.dll and corresponding source code is distributed
// in the hope that it will be useful, but with permitted additional restrictions
// under Section 7 of the GPL. See the GNU General Public License in LICENSE.TXT
// distributed with this program. You should have received a copy of the
// GNU General Public License along with permitted additional restrictions
// with this program. If not, see https://github.com/electronicarts/CnC_Remastered_Collection




struct CarryoverObjectStruct;


/*
** DLL Interface version
**
**
**
*/
#define CNC_DLL_API_VERSION 0x102



#define MAX_EXPORT_CELLS			(128 * 128)



/*
** Interface structs require stricter packing
**
**
*/
#pragma pack(push)
#pragma pack(1)




/**************************************************************************************
**
** Game state request types
**
**
*/
enum GameStateRequestEnum {
	GAME_STATE_NONE,
	GAME_STATE_STATIC_MAP,
	GAME_STATE_DYNAMIC_MAP,
	GAME_STATE_LAYERS,
	GAME_STATE_SIDEBAR,
	GAME_STATE_PLACEMENT,
	GAME_STATE_SHROUD,
	GAME_STATE_OCCUPIER,
	GAME_STATE_PLAYER_INFO
};




/**************************************************************************************
**
** Static map data (tiles)
**
**
*/
struct CNCStaticCellStruct {
	char	TemplateTypeName[32];
	int	IconNumber;
};



enum CnCTheaterType {
	CNC_THEATER_NONE=-1,
	CNC_THEATER_DESERT,
	CNC_THEATER_JUNGLE,
	CNC_THEATER_TEMPERATE,
	CNC_THEATER_WINTER,

	CNC_THEATER_COUNT,
	CNC_THEATER_FIRST=0
};


struct CNCMapDataStruct {
	int	MapCellX;
	int	MapCellY;
	int	MapCellWidth;
	int	MapCellHeight;
	int	OriginalMapCellX;
	int	OriginalMapCellY;
	int	OriginalMapCellWidth;
	int	OriginalMapCellHeight;

	CnCTheaterType Theater;
	char ScenarioName[_MAX_FNAME+_MAX_EXT];

	CNCStaticCellStruct StaticCells[MAX_EXPORT_CELLS];
};




/**************************************************************************************
**
**  Object type enum
**
**
*/
#define DLL_LAYER_COUNT 3

enum DllObjectTypeEnum {
	UNKNOWN,
	INFANTRY,
	UNIT,
	AIRCRAFT,
	BUILDING,
	TERRAIN,
	ANIM,
	BULLET,
	OVERLAY,
	SMUDGE,
	OBJECT,
	SPECIAL,
	INFANTRY_TYPE,
	UNIT_TYPE,
	AIRCRAFT_TYPE,
	BUILDING_TYPE,
	VESSEL,
	VESSEL_TYPE
};



/**************************************************************************************
**
**  Object action types
**
**
*/
enum DllActionTypeEnum : unsigned char {
	DAT_NONE,
	DAT_MOVE,
	DAT_NOMOVE,
	DAT_ENTER,
	DAT_SELF,
	DAT_ATTACK,
	DAT_ATTACK_OUT_OF_RANGE,
	DAT_GUARD,
	DAT_SELECT,
	DAT_CAPTURE,
	DAT_SABOTAGE,
	DAT_HEAL,
	DAT_DAMAGE,
	DAT_TOGGLE_PRIMARY,
	DAT_CANT_DEPLOY,
	DAT_REPAIR,
	DAT_CANT_REPAIR
};






/**************************************************************************************
**
**  Object state data
**
**
*/
#define MAX_OCCUPY_CELLS 36
#define MAX_OBJECT_PIPS 18
#define MAX_OBJECT_LINES 3
#define MAX_HOUSES 32

struct CNCObjectLineStruct {
	int X;
	int Y;
	int X1;
	int Y1;
	int Frame;
	unsigned char Color;
};

#define CNC_OBJECT_ASSET_NAME_LENGTH 16
struct CNCObjectStruct {
	void				*CNCInternalObjectPointer;
	char				TypeName[CNC_OBJECT_ASSET_NAME_LENGTH];
	char 				AssetName[CNC_OBJECT_ASSET_NAME_LENGTH];		// CNC uses 8.3 filenames, so it shouldn't need to be bigger than 9
	DllObjectTypeEnum	Type;
	int					ID;
	int					BaseObjectID;
	DllObjectTypeEnum	BaseObjectType;
	int					PositionX;
	int					PositionY;
	int					Width;
	int					Height;
	int					Altitude;
	int					SortOrder;
	int					Scale;
	int					DrawFlags;
	short				MaxStrength;
	short				Strength;
	unsigned short		ShapeIndex;
	unsigned short		CellX;
	unsigned short		CellY;
	unsigned short		CenterCoordX;
	unsigned short		CenterCoordY;
	short				SimLeptonX;
	short				SimLeptonY;
	unsigned char		DimensionX;
	unsigned char		DimensionY;
	unsigned char		Rotation;
	unsigned char		MaxSpeed;
	char				Owner;
	char				RemapColor;
	char				SubObject;
	bool				IsSelectable;
	unsigned int		IsSelectedMask;
	bool				IsRepairing;
	bool				IsDumping;
	bool				IsTheaterSpecific;
	unsigned int		FlashingFlags;
	unsigned char		Cloak;
	bool				CanRepair;
	bool				CanDemolish;
	bool				CanDemolishUnit;
	short				OccupyList[MAX_OCCUPY_CELLS];
	int					OccupyListLength;
	int					Pips[MAX_OBJECT_PIPS];
	int					NumPips;
	int					MaxPips;
	CNCObjectLineStruct	Lines[MAX_OBJECT_LINES];
	int					NumLines;
	bool				RecentlyCreated;
	bool				IsALoaner;
	bool				IsFactory;
	bool				IsPrimaryFactory;
	bool				IsDeployable;
	bool				IsAntiGround;
	bool				IsAntiAircraft;
	bool				IsSubSurface;
	bool				IsNominal;
	bool				IsDog;
	bool				IsIronCurtain;
	bool				IsInFormation;
	bool				CanMove[MAX_HOUSES];
	bool				CanFire[MAX_HOUSES];
	bool				CanDeploy;
	bool				CanHarvest;
	bool				CanPlaceBombs;
	bool				IsFixedWingedAircraft;
	bool				IsFake;
	unsigned char		ControlGroup;
	unsigned int		VisibleFlags;
	unsigned int		SpiedByFlags;
	char 				ProductionAssetName[CNC_OBJECT_ASSET_NAME_LENGTH];
	const char*			OverrideDisplayName;
	DllActionTypeEnum	ActionWithSelected[MAX_HOUSES];

	static const unsigned int VISIBLE_FLAGS_ALL = 0xffffffff;
};

struct CNCObjectListStruct {
	int					Count;
	CNCObjectStruct	Objects[1];		// Variable length
};




/**************************************************************************************
**
**  Placement validity data
**
**  Used to pass back info about tructure placement validity
*/
struct CNCPlacementCellInfoStruct {
	bool	PassesProximityCheck;			// If the structure was placed in this cell, does that satisfy the proximity check for the whole structure?
	bool	GenerallyClear;					// Is this cell generally clear of obstructions that would prevent placement?
};

struct CNCPlacementInfoStruct {
	int								Count;
	CNCPlacementCellInfoStruct CellInfo[1];		// Variable length
};





/**************************************************************************************
**
**  Sidebar/construction state data
**
**
*/
enum DllSuperweaponTypeEnum {
	SW_NONE,
	SW_UNKNOWN,

	//TD values
	SW_NUKE,
	SW_AIR_STRIKE,
	SW_ION_CANNON,

	//RA values
	SW_SONAR_PULSE,
	SW_CHRONOSPHERE,
	SW_PARA_BOMB,
	SW_PARA_INFANTRY,
	SW_SPY_MISSION,
	SW_IRON_CURTAIN,
	SW_GPS,
	SW_CHRONOSPHERE_DESTINATION
};

struct CNCSidebarEntryStruct {
	char							AssetName[16];						// CNC uses 8.3 filenames, so it shouldn't need to be bigger than 9
	int							BuildableType;						// This is the original buildable type that should be passed back if we want to start/cancel construction
	int							BuildableID;	   				// This is the original buildable id that should be passed back if we want to start/cancel construction
	DllObjectTypeEnum			Type;									// Type converted to shared enum
	DllSuperweaponTypeEnum	SuperWeaponType;
	int							Cost;									// Cost to construct
	int							PowerProvided;						// Power cost to construct
	int							BuildTime;							// Cost to construct
	float							Progress;							// Construction progress (0.0 - 1.0)
	short							PlacementList[MAX_OCCUPY_CELLS];	// Which cells this structure occupies for placement (if structure)
	int							PlacementListLength;					// How many cells
	bool							Completed;							// Construction has completed
	bool							Constructing;						// Is it currently constructing
	bool							ConstructionOnHold;				// Is the current construction on hold
	bool							Busy;									// Is the associated factory busy
	bool							BuildableViaCapture;				// Is this buildable due to the capture of a structure of a different faction. This will be false for captured structures of the same faction (ActLike)
	bool							Fake;									// Is this a fake structure?
};


struct CNCSidebarStruct {
	int							EntryCount[2];			// Counts for the left and right columns
	int							Credits;					// Amount of currency available (excluding Tiberium)
	int							CreditsCounter;		// Visible credits to display in the sidebar (includes count up/down logic)
	int							Tiberium;				// Amount of Tiberium in reserve
	int							MaxTiberium;			// Maximum amount of Tiberium storage available
	int							PowerProduced;
	int							PowerDrained;
	int							MissionTimer;
	unsigned int	  			UnitsKilled;				// Total count of enemy units killed by this player; Includes Infantry, Vehicles, Aircraft
	unsigned int	  			BuildingsKilled;        // Total count of enemy structures killed by this player
	unsigned int	  			UnitsLost;              // Total count player-owned units killed/lost
	unsigned int	  			BuildingsLost;          // Total count player-owned structures killed/lost
	unsigned int 				TotalHarvestedCredits;  // Complete total of gained credits over the match (does not include starting credits)
	bool							RepairBtnEnabled;
	bool							SellBtnEnabled;
	bool							RadarMapActive;

	CNCSidebarEntryStruct	Entries[1];			// Variable length column entries
};



enum SidebarRequestEnum {
	SIDEBAR_REQUEST_START_CONSTRUCTION,
	SIDEBAR_REQUEST_HOLD_CONSTRUCTION,
	SIDEBAR_REQUEST_CANCEL_CONSTRUCTION,
	SIDEBAR_REQUEST_START_PLACEMENT,
	SIDEBAR_REQUEST_PLACE,
	SIDEBAR_CANCEL_PLACE,
	SIDEBAR_CLICK_REPAIR,
	SIDEBAR_REQUEST_ENABLE_QUEUE,
	SIDEBAR_REQUEST_DISABLE_QUEUE,
	SIDEBAR_REQUEST_START_CONSTRUCTION_MULTI,
	SIDEBAR_REQUEST_CANCEL_CONSTRUCTION_MULTI
};

enum SuperWeaponRequestEnum {
	SUPERWEAPON_REQUEST_PLACE_SUPER_WEAPON
};

enum ControlGroupRequestEnum {
	CONTROL_GROUP_REQUEST_CREATE,
	CONTROL_GROUP_REQUEST_TOGGLE,
	CONTROL_GROUP_REQUEST_ADDITIVE_SELECTION,
};



/**************************************************************************************
**
**  Input events sent into the DLL
**
**
*/
enum InputRequestEnum {
	INPUT_REQUEST_NONE,
	INPUT_REQUEST_MOUSE_MOVE,
	INPUT_REQUEST_MOUSE_LEFT_CLICK,
	INPUT_REQUEST_MOUSE_RIGHT_DOWN,
	INPUT_REQUEST_MOUSE_RIGHT_CLICK,
	INPUT_REQUEST_MOUSE_AREA,
	INPUT_REQUEST_MOUSE_AREA_ADDITIVE,
	INPUT_REQUEST_SELL_AT_POSITION,
	INPUT_REQUEST_SELECT_AT_POSITION,
	INPUT_REQUEST_COMMAND_AT_POSITION,
	INPUT_REQUEST_SPECIAL_KEYS,
	INPUT_REQUEST_MOD_GAME_COMMAND_1_AT_POSITION,
	INPUT_REQUEST_MOD_GAME_COMMAND_2_AT_POSITION,
	INPUT_REQUEST_MOD_GAME_COMMAND_3_AT_POSITION,
	INPUT_REQUEST_MOD_GAME_COMMAND_4_AT_POSITION,
};


/**************************************************************************************
**
**  Structure Requests Repair, Sell
**
**
*/
enum StructureRequestEnum {
	INPUT_STRUCTURE_NONE,
	INPUT_STRUCTURE_REPAIR_START,
	INPUT_STRUCTURE_REPAIR,
	INPUT_STRUCTURE_SELL_START,
	INPUT_STRUCTURE_SELL,
	INPUT_STRUCTURE_CANCEL,
};


/**************************************************************************************
**
**  Unit Requests Scatter, Select Next, Select Previous, Guard Mode, Stop
**
**
*/
enum UnitRequestEnum {
	INPUT_UNIT_NONE,
	INPUT_UNIT_SCATTER,
	INPUT_UNIT_SELECT_NEXT,
	INPUT_UNIT_SELECT_PREVIOUS,
	INPUT_UNIT_GUARD_MODE,
	INPUT_UNIT_STOP,
	INPUT_UNIT_FORMATION_TOGGLE,		// RA Only
	INPUT_UNIT_QUEUED_MOVEMENT_ON, 	// RA Only
	INPUT_UNIT_QUEUED_MOVEMENT_OFF,	// RA Only
};


/**************************************************************************************
**
**  Game Action Requests
**
**
*/
enum GameRequestEnum {
	INPUT_GAME_MOVIE_DONE,
	INPUT_GAME_LOADING_DONE,
};


/**************************************************************************************
**
**  Beacon Requests
**
**
*/
enum BeaconRequestEnum {
	INPUT_BEACON_NONE,
	INPUT_BEACON_PLACE,
};



/**************************************************************************************
**
**  Special Keys
**
**
*/
enum SpecialKeyRequestEnum {
	INPUT_SPECIAL_KEY_CTRL =	0b00000001,
	INPUT_SPECIAL_KEY_ALT =		0b00000010,
	INPUT_SPECIAL_KEY_SHIFT =	0b00000100,
};



/**************************************************************************************
**
**  Non-static map data.
**
**  Per-cell smudges and overlays. Smudges are used for things like craters and structure bibs that draw under units.
**  Overlays are things like walls and tiberium that can't move from the cell but aren't flat like smudges.
**
**
*/
struct CNCDynamicMapEntryStruct {
	char						AssetName[16];
	int						PositionX;
	int						PositionY;
	int						Width;
	int						Height;
	short						Type;
	char						Owner;
	int						DrawFlags;
	unsigned char			CellX;
	unsigned char			CellY;
	unsigned char			ShapeIndex;
	bool						IsSmudge;
	bool						IsOverlay;
	bool						IsResource;
	bool						IsSellable;
	bool						IsTheaterShape;
	bool						IsFlag;
};

struct CNCDynamicMapStruct {
	bool							VortexActive;
	int								VortexX;
	int								VortexY;
	int								VortexWidth;
	int								VortexHeight;
	int								Count;
	CNCDynamicMapEntryStruct	Entries[1];			// Variable length
};





/**************************************************************************************
**
**  Event data
**
**  Used to call back into the GlyphX engine for one-time events like sound effect triggers
**
**
*/
enum EventCallbackType {
	CALLBACK_EVENT_INVALID = -1,
	CALLBACK_EVENT_SOUND_EFFECT = 0,
	CALLBACK_EVENT_SPEECH,
	CALLBACK_EVENT_GAME_OVER,
	CALLBACK_EVENT_DEBUG_PRINT,
	CALLBACK_EVENT_MOVIE,
	CALLBACK_EVENT_MESSAGE,
	CALLBACK_EVENT_UPDATE_MAP_CELL,
	CALLBACK_EVENT_ACHIEVEMENT,
	CALLBACK_EVENT_STORE_CARRYOVER_OBJECTS,
	CALLBACK_EVENT_SPECIAL_WEAPON_TARGETTING,
	CALLBACK_EVENT_BRIEFING_SCREEN,
	CALLBACK_EVENT_CENTER_CAMERA,
	CALLBACK_EVENT_PING
};


struct GameOverMultiPlayerStatsStruct
{
	GameOverMultiPlayerStatsStruct()
	:
		GlyphXPlayerID( 0 ),
		IsHuman( false ),
		WasHuman( false ),
		IsWinner( false ),
		ResourcesGathered( 0 ),
		TotalUnitsKilled( 0 ),
		TotalStructuresKilled( 0 ),
		Efficiency( 0 ),
		Score( 0 )
	{
	}
	__int64 GlyphXPlayerID;
	bool IsHuman;
	bool WasHuman;
	bool IsWinner;
	int ResourcesGathered;
	int TotalUnitsKilled;
	int TotalStructuresKilled;
	int Efficiency; // AKA Economy
	int Score;
};

#define GAME_OVER_MULTIPLAYER_MAX_PLAYERS_TRACKED	8

enum EventCallbackMessageEnum {
	MESSAGE_TYPE_DIRECT = 0,
	MESSAGE_TYPE_PLAYER_DEFEATED,
	MESSAGE_TYPE_COMPUTER_TAUNT,
	MESSAGE_TYPE_PLAYER_DISCONNECTED
};

struct EventCallbackStruct {

	EventCallbackStruct::EventCallbackStruct(void) : EventType(CALLBACK_EVENT_INVALID), GlyphXPlayerID(0) { }

	EventCallbackType EventType;

	__int64 GlyphXPlayerID;

	union {

		struct SoundEffectEvent {
			int SFXIndex;
			int Variation;
			int PixelX;
			int PixelY;
			int PlayerID;		//TO_FIX
			char SoundEffectName[ 16 ];
			int SoundEffectPriority;
			int SoundEffectContext;
		} SoundEffect;

		struct SpeechEvent {
			int SpeechIndex;
			int PlayerID;		//TO_FIX
			char SpeechName[ 16 ];
		} Speech;

		struct GameOverEvent {
			bool Multiplayer;
			//
			// Single-player data
			//
			bool IsHuman;
			bool PlayerWins;
			const char* MovieName;
			const char* MovieName2;
			const char* MovieName3;
			const char* MovieName4;
			const char* AfterScoreMovieName;
			int Score;
			int Leadership;
			int Efficiency;
			int CategoryTotal;
			int NODKilled;
			int GDIKilled;
			int CiviliansKilled;
			int NODBuildingsDestroyed;
			int GDIBuildingsDestroyed;
			int CiviliansBuildingsDestroyed;
			int RemainingCredits;
			int SabotagedStructureType;
			int TimerRemaining;
			//
			// Multi-player data
			//
		int MultiPlayerTotalPlayers;
			GameOverMultiPlayerStatsStruct MultiPlayerPlayersData[ GAME_OVER_MULTIPLAYER_MAX_PLAYERS_TRACKED ];
		} GameOver;

		struct DebugPrintEvent {
			const char *PrintString;
		} DebugPrint;

		struct MovieEvent {
			const char* MovieName;
			int Theme;
			bool Immediate;
		} Movie;

		struct MessageEvent {
			const char* Message;
			float TimeoutSeconds;
			EventCallbackMessageEnum MessageType;
			__int64 MessageParam1;
		} Message;

		struct UpdateMapCellEvent {
			int CellX;
			int CellY;
			char TemplateTypeName[32];
		} UpdateMapCell;

		struct AchievementEvent {
			const char* AchievementType;
			const char* AchievementReason;
		} Achievement;

		struct StoreCarryoverObjectsEvent {
			CarryoverObjectStruct* CarryoverList;
		} StoreCarryoverObjects;

		struct SpecialWeaponTargettingEvent {
			int Type;
			int ID;
			char Name[16];
			DllSuperweaponTypeEnum WeaponType;
		} SpecialWeaponTargetting;

		struct CenterCameraEvent {
			int CoordX;
			int CoordY;
		} CenterCamera;

		struct PingEvent {
			int CoordX;
			int CoordY;
		} Ping;
	};

};








/**************************************************************************************
**
**  Multiplayer setup data
**
**  Used to pass multiplayer setup info into the C&C code from the GlyphX engine
**
**
*/



struct CNCMultiplayerOptionsStruct {
	//int MPlayerPrefColor;				// preferred color index for this player
	//int MPlayerColorIdx;					// actual color index of this player
	//CnCHousesType MPlayerHouse;		// House of this player (GDI/NOD)
	//unsigned char MPlayerLocalID;		// ID of this player
	int MPlayerCount;						// # of human players in this game
	int MPlayerBases;						// 1 = bases are on for this scenario
	int MPlayerCredits;					// # credits everyone gets
	int MPlayerTiberium;					// >0 = tiberium enabled for this scenario
	int MPlayerGoodies;					// 1 = goodies enabled for this scenario
	int MPlayerGhosts;					// 1 = houses with no players will still play
	int MPlayerSolo;						// 1 = allows a single-player net game
	int MPlayerUnitCount;				// # units for non-base multiplayer scenarios
	bool IsMCVDeploy;						// MCV undeploys instead of selling
	bool SpawnVisceroids;				// Do visceroids spawn
	bool EnableSuperweapons;			// Are superweapons available
	bool MPlayerShadowRegrow;
	bool MPlayerAftermathUnits;
	bool CaptureTheFlag;
	bool DestroyStructures;				// New early win condition via destroying all a player's structures
	bool ModernBalance;
};



struct CNCSpiedInfoStruct {
	int Power;
	int Drain;
	int Money;
};


struct CNCPlayerInfoStruct {
	char					Name[64];
	unsigned char		House;
	int					ColorIndex;
	unsigned __int64	GlyphxPlayerID;
	int					Team;
	int					StartLocationIndex;
	unsigned char		HomeCellX;
	unsigned char		HomeCellY;
	bool					IsAI;
	unsigned int		AllyFlags;
	bool					IsDefeated;
	unsigned int		SpiedPowerFlags;
	unsigned int		SpiedMoneyFlags;
	CNCSpiedInfoStruct	SpiedInfo[MAX_HOUSES];
	int					SelectedID;
	DllObjectTypeEnum	SelectedType;
	DllActionTypeEnum	ActionWithSelected[MAX_EXPORT_CELLS];
	unsigned int		ActionWithSelectedCount;
	unsigned int		ScreenShake;
	bool				IsRadarJammed;
};




//
enum GameRequestType {
	GAME_REQUEST_MOVIE_DONE,
};




/**************************************************************************************
**
**  Rules configuration data
**
**
*/
struct CNCDifficultyDataStruct
{
	float FirepowerBias;
	float GroundspeedBias;
	float AirspeedBias;
	float ArmorBias;
	float ROFBias;
	float CostBias;
	float BuildSpeedBias;

	float RepairDelay;
	float BuildDelay;

	bool IsBuildSlowdown;
	bool IsWallDestroyer;
	bool IsContentScan;
};

struct CNCRulesDataStruct
{
	CNCDifficultyDataStruct Difficulties[3];
};




/**************************************************************************************
**
**  Debug input interface
**
**
*/

enum DebugRequestEnum {
	DEBUG_REQUEST_SPAWN_OBJECT,
	DEBUG_REQUEST_END_GAME,
	DEBUG_REQUEST_UNSHROUD,
	DEBUG_REQUEST_SUPERWEAPON_RECHARGE,
	DEBUG_REQUEST_KILL_OBJECT,
	DEBUG_REQUEST_END_PRODUCTION,
	DEBUG_REQUEST_ADD_RESOURCES,
	DEBUG_REQUEST_UNLOCK_BUILDABLES,
	DEBUG_REQUEST_FORCE_CRASH,
	DEBUG_REQUEST_SET_GLOBAL_FLAG,
};






/**************************************************************************************
**
**  Shroud data.
**
**  Per-cell shroud info
**
**
*/
struct CNCShroudEntryStruct {
	char			ShadowIndex;
	bool			IsVisible;
	bool			IsMapped;
	bool			IsJamming;
};

struct CNCShroudStruct {
	int							Count;
	CNCShroudEntryStruct		Entries[1];			// Variable length
};






/**************************************************************************************
**
**  Occupier data.
**
**  Per-cell occupier info
**
**
*/
struct CNCOccupierObjectStruct {
	DllObjectTypeEnum			Type;
	int							ID;
};

struct CNCOccupierEntryHeaderStruct {
	int							Count;
};

struct CNCOccupierHeaderStruct {
	int							Count;
};




/**************************************************************************************
**
**  Carryover object.
**
**  Used to store object data that persists between missions
**
**
*/
struct CarryoverObjectStruct
{
	CarryoverObjectStruct() : Next(0) {}

	CarryoverObjectStruct* Next;

	int RTTI;
	int Type;
	int Cell;
	int Strength;
	int House;
};





/*
** End of strict structure packing
**
**
*/
#pragma pack(pop)

/* Win32 `long`/`unsigned long` are 32-bit; pinned to int32_t/uint32_t so the
   host's 64-bit long does not leak into the translation (TD lane pattern). */
typedef int32_t HRESULT;
typedef struct tagSAFEARRAYBOUND { int32_t lLbound; uint32_t cElements; } SAFEARRAYBOUND;
typedef struct tagSAFEARRAY { unsigned short vt; unsigned int dims; uint32_t cElements; void *data; } SAFEARRAY;
#define VT_UI1 17
#define VT_I4 3
#define SUCCEEDED(hr) ((hr) >= 0)
SAFEARRAY *SafeArrayCreate(unsigned short vt, unsigned int dims, SAFEARRAYBOUND *bounds);
HRESULT SafeArrayAccessData(SAFEARRAY *psa, void **ppvData);
HRESULT SafeArrayUnaccessData(SAFEARRAY *psa);

/* `FUNCTION.H` inline coordinate helpers (TD 6-bit packing), verbatim. */
inline CELL XY_Cell(int x, int y) {return ((CELL)(((y)<<6)|(x)));}
inline COORDINATE XY_Coord(int x, int y) {return ((COORDINATE)MAKE_LONG(y, x));}
inline int Coord_X(COORDINATE coord) {return (short)(LOW_WORD(coord));}
inline int Coord_Y(COORDINATE coord) {return (short)(HIGH_WORD(coord));}
inline int Cell_X(CELL cell) {return (int)(((unsigned)cell) & 0x3F);}
inline int Cell_Y(CELL cell) {return (int)(((unsigned)cell) >> 6);}
inline COORDINATE Cell_Coord(CELL cell) {return (COORDINATE) MAKE_LONG( (((cell & 0x0FC0)<<2)|0x80), ((((cell & 0x003F)<<1)+1)<<7) );}
inline COORDINATE XYPixel_Coord(int x, int y) {return ((COORDINATE)MAKE_LONG((int)(((cnc_long)y*(cnc_long)ICON_LEPTON_H)/(cnc_long)ICON_PIXEL_H), (int)(((cnc_long)x*(cnc_long)ICON_LEPTON_W)/(cnc_long)ICON_PIXEL_W)));}
CELL Coord_Cell(COORDINATE coord);
inline FacingType Dir_Facing(DirType facing) {return (FacingType)(((unsigned char)(facing+0x10)&0xFF)>>5);}
inline DirType Facing_Dir(FacingType facing) {return (DirType)((int)facing << 5);}

/* `EXTERNS.H` scalar globals the body touches, with shipped types. */
extern bool PlayerWins;
extern bool PlayerLoses;
extern bool PlayerRestarts;
extern StructType SabotagedType;
extern int32_t Frame;
extern CELL Waypoint[WAYPT_COUNT];
extern HousesType Whom;
extern int EndCountDown;
extern bool GameActive;
extern int ScenarioInit;
extern unsigned Scenario;
extern ScenarioPlayerType ScenPlayer;
extern ScenarioDirType ScenDir;
extern ScenarioVarType ScenVar;
extern char ScenarioName[_MAX_FNAME+_MAX_EXT];
extern unsigned BuildLevel;
extern GameType GameToPlay;
extern int MPlayerMax;
extern unsigned char MPlayerLocalID;
extern int MPlayerCount;
extern int MPlayerBases;
extern int MPlayerCredits;
extern int MPlayerTiberium;
extern int MPlayerGoodies;
extern int MPlayerGhosts;
extern int MPlayerSolo;
extern int MPlayerUnitCount;
extern unsigned char MPlayerID[MAX_PLAYERS];
extern HousesType MPlayerHouses[MAX_PLAYERS];
extern char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
extern int Seed;
extern bool InMainLoop;
extern unsigned char *GamePalette;
extern unsigned char *BlackPalette;
extern unsigned char *WhitePalette;
extern unsigned char *OriginalPalette;
extern int WindowList[16][8];
extern void *_ShapeBuffer;
extern unsigned int _ShapeBufferSize;
extern void *SeenBuffPtr;

/* Game-core class forward declarations (definitions below as modelled). */
class HouseClass;
class ObjectClass;
class BuildingClass;
class BuildingTypeClass;
class TechnoClass;
class SidebarGlyphxClass;
class FactoryClass;
class ObjectTypeClass;
class InfantryClass;
class UnitClass;
class AircraftClass;
class TechnoTypeClass;
class FileClass;
class AnimClass;
class OverlayTypeClass;
class OverlayClass;
class GraphicViewPortClass;
class GraphicBufferClass;
class CCFileClass;
class SuperClass;
class CellClass;
class MapClass;
class DisplayClass;
class LogicClass;
class SpecialClass;
class RulesClass;
class EventClass;
class GadgetClass;
class BaseNodeClass;
class BaseClass;
class SmudgeTypeClass;
class UnitTypeClass;
class InfantryTypeClass;
class AircraftTypeClass;
class DriveClass;
class TerrainClass;
class BulletClass;
class TemplateTypeClass;
class TeamClass;
class TriggerClass;

template <typename T> class DynamicVectorClass {
public:
	T Items[64];
	int Count_;
	DynamicVectorClass(void) : Count_(0) { memset(Items, 0, sizeof(Items)); }
	T &operator[](int index) { if (index < 0 || index >= Count_) index = 0; return Items[index]; }
	const T &operator[](int index) const { if (index < 0 || index >= Count_) index = 0; return Items[index]; }
	int Count(void) const { return Count_; }
	void Add(T item) { if (Count_ < 64) Items[Count_++] = item; }
	void Clear(void) { Count_ = 0; }
	void Delete(int index) { if (index < 0 || index >= Count_) return; for (int i = index; i + 1 < Count_; i++) Items[i] = Items[i+1]; Count_--; }
	int ID(T item) const { for (int i = 0; i < Count_; i++) if (Items[i] == item) return i; return -1; }
};
/* ------------------------------------------------------------------ */
/* Game-core stub model (reached slice, flattened; editor precedent). */
/* Member surface is added per-class as the TU reaches it; types and   */
/* signatures are the shipped ones (vendor headers cited per class).  */
/* ------------------------------------------------------------------ */

#define ABS(x) (((x) < 0) ? -(x) : (x))
#define UNREFERENCED_PARAMETER(x) ((void)(x))
int stricmp(const char *a, const char *b);
char *itoa(int value, char *buffer, int radix);
uint32_t timeGetTime(void);
/* By-value returns: plain `decltype(a<b?a:b)` is an lvalue reference
   when A == B, dangling to the by-value parameters (UB at -O2). */
template <typename A, typename B> auto dll_min(A a, B b) -> typename std::decay<decltype(a < b ? a : b)>::type { return a < b ? a : b; }
template <typename A, typename B> auto dll_max(A a, B b) -> typename std::decay<decltype(a > b ? a : b)>::type { return a > b ? a : b; }
#define min dll_min
#define max dll_max
#define MIN(a, b) dll_min(a, b)
#define MAX(a, b) dll_max(a, b)

/* `DEFINES.H` reached constants. */
enum WindowListIndex { WINDOWX = 0, WINDOWY, WINDOWWIDTH, WINDOWHEIGHT, WINDOWFCOL, WINDOWBCOL, WINDOWCURSORX, WINDOWCURSORY };

/* `WIN32LIB/KEYBOARD.H` reached KN_* shift bits. */
enum KeyShiftConstants { KN_LCTRL = 0x100, KN_LSHIFT = 0x200, KN_LALT = 0x400 };

/* `EXTERNS.H` reached scalar globals (continued). */
/* `CONQUER.H` reached text ids. */
#define TXT_NONE 0
#define TXT_LOW_POWER 755
#define TXT_INSUFFICIENT_FUNDS 756

extern bool Debug_Unshroud;
extern bool Debug_Force_Crash;
extern bool Debug_Map;
extern bool AllowVoice;
extern int AreThingiesEnabled;
extern bool IsTheaterShape;
extern bool TempleIoned;
extern char IntroMovie[_MAX_FNAME + _MAX_EXT];
extern char BriefMovie[_MAX_FNAME + _MAX_EXT];
extern char ActionMovie[_MAX_FNAME + _MAX_EXT];
extern char WinMovie[_MAX_FNAME + _MAX_EXT];
extern char LoseMovie[_MAX_FNAME + _MAX_EXT];
extern char WinMovie2[_MAX_FNAME + _MAX_EXT];
extern char WinMovie3[_MAX_FNAME + _MAX_EXT];
extern char WinMovie4[_MAX_FNAME + _MAX_EXT];
extern unsigned char *CurrentPalette;
void _makepath(char *path, const char *drive, const char *dir, const char *fname, const char *ext);

/* `FUNCTION.H`/`WIN32LIB` reached free functions, shipped signatures. */
void Handle_Team(int team, int action = 0);
TechnoTypeClass const *Fetch_Techno_Type(RTTIType type, int id);
void Unselect_All(void);
COORDINATE Adjacent_Cell(COORDINATE coord, FacingType dir);
CELL Adjacent_Cell(CELL cell, FacingType dir);
ActionType Best_Object_Action(ObjectClass *object);
ActionType Best_Object_Action(DynamicVectorClass<ObjectClass *> &objects, ObjectClass *object);
ActionType Best_Object_Action(CELL cell);
void Set_Scenario_Name(char *buf, int scenario, ScenarioPlayerType player, ScenarioDirType dir = SCEN_DIR_NONE, ScenarioVarType var = SCEN_VAR_NONE);
bool Read_Scenario_Ini_File(char *scenario_file_name, char *bin_file_name, const char *root, bool fresh);
unsigned short Get_Build_Frame_Width(void const *dataptr);
unsigned short Get_Build_Frame_Height(void const *dataptr);
void Queue_AI(void);
int IRandom(int minval, int maxval);
bool Load_Game(int id);
bool Load_Game(const char *file_name);
bool Save_Game(int id, char *descr);
bool Save_Game(const char *file_name, const char *descr);
bool Start_Scenario(char *root, bool briefing = true);
void Set_Scenario_Difficulty(int difficulty);
void Clear_Scenario(void);
BuildingClass *As_Building(TARGET target, bool check_active = true);
bool Target_Legal(TARGET target);
TARGET As_Target(CELL cell);
TARGET Build_Target(KindType kind, int value);
inline int Pixel_To_Lepton(int pixel) {return ((pixel * ICON_LEPTON_W) + (ICON_PIXEL_W / 2) - ((pixel < 0) ? (ICON_LEPTON_W - 1) : 0)) / ICON_LEPTON_W;}
inline int Lepton_To_Pixel(int lepton) {return ((lepton * ICON_PIXEL_W) + (ICON_LEPTON_W / 2) - ((lepton < 0) ? (ICON_LEPTON_W - 1) : 0)) / ICON_LEPTON_W;}
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal) {return (base << 8) / (cardinal ? cardinal : 1);}
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed) {return (base * fixed) >> 8;}
inline PlayerColorType MPlayerID_To_ColorIndex(unsigned short id) {return (PlayerColorType)(id >> 4);}
inline HousesType MPlayerID_To_HousesType(unsigned short id) {return (HousesType)(id & 0x0F);}
inline unsigned short Build_MPlayerID(int c_idx, HousesType htype) { return ((c_idx << 4) | htype); }
template <class T> inline T Random_Picky(T a, T b, char *sfile, int line) { (void)sfile; (void)line; return (T)IRandom((int)a, (int)b); }
#define Random_Pick(low, high) Random_Picky((low), (high), __FILE__, __LINE__)
void Set_Palette(void *palette);
void Sidebar_Glyphx_AI(HouseClass *house, KeyNumType &input);
void Sidebar_Glyphx_Recalc(HouseClass *house);
void Sidebar_Glyphx_Save(FileClass &file, SidebarGlyphxClass *sidebar);
void Sidebar_Glyphx_Load(FileClass &file, SidebarGlyphxClass *sidebar);
void Sidebar_Glyphx_Code_Pointers(SidebarGlyphxClass *sidebar);
void Sidebar_Glyphx_Decode_Pointers(SidebarGlyphxClass *sidebar);
void Set_Logic_Page(GraphicViewPortClass &page);
void Play_Movie(char *name);
void Play_Movie(char *name, ThemeType theme);
extern ThemeType TransitTheme;
char *Build_Frame(void const *shapefile, int shapenum, void *buffer);
int Get_Last_Frame_Length(void);
void Buffer_Frame_To_Page(int x, int y, int width, int height, void *shape_pointer, GraphicViewPortClass &page, int flags);
void Buffer_Frame_To_Page(int x, int y, int width, int height, void *shape_pointer, GraphicViewPortClass &page, int flags, void const *ghostdata);
inline COORDINATE Coord_Add(COORDINATE coord1, COORDINATE coord2) {return (COORDINATE)MAKE_LONG((*((short*)(&coord1)+1) + *((short*)(&coord2)+1)), (*((short*)(&coord1)) + *((short*)(&coord2))));}

/* `CCFILE.H` reached slice. */
class CCFileClass {
public:
	CCFileClass(char const *filename);
	CCFileClass(void);
	bool Is_Available(void);
	int Read(void *buffer, int size);
	static void Clear_Search_Drives(void);
	static void Reset_Raw_Path(void);
	static void Set_Search_Drives(char *path);
	char const *Filename;
};
class MixFileClass {
public:
	MixFileClass(char const *filename);
	static const void *Retrieve(char const *filename);
	char const *Filename;
};

/* `FILE.H` reached slice (pointer-only in this TU). */
class FileClass {
public:
	FileClass(char const *filename);
	bool Is_Available(void);
	int32_t Read(void *buffer, int32_t size);
	int32_t Write(void const *buffer, int32_t size);
	char const *Filename;
};

/* `GRAPHBUF.H`/`SCREEN.H` reached slice over a real pixel buffer. */
class GraphicBufferClass {
public:
	GraphicBufferClass(void);
	GraphicBufferClass(int width, int height);
	void Clear(void);
	unsigned char *Get_Graphic_Buffer(void);
	unsigned char *Get_Buffer(void);
	int Get_Width(void);
	int Get_Height(void);
	int32_t Get_Size(void);
	int Width;
	int Height;
	unsigned char *Buffer;
};
class GraphicViewPortClass {
public:
	GraphicViewPortClass(void);
	GraphicViewPortClass(GraphicBufferClass *buffer, int x, int y, int width, int height);
	GraphicBufferClass *Get_Graphic_Buffer(void);
	void Clear(void);
	int Width;
	int Height;
};

/* `TYPE.H` reached slice. */
class ObjectTypeClass {
public:
	char Name[32];
	char const *IniName;
	void const *ImageData;
	bool IsSelectable;
	int MaxStrength;
	void Dimensions(int &width, int &height) const;
	virtual ~ObjectTypeClass(void) {}
};
typedef unsigned char MPHType;
class TechnoTypeClass : public ObjectTypeClass {
public:
	WeaponType Primary;
	WeaponType Secondary;
	int Cost;
	bool IsFactory;
	bool IsFixedWing;
	bool IsNominal;
	MPHType MaxSpeed;
	int Max_Pips(void) const;
	int Time_To_Build(HousesType house) const;
	virtual ObjectClass *Create_One_Of(HouseClass *) const;
};
class BuildingTypeClass : public TechnoTypeClass {
public:
	StructType Type;
	int Power;
	int Drain;
	bool IsBuildable;
	short const *Occupy_List(bool placement = false) const;
	static BuildingTypeClass const &As_Reference(StructType index);
	static StructType From_Name(char const *name);
};
class UnitTypeClass : public TechnoTypeClass {
public:
	UnitType Type;
	bool IsBuildable;
	static UnitTypeClass const &As_Reference(UnitType index);
	static UnitType From_Name(char const *name);
};
class InfantryTypeClass : public TechnoTypeClass {
public:
	InfantryType Type;
	bool IsBuildable;
	static InfantryTypeClass const &As_Reference(InfantryType index);
	static InfantryType From_Name(char const *name);
};
class AircraftTypeClass : public TechnoTypeClass {
public:
	AircraftType Type;
	bool IsBuildable;
	static AircraftTypeClass const &As_Reference(AircraftType index);
	static AircraftType From_Name(char const *name);
};
class BulletTypeClass : public ObjectTypeClass {
public:
	bool IsAntiAircraft;
	static BulletTypeClass const &As_Reference(BulletType index);
};
class OverlayTypeClass : public ObjectTypeClass {
public:
	bool IsTheater;
	bool IsTiberium;
	bool IsWall;
	void const *Get_Image_Data(void) const;
	static OverlayTypeClass const &As_Reference(OverlayType index);
	static OverlayType From_Name(char const *name);
};
class SmudgeTypeClass : public ObjectTypeClass {
public:
	void const *Get_Image_Data(void) const;
	static SmudgeTypeClass const &As_Reference(SmudgeType index);
};
class TemplateTypeClass : public ObjectTypeClass {
public:
	void *Get_Image_Data(void) const;
	short const *Occupy_List(void) const;
};
class WeaponTypeClass {
public:
	BulletType Fires;
};
extern WeaponTypeClass const Weapons[64];

/* `OBJECT.H`/`TECHNO.H` reached slice (flattened hierarchy). */
class ObjectClass {
public:
	bool IsActive;
	bool IsInLimbo;
	bool IsDown;
	bool IsRecentlyCreated;
	unsigned short IsSelectedMask;
	short Strength;
	ObjectClass *Next;
	virtual ~ObjectClass(void) {}
	virtual RTTIType What_Am_I(void) const;
	COORDINATE Center_Coord(void) const;
	COORDINATE Render_Coord(void) const;
	ActionType What_Action(CELL cell) const;
	TARGET As_Target(void) const;
	HousesType Owner(void) const;
	ObjectTypeClass const &Class_Of(void) const;
	bool Is_Techno(void) const;
	bool Can_Player_Fire(void) const;
	bool Can_Player_Move(void) const;
	bool Can_Demolish(void) const;
	bool Can_Demolish_Unit(void) const;
	bool Can_Repair(void) const;
	void Draw_It(int x, int y, WindowNumberType window);
	int Sort_Y(void) const;
	void Select(void);
	bool Is_Selected_By_Player(HouseClass *player = NULL) const;
	bool Unlimbo(COORDINATE coord, DirType facing = DIR_N);
	ResultType Take_Damage(int &damage, int distance, WarheadType warhead, TechnoClass *source = 0);
};
class TechnoClass : public ObjectClass {
public:
	TechnoTypeClass *Class;
	HouseClass *House;
	CloakType Cloak;
	bool IsALoaner;
	bool IsTethered;
	bool In_Range(TARGET target, int distance = 0) const;
	bool In_Radio_Contact(void) const;
	TechnoClass *Contact_With_Whom(void) const;
	unsigned int Get_Flashing_Flags(void) const;
	TechnoTypeClass const *Techno_Type_Class(void) const;
	BuildingClass *Who_Can_Build_Me(bool intheory, bool legal) const;
};
class FootClass : public TechnoClass {
public:
	int Group;
};
class InfantryClass : public FootClass {
public:
	InfantryTypeClass *Class;
	InfantryClass(void);
	InfantryClass(InfantryType type, HouseClass *house);
	InfantryClass(InfantryType type, HousesType house);
};
class UnitClass : public FootClass {
public:
	UnitTypeClass *Class;
	UnitClass(void);
	UnitClass(UnitType type, HouseClass *house);
	UnitClass(UnitType type, HousesType house);
};
class AircraftClass : public FootClass {
public:
	AircraftTypeClass *Class;
	int Altitude;
	AircraftClass(void);
	AircraftClass(AircraftType type, HouseClass *house);
	AircraftClass(AircraftType type, HousesType house);
};
class BuildingClass : public TechnoClass {
public:
	BuildingTypeClass *Class;
	BStateType BState;
	bool IsLeader;
	bool IsRepairing;
	BuildingClass(void);
	BuildingClass(BuildingTypeClass const &type, HouseClass *house);
	BuildingClass(BuildingTypeClass const &type, HousesType house);
	BuildingClass(StructType type, HouseClass *house);
	BuildingClass(StructType type, HousesType house);
	void Limbo(void);
	void Repair(int amount);
	bool operator==(StructType type) const;
	bool operator!=(StructType type) const;
	void Sell_Back(int amount);
};
class AnimClass : public ObjectClass {
public:
	HousesType OwnerHouse;
	AnimClass(void);
	AnimClass(AnimType type, CELL cell);
	AnimClass(AnimType type, CELL cell, HouseClass *house);
	unsigned int Get_Visible_Flags(void) const;
	bool operator==(AnimType type) const;
	bool operator!=(AnimType type) const;
};
class OverlayClass : public ObjectClass {
public:
	OverlayClass(void);
	OverlayClass(OverlayType type, CELL cell);
};
class TerrainClass : public ObjectClass {};
class BulletClass : public ObjectClass {};
class SmudgeClass : public ObjectClass {};
class DriveClass {
public:
	int Drive;
	int SimLeptonX;
	int SimLeptonY;
};

/* `SUPER.H` reached slice. */
class SuperClass {
public:
	enum { ANIMATION_STAGES = 102 };
	int SuperWeaponType;
	int Anim_Stage(void) const;
	bool Is_Ready(void) const;
	int Get_Recharge_Time(void) const;
	void Forced_Charge(bool player = false);
};

/* `HOUSE.H` reached slice. */
class HouseTypeClass {
public:
	HousesType House;
};
struct UnitTrackerClass {
	int Get_Unit_Count(void) const;
	unsigned int Get_Unit_Total(int index) const;
};
typedef UnitTrackerClass CounterStub;
struct VisibleCreditsStub {
	int Current;
};
class HouseClass {
public:
	HouseTypeClass *Class;
	bool WasHuman;
	bool IsHuman;
	bool IsStarted;
	bool IsBaseBuilding;
	bool IsDefeated;
	bool IsActive;
	bool IsRecalcNeeded;
	bool DebugUnlockBuildables;
	int IQ;
	int StartLocationOverride;
	int InitialCredits;
	int Credits;
	int Tiberium;
	int Capacity;
	int Power;
	int Drain;
	int BScan;
	int Radar;
	int InfantryFactory;
	int UnitFactory;
	int BuildingFactory;
	int AircraftFactory;
	unsigned int CurUnits;
	unsigned int CurBuildings;
	unsigned int CurInfantry;
	unsigned int CurAircraft;
	unsigned int UnitsKilled[HOUSE_COUNT];
	unsigned int BuildingsKilled[HOUSE_COUNT];
	unsigned int UnitsLost;
	unsigned int BuildingsLost;
	unsigned int HarvestedCredits;
	float CostBias;
	PlayerColorType RemapColor;
	char Name[MPLAYER_NAME_MAX];
	VisibleCreditsStub VisibleCredits;
	UnitTrackerClass *DestroyedBuildings;
	UnitTrackerClass *DestroyedUnits;
	UnitTrackerClass *DestroyedInfantry;
	UnitTrackerClass *DestroyedAircraft;
	SuperClass AirStrike;
	SuperClass IonCannon;
	SuperClass NukeStrike;
	struct ScreenShakeStub { operator int(void) const; } ScreenShakeTime;
	static HouseClass *As_Pointer(HousesType house);
	void Flag_To_Die(void);
	int Available_Money(void) const;
	bool Sell_Wall(CELL cell);
	void Clobber_All(void);
	void Init_Data(PlayerColorType color, HousesType house, int credits);
	void Make_Ally(HousesType house);
	bool Is_Ally(const HouseClass *house) const;
	unsigned int Get_Allies(void) const;
	unsigned int Get_Ally_Flags(void);
	bool Manual_Place(BuildingClass *builder, BuildingClass *object);
	bool Place_Object(RTTIType type, CELL cell);
};
extern HouseClass *PlayerPtr;

/* `RULES.H` reached slice. */
struct DifficultyStub {
	int FirepowerBias;
	int GroundspeedBias;
	int AirspeedBias;
	int ArmorBias;
	int ROFBias;
	int CostBias;
	int BuildSpeedBias;
	int RepairDelay;
	int BuildDelay;
	int IsBuildSlowdown;
	int IsWallDestroyer;
	int IsContentScan;
};
class RulesClass {
public:
	DifficultyStub Diff[3];
	int MaxIQ;
	bool AllowSuperWeapons;
};
extern RulesClass Rule;

/* `SPECIAL.H` reached slice. */
class SpecialClass {
public:
	enum eHealthBarDisplayMode { HB_DAMAGED = 0, HB_ALWAYS, HB_SELECTED } HealthBarDisplayMode;
	enum eResourceBarDisplayMode { RB_SELECTED = 0, RB_ALWAYS } ResourceBarDisplayMode;
	bool IsJuvenile;
	bool IsMCVDeploy;
	bool IsVisceroids;
	bool IsCaptureTheFlag;
	bool IsEarlyWin;
	bool ModernBalance;
	bool IsTGrowth;
	bool IsTSpread;
	bool IsJurassic;
};
extern SpecialClass Special;

/* `MAP.H` reached slice (shipped Map is MouseClass; flattened here). */
struct MapLayerStub {
	void Sort(void);
	int Count(void) const;
	ObjectClass *operator[](int index) const;
};
struct SidebarBuildableStub {
	int BuildableID;
	RTTIType BuildableType;
	bool BuildableViaCapture;
	int Factory;
};
struct SidebarColumnStub {
	int BuildableCount;
	SidebarBuildableStub Buildables[64];
};
class MapClass {
public:
	CellClass &operator[](CELL cell);
	SidebarColumnStub Column[2];
	ObjectClass *PendingObjectPtr;
	ObjectClass *PendingObject;
	HousesType PendingHouse;
	CELL ZoneCell;
	short ZoneOffset;
	int Cell_Shadow(CELL cell, HouseClass *house);
	COORDINATE Center_Map(void);
	void Compute_Start_Pos(int32_t &x, int32_t &y);
	bool Coord_To_Pixel(COORDINATE coord, int &x, int &y);
	bool In_Radar(CELL cell) const;
	COORDINATE Pixel_To_Coord(int x, int y);
	void Select_These(COORDINATE coord1, COORDINATE coord2, bool additive = false);
	CELL Set_Cursor_Pos(CELL pos = -1);
	void Set_Cursor_Shape(short const *list);
	int MapCellX;
	int MapCellY;
	int MapCellWidth;
	int MapCellHeight;
	int Theater;
	COORDINATE TacticalCoord;
	const void *ShadowShapes;
	unsigned char ShadowTrans[256];
	MapLayerStub Layer[3];
	void Set_Tactical_Position(COORDINATE coord);
	void Flag_To_Redraw(bool flag);
	void Render(void);
	void Input(KeyNumType &input, int x, int y);
	void Help_Text(int text);
	void Clean(void);
	bool Validate(void);
	ObjectClass *Next_Object(ObjectClass *object);
	ObjectClass *Prev_Object(ObjectClass *object);
	CellClass *Get_Cell(CELL cell);
	CellClass *Get_Cell(int x, int y);
};
extern MapClass Map;

/* `CELL.H` reached slice. */
class CellClass {
public:
	int TType;
	OverlayType Overlay;
	SmudgeType Smudge;
	unsigned char OverlayData;
	unsigned char SmudgeData;
	HousesType Owner;
	bool IsFlagged;
	bool IsVisible;
	bool Get_Template_Info(char *template_name, int &icon, void *&image_data);
	CELL Cell_Number(void) const;
	ObjectClass *Cell_Object(int x = 0, int y = 0) const;
	ObjectClass *Cell_Occupier(void) const;
	ObjectClass *Cell_Find_Object(RTTIType rtti) const;
	CellClass *Adjacent_Cell(FacingType face);
	bool Is_Visible(HouseClass *house) const;
	bool Is_Mapped(HouseClass *house) const;
	bool Is_Generally_Clear(bool ignore_cloaked = false) const;
	LandType Land_Type(void) const;
	void Recalc_Attributes(void);
	void Redraw_Objects(bool forced = false);
	int Reduce_Tiberium(int levels);
	void Reduce_Wall(int damage);
};

/* `DISPLAY.H`/`LOGIC.H` reached slice. */
class TacticalClass {
public:
	int Clicked_On(KeyNumType &key, unsigned flags, int x, int y);
	int Selection_At_Mouse(unsigned flags, KeyNumType &key);
	int Command_Object(unsigned flags, KeyNumType &key);
};
class DisplayClass {
public:
	static bool IgnoreViewConstraints;
	static TacticalClass TacButton;
	void Flag_To_Redraw(bool flag);
};
class LogicClass {
public:
	void Clear_Recently_Created_Bits(void);
	void AI(void);
	int Count(void) const;
	ObjectClass *operator[](int index) const;
};
extern LogicClass Logic;

/* `BASE.H` reached slice. */
class BaseNodeClass {
public:
	int NodeID;
	StructType Type;
};
class BaseClass {
public:
	DynamicVectorClass<BaseNodeClass *> Nodes;
	BaseNodeClass *Get_Node(int index);
};
extern BaseClass Base;

/* `FACTORY.H` reached slice. */
class FactoryClass {
public:
	enum { STEP_COUNT = 108 };
	int Production_Type(void) const;
	int Completion(void);
	bool Has_Completed(void);
	bool Is_Building(void) const;
	TechnoClass *Get_Object(void) const;
	int Get_Special_Item(void) const;
	HouseClass *Get_House(void);
	void Force_Complete(void);
};

/* `SIDEBARGLYPHX.H` reached slice. */
class SidebarGlyphxClass {
public:
	SidebarColumnStub Column[2];
	int EntryCount[2];
	CNCSidebarEntryStruct *Entries;
	unsigned int UnitsKilled;
	unsigned int UnitsLost;
	unsigned int BuildingsKilled;
	unsigned int BuildingsLost;
	unsigned int TotalHarvestedCredits;
	void Init_Clear(HouseClass *house);
	int Credits;
	int CreditsCounter;
	int Tiberium;
	int MaxTiberium;
	int PowerProduced;
	int PowerDrained;
	bool RepairBtnEnabled;
	bool SellBtnEnabled;
	bool RadarMapActive;
};

/* `EVENT.H` reached slice. */
class EventClass {
public:
	enum EventType {
		ABANDON,
		SUSPEND,
		PRODUCE,
		PLACE,
		REPAIR,
		SELL,
		STOP,
		GUARD,
		SCATTER,
		DEPLOY,
		ENTER,
		CAPTURE,
		ATTACK,
		MOVE,
		IDLE,
		SPECIAL_PLACE,
		NONE
	};
	EventClass(EventType type, RTTIType rtti, int id);
	EventClass(EventType type, int rtti, int id);
	EventClass(EventType type, TARGET target);
	EventClass(AnimType type, HousesType house, COORDINATE coord, unsigned int allies);
	EventClass(TARGET target, MissionType mission);
	EventClass(void);
	void Execute(void);
	bool IsExecuted;
	uint32_t Frame;
	EventType Type;
	RTTIType RTTI;
	int ID;
};
template <typename T, int N> class QueueClass {
public:
	T Items[N];
	int Head;
	int Tail;
	int Count;
	QueueClass(void) : Head(0), Tail(0), Count(0) { memset(Items, 0, sizeof(Items)); }
	bool Add(T item) { if (Count >= N) return false; Items[Tail] = item; Tail = (Tail + 1) % N; Count++; return true; }
	T &First(void) { return Items[Head]; }
	void Next(void) { if (Count > 0) { Head = (Head + 1) % N; Count--; } }
	T &operator[](int index) { return Items[(Head + index) % N]; }
};
extern QueueClass<EventClass, 64> OutList;
extern QueueClass<EventClass, 512> DoList;

/* `HEAP.H` reached slice: fixed heaps over the object classes. */
template <typename T> class TFixedIHeapClass {
public:
	T *Items[64];
	int Count_;
	TFixedIHeapClass(void) : Count_(0) { memset(Items, 0, sizeof(Items)); }
	int Count(void) const { return Count_; }
	int32_t Avail(void) const { return 64 - Count_; }
	T *Ptr(int index) { if (index < 0 || index >= Count_) return 0; return Items[index]; }
	T *Raw_Ptr(int index) { if (index < 0 || index >= Count_) return 0; return Items[index]; }
	int ID(T *item) { for (int i = 0; i < Count_; i++) if (Items[i] == item) return i; return -1; }
};
extern TFixedIHeapClass<UnitClass> Units;
extern TFixedIHeapClass<FactoryClass> Factories;
extern TFixedIHeapClass<InfantryClass> Infantry;
extern TFixedIHeapClass<BuildingClass> Buildings;
extern TFixedIHeapClass<AnimClass> Anims;
extern TFixedIHeapClass<AircraftClass> Aircraft;
extern TFixedIHeapClass<HouseClass> Houses;
extern TFixedIHeapClass<BulletClass> Bullets;
extern TFixedIHeapClass<SmudgeClass> Smudges;
extern TFixedIHeapClass<TerrainClass> Terrains;

/* `EXTERNS.H` SelectedObjectsType reached slice. */
class SelectedObjectsType {
public:
	DynamicVectorClass<ObjectClass *> &Raw(HousesType house);
	int Count(void) const;
	ObjectClass *operator[](int index) const;
	void Set_Active_Context(HousesType house);
	void Clear_All(void);
};
extern SelectedObjectsType CurrentObject;

/* `KEYBOARD.H` reached slice. */
class WWKeyboardClass {
public:
	int MouseQX;
	int MouseQY;
};
extern WWKeyboardClass *_Kbd;

/* `SCREEN.H` reached slice. */
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass HiddenPage;
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;

/* `GADGET.H`/`SUPER.H`/`TEAM.H`/`TRIGGER.H` pointer-only reached slice. */
class GadgetClass {
public:
	enum GadgetFlags {
		LEFTPRESS = 0x0001,
		LEFTHELD = 0x0002,
		LEFTRELEASE = 0x0004,
		RIGHTPRESS = 0x0010,
		RIGHTHELD = 0x0020,
		RIGHTRELEASE = 0x0040
	};
	int GadgetID;
};
class TeamClass {
public:
	int TeamID;
};
class TriggerClass {
public:
	int TriggerID;
};


#endif
