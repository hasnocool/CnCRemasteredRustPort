#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `REDALERT/GLOBALS.CPP` needs from the object model.
//
// `GLOBALS.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`,
// the unit is **208 own live lines** (228 with the umbrella on) and reaches
// the `*Class` set enumerated in `tools/prepare_globals.py`. Every live line
// is a namespace-scope variable definition: the unit owns no functions.
//
// This stub supplies exactly the names the live lines reach:
//
//   * the shipped build defines the unit's `#ifdef`s select on
//     (`WIN32`, the `FIXIT_*` family `DEFINES.H` turns on unconditionally,
//     `TIMING_FIX`, `RESFACTOR`), so the extracted unit compiles the same
//     live set as the shipped build -- `SCENARIO_EDITOR`, `CHEAT_KEYS`,
//     `MPEGMOVIE` and `MIRROR_QUEUE` stay off, `TEN`/`MPATH` stay 0;
//   * the game's enumerations and counts (`SpeedType`, `MPHType`,
//     `HousesType`, `MissionType`, `VoxType`, `DMonoType`, `TheaterType`,
//     `SpecialDialogType`) with their shipped widths and values;
//   * `fixed`, the shipped `FIXED.H` value, included verbatim; `fixed.cpp`
//     is translated with the unit so the ASCII constructor and the
//     `_1_2`/`_1_4`/`_3_4` constants are the shipped ones;
//   * every class the globals instantiate, narrowed to the surface the
//     definitions reach: a default constructor, plus -- for the six globals
//     built with arguments (`SysMemPage`, `ModeXBuff`, the six palettes,
//     `SeenBuff`/`HidPage`, `Ipx`, `TickCount`) -- a constructor that records
//     its arguments in fields so the harness can compare them;
//   * the five templates the definitions spell (`TFixedIHeapClass`,
//     `QueueClass`, `DynamicVectorClass`, `CDTimerClass`, `TTimerClass`),
//     each narrowed to its counter field.
//
// Every stub class carries at least one `int` field so `sizeof` agrees on
// both sides of the harness (`Ipx`'s first argument is a `MAX` of two
// `sizeof`s, `GLOBALS.CPP:650-651`).
#ifndef GLOBALSSTUB_H
#define GLOBALSSTUB_H

#include <stdint.h>
#include <stdlib.h>
#include <string.h>
/* `fixed.h` switches its Composite member order on BIG_ENDIAN, which glibc
** leaks in through the system headers above. The shipped layout is the
** little-endian one (Fraction below Whole); undefining the leak keeps every
** translation unit on the shipped layout. */
#ifdef BIG_ENDIAN
#undef BIG_ENDIAN
#endif

#include "fixed.h"

/* The shipped build defines (`DEFINES.H:80-194`, the release `.vcxproj`
** string `TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;
** REDALERT_EXPORTS`). */
#define WIN32 1
#define FIXIT_ANTS 1
#define FIXIT_CSII 1
#define FIXIT_CARRIER 1
#define FIXIT_ENGINEER 1
#define FIXIT_NAME_OVERRIDE 1
#define FIXIT_VERSION_3 1
#define TIMING_FIX 1
#define TEN 0
#define MPATH 0

/* `DEFINES.H:221-222` (`RESFACTOR` under `WIN32`). */
#define RESFACTOR 2

/* `WIN32LIB/GBUFFER.H:199`. */
#define DEFAULT_SCREEN_WIDTH 356

/* `DEFINES.H:3556`, `DEFINES.H:3634`, `DEFINES.H:3640`. */
#define MAX_EVENTS 256
#define MAX_LOG_LEVEL 10
#define MAX_TEAMS 10

/* `IPXMGR.H:131`. */
#define VIRGIN_SOCKET 0x8813

#ifndef TRUE
#define TRUE true
#endif
#ifndef FALSE
#define FALSE false
#endif

#define min(a, b) ((a) < (b) ? (a) : (b))
#define max(a, b) ((a) > (b) ? (a) : (b))
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#define MIN(a, b) ((a) < (b) ? (a) : (b))

/* `WIN32LIB/WWSTD.H:321-340`, the shipped order and count. */
typedef enum : unsigned short {
	TBLACK,
	PURPLE,
	CYAN,
	GREEN,
	LTGREEN,
	YELLOW,
	PINK,
	BROWN,
	RED,
	LTCYAN,
	LTBLUE,
	BLUE,
	BLACK,
	GREY,
	LTGREY,
	WHITE,
	COLOR_PADDING = 0x1000
} ColorType;

/* `COMPAT.H:129`. */
#define DKGREY GREY

/* `DEFINES.H:3135-3147`. */
typedef enum SpeedType : char {
	SPEED_NONE = -1,
	SPEED_FOOT,
	SPEED_TRACK,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_FLOAT,
	SPEED_COUNT,
	SPEED_FIRST = SPEED_FOOT
} SpeedType;

/* `DEFINES.H:1150-1169`, trimmed to the reached names. */
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE = 0,
	MPH_COUNT,
	MPH_FIRST = 0
} MPHType;

/* `DEFINES.H:1171-1192`, the shipped order and count. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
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
	HOUSE_FIRST = 0
} HousesType;

/* `DEFINES.H:1010-1036`, the shipped order and count. */
typedef enum MissionType : char {
	MISSION_NONE = -1,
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
	MISSION_FIRST = 0
} MissionType;

/* `DEFINES.H:3348-3349`, trimmed to the reached name. */
typedef enum VoxType : char {
	VOX_NONE = -1
} VoxType;

/* `DEFINES.H:2773-2781`, the shipped order and count. */
typedef enum DMonoType : unsigned char {
	DMONO_OBJECT,
	DMONO_HOUSE,
	DMONO_STRESS,
	DMONO_EVENTS,
	DMONO_COUNT,
	DMONO_FIRST = 0
} DMonoType;

/* `DEFINES.H:2946-2954`, the shipped order and count. */
typedef enum TheaterType : char {
	THEATER_NONE = -1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,
	THEATER_COUNT,
	THEATER_FIRST = 0
} TheaterType;

/* `DEFINES.H:3588-3593`. */
typedef enum : unsigned char {
	SDLG_NONE,
	SDLG_OPTIONS,
	SDLG_SURRENDER,
	SDLG_SPECIAL
} SpecialDialogType;

/* `DEFINES.H:1230-1244` (`PCOLOR_COUNT` is 11). */
#define PCOLOR_COUNT 11

/* `DEFINES.H:587`. */
typedef cnc_long TARGET;

/* `cpp/win32shim/windows.h:25`'s spelling, narrowed to this unit. */
typedef void *HANDLE;

/* `TEAM.H:50-54`. */
struct TeamFormDataStruct {
	MPHType TeamMaxSpeed[MAX_TEAMS];
	SpeedType TeamSpeed[MAX_TEAMS];
};

/* `DEFINES.H:3498-3512`. */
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

/* `DEFINES.H:3569-3581`. */
typedef struct {
	unsigned DigitCard;
	unsigned Port;
	unsigned IRQ;
	unsigned DMA;
	unsigned BitsPerSample;
	unsigned Channels;
	unsigned Speed;
	bool Reverse;
	char Language[4];
} NewConfigType;

/* `MISSION.H:135` / `MISSION.CPP:529-541`, the shipped constructor. */
class MissionControlClass {
	public:
		MissionControlClass(void) :
			Mission(MISSION_NONE),
			IsNoThreat(false),
			IsZombie(false),
			IsRecruitable(true),
			IsParalyzed(false),
			IsRetaliate(true),
			IsScatter(true),
			Rate(".016"),
			AARate(".016") {}
		MissionType Mission;
		bool IsNoThreat;
		bool IsZombie;
		bool IsRecruitable;
		bool IsParalyzed;
		bool IsRetaliate;
		bool IsScatter;
		fixed Rate;
		fixed AARate;
};

/* `RGB.H:90-104`, narrowed to the recorded channels. */
class RGBClass {
	public:
		RGBClass(void) : Red(0), Green(0), Blue(0) {}
		RGBClass(int red, int green, int blue) : Red(red), Green(green), Blue(blue) {}
		enum { MAX_VALUE = 255 };
		int Red;
		int Green;
		int Blue;
};

/* `PALETTE.H`, narrowed to the recorded color. */
class PaletteClass {
	public:
		PaletteClass(void) : Red(0), Green(0), Blue(0) {}
		PaletteClass(RGBClass const & color) : Red(color.Red), Green(color.Green), Blue(color.Blue) {}
		int Red;
		int Green;
		int Blue;
};

/* `GBUFFER.H`, narrowed to the recorded geometry. */
class GraphicBufferClass {
	public:
		GraphicBufferClass(void) : Width(0), Height(0), Ptr(0) {}
		GraphicBufferClass(int width, int height, void * ptr) : Width(width), Height(height), Ptr(ptr) {}
		int Width;
		int Height;
		void * Ptr;
};

/* `GBUFFER.H`, narrowed to the recorded window. */
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void) : Buffer(0), X(0), Y(0), Width(0), Height(0) {}
		GraphicViewPortClass(GraphicBufferClass * buffer, int x, int y, int width, int height) :
			Buffer(buffer), X(x), Y(y), Width(width), Height(height) {}
		GraphicBufferClass * Buffer;
		int X;
		int Y;
		int Width;
		int Height;
};

/* The `Ipx` constructor arguments (`GLOBALS.CPP:650-656`). */
class GlobalPacketType {
	public:
		int _stub;
		GlobalPacketType(void) : _stub(0) {}
};
class RemoteFileTransferType {
	public:
		int _stub;
		RemoteFileTransferType(void) : _stub(0) {}
};
class CommHeaderType {
	public:
		int _stub;
		CommHeaderType(void) : _stub(0) {}
};

/* `IPXGCONN.H:128`. */
class IPXGlobalConnClass {
	public:
		enum { COMMAND_AND_CONQUER0 = 0xaa00 };
};

/* `IPXMGR.H`, narrowed to the recorded arguments. */
class IPXManagerClass {
	public:
		IPXManagerClass(int arg1, int arg2, int arg3, int arg4, int arg5, int arg6) :
			Arg1(arg1), Arg2(arg2), Arg3(arg3), Arg4(arg4), Arg5(arg5), Arg6(arg6) {}
		int Arg1;
		int Arg2;
		int Arg3;
		int Arg4;
		int Arg5;
		int Arg6;
};

/* The remaining instantiated classes, each narrowed to one counter field. */
#define GLOBALS_STUB_CLASS(name) \
	class name { \
		public: \
			int _stub; \
			name(void) : _stub(0) {} \
	};

GLOBALS_STUB_CLASS(AircraftClass)
GLOBALS_STUB_CLASS(AnimClass)
GLOBALS_STUB_CLASS(BuildingClass)
GLOBALS_STUB_CLASS(BulletClass)
GLOBALS_STUB_CLASS(FactoryClass)
GLOBALS_STUB_CLASS(HouseClass)
GLOBALS_STUB_CLASS(InfantryClass)
GLOBALS_STUB_CLASS(OverlayClass)
GLOBALS_STUB_CLASS(SmudgeClass)
GLOBALS_STUB_CLASS(TeamClass)
GLOBALS_STUB_CLASS(TeamTypeClass)
GLOBALS_STUB_CLASS(TemplateClass)
GLOBALS_STUB_CLASS(TerrainClass)
GLOBALS_STUB_CLASS(TriggerClass)
GLOBALS_STUB_CLASS(UnitClass)
GLOBALS_STUB_CLASS(VesselClass)
GLOBALS_STUB_CLASS(TriggerTypeClass)
GLOBALS_STUB_CLASS(HouseTypeClass)
GLOBALS_STUB_CLASS(BuildingTypeClass)
GLOBALS_STUB_CLASS(AircraftTypeClass)
GLOBALS_STUB_CLASS(InfantryTypeClass)
GLOBALS_STUB_CLASS(BulletTypeClass)
GLOBALS_STUB_CLASS(AnimTypeClass)
GLOBALS_STUB_CLASS(UnitTypeClass)
GLOBALS_STUB_CLASS(VesselTypeClass)
GLOBALS_STUB_CLASS(TemplateTypeClass)
GLOBALS_STUB_CLASS(TerrainTypeClass)
GLOBALS_STUB_CLASS(OverlayTypeClass)
GLOBALS_STUB_CLASS(SmudgeTypeClass)
GLOBALS_STUB_CLASS(ObjectClass)
GLOBALS_STUB_CLASS(EventClass)
GLOBALS_STUB_CLASS(WWMouseClass)
GLOBALS_STUB_CLASS(WinTimerClass)
GLOBALS_STUB_CLASS(PKey)
GLOBALS_STUB_CLASS(CCINIClass)
GLOBALS_STUB_CLASS(RulesClass)
GLOBALS_STUB_CLASS(KeyboardClass)
GLOBALS_STUB_CLASS(RandomClass)
GLOBALS_STUB_CLASS(RandomStraw)
GLOBALS_STUB_CLASS(ScenarioClass)
GLOBALS_STUB_CLASS(GameOptionsClass)
GLOBALS_STUB_CLASS(LogicClass)
GLOBALS_STUB_CLASS(ThemeClass)
GLOBALS_STUB_CLASS(MouseClass)
GLOBALS_STUB_CLASS(MapEditClass)
GLOBALS_STUB_CLASS(ScoreClass)
GLOBALS_STUB_CLASS(CreditClass)
GLOBALS_STUB_CLASS(SpecialClass)
GLOBALS_STUB_CLASS(MonoClass)
GLOBALS_STUB_CLASS(BaseClass)
GLOBALS_STUB_CLASS(SessionClass)
GLOBALS_STUB_CLASS(SystemTimerClass)
GLOBALS_STUB_CLASS(CarryoverClass)
GLOBALS_STUB_CLASS(Buffer)
GLOBALS_STUB_CLASS(MFCD)

#undef GLOBALS_STUB_CLASS

/* `EXTERNS.H:249`'s `SelectedObjectsType` (`DynamicVectorArrayClass` over
** the houses), narrowed to its counter field. */
class SelectedObjectsType {
	public:
		int _stub;
		SelectedObjectsType(void) : _stub(0) {}
};

/* `HEAP.H`'s `TFixedIHeapClass<T>`, narrowed to its counter. */
template<class T> class TFixedIHeapClass {
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {}
		int ActiveCount;
};

/* `QUEUE.H`'s `QueueClass<T, N>`, narrowed to its counter. */
template<class T, int N> class QueueClass {
	public:
		QueueClass(void) : ActiveCount(0) {}
		int ActiveCount;
};

/* `VECTOR.H`'s `DynamicVectorClass<T>`, narrowed to its counter. */
template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ActiveCount(0) {}
		int ActiveCount;
};

/* `TIMER.H`'s `CDTimerClass<T>`, narrowed to its counter. */
template<class T> class CDTimerClass {
	public:
		CDTimerClass(void) : _stub(0) {}
		int _stub;
};

/* `TIMER.H`'s `TTimerClass<T>`; `TickCount` copy-initialises it from `0`. */
template<class T> class TTimerClass {
	public:
		TTimerClass(void) : _stub(0) {}
		TTimerClass(int value) : _stub(value) {}
		int _stub;
};

#endif
