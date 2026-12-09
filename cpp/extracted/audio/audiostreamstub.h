// The closure `REDALERT/AUDIO.CPP` needs from the object model.
//
// The unit includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// REDALERT/AUDIO.CPP`: 363 own live lines and the `*Class` set `['HouseClass']`.
// The unit's own bodies are the two `Sound_Effect` overloads, `Voc_From_Name`,
// `Voc_Name`, `Speech_Name`, `Speak`, `Speak_AI`, `Stop_Speaking`,
// `Is_Speaking`, the two lookup tables, and the Win32 audio stand-ins at the
// top. It includes `function.h`, the umbrella that pulls in the whole object
// model.
//
// The closure those lines reach:
//
//   * `HouseClass` -- only ever forwarded to `On_Speech`/`On_Ping`, never
//     dereferenced. An empty stub is the whole of it.
//   * `MixFileClass::Retrieve` / `MFCD::Retrieve` -- only reached from the
//     shipped `#if 0` bodies, so no definition is needed.
//   * `Options.Volume`, `Special.IsJuvenile`, `SoundOn`, `SampleType`,
//     `Debug_Quiet`, `SpeakQueue`, `SpeechBuffer` -- the globals
//     `function.h` declared.
//   * `On_Sound_Effect` (four arguments in Red Alert) / `On_Speech` /
//     `On_Ping` -- the remaster's intercepts.
//   * `Play_Sample`, `Is_Sample_Playing`, `Stop_Sample_Playing` -- the Win32
//     sound layer, defined by the unit itself.
//   * `_makepath`, `Fixed_To_Cardinal`, `MIN`/`ABS` -- the shipped helpers,
//     reached only from the `#if 0` bodies.
//
// The recorders are declared here and defined in `audiostreamstub.cpp`; both
// halves of the differential harness compile them, so the shipped arguments
// are compared without a sound card.
#ifndef AUDIOSTUB_H
#define AUDIOSTUB_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The shipped build's `DEFINES.H:87-89` and the Red Alert project's ENGLISH. */
#define FIXIT_CSII 1
#define FIXIT_ANTS 1
#define ENGLISH 1

typedef int BOOL;
typedef void * HWND;
#define FALSE 0
#define TRUE 1
#define far
#define __cdecl

/* `DEFINES.H:1648`'s world coordinate, pinned to the Win32 32 bits. */
typedef uint32_t COORDINATE;

/* `DEFINES.H:241`'s speech buffer size. */
#ifndef SPEECH_BUFFER_SIZE
#define SPEECH_BUFFER_SIZE 50000L
#endif

#ifndef MAX
#define MAX(a,b) ((a) > (b) ? (a) : (b))
#endif
#ifndef MIN
#define MIN(a,b) ((a) < (b) ? (a) : (b))
#endif
#ifdef ABS
#undef ABS
#endif
template<class T> T ABS(T a) { return (a < 0) ? -a : a; }

/* `DEFINES.H:2181`'s `VocType : short` and `:2326`'s `VoxType : char`,
** complete: the tables are indexed by every enumerator. The shipped build
** defines FIXIT_CSII and FIXIT_ANTS in `DEFINES.H:87-89`, so the conditional
** entries are present. */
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


/* `DEFINES.H`'s `HousesType : char`, complete. The world overload forwards
** the value to `On_Sound_Effect` as an int; nothing dereferences it. */


/* `WIN32LIB/AUDIO.H:66` and `:99`: the driver selectors. Only
** `SAMPLE_NONE` (0) and "anything else" are read. */
typedef enum {
	SAMPLE_NONE,
	SAMPLE_SB,
	SAMPLE_LAST
} Sample_Type;

typedef enum {
	SFX_NONE,
	SFX_ALFX,
	SFX_LAST
} SFX_Type;

/* `FIXED.H`: the shipped 32-bit fixed-point value. The general `Sound_Effect`
** takes one; its live body never reads it. */
typedef int32_t fixed;

/* `SPECIAL.H:38`, narrowed to the one flag this unit reads (only inside the
** `#if 0` body, but the declaration keeps the closure honest). */
class SpecialClass {
	public:
		unsigned IsJuvenile;
};

/* `OPTIONS.H:82`, narrowed to the one field. */
class GameOptionsClass {
	public:
		unsigned char Volume;
};

extern SpecialClass Special;
extern GameOptionsClass Options;

/* `EXTERNS.H:173,179,406`. Red Alert keeps two speech buffers. */
extern int SoundOn;
extern VoxType SpeakQueue;
extern void * SpeechBuffer[2];
extern bool Debug_Quiet;

/* `EXTERNS.H:154-155`'s sound globals, defined by the unit itself. */
extern SFX_Type SoundType;
extern Sample_Type SampleType;

/* `HOUSE.H`'s player class: the module only forwards a pointer. */
class HouseClass {
	public:
		HouseClass(void) {}
};

/* `MIXFILE.H`'s archive reader, narrowed to `Retrieve`. The body is the
** recorder in `audiostreamstub.cpp`. */
class MixFileClass {
	public:
		static void const * Retrieve(char const * filename);
};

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

/* `DEFINES.H`'s `_MAX_FNAME`/`_MAX_EXT`, which the working filename uses. */
#ifndef _MAX_FNAME
#define _MAX_FNAME 256
#endif
#ifndef _MAX_EXT
#define _MAX_EXT 256
#endif

/* MSVC's `_makepath`; the module always passes a null drive and directory. */
void _makepath(char * buffer, char const * drive, char const * dir,
	char const * fname, char const * ext);

/* The remaster's intercepts (`FUNCTION.H:511`'s externs). */
void On_Sound_Effect(int sound_index, int variation, COORDINATE coord, int house);
void On_Speech(int speech_index, HouseClass * house);
void On_Ping(HouseClass const * player_ptr, COORDINATE coord);

/* `WIN32LIB/AUDIO.H:139-141`; the unit itself defines these. */
int Play_Sample(void const * sample, int priority=0xFF, int volume=0xFF,
	signed short panloc=0x0);
BOOL Is_Sample_Playing(void const * sample);
void Stop_Sample_Playing(void const * sample);

/* The unit's entry points, declared by `FUNCTION.H:473-482`. */
VocType Voc_From_Name(char const * name);
char const * Voc_Name(VocType voc);
char const * Speech_Name(VoxType speech);
int Sound_Effect(VocType voc, fixed volume=1, int variation=1,
	signed short panvalue=0, HousesType house=HOUSE_NONE);
void Sound_Effect(VocType voc, COORDINATE coord, int variation=1,
	HousesType house=HOUSE_NONE);
void Speak(VoxType voice, HouseClass * house=NULL, COORDINATE coord=0);
void Speak_AI(void);
void Stop_Speaking(void);
bool Is_Speaking(void);

/* The observable record, shared with the differential harness. */
struct CNC_Audio_Record {
	int OnSoundCalls;
	int SoundIndex;
	int Variation;
	unsigned Coord;
	int SoundHouse;
	int OnSpeechCalls;
	int SpeechIndex;
	void * SpeechHouse;
	int OnPingCalls;
	void * PingHouse;
	unsigned PingCoord;
	int RetrieveCalls;
	char RetrieveName[128];
};

extern "C" CNC_Audio_Record const * CNC_Audio_Record_Get(void);
extern "C" void CNC_Audio_Record_Reset(void);

/* The MSVC CRT `char` case-insensitive compare `Voc_From_Name` calls. */
int stricmp(char const *a, char const *b);

/* The unit's own Win32 stand-ins, declared so their definitions type-check. */
int File_Stream_Sample(char const * filename, BOOL real_time_start);
int File_Stream_Sample_Vol(char const * filename, int volume,
	BOOL real_time_start);
void __cdecl Sound_Callback(void);
void __cdecl far maintenance_callback(void);
void * Load_Sample(char const * filename);
int32_t Load_Sample_Into_Buffer(char const * filename, void * buffer, int32_t size);
int32_t Sample_Read(int fh, void * buffer, int32_t size);
void Free_Sample(void const * sample);
BOOL Audio_Init(HWND window, int bits_per_sample, BOOL stereo, int rate,
	int reverse_channels);
void Sound_End(void);
void Stop_Sample(int handle);
BOOL Sample_Status(int handle);
int Play_Sample_Handle(void const * sample, int priority, int volume,
	signed short panloc, int id);
int Set_Sound_Vol(int volume);
int Set_Score_Vol(int volume);
void Fade_Sample(int handle, int ticks);
int Get_Free_Sample_Handle(int priority);
int Get_Digi_Handle(void);
int32_t Sample_Length(void const * sample);
void Restore_Sound_Buffers(void);
BOOL Set_Primary_Buffer_Format(void);
BOOL Start_Primary_Sound_Buffer(BOOL forced);
void Stop_Primary_Sound_Buffer(void);

#endif
