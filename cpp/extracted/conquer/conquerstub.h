#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure for REDALERT/CONQUER.CPP (cnc_conquer). Measured:
// tools/measure_units.py --defines shipped REDALERT/CONQUER.CPP
// = 1471 own live lines, 29 *Class names. Enum values are shipped
// DEFINES.H/KEYBOARD.H/SHAPE.H values; coord helpers carry shipped
// INLINE.H bit layouts (CELL 7+7 bits, COORDINATE X/Y lepton halves).
// Game-object surface is flattened into ObjectClass (Group/House/
// Class/IsInLimbo/XFormOffset live there; Foot/Techno casts in the
// unit hit the same fields). Recorder counters (CNC_Rec_*) are
// defined in conquerstub.cpp and mirrored by the Rust patch.
#ifndef CONQUERSTUB_H
#define CONQUERSTUB_H
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <limits.h>
#include <stdio.h>
#include <assert.h>

#ifndef WIN32
#define WIN32 1
#endif
#ifndef ENGLISH
#define ENGLISH 1
#endif
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef __null
#define __null 0
#endif
#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) (sizeof(a)/sizeof(a[0]))
#endif
#ifndef _MAX_FNAME
#define _MAX_FNAME 256
#endif
#ifndef _MAX_EXT
#define _MAX_EXT 256
#endif
#define RESFACTOR 2
#define TIMER_SECOND 60
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)
#define FADE_PALETTE_FAST (TIMER_SECOND/8)
#define FADE_PALETTE_MEDIUM (TIMER_SECOND/4)
#define FADE_PALETTE_SLOW (TIMER_SECOND/2)
#define CELL_PIXEL_W 24
#define CELL_PIXEL_H 24
#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define REFRESH_EOL 32767
#define SHAPE_BUFFER_SIZE 131072L
#define SHAPE_TRANS 0x40
#define MAX_MESSAGE_LENGTH 120
#define MAX_TEAMS 10
#define CC_PULSE_COLOR 255
#define CYCLE_COLOR_START (6*16)
#define CYCLE_COLOR_COUNT 7
#define CC_EMBER_COLOR (CYCLE_COLOR_START+CYCLE_COLOR_COUNT)
#define LTGREEN 4
#define READ 0

typedef int BOOL;
typedef void * HANDLE;
#define INVALID_HANDLE_VALUE ((HANDLE)-1)
#define GENERIC_READ 0x80000000L
#define FILE_SHARE_READ 0x00000001
#define OPEN_EXISTING 3
#define FILE_ATTRIBUTE_NORMAL 0x80

inline int stricmp(char const * a, char const * b) {
	if (!a || !b) return (a == b) ? 0 : (a ? 1 : -1);
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return (ca - cb);
		a++; b++;
	}
	return (tolower((unsigned char)*a) - tolower((unsigned char)*b));
}
inline void _makepath(char * buf, char const * drive, char const * dir, char const * name, char const * ext) {
	(void)drive; (void)dir;
	buf[0] = '\0';
	if (name) strcat(buf, name);
	if (ext) strcat(buf, ext);
}

// VK codes (win32shim windows.h values) and key bits (KEYBOARD.H).
#define VK_ESCAPE 0x1B
#define VK_RETURN 0x0D
#define VK_LEFT 0x25
#define VK_UP 0x26
#define VK_RIGHT 0x27
#define VK_DOWN 0x28
#define VK_PRIOR 0x21
#define VK_NEXT 0x22
#define VK_END 0x23
#define VK_HOME 0x24
#define VK_F1 0x70
#define VK_0 0x30
#define VK_1 0x31
#define VK_2 0x32
#define VK_3 0x33
#define VK_4 0x34
#define VK_5 0x35
#define VK_6 0x36
#define VK_7 0x37
#define VK_8 0x38
#define VK_9 0x39
enum { WWKEY_SHIFT_BIT=0x100, WWKEY_CTRL_BIT=0x200, WWKEY_ALT_BIT=0x400,
       WWKEY_RLS_BIT=0x800, WWKEY_VK_BIT=0x1000, WWKEY_DBL_BIT=0x2000, WWKEY_BTN_BIT=0x8000 };
typedef enum KeyNumType {
	KN_NONE=0,
	KN_0=VK_0, KN_1=VK_1, KN_2=VK_2, KN_3=VK_3, KN_4=VK_4,
	KN_5=VK_5, KN_6=VK_6, KN_7=VK_7, KN_8=VK_8, KN_9=VK_9,
	KN_DOWN=VK_DOWN, KN_DOWNLEFT=VK_END, KN_DOWNRIGHT=VK_NEXT,
	KN_ESC=VK_ESCAPE, KN_F1=VK_F1, KN_HOME=VK_HOME, KN_LEFT=VK_LEFT,
	KN_PGDN=VK_NEXT, KN_PGUP=VK_PRIOR, KN_RETURN=VK_RETURN, KN_RIGHT=VK_RIGHT,
	KN_UP=VK_UP, KN_UPLEFT=VK_HOME, KN_UPRIGHT=VK_PRIOR,
	KN_SHIFT_BIT=WWKEY_SHIFT_BIT, KN_CTRL_BIT=WWKEY_CTRL_BIT, KN_ALT_BIT=WWKEY_ALT_BIT,
	KN_RLSE_BIT=WWKEY_RLS_BIT, KN_BUTTON=WWKEY_BTN_BIT
} KeyNumType;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_ANIM, RTTI_ANIMTYPE,
	RTTI_BUILDING, RTTI_BUILDINGTYPE, RTTI_BULLET, RTTI_BULLETTYPE, RTTI_CELL,
	RTTI_FACTORY, RTTI_HOUSE, RTTI_HOUSETYPE, RTTI_INFANTRY, RTTI_INFANTRYTYPE,
	RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE, RTTI_SPECIAL,
	RTTI_TEAM, RTTI_TEAMTYPE, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAIN,
	RTTI_TERRAINTYPE, RTTI_TRIGGER, RTTI_TRIGGERTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_VESSEL, RTTI_VESSELTYPE, RTTI_COUNT
} RTTIType;
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;
inline HousesType operator++(HousesType &ht) { ht = (HousesType)((int)ht + 1); return ht; }
#define HOUSEF_ENGLAND (1L<<HOUSE_ENGLAND)
#define HOUSEF_SPAIN (1L<<HOUSE_SPAIN)
#define HOUSEF_GREECE (1L<<HOUSE_GREECE)
#define HOUSEF_USSR (1L<<HOUSE_USSR)
#define HOUSEF_UKRAINE (1L<<HOUSE_UKRAINE)
#define HOUSEF_GERMANY (1L<<HOUSE_GERMANY)
#define HOUSEF_FRANCE (1L<<HOUSE_FRANCE)
#define HOUSEF_TURKEY (1L<<HOUSE_TURKEY)
#define HOUSEF_GOOD (1L<<HOUSE_GOOD)
#define HOUSEF_BAD (1L<<HOUSE_BAD)
#define HOUSEF_NEUTRAL (1L<<HOUSE_NEUTRAL)
#define HOUSEF_JP (1L<<HOUSE_JP)
#define HOUSEF_MULTI1 (1L<<HOUSE_MULTI1)
#define HOUSEF_MULTI2 (1L<<HOUSE_MULTI2)
#define HOUSEF_MULTI3 (1L<<HOUSE_MULTI3)
#define HOUSEF_MULTI4 (1L<<HOUSE_MULTI4)
#define HOUSEF_MULTI5 (1L<<HOUSE_MULTI5)
#define HOUSEF_MULTI6 (1L<<HOUSE_MULTI6)
#define HOUSEF_MULTI7 (1L<<HOUSE_MULTI7)
#define HOUSEF_MULTI8 (1L<<HOUSE_MULTI8)
#define HOUSEF_ALLIES (HOUSEF_ENGLAND|HOUSEF_SPAIN|HOUSEF_GREECE|HOUSEF_GERMANY|HOUSEF_FRANCE|HOUSEF_TURKEY|HOUSEF_GOOD)
#define HOUSEF_SOVIET (HOUSEF_USSR|HOUSEF_UKRAINE|HOUSEF_BAD)
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4,
	INFANTRY_RENOVATOR, INFANTRY_TANYA, INFANTRY_SPY, INFANTRY_THIEF,
	INFANTRY_MEDIC, INFANTRY_GENERAL, INFANTRY_DOG, INFANTRY_C1, INFANTRY_C2,
	INFANTRY_C3, INFANTRY_C4, INFANTRY_C5, INFANTRY_C6, INFANTRY_C7,
	INFANTRY_C8, INFANTRY_C9, INFANTRY_C10, INFANTRY_EINSTEIN,
	INFANTRY_DELPHI, INFANTRY_CHAN, INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_MTANK2, UNIT_LTANK, UNIT_APC,
	UNIT_MINELAYER, UNIT_JEEP, UNIT_HARVESTER, UNIT_ARTY, UNIT_MRJ, UNIT_MGG,
	UNIT_MCV, UNIT_V2_LAUNCHER, UNIT_TRUCK, UNIT_COUNT, UNIT_FIRST=0
} UnitType;
typedef enum VesselType : char {
	VESSEL_NONE=-1, VESSEL_SS, VESSEL_DD, VESSEL_CA, VESSEL_TRANSPORT,
	VESSEL_PT, VESSEL_COUNT, VESSEL_FIRST=0
} VesselType;
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT, AIRCRAFT_BADGER, AIRCRAFT_U2, AIRCRAFT_MIG,
	AIRCRAFT_YAK, AIRCRAFT_LONGBOW, AIRCRAFT_HIND, AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1, AIRCRAFT_FIRST=0
} AircraftType;
typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_ADVANCED_TECH, STRUCT_IRON_CURTAIN, STRUCT_WEAP,
	STRUCT_CHRONOSPHERE, STRUCT_PILLBOX, STRUCT_CAMOPILLBOX, STRUCT_RADAR,
	STRUCT_GAP, STRUCT_TURRET, STRUCT_AAGUN, STRUCT_FLAME_TURRET,
	STRUCT_CONST, STRUCT_REFINERY, STRUCT_STORAGE, STRUCT_HELIPAD,
	STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER, STRUCT_ADVANCED_POWER,
	STRUCT_SOVIET_TECH, STRUCT_HOSPITAL, STRUCT_BARRACKS, STRUCT_TENT,
	STRUCT_KENNEL, STRUCT_REPAIR, STRUCT_BIO_LAB, STRUCT_MISSION,
	STRUCT_SHIP_YARD, STRUCT_SUB_PEN, STRUCT_MSLO, STRUCT_FORWARD_COM,
	STRUCT_TESLA, STRUCT_FAKEWEAP, STRUCT_FAKE_RADAR, STRUCT_FAKE_CONST,
	STRUCT_FAKE_STORAGE, STRUCT_FAKE_POWER, STRUCT_FAKE_BARRACKS,
	STRUCT_FAKE_HELIPAD, STRUCT_FAKE_REFINERY, STRUCT_FAKE_SAM,
	STRUCT_FAKE_AIRSTRIP, STRUCT_FAKE_SHIP_YARD, STRUCT_FAKE_SUB_PEN,
	STRUCT_COUNT, STRUCT_FIRST=0
} StructType;
typedef enum TheaterType : char {
	THEATER_NONE=-1, THEATER_TEMPERATE, THEATER_SNOW, THEATER_INTERIOR,
	THEATER_COUNT, THEATER_FIRST=0
} TheaterType;
inline TheaterType operator++(TheaterType &t) { t = (TheaterType)((int)t + 1); return t; }
inline TheaterType operator++(TheaterType &t, int) { TheaterType o = t; t = (TheaterType)((int)t + 1); return o; }
typedef enum FacingType : char {
	FACING_NONE=-1, FACING_N, FACING_NE, FACING_E, FACING_SE, FACING_S,
	FACING_SW, FACING_W, FACING_NW, FACING_COUNT, FACING_FIRST=0
} FacingType;
typedef enum DirType {
	DIR_MIN=0, DIR_N=0, DIR_NE=1<<5, DIR_E=2<<5, DIR_SE=3<<5, DIR_S=4<<5,
	DIR_SW=5<<5, DIR_SW_X1=(5<<5)-8, DIR_SW_X2=(5<<5)-16, DIR_W=6<<5,
	DIR_NW=7<<5, DIR_MAX=255
} DirType;
typedef enum SpeedType : char {
	SPEED_NONE=-1, SPEED_FOOT, SPEED_TRACK, SPEED_WHEEL, SPEED_WINGED,
	SPEED_FLOAT, SPEED_COUNT, SPEED_FIRST=SPEED_FOOT
} SpeedType;
typedef enum MPHType : unsigned char {
	MPH_NONE=0, MPH_SLOW_ISH=10, MPH_MEDIUM_SLOW=12, MPH_MEDIUM=18,
	MPH_MEDIUM_FAST=30, MPH_MEDIUM_FASTER=35, MPH_FAST=40, MPH_ROCKET=60,
	MPH_VERY_FAST=100, MPH_LIGHT_SPEED=255
} MPHType;
typedef enum MissionType : char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_QMOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER,
	MISSION_CAPTURE, MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN,
	MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT, MISSION_UNLOAD,
	MISSION_SABOTAGE, MISSION_CONSTRUCTION, MISSION_DECONSTRUCTION,
	MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE, MISSION_HARMLESS,
	MISSION_COUNT, MISSION_FIRST=0
} MissionType;
typedef enum SourceType : char {
	SOURCE_NONE=-1, SOURCE_NORTH, SOURCE_EAST, SOURCE_SOUTH, SOURCE_WEST,
	SOURCE_AIR, SOURCE_COUNT, SOURCE_FIRST=0
} SourceType;
inline SourceType operator++(SourceType &s) { s = (SourceType)((int)s + 1); return s; }
inline SourceType operator++(SourceType &s, int) { SourceType o = s; s = (SourceType)((int)s + 1); return o; }
typedef enum CrateType : unsigned char {
	CRATE_MONEY, CRATE_UNIT, CRATE_PARA_BOMB, CRATE_HEAL_BASE, CRATE_CLOAK,
	CRATE_EXPLOSION, CRATE_NAPALM, CRATE_SQUAD, CRATE_DARKNESS, CRATE_REVEAL,
	CRATE_SONAR, CRATE_ARMOR, CRATE_SPEED, CRATE_FIREPOWER, CRATE_ICBM,
	CRATE_TIMEQUAKE, CRATE_INVULN, CRATE_VORTEX, CRATE_COUNT, CRATE_FIRST=0
} CrateType;
inline CrateType operator++(CrateType &c) { c = (CrateType)((int)c + 1); return c; }
inline CrateType operator++(CrateType &c, int) { CrateType o = c; c = (CrateType)((int)c + 1); return o; }
typedef enum DiffType : unsigned char { DIFF_EASY, DIFF_NORMAL, DIFF_HARD, DIFF_COUNT, DIFF_FIRST=0 } DiffType;
typedef enum ThemeType : char {
	THEME_QUIET=-3, THEME_PICK_ANOTHER=-2, THEME_NONE=-1, THEME_BIGF,
	THEME_CRUS, THEME_FAC1, THEME_FAC2, THEME_HELL, THEME_RUN1, THEME_SMSH,
	THEME_TREN, THEME_WORK, THEME_AWAIT, THEME_DENSE_R, THEME_FOGGER1A,
	THEME_MUD1A, THEME_RADIO2, THEME_ROLLOUT, THEME_SNAKE, THEME_TERMINAT,
	THEME_TWIN, THEME_VECTOR1A, THEME_MAP, THEME_SCORE, THEME_INTRO,
	THEME_CREDITS, THEME_2ND_HAND, THEME_ARAZOID, THEME_BACKSTAB,
	THEME_CHAOS2, THEME_SHUT_IT, THEME_TWINMIX1, THEME_UNDER3, THEME_VR2,
	THEME_COUNT, THEME_LAST=(int)THEME_COUNT-1, THEME_FIRST=0
} ThemeType;
typedef enum VQType {
	VQ_NONE=-1, VQ_AAGUN, VQ_MIG, VQ_SFROZEN, VQ_AIRFIELD, VQ_BATTLE, VQ_BMAP, VQ_BOMBRUN, VQ_DPTHCHRG, VQ_GRVESTNE, VQ_MONTPASS, VQ_MTNKFACT, VQ_CRONTEST, VQ_OILDRUM, VQ_ALLYEND, VQ_RADRRAID, VQ_SHIPYARD, VQ_SHORBOMB, VQ_SITDUCK, VQ_SLNTSRVC, VQ_SNOWBASE, VQ_EXECUTE, VQ_TITLE, VQ_NUKESTOK, VQ_V2ROCKET, VQ_SEARCH, VQ_BINOC, VQ_ELEVATOR, VQ_FROZEN, VQ_MCV, VQ_SHIPSINK, VQ_SOVMCV, VQ_TRINITY, VQ_ALLYMORF, VQ_APCESCPE, VQ_BRDGTILT, VQ_CRONFAIL, VQ_STRAFE, VQ_DESTROYR, VQ_DOUBLE, VQ_FLARE, VQ_SNSTRAFE, VQ_LANDING, VQ_ONTHPRWL, VQ_OVERRUN, VQ_SNOWBOMB, VQ_SOVCEMET, VQ_TAKE_OFF, VQ_TESLA, VQ_SOVIET8, VQ_SPOTTER, VQ_SCENE1, VQ_SCENE2, VQ_SCENE4, VQ_SOVFINAL, VQ_ASSESS, VQ_SOVIET10, VQ_DUD, VQ_MCV_LAND, VQ_MCVBRDGE, VQ_PERISCOP, VQ_SHORBOM1, VQ_SHORBOM2, VQ_SOVBATL, VQ_SOVTSTAR, VQ_AFTRMATH, VQ_SOVIET11, VQ_MASASSLT, VQ_REDINTRO, VQ_SOVIET1, VQ_SOVIET2, VQ_SOVIET3, VQ_SOVIET4, VQ_SOVIET5, VQ_SOVIET6, VQ_SOVIET7, VQ_INTRO_MOVIE, VQ_AVERTED, VQ_COUNTDWN, VQ_MOVINGIN, VQ_ALLIED10, VQ_ALLIED12, VQ_ALLIED5, VQ_ALLIED6, VQ_ALLIED8, VQ_TANYA1, VQ_TANYA2, VQ_ALLY10B, VQ_ALLY11, VQ_ALLY14, VQ_ALLY9, VQ_SPY, VQ_TOOFAR, VQ_SOVIET12, VQ_SOVIET13, VQ_SOVIET9, VQ_BEACHEAD, VQ_SOVIET14, VQ_SIZZLE, VQ_SIZZLE2, VQ_ANTEND, VQ_ANTINTRO, VQ_RETALIATION_ALLIED1, VQ_RETALIATION_ALLIED2, VQ_RETALIATION_ALLIED3, VQ_RETALIATION_ALLIED4, VQ_RETALIATION_ALLIED5, VQ_RETALIATION_ALLIED6, VQ_RETALIATION_ALLIED7, VQ_RETALIATION_ALLIED8, VQ_RETALIATION_ALLIED9, VQ_RETALIATION_ALLIED10, VQ_RETALIATION_SOVIET1, VQ_RETALIATION_SOVIET2, VQ_RETALIATION_SOVIET3, VQ_RETALIATION_SOVIET4, VQ_RETALIATION_SOVIET5, VQ_RETALIATION_SOVIET6, VQ_RETALIATION_SOVIET7, VQ_RETALIATION_SOVIET8, VQ_RETALIATION_SOVIET9, VQ_RETALIATION_SOVIET10, VQ_RETALIATION_WINA, VQ_RETALIATION_WINS, VQ_RETALIATION_ANTS, VQ_COUNT, VQ_FIRST=VQ_AAGUN
} VQType;
typedef enum GameType {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_SKIRMISH, GAME_TEN, GAME_MPATH, GAME_GLYPHX_MULTIPLAYER
} GameType;
typedef enum : unsigned char { SDLG_NONE, SDLG_OPTIONS, SDLG_SURRENDER, SDLG_SPECIAL } SpecialDialogType;
typedef enum CommProtocolType {
	COMM_PROTOCOL_SINGLE_NO_COMP=0, COMM_PROTOCOL_SINGLE_E_COMP,
	COMM_PROTOCOL_MULTI_E_COMP, COMM_PROTOCOL_COUNT,
	DEFAULT_COMM_PROTOCOL=COMM_PROTOCOL_MULTI_E_COMP
} CommProtocolType;
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN, WINDOW_ERROR, WINDOW_TACTICAL, WINDOW_MENU, WINDOW_SIDEBAR,
	WINDOW_EDITOR, WINDOW_PARTIAL, WINDOW_CUSTOM, WINDOW_VIRTUAL
} WindowNumberType;
enum { WINDOWX=0, WINDOWY=1, WINDOWWIDTH=2, WINDOWHEIGHT=3 };
typedef int ShapeFlags_Type;
const int SHAPE_NORMAL = 0x0000;
const int SHAPE_WIN_REL = 0x0010;
const int SHAPE_CENTER = 0x0020;
const int SHAPE_FADING = 0x0100;
const int SHAPE_PREDATOR = 0x0200;
const int SHAPE_GHOST = 0x1000;
const int MOUSE_NORMAL = 0;
typedef enum LayerType : char { LAYER_NONE=-1, LAYER_SURFACE, LAYER_GROUND, LAYER_AIR, LAYER_TOP, LAYER_COUNT, LAYER_FIRST=0 } LayerType;
typedef enum MarkType : char { MARK_NONE, MARK_CHANGE, MARK_UP, MARK_DOWN } MarkType;
enum { TPF_6PT_GRAD=0x0006, TPF_FULLSHADOW=0x0040, TPF_USE_GRAD_PAL=0x4000 };
enum { BENCH_GAME_FRAME=0, BENCH_PALETTE=17 };
typedef cnc_ulong COORDINATE;
typedef signed short CELL;
typedef cnc_long TARGET;
inline int Cell_X(CELL cell) { return ((int)cell & 0x7F); }
inline int Cell_Y(CELL cell) { return (((int)cell >> 7) & 0x7F); }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0x7F) | ((y & 0x7F) << 7)); }
inline COORDINATE XY_Coord(int x, int y) { return (COORDINATE)(((unsigned int)y << 16) | (unsigned int)x); }
inline CELL Coord_Cell(COORDINATE coord) {
	return XY_Cell((int)((coord >> 0) & 0xFF), (int)((coord >> 16) & 0xFF));
}
inline COORDINATE Cell_Coord(CELL cell) {
	return (COORDINATE)(((unsigned int)Cell_X(cell)) | (128u << 8) |
		(((unsigned int)Cell_Y(cell)) << 16) | (128u << 24));
}
inline COORDINATE Coord_Whole(COORDINATE coord) {
	return coord & ~0xFF00UL & ~0xFF000000UL;
}

// ---- recorder counters (defined in conquerstub.cpp) ----
extern int CNC_Rec_Select;
extern int CNC_Rec_Unselect;
extern int CNC_Rec_CenterMap;
extern int CNC_Rec_FlagRedraw;
extern int CNC_Rec_OutListAdd;
extern int CNC_Rec_HelpText;
extern int CNC_Rec_ScrollMap;
extern int CNC_Rec_PaletteSet;
extern int CNC_Rec_ThemeStop;
extern int CNC_Rec_ThemeAI;
extern int CNC_Rec_QueueAI;
extern int CNC_Rec_SoundCallback;
extern int CNC_Rec_SpeakAI;
extern int CNC_Rec_RecordWrite;
extern int CNC_Rec_RecordRead;
extern int CNC_Rec_PlayMovieGlyphX;
extern int CNC_Rec_DLLDraw;
extern int CNC_Rec_GlyphDebug;
extern int CNC_Rec_MouseErase;
extern int CNC_Rec_SetTactical;
extern int CNC_Rec_SelectThese;
extern int CNC_Rec_SidebarScroll;
extern int CNC_Rec_PrevNext;
extern int CNC_Rec_Mark;
extern int CNC_Rec_MonoCursor;
extern int CNC_Rec_Bench;

struct Rect {
	int X; int Y; int Width; int Height;
	Rect(void) : X(0), Y(0), Width(0), Height(0) {}
};
struct TPoint2D {
	int X; int Y;
	TPoint2D(int x, int y) : X(x), Y(y) {}
};
struct RGBClass {
	unsigned char R; unsigned char G; unsigned char B;
	RGBClass(void) : R(0), G(0), B(0) {}
	RGBClass(int r, int g, int b) : R((unsigned char)r), G((unsigned char)g), B((unsigned char)b) {}
	void Adjust(int val, RGBClass const & other) {
		R = (unsigned char)(((int)R * val) / 255 + ((int)other.R * (255 - val)) / 255);
		G = (unsigned char)(((int)G * val) / 255 + ((int)other.G * (255 - val)) / 255);
		B = (unsigned char)(((int)B * val) / 255 + ((int)other.B * (255 - val)) / 255);
	}
};
class PaletteClass {
	public:
	RGBClass Color[256];
	RGBClass & operator[](int i) { return Color[i & 0xFF]; }
	RGBClass const & operator[](int i) const { return Color[i & 0xFF]; }
	void Set(int) { CNC_Rec_PaletteSet++; }
	void Set(void) { CNC_Rec_PaletteSet++; }
};
extern PaletteClass GamePalette;
extern PaletteClass InGamePalette;
extern PaletteClass BlackPalette;
extern RGBClass BlackColor;
extern RGBClass WhiteColor;
enum { WHITE=15 };
#define ALWAYS_RELOAD_CD 1000

class FrameTimerClass {};
class SystemTimerClass {};
template<class T>
class CDTimerClass {
	public:
	int Value;
	CDTimerClass(void) : Value(0) {}
	CDTimerClass(int v) : Value(v) {}
	operator bool(void) const { return Value > 0; }
	CDTimerClass & operator=(int v) { Value = v; return *this; }
	int operator+(int v) const { return Value + v; }
	void Start(void) {}
};
class CountDownTimerClass {
	public:
	int Remain;
	CountDownTimerClass(void) : Remain(0) {}
	void Set(int v) { Remain = v; }
	int Time(void) { if (Remain > 0) Remain--; return Remain; }
};

class BitmapClass;
class GraphicBufferClass {
	public:
	unsigned char * Buffer;
	int W; int H;
	GraphicBufferClass(void) : Buffer(NULL), W(0), H(0) {}
	GraphicBufferClass(int w, int h, unsigned char * b) : Buffer(b), W(w), H(h) {}
	void Clear(void) {}
	void * Get_Buffer(void) { return Buffer; }
	GraphicBufferClass * Get_Graphic_Buffer(void) { return this; }
	int Get_XPos(void) { return 0; }
	int Get_YPos(void) { return 0; }
	void Scale_Rotate(BitmapClass & bm, TPoint2D pt, int scale, int rot);
};
class BitmapClass {
	public:
	int W; int H; unsigned char * Bits;
	BitmapClass(int w, int h, unsigned char * b) : W(w), H(h), Bits(b) {}
};
inline void GraphicBufferClass::Scale_Rotate(BitmapClass & bm, TPoint2D pt, int scale, int rot) { (void)bm; (void)pt; (void)scale; (void)rot; }
class GraphicViewPortClass {
	public:
	GraphicBufferClass * Page;
	GraphicViewPortClass(GraphicBufferClass * p, int x, int y, int w, int h) : Page(p) { (void)x; (void)y; (void)w; (void)h; }
	bool Lock(void) { return true; }
	void Unlock(void) {}
};
class TechnoTypeClass {
	public:
	char IniName[9];
	RTTIType IRTTI;
	int IType;
	SpeedType Speed;
	MPHType MaxSpeed;
	TechnoTypeClass(void) : IRTTI(RTTI_NONE), IType(0), Speed(SPEED_NONE), MaxSpeed(MPH_NONE) { IniName[0] = '\0'; }
	RTTIType What_Am_I(void) const { return IRTTI; }
};
class UnitTypeClass : public TechnoTypeClass {
	public:
	UnitType Type;
	UnitTypeClass(void) : Type(UNIT_NONE) {}
	static UnitTypeClass const & As_Reference(UnitType t);
};
class VesselTypeClass : public TechnoTypeClass {
	public:
	VesselType Type;
	VesselTypeClass(void) : Type(VESSEL_NONE) {}
	static VesselTypeClass const & As_Reference(VesselType t);
};
class BuildingTypeClass : public TechnoTypeClass {
	public:
	StructType Type;
	BuildingTypeClass(void) : Type(STRUCT_NONE) {}
	static BuildingTypeClass const & As_Reference(StructType t);
};
class InfantryTypeClass : public TechnoTypeClass {
	public:
	InfantryType Type;
	InfantryTypeClass(void) : Type(INFANTRY_NONE) {}
	static InfantryTypeClass const & As_Reference(InfantryType t);
};
class AircraftTypeClass : public TechnoTypeClass {
	public:
	AircraftType Type;
	AircraftTypeClass(void) : Type(AIRCRAFT_TRANSPORT) {}
	static AircraftTypeClass const & As_Reference(AircraftType t);
};
extern UnitTypeClass CNC_UnitTypeTable[UNIT_COUNT];
extern VesselTypeClass CNC_VesselTypeTable[VESSEL_COUNT];
extern BuildingTypeClass CNC_BuildingTypeTable[STRUCT_COUNT];
extern InfantryTypeClass CNC_InfantryTypeTable[INFANTRY_COUNT];
extern AircraftTypeClass CNC_AircraftTypeTable[AIRCRAFT_COUNT];
inline UnitTypeClass const & UnitTypeClass::As_Reference(UnitType t) { int i = (int)t; if (i < 0 || i >= UNIT_COUNT) i = 0; return CNC_UnitTypeTable[i]; }
inline VesselTypeClass const & VesselTypeClass::As_Reference(VesselType t) { int i = (int)t; if (i < 0 || i >= VESSEL_COUNT) i = 0; return CNC_VesselTypeTable[i]; }
inline BuildingTypeClass const & BuildingTypeClass::As_Reference(StructType t) { int i = (int)t; if (i < 0 || i >= STRUCT_COUNT) i = 0; return CNC_BuildingTypeTable[i]; }
inline InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType t) { int i = (int)t; if (i < 0 || i >= INFANTRY_COUNT) i = 0; return CNC_InfantryTypeTable[i]; }
inline AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType t) { int i = (int)t; if (i < 0 || i >= AIRCRAFT_COUNT) i = 0; return CNC_AircraftTypeTable[i]; }
class HouseTypeClass {
	public:
	HousesType House;
	HouseTypeClass(void) : House(HOUSE_NONE) {}
	static HousesType From_Name(char const * name);
};
class HouseClass {
	public:
	bool IsPlayerControl;
	bool IsDefeated;
	bool IsActive;
	bool IsHuman;
	bool CurBuildings;
	bool CurUnits;
	COORDINATE Center;
	HouseTypeClass * Class;
	DiffType Difficulty;
	CDTimerClass<FrameTimerClass> ScreenShakeTime;
	HouseClass(void) : IsPlayerControl(false), IsDefeated(false), IsActive(false), IsHuman(false), CurBuildings(false), CurUnits(false), Center(0), Class(NULL), Difficulty(DIFF_NORMAL) {}
	static HouseClass * As_Pointer(HousesType h);
};
extern HouseClass CNC_HouseTable[HOUSE_COUNT];
class ObjectClass {
	public:
	bool IsInLimbo;
	bool IsSelected;
	HouseClass * House;
	TechnoTypeClass * Class;
	int Group;
	int XFormOffset;
	int YFormOffset;
	TARGET TargetValue;
	COORDINATE Coord;
	ObjectClass(void) : IsInLimbo(false), IsSelected(false), House(NULL), Class(NULL), Group(0), XFormOffset(0), YFormOffset(0), TargetValue(0), Coord(0) {}
	bool Select(void);
	void Unselect(void);
	bool Can_Player_Move(void) const { return false; }
	bool Can_Player_Fire(void) const { return false; }
	RTTIType What_Am_I(void) const { return RTTI_NONE; }
	bool Is_Foot(void) const { return false; }
	bool Is_Selected_By_Player(void) const { return IsSelected; }
	COORDINATE Center_Coord(void) const { return Coord; }
	bool Mark(MarkType) { CNC_Rec_Mark++; return true; }
	TARGET As_Target(void) const { return TargetValue; }
	HousesType Owner(void) const { return House ? House->Class->House : HOUSE_NONE; }
};
class ObjectVector {
	public:
	ObjectClass * P[128];
	int N;
	ObjectVector(void) : N(0) {}
	int Count(void) const { return N; }
	ObjectClass * operator[](int i) const { return P[i]; }
	void Add(ObjectClass * o) { if (N < 128) P[N++] = o; }
	void Delete(ObjectClass * o) { for (int i = 0; i < N; i++) if (P[i] == o) { for (int j = i; j < N - 1; j++) P[j] = P[j + 1]; N--; return; } }
};
extern ObjectVector CurrentObject;
inline bool ObjectClass::Select(void) { CNC_Rec_Select++; if (!IsSelected) { IsSelected = true; CurrentObject.Add(this); } return true; }
inline void ObjectClass::Unselect(void) { CNC_Rec_Unselect++; IsSelected = false; CurrentObject.Delete(this); }
class TechnoClass : public ObjectClass {};
class FootClass : public TechnoClass {};
class BuildingClass : public TechnoClass {
	public:
	bool IsLeader;
	BuildingClass(void) : IsLeader(false) {}
	bool operator==(StructType t) const { return Class && Class->IType == (int)t; }
};
class UnitClass : public TechnoClass {
	public:
	bool operator==(UnitType t) const { return Class && Class->IType == (int)t; }
};
class VesselClass : public TechnoClass {};
class InfantryClass : public TechnoClass {};
class AircraftClass : public TechnoClass {};
class BuildingHeap {
	public:
	BuildingClass * P[64]; int ActiveCount;
	BuildingHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	BuildingClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
};
class UnitHeap {
	public:
	UnitClass * P[64]; int ActiveCount;
	UnitHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	UnitClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
};
class VesselHeap {
	public:
	VesselClass * P[64]; int ActiveCount;
	VesselHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	VesselClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
};
class InfantryHeap {
	public:
	InfantryClass * P[64]; int ActiveCount;
	InfantryHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	InfantryClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
};
class AircraftHeap {
	public:
	AircraftClass * P[64]; int ActiveCount;
	AircraftHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	AircraftClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
};
extern BuildingHeap Buildings;
extern UnitHeap Units;
extern VesselHeap Vessels;
extern InfantryHeap Infantry;
extern AircraftHeap Aircraft;
class TargetClass {
	public:
	TARGET Value;
	TargetClass(void) : Value(0) {}
	TargetClass(TARGET v) : Value(v) {}
	TargetClass(ObjectClass const * o) : Value(o ? o->TargetValue : 0) {}
	operator TARGET(void) const { return Value; }
};
class EventClass {
	public:
	typedef enum EventType : unsigned char {
		EMPTY, ALLY, MEGAMISSION, MEGAMISSION_F, IDLE, SCATTER, DESTRUCT,
		DEPLOY, PLACE, OPTIONS, GAMESPEED, PRODUCE, SUSPEND, ABANDON,
		PRIMARY, SPECIAL_PLACE
	} EventType;
	EventType Type;
	TARGET Target;
	int Mission;
	HousesType House;
	EventClass(void) : Type(EMPTY), Target(0), Mission(0), House(HOUSE_NONE) {}
	EventClass(EventType t) : Type(t), Target(0), Mission(0), House(HOUSE_NONE) {}
	EventClass(EventType t, TARGET tg) : Type(t), Target(tg), Mission(0), House(HOUSE_NONE) {}
	EventClass(TARGET tg, MissionType m) : Type(EMPTY), Target(tg), Mission((int)m), House(HOUSE_NONE) {}
	EventClass(EventType t, HousesType h) : Type(t), Target(0), Mission(0), House(h) {}
	EventClass(EventType t, TargetClass tg) : Type(t), Target((TARGET)tg), Mission(0), House(HOUSE_NONE) {}
};
class EventVector {
	public:
	EventClass P[128]; int N;
	EventVector(void) : N(0) {}
	void Add(EventClass const & e) { if (N < 128) P[N++] = e; CNC_Rec_OutListAdd++; }
	int Count(void) const { return N; }
	EventClass & operator[](int i) { return P[i]; }
};
extern EventVector OutList;
class CCFileClass {
	public:
	char NameBuf[256];
	bool Available;
	CCFileClass(void) : Available(false) { NameBuf[0] = '\0'; }
	CCFileClass(char const * n) : Available(false) { NameBuf[0] = '\0'; if (n) strncpy(NameBuf, n, 255); }
	bool Is_Available(void) const { return Available; }
	void Set_Name(char const * n) { if (n) strncpy(NameBuf, n, 255); }
	void Open(int) {}
	int Read(void *, int) { CNC_Rec_RecordRead++; return 0; }
	int Write(void const *, int) { CNC_Rec_RecordWrite++; return 0; }
	void Close(void) {}
	int Size(void) { return 0; }
};
class MessageClass {
	public:
	bool EditFlag;
	int InputResult;
	MessageClass(void) : EditFlag(false), InputResult(0) {}
	bool Is_Edit(void) const { return EditFlag; }
	void Add_Edit(int, int, char const *, int, int) {}
	int Input(KeyNumType &) { return InputResult; }
	bool Manage(void) { return false; }
};
class IPXAddressClass {
	public:
	IPXAddressClass(void) {}
};
class SessionClass {
	public:
	bool Play;
	bool Record;
	GameType Type;
	CCFileClass RecordFile;
	MessageClass Messages;
	IPXAddressClass MessageAddress;
	int ColorIdx;
	int MaxPlayers;
	bool ObiWan;
	cnc_ulong TrapFrame;
	bool TrapCheckHeap;
	cnc_ulong ProcessTimer;
	cnc_ulong ProcessTicks;
	cnc_ulong ProcessFrames;
	int CommProtocol;
	int DesiredFrameRate;
	bool ModemService;
	SessionClass(void) : Play(false), Record(false), Type(GAME_NORMAL), ColorIdx(0), MaxPlayers(0), ObiWan(false), TrapFrame(0), TrapCheckHeap(false), ProcessTimer(0), ProcessTicks(0), ProcessFrames(0), CommProtocol(COMM_PROTOCOL_MULTI_E_COMP), DesiredFrameRate(0), ModemService(false) {}
	void Trap_Object(void) {}
	void Free_Scenario_Descriptions(void) {}
};
extern SessionClass Session;
class LayerClass {
	public:
	void Sort(void) {}
};
class SidebarClass {
	public:
	void Scroll(bool, int) { CNC_Rec_SidebarScroll++; }
};
class DisplayClass : public SidebarClass {
	public:
	bool IsToRedraw;
	int TacLeptonWidth;
	int TacLeptonHeight;
	COORDINATE TacticalCoord;
	COORDINATE DesiredTacticalCoord;
	static LayerClass Layer[LAYER_COUNT];
	static void const * SpecialGhost;
	static void const * FadingShade;
	DisplayClass(void) : IsToRedraw(false), TacLeptonWidth(0), TacLeptonHeight(0), TacticalCoord(0), DesiredTacticalCoord(0) {}
	void Help_Text(int) { CNC_Rec_HelpText++; }
	void Override_Mouse_Shape(int, bool) {}
	void Revert_Mouse_Shape(void) {}
	ObjectClass * Prev_Object(ObjectClass * o) { (void)o; CNC_Rec_PrevNext++; return NULL; }
	ObjectClass * Next_Object(ObjectClass * o) { (void)o; CNC_Rec_PrevNext++; return NULL; }
	void Center_Map(void) { CNC_Rec_CenterMap++; }
	void Center_Map(COORDINATE c) { CNC_Rec_CenterMap++; TacticalCoord = c; }
	void Flag_To_Redraw(bool) { CNC_Rec_FlagRedraw++; }
	void Select_These(int, COORDINATE) { CNC_Rec_SelectThese++; }
	void Repair_Mode_Control(int) {}
	void Sell_Mode_Control(int) {}
	void Zoom_Mode_Control(void) {}
	void Scroll_Map(DirType, int, bool) { CNC_Rec_ScrollMap++; }
	void Input(KeyNumType &, int &, int &) {}
	void Render(void) {}
	bool Validate(void) { return true; }
	void Set_Tactical_Position(COORDINATE c) { CNC_Rec_SetTactical++; TacticalCoord = c; DesiredTacticalCoord = c; }
};
extern DisplayClass Map;
class ThemeClass {
	public:
	void AI(void) { CNC_Rec_ThemeAI++; }
	ThemeType What_Is_Playing(void) { return THEME_NONE; }
	void Queue_Song(ThemeType) {}
	void Stop(void) { CNC_Rec_ThemeStop++; }
};
extern ThemeClass Theme;
class OptionsClass {
	public:
	bool IsPaletteScroll;
	int GameSpeed;
	KeyNumType KeyNext, KeyPrevious, KeyStop, KeyGuard, KeyScatter, KeyHome1, KeyHome2, KeyBase, KeyFormation, KeyAlliance, KeySelectView, KeyRepair, KeySell, KeyMap, KeySidebarUp, KeySidebarDown, KeyOption1, KeyOption2, KeyScrollLeft, KeyScrollRight, KeyScrollUp, KeyScrollDown, KeyTeam1, KeyTeam2, KeyTeam3, KeyTeam4, KeyTeam5, KeyTeam6, KeyTeam7, KeyTeam8, KeyTeam9, KeyTeam10, KeyBookmark1, KeyBookmark2, KeyBookmark3, KeyBookmark4;
	OptionsClass(void) : IsPaletteScroll(false), GameSpeed(0), KeyNext(KN_NONE), KeyPrevious(KN_NONE), KeyStop(KN_NONE), KeyGuard(KN_NONE), KeyScatter(KN_NONE), KeyHome1(KN_NONE), KeyHome2(KN_NONE), KeyBase(KN_NONE), KeyFormation(KN_NONE), KeyAlliance(KN_NONE), KeySelectView(KN_NONE), KeyRepair(KN_NONE), KeySell(KN_NONE), KeyMap(KN_NONE), KeySidebarUp(KN_NONE), KeySidebarDown(KN_NONE), KeyOption1(KN_NONE), KeyOption2(KN_NONE), KeyScrollLeft(KN_NONE), KeyScrollRight(KN_NONE), KeyScrollUp(KN_NONE), KeyScrollDown(KN_NONE), KeyTeam1(KN_NONE), KeyTeam2(KN_NONE), KeyTeam3(KN_NONE), KeyTeam4(KN_NONE), KeyTeam5(KN_NONE), KeyTeam6(KN_NONE), KeyTeam7(KN_NONE), KeyTeam8(KN_NONE), KeyTeam9(KN_NONE), KeyTeam10(KN_NONE), KeyBookmark1(KN_NONE), KeyBookmark2(KN_NONE), KeyBookmark3(KN_NONE), KeyBookmark4(KN_NONE) {}
	void Process(void) {}
};
extern OptionsClass Options;
class SpecialClass {
	public:
	bool IsFromWChat;
	SpecialClass(void) : IsFromWChat(false) {}
};
extern SpecialClass Special;
class ScenarioClass {
	public:
	TheaterType Theater;
	COORDINATE Views[4];
	ScenarioClass(void) : Theater(THEATER_NONE) { Views[0] = Views[1] = Views[2] = Views[3] = 0; }
};
extern ScenarioClass Scen;
class VortexClass {
	public:
	void Stop(void) {}
	void Setup_Remap_Tables(TheaterType) {}
};
extern VortexClass ChronalVortex;
class DDEClass {
	public:
	void Disable(void) {}
	void Delete_MPlayer_Game_Info(void) {}
};
extern DDEClass DDEServer;
class TcpipManagerClass {
	public:
	void Close(void) {}
};
extern TcpipManagerClass Winsock;
class IPXManagerClass {
	public:
	int Num_Connections(void) { return 0; }
	int Connection_ID(int) { return 0; }
	IPXAddressClass * Connection_Address(int) { static IPXAddressClass a; return &a; }
	char const * Connection_Name(int) { return ""; }
};
extern IPXManagerClass Ipx;
class WWKeyboardClass {
	public:
	void Clear(void) {}
};
extern WWKeyboardClass * Keyboard;
class WWMouseClass {
	public:
	void Erase_Mouse(GraphicBufferClass *, BOOL) { CNC_Rec_MouseErase++; }
};
extern WWMouseClass * WWMouse;
class LogicClass {
	public:
	void AI(void) {}
};
extern LogicClass Logic;
class ScoreClass {
	public:
	cnc_ulong ElapsedTime;
	ScoreClass(void) : ElapsedTime(0) {}
};
extern ScoreClass Score;
class MixFileClass {
	public:
	MixFileClass(void) {}
};
class MFCD : public MixFileClass {
	public:
	MFCD(char const *, void *) {}
};
struct TeamFormDataStruct {
	MPHType TeamMaxSpeed[MAX_TEAMS];
	SpeedType TeamSpeed[MAX_TEAMS];
};
extern TeamFormDataStruct TeamFormData[HOUSE_COUNT];
extern HouseClass * PlayerPtr;
extern GraphicBufferClass * LogicPage;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass SysMemPage;
extern GraphicBufferClass VQ640;
extern unsigned char * _ShapeBuffer;
extern int WindowList[9][4];
extern bool RunningAsDLL;
extern int ScenarioInit;
extern bool GameActive;
extern bool GameInFocus;
extern bool PlayerWins;
extern bool PlayerLoses;
extern bool PlayerRestarts;
extern bool TimeQuake;
extern bool AllowVoice;
extern bool Debug_Flag;
extern bool Debug_Map;
extern bool Debug_Check_Map;
extern bool Debug_Rotate;
extern bool Debug_Trap_Check_Heap;
extern bool GameStatisticsPacketSent;
extern void * PacketLater;
extern bool ConnectionLost;
extern bool SpawnedFromWChat;
extern bool IsVQ640;
extern int SampleType;
extern cnc_ulong Frame;
extern cnc_ulong TickCount;
extern int FrameTimer;
extern int SpareTicks;
extern SpecialDialogType SpecialDialog;
extern int FastKey;
extern MixFileClass * MoviesMix;
extern MixFileClass * GeneralMix;
extern MixFileClass * ScoreMix;
extern MixFileClass * MainMix;
extern COORDINATE FormMove;
extern SpeedType FormSpeed;
extern SpeedType FormMaxSpeed;
struct TheaterDataType {
	char const * Name;
	char const * Root;
	char const * Suffix;
};
extern TheaterDataType const Theaters[THEATER_COUNT];
extern char const * const SourceName[SOURCE_COUNT];
extern char const * const CrateNames[CRATE_COUNT];
extern char const * const VQName[VQ_COUNT];
bool Init_Game(int argc, char * argv[]);
bool Select_Game(bool fade);
void Hide_Mouse(void);
void Show_Mouse(void);
void Register_Game_Start_Time(void);
void Register_Game_End_Time(void);
void Send_Statistics_Packet(void);
void Special_Dialog(void);
bool Surrender_Dialog(int txt);
void Queue_Options(void);
void Sound_Callback(void);
void Speak_AI(void);
void Queue_AI(void);
void Do_Win(void);
void Do_Lose(void);
void Do_Restart(void);
void Mono_Set_Cursor(int x, int y);
void Check_For_Focus_Loss(void);
void Reallocate_Big_Shape_Buffer(void);
void BStart(int bench);
void BEnd(int bench);
char const * Text_String(int txt);
void GlyphX_Debug_Print(char const * txt);
ObjectClass * As_Object(TARGET target);
void Play_Movie_GlyphX(char const * movie_name, ThemeType theme, bool immediate);
bool Spawn_WChat(bool can_launch);
void Unselect_All(void);
void Unselect_All_Except(ObjectClass * object);
void Handle_Team(int team, int action);
void Handle_View(int view, int action);
void Toggle_Formation(void);
void IPX_Call_Back(void);
#define TEXT_MAP_ERROR "Map Error!"
#define TEXT_STOP "Stop"
#define TEXT_CONTINUE "Continue"
class WWMessageBox {
	public:
	int Process(char const *, char const *, char const *) { return 0; }
};
int Get_Build_Frame_Width(void const * shapefile);
int Get_Build_Frame_Height(void const * shapefile);
int Get_Build_Frame_Count(void const * shapefile);
cnc_ulong Build_Frame(void const * shapefile, int shapenum, void * buffer);
void Buffer_Frame_To_Page(int x, int y, int width, int height, unsigned char * buffer, GraphicViewPortClass & window, int flags, void const * fadingdata, void const * ghostdata, int scale, int predoffset);
void Buffer_Frame_To_Page(int x, int y, int width, int height, unsigned char * buffer, GraphicViewPortClass & window, int flags, void const * fadingdata, int scale, int predoffset);
void Buffer_Frame_To_Page(int x, int y, int width, int height, unsigned char * buffer, GraphicViewPortClass & window, int flags, void const * ghostdata, int predoffset);
void Buffer_Frame_To_Page(int x, int y, int width, int height, unsigned char * buffer, GraphicViewPortClass & window, int flags, int predoffset);
BOOL GetVolumeInformation(char const * root, char * volume_name, cnc_ulong size, cnc_ulong * serial, cnc_ulong * max_len, cnc_ulong * flags, char * fs_name, cnc_ulong fs_size);
HANDLE CreateFile(char const * name, cnc_ulong access, cnc_ulong share, void * sec, cnc_ulong disp, cnc_ulong attr, HANDLE tmpl);
BOOL CloseHandle(HANDLE h);
cnc_ulong GetLastError(void);
void CNC_Conquer_RecReset(void);
void CNC_Conquer_TablesInit(void);
void CNC_Conquer_Units_Set(int idx, void * p);
void CNC_Conquer_Vessels_Set(int idx, void * p);
void CNC_Conquer_Infantry_Set(int idx, void * p);
void CNC_Conquer_Aircraft_Set(int idx, void * p);
void CNC_Conquer_Buildings_Set(int idx, void * p);
void CNC_Conquer_Current_Add(void * p);
void CNC_Conquer_Current_Clear(void);
void CNC_Conquer_OutList_Clear(void);
#endif
