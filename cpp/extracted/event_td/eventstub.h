// The closure `event.cpp` needs -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/EVENT.CPP` includes `function.h` (the umbrella) and
// `ccdde.h`; the unit itself is `EventClass`: the ten constructors, the
// `EventLength`/`EventNames` tables and `Execute`. Everything it reaches
// from the rest of the game is de-virtualised here to the exact members
// the live bodies use, with the shipped widths:
//
//   * the house side: `Houses.ID/Raw_Ptr`, `HouseClass::Is_Ally` (both
//     overloads), `Make_Ally`/`Make_Enemy`, `Flag_To_Die`, `Resigned`,
//     `Name`, `RemapColor`, `Sell_Wall`, `Place_Object`,
//     `Begin_Production`/`Suspend_Production`/`Abandon_Production` and
//     `Place_Special_Blast`, all as recorders over the heap slots;
//   * the object side: `As_Techno`/`As_Building`/`As_Object`/`As_Cell`,
//     `Is_Target_Cell`, `Target_Legal`, and the reached `TechnoClass`,
//     `ObjectClass`, `BuildingClass` and `FootClass` members, over three
//     64-slot registries keyed by the target's 12-bit mantissa;
//   * the world side: `Special`, `Messages.Add_Message`, `MPlayerTColors`,
//     `Map.Flag_To_Redraw`, `Theme.Queue_Song`, the speak family,
//     `GameActive`, `SpecialDialog`, `Options.GameSpeed`, the multiplayer
//     timing globals, `DDEServer` and `TheirProcessTime`;
//   * the clock: `FILETIME`/`GetSystemTimeAsFileTime` spelled over a fixed
//     stub reading so the ANIMATION beacon kill time is deterministic.
//
// Widths: `TARGET` the shipped unsigned short, `CELL` the signed short,
// `COORDINATE` the 32-bit word, `HousesType` the shipped signed char.
// The enumerations below are the shipped `DEFINES.H` blocks verbatim.
#ifndef EVENTSTUB_H
#define EVENTSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

/* `DEFINES.H:2865`: `size_of(typ,id)` measures a member in place. */
#define size_of(typ,id) sizeof(((typ*)0)->id)

/* `DEFINES.H:1651`: `typedef unsigned short TARGET`. */
typedef unsigned short TARGET;
#define TARGET_NONE ((TARGET)0)

typedef int16_t CELL;
typedef uint32_t COORDINATE;

typedef enum HousesType : char {
	HOUSE_NONE=-1,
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

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `TARGET.H:43-55`, verbatim. */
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

/* `TARGET.H:60-82`, verbatim helpers. */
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

inline bool Is_Target_Cell(TARGET a)
{
	return(Target_Kind(a) == KIND_CELL);
}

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

typedef enum StructType : char {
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
} StructType;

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

	// Hand to hand combat messages (yelled rather than radioed).
	RADIO_KICK,				// "Take this kick, you.. you.."
	RADIO_PUNCH,			// "Take this punch, you.. you.."
	RADIO_PREPARE_TO_BOX,//	"Fancy a little fisticuffs, eh?"

	RADIO_NEED_REPAIR,		// "Are you in need of service depot work?"
	RADIO_ON_DEPOT,			// "Are you sitting on a service depot?"

	RADIO_COUNT
} RadioMessageType;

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

typedef enum SpecialWeaponType : unsigned char {
	SPC_NONE,
	SPC_ION_CANNON,			//	Partical beam from satalite (Akira effect).
	SPC_NUCLEAR_BOMB,			//	Tactical nuclear weapon.
	SPC_AIR_STRIKE				//	Conventional air strike.
} SpecialWeaponType;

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

typedef enum {
	SDLG_NONE,
	SDLG_OPTIONS,
	SDLG_SURRENDER,
	SDLG_SPECIAL,
} SpecialDialogType;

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

/* `CONQUER.H:702`. */
#define TXT_SPECIAL_WARNING 686

/* `SPECIAL.H`'s special-option flags, the shipped 30 one-bit members in
** shipped order. */
class SpecialClass {
	public:
		unsigned IsEasy:1;
		unsigned IsDifficult:1;
		unsigned IsSpeedBuild:1;
		unsigned IsSeparate:1;
		unsigned IsDefenderAdvantage:1;
		unsigned IsNamed:1;
		unsigned IsFromInstall:1;
		unsigned IsCaptureTheFlag:1;
		unsigned IsVisibleTarget:1;
		unsigned IsJuvenile:1;
		unsigned IsSmartDefense:1;
		unsigned IsTreeTarget:1;
		unsigned IsMCVDeploy:1;
		unsigned IsVisceroids:1;
		unsigned IsMonoEnabled:1;
		unsigned IsInert:1;
		unsigned IsShowPath:1;
		unsigned IsThreePoint:1;
		unsigned IsTGrowth:1;
		unsigned IsTSpread:1;
		unsigned IsTFast:1;
		unsigned IsRoad:1;
		unsigned IsScatter:1;
		unsigned IsJurassic:1;
		unsigned IsVariation:1;
		unsigned IsGross:1;
		unsigned IsScrollMod:1;
		unsigned IsFromWChat:1;
		unsigned IsEarlyWin:1;
		unsigned ModernBalance:1;
};

/* `JSHELL.H`'s frame clock. */
extern int Frame;

/* `EXTERNS.H`'s play-as house pointer. */
class HouseClass;
extern HouseClass *PlayerPtr;

/* `EXTERNS.H`'s game-active flag. */
extern bool GameActive;

/* `SPECIAL.H`'s global special options. */
extern SpecialClass Special;

/* `EXTERNS.H`'s pending dialog. */
extern SpecialDialogType SpecialDialog;

/* `WINDOWS.H`'s file time, spelled for the beacon kill-time computation. */
typedef struct {
	uint32_t dwLowDateTime;
	uint32_t dwHighDateTime;
} FILETIME;
int GetSystemTimeAsFileTime(FILETIME *ft);
extern int CNC_Event_TimeCalls;

/* `CCFILE.H`'s debug string sink, the recorder. */
void CCDebugString(char *string);
extern int CNC_Event_DebugCalls;
extern char CNC_Event_DebugLast[256];

/* `FUNCTION.H`'s string table lookup; the stub returns the shipped
** warning's shape so the SPECIAL sprintf runs. */
char const * Text_String(int string);
extern int CNC_Event_TextStringLast;

/* `FUNCTION.H`'s voice family, the recorders. */
void Speak(VoxType voice, HouseClass *house = 0, COORDINATE coord = 0);
void Stop_Speaking(void);
bool Is_Speaking(void);
void Call_Back(void);
extern int CNC_Event_SpeakCalls;
extern int CNC_Event_LastVox;
extern int CNC_Event_StopCalls;
extern int CNC_Event_CallBackCalls;

class TechnoClass;
class BuildingClass;

/* `HOUSE.H`, narrowed to the members EVENT reaches. The recorder fields
** accumulate identically on both sides of the differential harness. */
class HouseClass {
	public:
		HouseClass(void)
			: RemapColor(0), Resigned(0), Index(0), AllyMask(0)
			, MakeAllyCalls(0), LastMakeAlly(0), MakeEnemyCalls(0), LastMakeEnemy(0)
			, FlagDieCalls(0), SellWallCalls(0), LastSellCell(0)
			, PlaceObjectCalls(0), LastPlaceType(0), LastPlaceCell(0)
			, BeginProdCalls(0), LastBeginType(0), LastBeginId(0)
			, SuspendCalls(0), LastSuspendType(0)
			, AbandonCalls(0), LastAbandonType(0)
			, PlaceBlastCalls(0), LastBlastId(0), LastBlastCell(0)
		{
			Name[0] = '\0';
		}
		char Name[32];
		int RemapColor;
		unsigned Resigned:1;
		int Index;
		int AllyMask;
		int MakeAllyCalls;
		int LastMakeAlly;
		int MakeEnemyCalls;
		int LastMakeEnemy;
		int FlagDieCalls;
		int SellWallCalls;
		int LastSellCell;
		int PlaceObjectCalls;
		int LastPlaceType;
		int LastPlaceCell;
		int BeginProdCalls;
		int LastBeginType;
		int LastBeginId;
		int SuspendCalls;
		int LastSuspendType;
		int AbandonCalls;
		int LastAbandonType;
		int PlaceBlastCalls;
		int LastBlastId;
		int LastBlastCell;

		bool Is_Ally(HouseClass const *house) const {
			if (house == this) return(true);
			if (!house || house->Index < 0 || house->Index > 30) return(false);
			return(((AllyMask >> house->Index) & 1) != 0);
		}
		bool Is_Ally(TechnoClass const *techno) const;
		void Make_Ally(HousesType house) {
			MakeAllyCalls++;
			LastMakeAlly = (int)house;
			if (house >= 0 && house <= 30) AllyMask |= (1 << (int)house);
		}
		void Make_Enemy(HousesType house) {
			MakeEnemyCalls++;
			LastMakeEnemy = (int)house;
			if (house >= 0 && house <= 30) AllyMask &= ~(1 << (int)house);
		}
		bool Flag_To_Die(void) { FlagDieCalls++; return(true); }
		void Sell_Wall(CELL cell) { SellWallCalls++; LastSellCell = (int)cell; }
		bool Place_Object(RTTIType type, CELL cell) {
			PlaceObjectCalls++; LastPlaceType = (int)type; LastPlaceCell = (int)cell;
			return(true);
		}
		int Begin_Production(RTTIType type, int id) {
			BeginProdCalls++; LastBeginType = (int)type; LastBeginId = id;
			return(0);
		}
		int Suspend_Production(RTTIType type) {
			SuspendCalls++; LastSuspendType = (int)type;
			return(0);
		}
		int Abandon_Production(RTTIType type) {
			AbandonCalls++; LastAbandonType = (int)type;
			return(0);
		}
		bool Place_Special_Blast(SpecialWeaponType id, CELL cell) {
			PlaceBlastCalls++; LastBlastId = (int)id; LastBlastCell = (int)cell;
			return(true);
		}
};

/* `EXTERNS.H:155`'s house heap, narrowed to `ID`/`Raw_Ptr`. */
class HouseHeap {
	public:
		HouseHeap(void) : ActiveCount(0) {}
		int ID(HouseClass const *pointer) const {
			for (int i = 0; i < ActiveCount; i++) {
				if (&Slots[i] == pointer) return(i);
			}
			return(-1);
		}
		HouseClass * Raw_Ptr(int index) {
			if (index < 0 || index >= HOUSE_COUNT) return(0);
			return(&Slots[index]);
		}
		HouseClass const * Raw_Ptr(int index) const {
			if (index < 0 || index >= HOUSE_COUNT) return(0);
			return(&Slots[index]);
		}
		HouseClass Slots[HOUSE_COUNT];
		int ActiveCount;
};
extern HouseHeap Houses;

/* The object surface EVENT reaches. `Rtti` and the `IsActive` word are
** the common prefix of every view, and `FootClass` carries the full
** `TechnoClass` prefix before its `Team`, so a building registered as an
** object reads the same `What_Am_I`/`ClickedCalls` through the
** ObjectClass view without overwriting its own fields. */
class ObjectClass {
	public:
		ObjectClass(void) : Rtti(RTTI_NONE), IsActive(0), ClickedCalls(0), LastClickedBy(HOUSE_NONE) {}
		RTTIType What_Am_I(void) const { return(Rtti); }
		void Clicked_As_Target(HousesType house) {
			ClickedCalls++;
			LastClickedBy = house;
		}
		RTTIType Rtti;
		unsigned IsActive:1;
		int ClickedCalls;
		HousesType LastClickedBy;
};

class TeamClass {
	public:
		TeamClass(void) : Removed(0) {}
		int Removed;
		void Remove(void *foot) { (void)foot; Removed++; }
};

/* `TECHNO.H`/`OBJECT.H`, narrowed to the reached members, all recorders. */
class TechnoClass {
	public:
		TechnoClass(void)
			: Rtti(RTTI_NONE), IsActive(0), IsInLimbo(0), IsTethered(0)
			, ArchiveTarget(TARGET_NONE), House(0), Team(0)
			, RepairCalls(0), SellBackCalls(0)
			, AssignMissionCalls(0), LastMission(MISSION_NONE)
			, AssignTargetCalls(0), LastTarget(TARGET_NONE)
			, AssignDestinationCalls(0), LastDestination(TARGET_NONE)
			, EnterIdleCalls(0), ScatterCalls(0), LastScatterSource(0), LastScatterForced(0)
			, TransmitCalls(0), LastRadio(0), LastRadioTarget(0)
		{}
		RTTIType Rtti;
		unsigned IsActive:1;
		unsigned IsInLimbo:1;
		unsigned IsTethered:1;
		TARGET ArchiveTarget;
		HouseClass *House;
		/* The FootClass view's team back-pointer sits here, before the
		** recorder fields, so writing it through the foot view cannot
		** overwrite a recorder. */
		TeamClass *Team;
		int RepairCalls;
		int SellBackCalls;
		int AssignMissionCalls;
		int LastMission;
		int AssignTargetCalls;
		int LastTarget;
		int AssignDestinationCalls;
		int LastDestination;
		int EnterIdleCalls;
		int ScatterCalls;
		unsigned int LastScatterSource;
		int LastScatterForced;
		int TransmitCalls;
		int LastRadio;
		void *LastRadioTarget;

		RTTIType What_Am_I(void) const { return(Rtti); }
		void Repair(int control) { (void)control; RepairCalls++; }
		void Sell_Back(int control) { (void)control; SellBackCalls++; }
		void Assign_Mission(MissionType mission) {
			AssignMissionCalls++; LastMission = (int)mission;
		}
		void Assign_Target(TARGET target) {
			AssignTargetCalls++; LastTarget = target;
		}
		void Assign_Destination(TARGET target) {
			AssignDestinationCalls++; LastDestination = target;
		}
		void Enter_Idle_Mode(bool initial = false) {
			(void)initial; EnterIdleCalls++;
		}
		void Scatter(COORDINATE source = 0, bool forced = false) {
			ScatterCalls++; LastScatterSource = (unsigned int)source;
			LastScatterForced = forced ? 1 : 0;
		}
		int Transmit_Message(int message, void *target = 0) {
			TransmitCalls++; LastRadio = message; LastRadioTarget = target;
			return(0);
		}
};

inline bool HouseClass::Is_Ally(TechnoClass const *techno) const
{
	return(techno && Is_Ally(techno->House));
}

/* `BUILDING.H`, narrowed to the reached members. */
class BuildingClass {
	public:
		BuildingClass(void)
			: Rtti(RTTI_BUILDING), IsActive(0), ClickedCalls(0), LastClickedBy(HOUSE_NONE)
			, Type(STRUCT_NONE), ToggleCalls(0)
		{}
		RTTIType Rtti;
		unsigned IsActive:1;
		int ClickedCalls;
		HousesType LastClickedBy;
		StructType Type;
		int ToggleCalls;
		RTTIType What_Am_I(void) const { return(Rtti); }
		bool Toggle_Primary(void) { ToggleCalls++; return(true); }
		bool operator == (StructType type) const { return(Type == type); }
};

/* `FOOT.H`, narrowed to the reached `Team` back-pointer. */
class FootClass {
	public:
		FootClass(void)
			: Rtti(RTTI_UNIT), IsActive(0), IsInLimbo(0), IsTethered(0)
			, ArchiveTarget(TARGET_NONE), House(0), Team(0)
		{}
		RTTIType Rtti;
		unsigned IsActive:1;
		unsigned IsInLimbo:1;
		unsigned IsTethered:1;
		TARGET ArchiveTarget;
		HouseClass *House;
		TeamClass *Team;
};

/* `ANIM.H`'s animation, the recorder. */
class AnimClass {
	public:
		AnimClass(AnimType type, COORDINATE coord) {
			Created++;
			LastType = (int)type;
			LastCoord = (unsigned int)coord;
		}
		void Set_Owner(HousesType owner) { LastOwner = (int)owner; }
		void Set_Visible_Flags(unsigned int flags) { LastVisible = flags; }
		void Kill_At(unsigned long long when) { KillCalls++; LastKillTime = when; }
		static int Created;
		static int LastType;
		static unsigned int LastCoord;
		static int LastOwner;
		static unsigned int LastVisible;
		static unsigned long long LastKillTime;
		static int KillCalls;
};

/* `MSGLIST.H`'s message list, narrowed to the reached `Add_Message`. */
class MessageList {
	public:
		MessageList(void)
			: Calls(0), LastColor(0), LastStyle(0), LastTimeout(0), LastExtra1(0), LastExtra2(0)
		{
			LastText[0] = '\0';
		}
		void Add_Message(char *txt, int color, int style, int timeout, int extra1, int extra2) {
			Calls++;
			LastColor = color;
			LastStyle = style;
			LastTimeout = timeout;
			LastExtra1 = extra1;
			LastExtra2 = extra2;
			if (txt) {
				strncpy(LastText, txt, sizeof(LastText) - 1);
				LastText[sizeof(LastText) - 1] = '\0';
			}
		}
		int Calls;
		int LastColor;
		int LastStyle;
		int LastTimeout;
		int LastExtra1;
		int LastExtra2;
		char LastText[128];
};
extern MessageList Messages;

/* `EXTERNS.H:248`'s per-player message colors. */
extern int MPlayerTColors[6];

/* `MAP.H`, narrowed to the reached redraw flag. */
class MapClass {
	public:
		MapClass(void) : RedrawCalls(0), LastRedraw(0) {}
		void Flag_To_Redraw(bool redraw) {
			RedrawCalls++;
			LastRedraw = redraw ? 1 : 0;
		}
		int RedrawCalls;
		int LastRedraw;
};
extern MapClass Map;

/* `THEME.H`'s theme control, narrowed to `Queue_Song`. */
class ThemeControl {
	public:
		ThemeControl(void) : QueueCalls(0), LastSong(THEME_NONE) {}
		void Queue_Song(ThemeType song) { QueueCalls++; LastSong = song; }
		int QueueCalls;
		ThemeType LastSong;
};
extern ThemeControl Theme;

/* `CCDDE.H`'s DDE server, narrowed to the heartbeat clock. */
class DDEServerClass {
	public:
		DDEServerClass(void) : Heartbeat(0) {}
		int Time_Since_Heartbeat(void) const { return(Heartbeat); }
		int Heartbeat;
};
extern DDEServerClass DDEServer;

/* `SESSION.H`'s game options, narrowed to `GameSpeed`. */
class OptionsClass {
	public:
		OptionsClass(void) : GameSpeed(0) {}
		unsigned int GameSpeed;
};
extern OptionsClass Options;

/* `EXTERNS.H`'s multiplayer timing globals. */
extern unsigned int MPlayerMaxAhead;
extern int NewMaxAheadFrame1;
extern int NewMaxAheadFrame2;
extern int DesiredFrameRate;
extern int MPlayerCount;
extern unsigned char MPlayerID[6];
extern int TheirProcessTime[5];

/* `FUNCTION.H`'s target resolution, over the harness registries. The
** `check_active` argument is accepted and ignored: the shipped callers
** test `IsActive` themselves. */
extern TechnoClass *CNC_Event_Technos[64];
extern BuildingClass *CNC_Event_Buildings[64];
extern ObjectClass *CNC_Event_Objects[64];

inline TechnoClass * As_Techno(TARGET target, bool check_active = true)
{
	(void)check_active;
	unsigned id = ((unsigned)target) & TARGET_MANTISSA_MASK;
	return(id < 64 ? CNC_Event_Technos[id] : (TechnoClass *)0);
}

inline BuildingClass * As_Building(TARGET target, bool check_active = true)
{
	(void)check_active;
	unsigned id = ((unsigned)target) & TARGET_MANTISSA_MASK;
	return(id < 64 ? CNC_Event_Buildings[id] : (BuildingClass *)0);
}

inline ObjectClass * As_Object(TARGET target, bool check_active = true)
{
	(void)check_active;
	unsigned id = ((unsigned)target) & TARGET_MANTISSA_MASK;
	return(id < 64 ? CNC_Event_Objects[id] : (ObjectClass *)0);
}

inline CELL As_Cell(TARGET target)
{
	return((CELL)(((unsigned)target) & TARGET_MANTISSA_MASK));
}

inline bool Target_Legal(TARGET target)
{
	return(target != TARGET_NONE);
}

#endif
