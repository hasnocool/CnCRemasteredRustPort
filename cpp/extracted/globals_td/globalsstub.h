#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `TIBERIANDAWN/GLOBALS.CPP` needs from the object model.
//
// `GLOBALS.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`,
// the unit is **392 own live lines** (394 with the umbrella on) and reaches
// the `*Class` set enumerated in `tools/prepare_globals_td.py`. Every live
// line is a namespace-scope variable definition: the unit owns no functions.
//
// This stub supplies exactly the names the live lines reach:
//
//   * the shipped build defines the unit's `#ifdef`s select on
//     (`PATCH` from `DEFINES.H:45`, which turns on `IsV107`/`OverridePath`;
//     `WIN32`), so the extracted unit compiles the same live set as the
//     shipped build -- `JAPANESE`, `SCENARIO_EDITOR`, `DEMO` and the `#if (0)`
//     modem block stay off;
//   * the game's enumerations and counts (`HousesType`, `ThemeType`,
//     `VoxType`, `StructType`, the `Scenario*` types, `GameType`,
//     `CommProtocolType`, `ModemGameType`, `TheaterType`,
//     `SpecialDialogType`, `RTTIType`, `BaseTimerEnum`, `ColorType`) with
//     their shipped widths and values;
//   * every class the globals instantiate, narrowed to the surface the
//     definitions reach: a default constructor, plus -- for the globals
//     built with arguments (`RecordFile`, `Ipx`, `SysMemPage`, the two
//     viewports, the three `CountDownTimerClass` timers) -- a constructor
//     that records its arguments in fields so the harness can compare them;
//   * the three templates the definitions spell (`TFixedIHeapClass`,
//     `QueueClass`, `DynamicVectorClass`), each narrowed to its counter.
//
// Every stub class carries at least one `int` field so `sizeof` agrees on
// both sides of the harness (`Ipx`'s and `MetaSize`'s first arguments are
// `sizeof` arithmetic, `GLOBALS.CPP:818-824`, `896`).
//
// TD has no `fixed` global in this unit, so unlike the RA twin there is no
// `fixed.h`/`fixed.cpp` copy here.
#ifndef GLOBALS_TD_STUB_H
#define GLOBALS_TD_STUB_H

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* The shipped build defines (`DEFINES.H:45` PATCH; the release string
** `TRUE_FALSE_DEFINED;WIN32;NDEBUG;_WINDOWS;_USRDLL`). */
#define WIN32 1
#define PATCH 1

/* `WIN32LIB/GBUFFER.H:200` (TD width, not RA's 356). */
#define DEFAULT_SCREEN_WIDTH 768

/* MSVC CRT (`cpp/extracted/aadata/aadatasub.h:50-51`). */
#define _MAX_FNAME 256
#define _MAX_EXT 256

/* `DEFINES.H:2690`, `2497`, `2519`, `2525`, `2557` (COMPAT_MESSAGE_LENGTH
** 28 * 3), `2756`, `2490` (WAYPT_HOME 26, WAYPT_REINF, WAYPT_COUNT). */
#define MAX_EVENTS 256
#define MAX_PLAYERS 6
#define MPLAYER_NAME_MAX 12
#define MAX_MPLAYER_COLORS 6
#define MAX_MESSAGE_LENGTH 84
#define MAX_MULTI_NAMES 8
#define MAX_MULTI_GAMES 4
#define WAYPT_COUNT 28

/* `IPXMGR.H:131`. */
#define VIRGIN_SOCKET 0x8813

#ifndef TRUE
#define TRUE true
#endif
#ifndef FALSE
#define FALSE false
#endif

/* `cpp/win32shim/windows.h` spellings, narrowed to this unit. */
typedef void *HANDLE;
typedef int BOOL;

/* `WIN32LIB/WWSTD.H:202-220`, the shipped order and count (plain enum). */
typedef enum {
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

/* `COMPAT.H:141`. */
#define DKGREY GREY

/* `DEFINES.H:2804-2810`, trimmed to the reached names. */
typedef enum : unsigned char {
	CC_GDI_COLOR = YELLOW,
	CC_NOD_COLOR = RED,
	CC_BLUE_GREEN = CYAN,
	CC_BLUE_GREY = LTBLUE,
	CC_ORANGE = PURPLE,
	CC_GREEN = GREEN
} CCPaletteType;

/* `DEFINES.H` HousesType, the shipped order and count. */
typedef enum HousesType : char {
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
} HousesType;

/* `DEFINES.H` ThemeType, trimmed to the reached names. */
typedef enum ThemeType : char {
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_AIRSTRIKE = 0
} ThemeType;

/* `DEFINES.H` VoxType, trimmed to the reached name. */
typedef enum VoxType : char {
	VOX_NONE = -1
} VoxType;

/* `DEFINES.H` StructType, trimmed to the reached name. */
typedef enum StructType : char {
	STRUCT_NONE = -1
} StructType;

/* `DEFINES.H` Scenario* enums, trimmed to their first names. */
typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_GDI = 0
} ScenarioPlayerType;
typedef enum ScenarioDirType : char {
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST = 0
} ScenarioDirType;
typedef enum ScenarioVarType : char {
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A = 0
} ScenarioVarType;

/* `DEFINES.H` GameEnum, the shipped order. */
typedef enum GameType : unsigned char {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `DEFINES.H:2531-2536`, trimmed to the first name. */
typedef enum CommProtocolType : unsigned char {
	COMM_PROTOCOL_SINGLE_NO_COMP = 0
} CommProtocolType;

/* `DEFINES.H` ModemGameType, the shipped order. */
typedef enum ModemGameType : unsigned char {
	MODEM_NULL_HOST = 0,
	MODEM_NULL_JOIN,
	MODEM_DIALER,
	MODEM_ANSWERER
} ModemGameType;

/* `DEFINES.H` TheaterType, the shipped order and count. */
typedef enum TheaterType : char {
	THEATER_NONE = -1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,
	THEATER_COUNT,
	THEATER_FIRST = 0
} TheaterType;

/* `DEFINES.H` SpecialDialogType (plain enum). */
typedef enum {
	SDLG_NONE,
	SDLG_OPTIONS,
	SDLG_SURRENDER,
	SDLG_SPECIAL
} SpecialDialogType;

/* `DEFINES.H` RTTIType, trimmed to the reached name. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE = 0
} RTTIType;

/* `WIN32LIB/TIMER.H:59-63`. */
typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

/* `DEFINES.H` custom types. */
typedef cnc_ulong COORDINATE;
typedef signed short CELL;

/* `DEFINES.H:2778-2790` NewConfigType. */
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

/* `DEFINES.H:2758-2763` MPlayerScoreType. */
typedef struct {
	char Name[MPLAYER_NAME_MAX];
	int Wins;
	int Kills[MAX_MULTI_GAMES];
	int Color;
} MPlayerScoreType;

/* The remaining instantiated classes, each narrowed to one counter field. */
#define GLOBALS_TD_STUB_CLASS(name) \
	class name { \
		public: \
			int _stub; \
			name(void) : _stub(0) {} \
	};

GLOBALS_TD_STUB_CLASS(AircraftClass)
GLOBALS_TD_STUB_CLASS(AnimClass)
GLOBALS_TD_STUB_CLASS(BuildingClass)
GLOBALS_TD_STUB_CLASS(BulletClass)
GLOBALS_TD_STUB_CLASS(FactoryClass)
GLOBALS_TD_STUB_CLASS(HouseClass)
GLOBALS_TD_STUB_CLASS(InfantryClass)
GLOBALS_TD_STUB_CLASS(OverlayClass)
GLOBALS_TD_STUB_CLASS(SmudgeClass)
GLOBALS_TD_STUB_CLASS(TeamClass)
GLOBALS_TD_STUB_CLASS(TeamTypeClass)
GLOBALS_TD_STUB_CLASS(TemplateClass)
GLOBALS_TD_STUB_CLASS(TerrainClass)
GLOBALS_TD_STUB_CLASS(TriggerClass)
GLOBALS_TD_STUB_CLASS(UnitClass)
GLOBALS_TD_STUB_CLASS(GameOptionsClass)
GLOBALS_TD_STUB_CLASS(LogicClass)
GLOBALS_TD_STUB_CLASS(ThemeClass)
GLOBALS_TD_STUB_CLASS(MouseClass)
GLOBALS_TD_STUB_CLASS(ScoreClass)
GLOBALS_TD_STUB_CLASS(CreditClass)
GLOBALS_TD_STUB_CLASS(SpecialClass)
GLOBALS_TD_STUB_CLASS(RulesClass)
GLOBALS_TD_STUB_CLASS(BaseClass)
GLOBALS_TD_STUB_CLASS(WWMouseClass)
GLOBALS_TD_STUB_CLASS(WWKeyboardClass)
GLOBALS_TD_STUB_CLASS(WinTimerClass)
GLOBALS_TD_STUB_CLASS(MixFileClass)
GLOBALS_TD_STUB_CLASS(CellClass)
GLOBALS_TD_STUB_CLASS(MessageListClass)
GLOBALS_TD_STUB_CLASS(IPXAddressClass)
GLOBALS_TD_STUB_CLASS(NodeNameType)
GLOBALS_TD_STUB_CLASS(EventClass)

#undef GLOBALS_TD_STUB_CLASS

/* `MONOC.H:83-86`: MAX_MONO_PAGES is an enum inside the class. */
class MonoClass {
	public:
		enum MonoClassPageEnums {
			MAX_MONO_PAGES = 16,
			SEGMENT = 0xB000
		};
		int _stub;
		MonoClass(void) : _stub(0) {}
};

/* `EXTERNS.H:288-299` TrapObjectType, narrowed to its pointer union. */
typedef struct {
	union {
		AircraftClass *Aircraft;
		AnimClass *Anim;
		BuildingClass *Building;
		BulletClass *Bullet;
		InfantryClass *Infantry;
		UnitClass *Unit;
		void *All;
	} Ptr;
} TrapObjectType;

/* `CCFILE.H:49-54`, narrowed to the recorded filename. */
class CCFileClass {
	public:
		CCFileClass(char const * filename) : Name(filename), _stub(0) {}
		CCFileClass(void) : Name(0), _stub(0) {}
		char const * Name;
		int _stub;
};

/* `WIN32LIB/TIMER.H:64-95`, narrowed to its counter field. */
class TimerClass {
	public:
		TimerClass(void) : _stub(0) {}
		int _stub;
};

/* `WIN32LIB/TIMER.H:97-105`, narrowed to the recorded arguments. */
class CountDownTimerClass {
	public:
		CountDownTimerClass(BaseTimerEnum timer, cnc_long set, int on = false) :
			TimerType(timer), SetValue(set), On(on) {}
		BaseTimerEnum TimerType;
		cnc_long SetValue;
		int On;
};

/* `FTIMER.H:43-52`, narrowed: the shipped constructor stamps
** `Started = Frame`, and `Frame` is still its zero initialiser when
** `CrateTimer` (GLOBALS.CPP:165) is constructed before `Frame`
** (GLOBALS.CPP:174), so `Started` records 0. */
class TCountDownTimerClass {
	public:
		TCountDownTimerClass(cnc_long set = 0) : Started(0), DelayTime(set) {}
		cnc_long Started;
		cnc_long DelayTime;
};

/* `GBUFFER.H:367-371`, narrowed to the recorded geometry. */
class GraphicBufferClass {
	public:
		GraphicBufferClass(void) : Width(0), Height(0), Ptr(0) {}
		GraphicBufferClass(int width, int height, void * ptr) : Width(width), Height(height), Ptr(ptr) {}
		int Width;
		int Height;
		void * Ptr;
};

/* `GBUFFER.H:235`, narrowed to the recorded window. */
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

/* The `Ipx` constructor arguments (`GLOBALS.CPP:818-824`). */
class GlobalPacketType {
	public:
		int _stub;
		GlobalPacketType(void) : _stub(0) {}
};
class CommHeaderType {
	public:
		int _stub;
		CommHeaderType(void) : _stub(0) {}
};

/* `IPXGCONN.H:99`. */
class IPXGlobalConnClass {
	public:
		enum { COMMAND_AND_CONQUER = 0xaa01 };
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

/* `EXTERNS.H:160`'s `SelectedObjectsType`, narrowed to its counter field. */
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

#endif
