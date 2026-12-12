#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `TIBERIANDAWN/AUDIO.CPP` needs from the object model.
//
// The unit includes `function.h`, the umbrella that pulls in the whole object
// model, and also pulls `WIN32LIB/AUDIO.H` in through it (the file's own
// `audio.h` declares `AudioClass`, which this module never uses). Measured, the
// unit's own live lines are the two `Sound_Effect` overloads, `Speak`,
// `Speak_AI`, `Stop_Speaking`, `Is_Speaking`, the `SoundEffectName` and
// `Speech` tables, and the Win32 audio stubs at the top.
//
// The closure those lines reach:
//
//   * `HouseClass` -- only ever forwarded to `On_Speech`/`On_Ping`, never
//     dereferenced. An empty stub is the whole of it.
//   * `MixFileClass::Retrieve` -- the archive lookup that turns a computed
//     name into a sound sample. The real body searches the loaded archives,
//     which are not in the closure; `audiostreamstub.cpp` records the name and
//     returns a fixed sentinel so `Play_Sample` is reached.
//   * `Special.IsJuvenile`, `Options.Volume`, `SoundOn`, `SampleType`,
//     `SpeakQueue`, `SpeechBuffer` -- the globals `function.h` declared.
//   * `On_Sound_Effect` / `On_Speech` / `On_Ping` -- the remaster's intercepts.
//   * `Play_Sample`, `Is_Sample_Playing`, `Stop_Sample_Playing` -- the Win32
//     sound layer, recorded rather than played.
//   * `_makepath`, `Fixed_To_Cardinal`, `MIN`/`ABS` -- the shipped helpers.
//   * `HouseClass` and `MixFileClass` are the measured `*Class` set
//     (`COORDINATE`, `VocType`, `VoxType`, `VolType`, `SFX_Type`,
//     `Sample_Type` are the value types the unit stores).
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

/* `DEFINES.H:2181`'s `VocType : char`, complete: the `SoundEffectName` table
** is indexed by every enumerator. */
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



/* `DEFINES.H:2326`'s `VoxType : char`, complete: `Speech` is indexed by every
** enumerator. */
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

/* `DEFINES.H:633`'s `VolType : unsigned char`, complete. */
typedef enum VolType : unsigned char
{
	VOL_OFF=0,
	VOL_0=VOL_OFF,
	VOL_1=0x19,
	VOL_2=0x32,
	VOL_3=0x4C,
	VOL_4=0x66,
	VOL_5=0x80,
	VOL_6=0x9A,
	VOL_7=0xB4,
	VOL_8=0xCC,
	VOL_9=0xE6,
	VOL_10=0xFF,
	VOL_FULL=VOL_10
} VolType;

/* `WIN32LIB/AUDIO.H:66` and `:99`: the driver selectors. Only `SAMPLE_NONE`
** (0) and "anything else" are read. */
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

/* `SPECIAL.H:38`, narrowed to the one flag this unit reads. */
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

/* `EXTERNS.H:357` and `:106,113`. */
extern int SoundOn;
extern VoxType SpeakQueue;
extern void * SpeechBuffer;

/* `EXTERNS.H`'s sound globals, defined by the unit itself. */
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

/* The remaster's intercepts (`FUNCTION.H`'s externs). */
void On_Sound_Effect(int sound_index, int variation, COORDINATE coord);
void On_Speech(int speech_index, HouseClass * house);
void On_Ping(HouseClass const * player_ptr, COORDINATE coord);

/* `WIN32LIB/AUDIO.H:139-141`. */
int Play_Sample(void const * sample, int priority=0xFF, int volume=0xFF,
	signed short panloc=0x0);
BOOL Is_Sample_Playing(void const * sample);
void Stop_Sample_Playing(void const * sample);

/* The unit's entry points, declared by `FUNCTION.H` in the shipped tree. */
int Sound_Effect(VocType voc, VolType volume, int variation=1,
	signed short panvalue=0);
void Sound_Effect(VocType voc, COORDINATE coord, int variation=0);
void Speak(VoxType voice, HouseClass * house, COORDINATE coord);
void Speak_AI(void);
void Stop_Speaking(void);
bool Is_Speaking(void);

/* The observable record, shared with the differential harness. */
struct CNC_Audio_Record {
	int OnSoundCalls;
	int SoundIndex;
	int Variation;
	unsigned Coord;
	int OnSpeechCalls;
	int SpeechIndex;
	void * SpeechHouse;
	int OnPingCalls;
	unsigned PingCoord;
	int RetrieveCalls;
	char RetrieveName[128];
};

extern "C" CNC_Audio_Record const * CNC_Audio_Record_Get(void);
extern "C" void CNC_Audio_Record_Reset(void);

/* The unit's own Win32 stand-ins, declared so their definitions type-check. */
int File_Stream_Sample(char const * filename, BOOL real_time_start);
int File_Stream_Sample_Vol(char const * filename, int volume,
	BOOL real_time_start);
void __cdecl Sound_Callback(void);
void __cdecl far maintenance_callback(void);
void * Load_Sample(char const * filename);
int32_t Load_Sample_Into_Buffer(char const * filename, void * buffer, cnc_long size);
int32_t Sample_Read(int fh, void * buffer, cnc_long size);
void Free_Sample(void const * sample);
BOOL Audio_Init(HWND window, int bits_per_sample, BOOL stereo, int rate,
	int reverse_channels);
void Sound_End(void);
void Stop_Sample(int handle);
BOOL Sample_Status(int handle);
void Stop_Sample_Playing(void const * sample);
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
