#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure for TIBERIANDAWN/CONQUER.CPP (cnc_conquer_td). Measured:
// tools/measure_units.py --defines shipped TIBERIANDAWN/CONQUER.CPP
// = 1229 own live lines, 21 *Class names. Enum values are shipped
// TD DEFINES.H values; coord helpers carry shipped TD function.h
// layouts (CELL 6+6 bits, Cell_Coord lepton halves). Game-object
// surface flattened into ObjectClass. Recorder counters
// (CNC_Rec_*) defined in conquer_tdstub.cpp, mirrored by patch.
#ifndef CONQUER_TDSTUB_H
#define CONQUER_TDSTUB_H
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
#define TIMER_SECOND 60
#define TICKS_PER_SECOND 15
#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define REFRESH_EOL 32767
#define SHAPE_BUFFER_SIZE 131072L
#define SHAPE_TRANS 0x40
#define MAX_MESSAGE_LENGTH 84
#define COMPAT_MESSAGE_LENGTH 28
#define READ 0
#define WRITE 1
#define MIN_CYCLE_COLOR 16
#define MAX_CYCLE_COLOR 63
#define CYCLE_COLOR_START 224
#define CYCLE_COLOR_COUNT 32
#define LTGREEN 4
#define BT_SYSTEM 0
#define ALWAYS_RELOAD_CD 1000
#define FADE_PALETTE_MEDIUM (TIMER_SECOND/4)
#define FADE_PALETTE_SLOW (TIMER_SECOND/2)
#define VK_S 0x53
#define VK_X 0x58
#define VK_G 0x47
enum { WINDOWX=0, WINDOWY=1, WINDOWWIDTH=2, WINDOWHEIGHT=3 };
enum { NET_QUERY_GAME=0, NET_SIGN_OFF=10, NET_MESSAGE=12 };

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

// VK codes (win32lib keyboard.h) and TD key values: letters/digits are
// ASCII codes, arrows/F-keys carry WWKEY_VK_BIT (KN_To_VK clears it).
#define VK_NONE 0
#define VK_ESCAPE 0x1B
#define VK_RETURN 0x0D
#define VK_SPACE 0x20
#define VK_PRIOR 0x21
#define VK_NEXT 0x22
#define VK_END 0x23
#define VK_HOME 0x24
#define VK_LEFT 0x25
#define VK_UP 0x26
#define VK_RIGHT 0x27
#define VK_DOWN 0x28
#define VK_F1 0x70
enum { WWKEY_SHIFT_BIT=0x100, WWKEY_CTRL_BIT=0x200, WWKEY_ALT_BIT=0x400,
       WWKEY_RLS_BIT=0x800, WWKEY_VK_BIT=0x1000, WWKEY_DBL_BIT=0x2000, WWKEY_BTN_BIT=0x8000 };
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
#define VK_A 0x41
#define VK_F7 0x76
#define VK_F8 0x77
#define VK_F9 0x78
#define VK_F10 0x79
#define VK_H 0x48
#define VK_N 0x4E
#define VK_R 0x52
#define VK_A_KEY 0x41
typedef int KeyNumType;
const int KN_NONE = 0;
const int KN_0 = '0';
const int KN_1 = '1';
const int KN_2 = '2';
const int KN_3 = '3';
const int KN_4 = '4';
const int KN_5 = '5';
const int KN_6 = '6';
const int KN_7 = '7';
const int KN_8 = '8';
const int KN_9 = '9';
const int KN_A = 'A';
const int KN_B = 'B';
const int KN_C = 'C';
const int KN_D = 'D';
const int KN_E = 'E';
const int KN_F = 'F';
const int KN_G = 'G';
const int KN_H = 'H';
const int KN_I = 'I';
const int KN_J = 'J';
const int KN_K = 'K';
const int KN_L = 'L';
const int KN_M = 'M';
const int KN_N = 'N';
const int KN_O = 'O';
const int KN_P = 'P';
const int KN_Q = 'Q';
const int KN_R = 'R';
const int KN_S = 'S';
const int KN_T = 'T';
const int KN_U = 'U';
const int KN_V = 'V';
const int KN_W = 'W';
const int KN_X = 'X';
const int KN_Y = 'Y';
const int KN_Z = 'Z';
const int KN_SLASH = '/';
const int KN_SPACE = ' ';
const int KN_ESC = VK_ESCAPE|WWKEY_VK_BIT;
const int KN_F1 = VK_F1|WWKEY_VK_BIT;
const int KN_F2 = (VK_F1+1)|WWKEY_VK_BIT;
const int KN_F3 = (VK_F1+2)|WWKEY_VK_BIT;
const int KN_F4 = (VK_F1+3)|WWKEY_VK_BIT;
const int KN_F5 = (VK_F1+4)|WWKEY_VK_BIT;
const int KN_F6 = (VK_F1+5)|WWKEY_VK_BIT;
const int KN_F7 = VK_F7|WWKEY_VK_BIT;
const int KN_F8 = VK_F8|WWKEY_VK_BIT;
const int KN_F9 = VK_F9|WWKEY_VK_BIT;
const int KN_F10 = VK_F10|WWKEY_VK_BIT;
const int KN_F11 = (VK_F1+10)|WWKEY_VK_BIT;
const int KN_F12 = (VK_F1+11)|WWKEY_VK_BIT;
const int KN_HOME = VK_HOME|WWKEY_VK_BIT;
const int KN_LEFT = VK_LEFT|WWKEY_VK_BIT;
const int KN_UP = VK_UP|WWKEY_VK_BIT;
const int KN_RIGHT = VK_RIGHT|WWKEY_VK_BIT;
const int KN_DOWN = VK_DOWN|WWKEY_VK_BIT;
const int KN_UPLEFT = VK_HOME|WWKEY_VK_BIT;
const int KN_UPRIGHT = VK_PRIOR|WWKEY_VK_BIT;
const int KN_DOWNLEFT = VK_END|WWKEY_VK_BIT;
const int KN_DOWNRIGHT = VK_NEXT|WWKEY_VK_BIT;
const int KN_SHIFT_BIT = WWKEY_SHIFT_BIT;
const int KN_CTRL_BIT = WWKEY_CTRL_BIT;
const int KN_ALT_BIT = WWKEY_ALT_BIT;
const int KN_RLSE_BIT = WWKEY_RLS_BIT;
const int KN_BUTTON = WWKEY_BTN_BIT;
inline int KN_To_VK(int key) {
	if (key & WWKEY_RLS_BIT) return VK_NONE;
	return key & ~WWKEY_VK_BIT;
}

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL, RTTI_COUNT
} RTTIType;
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4,
	INFANTRY_E5, INFANTRY_E7, INFANTRY_RAMBO, INFANTRY_C1, INFANTRY_C2,
	INFANTRY_C3, INFANTRY_C4, INFANTRY_C5, INFANTRY_C6, INFANTRY_C7,
	INFANTRY_C8, INFANTRY_C9, INFANTRY_C10, INFANTRY_MOEBIUS, INFANTRY_DELPHI,
	INFANTRY_CHAN, INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_LTANK, UNIT_STANK, UNIT_FTANK,
	UNIT_VICE, UNIT_APC, UNIT_MLRS, UNIT_JEEP, UNIT_BUGGY, UNIT_HARVESTER,
	UNIT_ARTY, UNIT_MSAM, UNIT_HOVER, UNIT_MHQ, UNIT_GUNBOAT, UNIT_MCV,
	UNIT_BIKE, UNIT_TRIC, UNIT_TREX, UNIT_RAPT, UNIT_STEG, UNIT_COUNT, UNIT_FIRST=0
} UnitType;
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT, AIRCRAFT_A10, AIRCRAFT_HELICOPTER, AIRCRAFT_CARGO,
	AIRCRAFT_ORCA, AIRCRAFT_COUNT, AIRCRAFT_NONE=-1, AIRCRAFT_FIRST=0
} AircraftType;
typedef enum StructType {
	STRUCT_NONE=-1, STRUCT_WEAP, STRUCT_GTOWER, STRUCT_ATOWER, STRUCT_OBELISK, STRUCT_RADAR, STRUCT_TURRET, STRUCT_CONST, STRUCT_REFINERY, STRUCT_STORAGE, STRUCT_HELIPAD, STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER, STRUCT_ADVANCED_POWER, STRUCT_HOSPITAL, STRUCT_BARRACKS, STRUCT_TANKER, STRUCT_REPAIR, STRUCT_BIO_LAB, STRUCT_HAND, STRUCT_TEMPLE, STRUCT_EYE, STRUCT_MISSION, STRUCT_V01, STRUCT_V02, STRUCT_V03, STRUCT_V04, STRUCT_V05, STRUCT_V06, STRUCT_V07, STRUCT_V08, STRUCT_V09, STRUCT_V10, STRUCT_V11, STRUCT_V12, STRUCT_V13, STRUCT_V14, STRUCT_V15, STRUCT_V16, STRUCT_V17, STRUCT_V18, STRUCT_PUMP, STRUCT_V20, STRUCT_V21, STRUCT_V22, STRUCT_V23, STRUCT_V24, STRUCT_V25, STRUCT_V26, STRUCT_V27, STRUCT_V28, STRUCT_V29, STRUCT_V30, STRUCT_V31, STRUCT_V32, STRUCT_V33, STRUCT_V34, STRUCT_V35, STRUCT_V36, STRUCT_V37, STRUCT_CYCLONE_WALL, STRUCT_BRICK_WALL, STRUCT_BARBWIRE_WALL, STRUCT_WOOD_WALL, STRUCT_COUNT, STRUCT_FIRST=0
} StructType;
typedef enum TheaterType : char {
	THEATER_NONE=-1, THEATER_DESERT, THEATER_JUNGLE, THEATER_TEMPERATE,
	THEATER_WINTER, THEATER_COUNT, THEATER_FIRST=0
} TheaterType;
inline TheaterType operator++(TheaterType &t) { t = (TheaterType)((int)t + 1); return t; }
inline TheaterType operator++(TheaterType &t, int) { TheaterType o = t; t = (TheaterType)((int)t + 1); return o; }
typedef enum FacingType : char {
	FACING_NONE=-1, FACING_N, FACING_NE, FACING_E, FACING_SE, FACING_S,
	FACING_SW, FACING_W, FACING_NW, FACING_COUNT, FACING_FIRST=0
} FacingType;
typedef enum ThemeType {
	THEME_PICK_ANOTHER=-2, THEME_NONE=-1, THEME_AIRSTRIKE, THEME_80MX, THEME_CHRG, THEME_CREP, THEME_DRIL, THEME_DRON, THEME_FIST, THEME_RECON, THEME_VOICE, THEME_HEAVYG, THEME_J1, THEME_JDI_V2, THEME_RADIO, THEME_RAIN, THEME_AOI, THEME_CCTHANG, THEME_DIE, THEME_FWP, THEME_IND, THEME_IND2, THEME_JUSTDOIT, THEME_LINEFIRE, THEME_MARCH, THEME_MECHMAN, THEME_NOMERCY, THEME_OTP, THEME_PRP, THEME_ROUT, THEME_HEART, THEME_STOPTHEM, THEME_TROUBLE, THEME_WARFARE, THEME_BFEARED, THEME_IAM, THEME_WIN1, THEME_MAP1, THEME_VALKYRIE, THEME_COUNT, THEME_LAST=THEME_BFEARED, THEME_FIRST=0
} ThemeType;
typedef enum MissionType {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE, MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT, MISSION_TIMED_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION, MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE, MISSION_COUNT, MISSION_FIRST=0
} MissionType;
typedef enum SourceType : char {
	SOURCE_NONE=-1, SOURCE_FIRST=0, SOURCE_NORTH=SOURCE_FIRST, SOURCE_EAST,
	SOURCE_SOUTH, SOURCE_WEST, SOURCE_SHIPPING, SOURCE_BEACH, SOURCE_AIR,
	SOURCE_VISIBLE, SOURCE_ENEMYBASE, SOURCE_HOMEBASE, SOURCE_OCEAN, SOURCE_COUNT
} SourceType;
inline SourceType operator++(SourceType &s) { s = (SourceType)((int)s + 1); return s; }
inline SourceType operator++(SourceType &s, int) { SourceType o = s; s = (SourceType)((int)s + 1); return o; }
typedef enum GameType {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET, GAME_GLYPHX_MULTIPLAYER
} GameType;
typedef enum : unsigned char { SDLG_NONE, SDLG_OPTIONS, SDLG_SURRENDER, SDLG_SPECIAL } SpecialDialogType;
typedef enum CommProtocolType {
	COMM_PROTOCOL_SINGLE_NO_COMP=0, COMM_PROTOCOL_SINGLE_E_COMP,
	COMM_PROTOCOL_MULTI_E_COMP, COMM_PROTOCOL_COUNT,
	DEFAULT_COMM_PROTOCOL=COMM_PROTOCOL_MULTI_E_COMP
} CommProtocolType;
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN, WINDOW_ERROR, WINDOW_TACTICAL, WINDOW_MENU, WINDOW_SIDEBAR,
	WINDOW_EDITOR, WINDOW_CUSTOM, WINDOW_VIRTUAL
} WindowNumberType;
typedef int ShapeFlags_Type;
const int SHAPE_NORMAL = 0x0000;
const int SHAPE_FADING = 0x0100;
const int SHAPE_PREDATOR = 0x0200;
const int SHAPE_GHOST = 0x1000;
const int MOUSE_NORMAL = 0;
typedef enum LayerType : char { LAYER_NONE=-1, LAYER_SURFACE, LAYER_GROUND, LAYER_AIR, LAYER_TOP, LAYER_COUNT, LAYER_FIRST=0 } LayerType;
enum { TPF_6PT_GRAD=0x0006, TPF_FULLSHADOW=0x0040, TPF_USE_GRAD_PAL=0x4000 };
typedef cnc_ulong COORDINATE;
typedef signed short CELL;
typedef cnc_long TARGET;
inline int Cell_X(CELL cell) { return ((int)cell & 0x3F); }
inline int Cell_Y(CELL cell) { return (((unsigned int)cell >> 6) & 0x3F); }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0x3F) | ((y & 0x3F) << 6)); }
inline COORDINATE XY_Coord(int x, int y) { return (COORDINATE)(((unsigned int)y << 16) | (unsigned int)x); }
inline CELL Coord_Cell(COORDINATE coord) {
	return XY_Cell((int)((coord >> 8) & 0x3F), (int)((coord >> 24) & 0x3F));
}
inline COORDINATE Cell_Coord(CELL cell) {
	return (COORDINATE)(((((unsigned int)Cell_Y(cell) << 8) | 0x80u) << 16) | (((unsigned int)Cell_X(cell) << 8) | 0x80u));
}
inline void * Add_Long_To_Pointer(void * ptr, cnc_long off) { return (void *)((char *)ptr + off); }

// ---- recorder counters (defined in conquer_tdstub.cpp) ----
extern int CNC_Rec_Select;
extern int CNC_Rec_Unselect;
extern int CNC_Rec_CenterMap;
extern int CNC_Rec_FlagRedraw;
extern int CNC_Rec_OutListAdd;
extern int CNC_Rec_HelpText;
extern int CNC_Rec_ThemeStop;
extern int CNC_Rec_ThemeAI;
extern int CNC_Rec_QueueAI;
extern int CNC_Rec_SpeakAI;
extern int CNC_Rec_RecordWrite;
extern int CNC_Rec_RecordRead;
extern int CNC_Rec_PlayMovieGlyphX;
extern int CNC_Rec_DLLDraw;
extern int CNC_Rec_GlyphDebug;
extern int CNC_Rec_MouseErase;
extern int CNC_Rec_SetTactical;
extern int CNC_Rec_PrevNext;
extern int CNC_Rec_PaletteSet;
extern int CNC_Rec_FadePalette;
extern int CNC_Rec_Blit;
extern int CNC_Rec_TextureFill;
extern int CNC_Rec_DrawLine;
extern int CNC_Rec_CCDebug;
extern int CNC_Rec_ShutdownNetwork;
extern int CNC_Rec_UninitGame;
extern int CNC_Rec_FreeScen;

struct Rect {
	int X; int Y; int Width; int Height;
	Rect(void) : X(0), Y(0), Width(0), Height(0) {}
};
class CountDownTimerClass {
	public:
	int Remain;
	CountDownTimerClass(void) : Remain(0) {}
	CountDownTimerClass(int, cnc_long v) : Remain((int)v) {}
	void Set(int v) { Remain = v; }
	void Set(int v, bool) { Remain = v; }
	int Time(void) { if (Remain > 0) Remain--; return Remain; }
};
extern unsigned char GamePalette[768];
extern unsigned char BlackPalette[768];
class GraphicBufferClass {
	public:
	unsigned char * Buffer;
	int W; int H;
	GraphicBufferClass(void) : Buffer(NULL), W(320), H(200) {}
	GraphicBufferClass(int w, int h, unsigned char * b) : Buffer(b), W(w), H(h) {}
	void Clear(void) {}
	void * Get_Buffer(void) { return Buffer; }
	int Get_Width(void) { return W; }
	void Blit(GraphicBufferClass &) { CNC_Rec_Blit++; }
	void Texture_Fill_Rect(int, int, int, int, unsigned char *, int, int) { CNC_Rec_TextureFill++; }
	void Draw_Line(int, int, int, int, unsigned char) { CNC_Rec_DrawLine++; }
	GraphicBufferClass * Get_Graphic_Buffer(void) { return this; }
	int Get_XPos(void) { return 0; }
	int Get_YPos(void) { return 0; }
};
class GraphicViewPortClass {
	public:
	GraphicBufferClass * Page;
	GraphicViewPortClass(GraphicBufferClass * pg, int x, int y, int w, int h) : Page(pg) { (void)x; (void)y; (void)w; (void)h; }
	bool Lock(void) { return true; }
	void Unlock(void) {}
};
class TechnoTypeClass {
	public:
	char IniName[9];
	RTTIType IRTTI;
	int IType;
	TechnoTypeClass(void) : IRTTI(RTTI_NONE), IType(0) { IniName[0] = '\0'; }
	RTTIType What_Am_I(void) const { return IRTTI; }
};
class UnitTypeClass : public TechnoTypeClass {
	public:
	UnitType Type;
	UnitTypeClass(void) : Type(UNIT_NONE) {}
	static UnitTypeClass const & As_Reference(UnitType t);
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
extern BuildingTypeClass CNC_BuildingTypeTable[STRUCT_COUNT];
extern InfantryTypeClass CNC_InfantryTypeTable[INFANTRY_COUNT];
extern AircraftTypeClass CNC_AircraftTypeTable[AIRCRAFT_COUNT];
inline UnitTypeClass const & UnitTypeClass::As_Reference(UnitType t) { int i = (int)t; if (i < 0 || i >= UNIT_COUNT) i = 0; return CNC_UnitTypeTable[i]; }
inline BuildingTypeClass const & BuildingTypeClass::As_Reference(StructType t) { int i = (int)t; if (i < 0 || i >= STRUCT_COUNT) i = 0; return CNC_BuildingTypeTable[i]; }
inline InfantryTypeClass const & InfantryTypeClass::As_Reference(InfantryType t) { int i = (int)t; if (i < 0 || i >= INFANTRY_COUNT) i = 0; return CNC_InfantryTypeTable[i]; }
inline AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType t) { int i = (int)t; if (i < 0 || i >= AIRCRAFT_COUNT) i = 0; return CNC_AircraftTypeTable[i]; }
class HouseTypeClass {
	public:
	HousesType House;
	HouseTypeClass(void) : House(HOUSE_NONE) {}
};
class HouseClass {
	public:
	bool Blockage;
	bool IsDefeated;
	bool IsActive;
	bool IsHuman;
	HouseTypeClass * Class;
	int ScreenShakeTime;
	HouseClass(void) : Blockage(false), IsDefeated(false), IsActive(false), IsHuman(false), Class(NULL), ScreenShakeTime(0) {}
	void Flag_To_Win(void) {}
	static HouseClass * As_Pointer(HousesType h);
};
extern HouseClass CNC_HouseTable[HOUSE_COUNT];
class ObjectClass {
	public:
	bool IsInLimbo;
	bool IsSelected;
	RTTIType RTTIValue;
	HouseClass * House;
	TechnoTypeClass * Class;
	int Group;
	TARGET TargetValue;
	COORDINATE Coord;
	ObjectClass(void) : IsInLimbo(false), IsSelected(false), RTTIValue(RTTI_NONE), House(NULL), Class(NULL), Group(0), TargetValue(0), Coord(0) {}
	bool Select(void);
	void Unselect(void);
	bool Can_Player_Move(void) const { return false; }
	bool Can_Player_Fire(void) const { return false; }
	RTTIType What_Am_I(void) const { return RTTIValue; }
	bool Is_Selected_By_Player(void) const { return IsSelected; }
	COORDINATE Center_Coord(void) const { return Coord; }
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
	bool operator==(StructType t) const { return Class && Class->IType == (int)t; }
};
class UnitClass : public TechnoClass {
	public:
	bool operator==(UnitType t) const { return Class && Class->IType == (int)t; }
};
class InfantryClass : public TechnoClass {};
class AircraftClass : public TechnoClass {};
class AnimClass : public ObjectClass {};
class BulletClass : public ObjectClass {};
class BuildingHeap {
	public:
	BuildingClass * P[64]; int ActiveCount;
	BuildingHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	BuildingClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
	BuildingClass * Raw_Ptr(int i) const { return P[i]; }
};
class UnitHeap {
	public:
	UnitClass * P[64]; int ActiveCount;
	UnitHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	UnitClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
	UnitClass * Raw_Ptr(int i) const { return P[i]; }
};
class InfantryHeap {
	public:
	InfantryClass * P[64]; int ActiveCount;
	InfantryHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	InfantryClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
	InfantryClass * Raw_Ptr(int i) const { return P[i]; }
};
class AircraftHeap {
	public:
	AircraftClass * P[64]; int ActiveCount;
	AircraftHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	AircraftClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
	AircraftClass * Raw_Ptr(int i) const { return P[i]; }
};
class AnimHeap {
	public:
	AnimClass * P[64]; int ActiveCount;
	AnimHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	AnimClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
	AnimClass * Raw_Ptr(int i) const { return P[i]; }
};
class BulletHeap {
	public:
	BulletClass * P[64]; int ActiveCount;
	BulletHeap(void) : ActiveCount(0) { for (int i = 0; i < 64; i++) P[i] = NULL; }
	int Count(void) const { return ActiveCount; }
	BulletClass * Ptr(int i) const { return (i >= 0 && i < ActiveCount) ? P[i] : NULL; }
	BulletClass * Raw_Ptr(int i) const { return P[i]; }
};
extern BuildingHeap Buildings;
extern UnitHeap Units;
extern InfantryHeap Infantry;
extern AircraftHeap Aircraft;
extern AnimHeap Anims;
extern BulletHeap Bullets;
struct TrapPtrStruct {
	void * All;
	AircraftClass * Aircraft;
	AnimClass * Anim;
	BuildingClass * Building;
	BulletClass * Bullet;
	InfantryClass * Infantry;
	UnitClass * Unit;
	TrapPtrStruct(void) : All(NULL), Aircraft(NULL), Anim(NULL), Building(NULL), Bullet(NULL), Infantry(NULL), Unit(NULL) {}
};
struct TrapObjectStruct {
	TrapPtrStruct Ptr;
};
extern TrapObjectStruct TrapObject;
extern RTTIType TrapObjType;
extern COORDINATE TrapCoord;
extern ObjectClass * TrapThis;
class EventClass {
	public:
	typedef enum EventType : unsigned char {
		EMPTY, ALLY, MEGAMISSION, IDLE, SCATTER, DESTRUCT, DEPLOY, PLACE,
		OPTIONS, GAMESPEED, PRODUCE, SUSPEND, ABANDON, PRIMARY, SPECIAL_PLACE,
		EXIT, ANIMATION, REPAIR, SELL, SPECIAL
	} EventType;
	EventType Type;
	TARGET Target;
	int Mission;
	int House;
	EventClass(void) : Type(EMPTY), Target(0), Mission(0), House(0) {}
	EventClass(EventType t) : Type(t), Target(0), Mission(0), House(0) {}
	EventClass(EventType t, TARGET tg) : Type(t), Target(tg), Mission(0), House(0) {}
	EventClass(TARGET tg, MissionType m) : Type(EMPTY), Target(tg), Mission((int)m), House(0) {}
	EventClass(EventType t, HousesType h) : Type(t), Target(0), Mission(0), House(h) {}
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
	void Seek(int, int) {}
	int Size(void) { return 0; }
};
extern CCFileClass RecordFile;
class MessageClass {
	public:
	bool EditFlag;
	int InputResult;
	bool ManageFlag;
	MessageClass(void) : EditFlag(false), InputResult(0), ManageFlag(false) {}
	char const * Get_Edit_Buf(void) const { return EditFlag ? "" : NULL; }
	void Add_Edit(int, int, char const *, int) {}
	void Add_Message(char const *, int, int, int, unsigned short, unsigned short) {}
	int Input(KeyNumType &) { return InputResult; }
	bool Manage(void) { return ManageFlag; }
};
extern MessageClass Messages;
class IPXAddressClass {
	public:
	IPXAddressClass(void) {}
	bool operator==(IPXAddressClass const &) const { return true; }
};
struct GPacketStruct {
	int Command;
	char Name[80];
	struct {
		unsigned short NameCRC;
		char Buf[COMPAT_MESSAGE_LENGTH];
		int ID;
	} Message;
	GPacketStruct(void) : Command(0) { Name[0] = '\0'; Message.NameCRC = 0; Message.Buf[0] = '\0'; Message.ID = 0; }
};
extern GPacketStruct GPacket;
extern int GPacketlen;
extern IPXAddressClass GAddress;
extern int GProductID;
class IPXGlobalConnClass {
	public:
	enum { COMMAND_AND_CONQUER = 0xaa01 };
};
class IPXManagerClass {
	public:
	int Num_Connections(void) { return 0; }
	int Connection_ID(int) { return 0; }
	IPXAddressClass * Connection_Address(int) { static IPXAddressClass a; return &a; }
	char const * Connection_Name(int) { return ""; }
	void Service(void) {}
	bool Get_Global_Message(GPacketStruct *, int *, IPXAddressClass *, int *) { return false; }
};
extern IPXManagerClass Ipx;
class LayerClass {
	public:
	void Sort(void) {}
};
class DisplayClass {
	public:
	bool IsToRedraw;
	COORDINATE TacticalCoord;
	COORDINATE DesiredTacticalCoord;
	LayerClass Layer[LAYER_COUNT];
	void const * SpecialGhost;
	DisplayClass(void) : IsToRedraw(false), TacticalCoord(0), DesiredTacticalCoord(0), SpecialGhost(NULL) {}
	void Help_Text(int) { CNC_Rec_HelpText++; }
	void Override_Mouse_Shape(int, bool) {}
	void Revert_Mouse_Shape(void) {}
	ObjectClass * Prev_Object(ObjectClass * o) { (void)o; CNC_Rec_PrevNext++; return NULL; }
	ObjectClass * Next_Object(ObjectClass * o) { (void)o; CNC_Rec_PrevNext++; return NULL; }
	void Center_Map(void) { CNC_Rec_CenterMap++; }
	void Flag_To_Redraw(bool) { CNC_Rec_FlagRedraw++; }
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
	static void Scan(void) {}
};
extern ThemeClass Theme;
class OptionsClass {
	public:
	int GameSpeed;
	OptionsClass(void) : GameSpeed(0) {}
	void Process(void) {}
};
extern OptionsClass Options;
class SpecialClass {
	public:
	bool IsFromWChat;
	SpecialClass(void) : IsFromWChat(false) {}
};
extern SpecialClass Special;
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
class Keyboard {
	public:
	static void Clear(void) {}
};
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
	MixFileClass(char const *) {}
	static void const * Retrieve(char const *) { return NULL; }
};
extern HouseClass * PlayerPtr;
extern GraphicBufferClass * LogicPage;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass SysMemPage;
extern GraphicBufferClass VisiblePage;
extern unsigned char * _ShapeBuffer;
extern cnc_ulong _ShapeBufferSize;
extern int WindowList[9][4];
extern COORDINATE Views[4];
extern bool RunningAsDLL;
extern int ScenarioInit;
extern bool GameActive;
extern bool GameInFocus;
extern bool PlayerWins;
extern bool PlayerLoses;
extern bool PlayerRestarts;
extern bool AllowVoice;
extern bool Debug_Flag;
extern bool Debug_Map;
extern bool Debug_Check_Map;
extern bool Debug_Trap_Check_Heap;
extern bool GameStatisticsPacketSent;
extern void * PacketLater;
extern bool ConnectionLost;
extern bool SpawnedFromWChat;
extern int TotalLocks;
extern int DebugColour;
extern int SampleType;
extern cnc_ulong Frame;
extern int SpareTicks;
extern SpecialDialogType SpecialDialog;
extern GameType GameToPlay;
extern bool PlaybackGame;
extern bool RecordGame;
extern bool SuperRecord;
extern IPXAddressClass MessageAddress;
extern int MPlayerMax;
extern int MPlayerColorIdx;
extern int MPlayerTColors[8];
extern bool MPlayerObiWan;
extern bool MPlayerGhosts;
extern char MPlayerGameName[80];
extern bool ModemService;
extern int CommProtocol;
extern int DesiredFrameRate;
extern cnc_ulong TrapFrame;
extern bool TrapCheckHeap;
extern cnc_ulong ProcessTicks;
extern cnc_ulong ProcessFrames;
extern int EndCountDown;
extern bool NetOpen;
extern bool NetProtect;
extern char LastMessage[80];
extern CountDownTimerClass FrameTimer;
extern CountDownTimerClass ProcessTimer;
extern MixFileClass * MoviesMix;
extern MixFileClass * GeneralMix;
extern MixFileClass * ScoreMix;
struct TheaterDataType {
	char const * Name;
	char const * Root;
	char const * Suffix;
};
extern TheaterDataType const Theaters[THEATER_COUNT];
extern char const * const SourceName[SOURCE_COUNT];
class CCMessageBox {
	public:
	int Process(char const *, char const *, char const *) { return 0; }
};
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata);
void Buffer_Frame_To_Page(int x, int y, int width, int height, char * buffer, GraphicViewPortClass & window, int flags, void const * fadingdata, void const * ghostdata, int scale, int predoffset);
void Buffer_Frame_To_Page(int x, int y, int width, int height, char * buffer, GraphicViewPortClass & window, int flags, void const * fadingdata, int scale, int predoffset);
void Buffer_Frame_To_Page(int x, int y, int width, int height, char * buffer, GraphicViewPortClass & window, int flags, void const * ghostdata, int predoffset);
void Buffer_Frame_To_Page(int x, int y, int width, int height, char * buffer, GraphicViewPortClass & window, int flags, int predoffset);
void Unselect_All(void);
void Unselect_All_Except(ObjectClass * object);
void Handle_Team(int team, int action);
void Handle_View(int view, int action);
bool Init_Game(int argc, char * argv[]);
bool Select_Game(bool fade);
void CCDebugString(char const * txt);
void Fade_Palette_To(unsigned char * pal, int speed, void * unused);
void Hide_Mouse(void);
void Show_Mouse(void);
void Register_Game_Start_Time(void);
void Register_Game_End_Time(void);
void Send_Statistics_Packet(void);
void Special_Dialog(void);
bool Surrender_Dialog(void);
void Queue_Options(void);
void Shutdown_Network(void);
void Free_Scenario_Descriptions(void);
void Uninit_Game(void);
void Speak_AI(void);
void Queue_AI(void);
void Do_Win(void);
void Do_Lose(void);
void Do_Restart(void);
void Check_For_Focus_Loss(void);
void Reallocate_Big_Shape_Buffer(void);
char const * Text_String(int txt);
void GlyphX_Debug_Print(char const * txt);
ObjectClass * As_Object(TARGET target);
void Play_Movie_GlyphX(char const * movie_name, ThemeType theme);
bool Spawn_WChat(bool can_launch);
int Get_Build_Frame_Width(void const * shapefile);
int Get_Build_Frame_Height(void const * shapefile);
int Get_Build_Frame_Count(void const * shapefile);
cnc_ulong Build_Frame(void const * shapefile, int shapenum, void * buffer);
int Get_Last_Frame_Length(void);
int Get_Key(void);
void Mono_Printf(char const * format, ...);
void Set_Palette(unsigned char * pal);
void Wait_Vert_Blank(void);
void Destroy_Connection(int id, int flag);
unsigned short Compute_Name_CRC(char const * name);
int MPlayerID_To_ColorIndex(int id);
void Process_Global_Packet(GPacketStruct * packet, IPXAddressClass * addr);
void Computer_Message(void);
int IRandom(int low, int high);
bool Get_Mouse_State(void);
void DLL_Draw_Intercept(int shape_number, int x, int y, int width, int height, int flags, ObjectClass * object, char const * shape_file_name, char override_owner, int scale);
void DLL_Draw_Pip_Intercept(ObjectClass const * object, int pip);
void DLL_Draw_Line_Intercept(int x, int y, int x1, int y1, unsigned char color, int frame);
BOOL GetVolumeInformation(char const * root, char * volume_name, cnc_ulong size, cnc_ulong * serial, cnc_ulong * max_len, cnc_ulong * flags, char * fs_name, cnc_ulong fs_size);
HANDLE CreateFile(char const * name, cnc_ulong access, cnc_ulong share, void * sec, cnc_ulong disp, cnc_ulong attr, HANDLE tmpl);
BOOL CloseHandle(HANDLE h);
cnc_ulong GetLastError(void);
void CNC_ConquerTD_RecReset(void);
void CNC_ConquerTD_TablesInit(void);
void CNC_ConquerTD_Units_Set(int idx, void * p);
void CNC_ConquerTD_Infantry_Set(int idx, void * p);
void CNC_ConquerTD_Aircraft_Set(int idx, void * p);
void CNC_ConquerTD_Buildings_Set(int idx, void * p);
void CNC_ConquerTD_Anims_Set(int idx, void * p);
void CNC_ConquerTD_Bullets_Set(int idx, void * p);
void CNC_ConquerTD_Current_Add(void * p);
void CNC_ConquerTD_Current_Clear(void);
void CNC_ConquerTD_OutList_Clear(void);
#endif
