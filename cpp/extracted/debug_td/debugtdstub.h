#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `debug.cpp` (TIBERIANDAWN/DEBUG.CPP) needs from the game.
//
// DEBUG.CPP includes "function.h", the umbrella that pulls in the whole
// object model. Measured with tools/measure_units.py: the Tiberian Dawn unit
// has 240 own live lines with the umbrella on (0 with it stripped, because
// CHEAT_KEYS comes from DEFINES.H through the umbrella). Unlike the Red
// Alert copy, whose CHEAT_KEYS is defined only under INTERNAL_VERSION or
// PLAYTEST_VERSION (REDALERT/DEFINES.H:153-155, neither in the shipped
// build, so the RA unit is compiled out), the Tiberian Dawn DEFINES.H
// defines CHEAT_KEYS unconditionally (DEFINES.H:88). So this unit is live
// in the shipped TD build and this stub defines CHEAT_KEYS the same way.
//
// The two functions are Debug_Key (a keyboard cheat switch over game
// globals) and Self_Regulate (the monochrome debug-page refresh). Both are
// pure side effects on globals, so the closure is the globals and recorder
// stand-ins for the classes they touch, spelled as the shipped headers
// spell them:
//
//   * enums verbatim: HousesType, AircraftType, WarheadType, WeaponType,
//     GameType, ResultType, DirType, BaseTimerEnum (BT_SYSTEM=0),
//     MemoryFlagType (MEM_NORMAL=0), ColorType order (RED=8, WHITE=15),
//     and the KN_* key codes (KEYBOARD.H: KA letters are ASCII from
//     KA_SPACE=32, KN_DELETE/KN_INSERT/KN_F3/KN_F4/KN_F7 are VK|WWKEY_VK_BIT,
//     KN_CTRL_BIT/KN_ALT_BIT include WWKEY_VK_BIT, KN_BUTTON=0x8000).
//   * AnimType is spelled only through ANIM_ART_EXP1 (=7, ANIM_FBALL1=0):
//     the rest of the shipped list is never reached by the live lines.
//   * COORDINATE is unsigned int here (the shipped unsigned long is
//     32-bit in the target build).
//   * MonoClass::Printf is shipped variadic; the one live call passes a
//     format plus four longs, so the recorder spells that shape.
//   * Buildings/Teams are shipped TFixedIHeapClass<T>; the recorder uses
//     concrete heap classes with the same Count()/Ptr(i) surface the live
//     lines use. CurrentObject is shipped SelectedObjectsType
//     (DynamicVectorArrayClass<ObjectClass*>); same simplification.
//   * TechnoClass is shipped derived from ObjectClass, but cpp2rust drops
//     bases, so one concrete recorder class carries both names and the
//     IsCloakable field; the (TechnoClass*) cast in KN_R is then identity
//     on both sides instead of an offset guess on one.
//   * Debug_Dump methods are shipped const; the recorders increment a
//     counter, so the stub drops const (every live call site has a
//     non-const object anyway).
//   * Keyboard is shipped JSHELL.H's static class over the Win32 keyboard;
//     the recorder backs Check() with a settable result so the KN_P pause
//     loop terminates under test.
//
// Storage for every global and static lives in debugtdstub.cpp, which is
// the second translation unit of the extraction, the same shape as
// rulesstub.cpp. The C++ half of the differential harness links that file;
// the Rust half is generated from it.
#ifndef DEBUGTDSTUB_H
#define DEBUGTDSTUB_H

#include <stdint.h>
#include <stddef.h>
#ifdef BIG_ENDIAN
#undef BIG_ENDIAN
#endif

/* TIBERIANDAWN/DEFINES.H:88 -- unconditional in the shipped TD build. */
#define CHEAT_KEYS
/* TIBERIANDAWN/DEFINES.H:2149. */
#define TIMER_SECOND 60

typedef unsigned int COORDINATE;

typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=254
} DirType;

/* TIBERIANDAWN/DEFINES.H HousesType, verbatim (HOUSE_GOOD=0). */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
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
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* TIBERIANDAWN/DEFINES.H AircraftType, verbatim. */
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT,
	AIRCRAFT_A10,
	AIRCRAFT_HELICOPTER,
	AIRCRAFT_CARGO,
	AIRCRAFT_ORCA,
	AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1,
	AIRCRAFT_FIRST=0
} AircraftType;

/* TIBERIANDAWN/DEFINES.H AnimType, through the one enumerator the live
** lines name: ANIM_ART_EXP1 is 7 (ANIM_FBALL1=0). */
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1=0,
	ANIM_GRENADE,
	ANIM_FRAG1,
	ANIM_FRAG2,
	ANIM_VEH_HIT1,
	ANIM_VEH_HIT2,
	ANIM_VEH_HIT3,
	ANIM_ART_EXP1,
	ANIM_COUNT
} AnimType;

/* TIBERIANDAWN/DEFINES.H WarheadType, verbatim. */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,
	WARHEAD_SA,
	WARHEAD_HE,
	WARHEAD_AP,
	WARHEAD_FIRE,
	WARHEAD_LASER,
	WARHEAD_PB,
	WARHEAD_FIST,
	WARHEAD_FOOT,
	WARHEAD_HOLLOW_POINT,
	WARHEAD_SPORE,
	WARHEAD_HEADBUTT,
	WARHEAD_FEEDME,
	WARHEAD_COUNT
} WarheadType;

/* TIBERIANDAWN/DEFINES.H WeaponType, verbatim (WEAPON_COUNT=25). */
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
	WEAPON_COUNT
} WeaponType;

/* TIBERIANDAWN/DEFINES.H GameType, verbatim (GAME_NORMAL=0). */
typedef enum GameType : unsigned char {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* TIBERIANDAWN/DEFINES.H ResultType, verbatim. */
typedef enum ResultType : unsigned char {
	RESULT_NONE,
	RESULT_LIGHT,
	RESULT_HALF,
	RESULT_MAJOR,
	RESULT_DESTROYED
} ResultType;

/* TIBERIANDAWN/WWALLOC.H MemoryFlagType (MEM_NORMAL=0). */
typedef enum MemoryFlagType {
	MEM_NORMAL=0x0000,
	MEM_PUBLIC=0x0000,
	MEM_CHIP=0x0000,
	MEM_UNUSED=0x0001,
	MEM_SYSTEM=0x0002,
	MEM_RELAXED=0x0004,
	MEM_TEMP=0x0008,
	MEM_CLEAR=0x0010,
	MEM_PARA=0x0020,
	MEM_EMS=0x0040,
	MEM_XMS=0x0080,
	MEM_X=0x8000
} MemoryFlagType;

/* TIBERIANDAWN/WIN32LIB/TIMER.H BaseTimerEnum (BT_SYSTEM=0). */
typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

/* TIBERIANDAWN/WIN32LIB/WWSTD.H ColorType order: RED=8, WHITE=15. */
enum DebugTdColor { DEBUGTD_RED=8, DEBUGTD_WHITE=15 };
#define RED DEBUGTD_RED
#define WHITE DEBUGTD_WHITE

/* TIBERIANDAWN/WIN32LIB/KEYBOARD.H KN_* values the live lines name. */
typedef enum KeyNumType : int {
	KN_NONE=0,
	KN_GRAVE=96,
	KN_B=98,
	KN_C=99,
	KN_D=100,
	KN_F=102,
	KN_K=107,
	KN_L=108,
	KN_M=109,
	KN_O=111,
	KN_P=112,
	KN_R=114,
	KN_T=116,
	KN_W=119,
	KN_Z=122,
	KN_INSERT=0x2D|0x1000,
	KN_DELETE=0x2E|0x1000,
	KN_F3=0x72|0x1000,
	KN_F4=0x73|0x1000,
	KN_F7=0x76|0x1000,
	KN_SHIFT_BIT=0x100,
	KN_CTRL_BIT=0x200|0x1000,
	KN_ALT_BIT=0x400|0x1000,
	KN_BUTTON=0x8000
} KeyNumType;

class MonoClass;
class HouseClass;
class GraphicBufferClass;

class TechnoTypeClass {
	public:
		int SightRange;
		WeaponType Primary;
		class ObjectClass * CreateResult;
		int CreateCalls;
		HousesType LastHouse;
		int OccupyValue;
		int OccupyCalls;
		TechnoTypeClass(void) {
			SightRange = 0;
			Primary = WEAPON_NONE;
			CreateResult = 0;
			CreateCalls = 0;
			LastHouse = HOUSE_NONE;
			OccupyValue = 0;
			OccupyCalls = 0;
		}
		class ObjectClass * Create_One_Of(HouseClass * house);
		int Occupy_List(void) { OccupyCalls++; return OccupyValue; }
};

class ObjectClass {
	public:
		bool IsCloakable;
		bool IsActive;
		bool IsTechnoFlag;
		int DebugDumpCalls;
		int TakeDamageCalls;
		int LastDamage;
		int LastDistance;
		WarheadType LastWarhead;
		TechnoTypeClass Type;
		HousesType OwnerHouse;
		COORDINATE Center;
		COORDINATE Fire;
		ObjectClass(void) {
			IsCloakable = false;
			IsActive = false;
			IsTechnoFlag = false;
			DebugDumpCalls = 0;
			TakeDamageCalls = 0;
			LastDamage = 0;
			LastDistance = 0;
			LastWarhead = WARHEAD_NONE;
			OwnerHouse = HOUSE_NONE;
			Center = 0;
			Fire = 0;
		}
		bool Is_Techno(void) { return IsTechnoFlag; }
		TechnoTypeClass & Class_Of(void) { return Type; }
		COORDINATE Center_Coord(void) { return Center; }
		COORDINATE Fire_Coord(int which) { return Fire; }
		ResultType Take_Damage(int & damage, int distance, WarheadType warhead, ObjectClass * source=0) {
			TakeDamageCalls++;
			LastDamage = damage;
			LastDistance = distance;
			LastWarhead = warhead;
			return RESULT_NONE;
		}
		void Debug_Dump(MonoClass *mono) { DebugDumpCalls++; }
		HousesType Owner(void) { return OwnerHouse; }
};

/* Shipped TechnoClass derives from ObjectClass; cpp2rust drops bases, so
** the recorder spells one concrete class for both names (IsCloakable is
** the TechnoClass field, carried on ObjectClass here). */
typedef ObjectClass TechnoClass;

class HouseTypeClass {
	public:
		HousesType House;
		HouseTypeClass(void) { House = HOUSE_NONE; }
};

class HouseClass {
	public:
		HouseTypeClass * Class;
		bool IsRecalcNeeded;
		int NukePieces;
		int WinCalls;
		int LoseCalls;
		HouseClass(void) {
			Class = 0;
			IsRecalcNeeded = false;
			NukePieces = 0;
			WinCalls = 0;
			LoseCalls = 0;
		}
		static HouseClass * As_Pointer(HousesType house) {
			AsPointerCalls++;
			LastAsPointerHouse = house;
			return AsPointerResult;
		}
		void Add_Nuke_Piece(int piece=-1) { NukePieces++; }
		bool Flag_To_Win(void) { WinCalls++; return true; }
		bool Flag_To_Lose(void) { LoseCalls++; return true; }
		static HouseClass * AsPointerResult;
		static int AsPointerCalls;
		static HousesType LastAsPointerHouse;
};

inline ObjectClass * TechnoTypeClass::Create_One_Of(HouseClass * house) {
	CreateCalls++;
	LastHouse = house ? house->Class->House : HOUSE_NONE;
	return CreateResult;
}

class MonoClass {
	public:
		enum MonoClassPageEnums {
			MAX_MONO_PAGES=16
		};
		char X;
		char Y;
		char Attrib;
		char Page;
		int ClearCalls;
		int CursorCalls;
		int PrintfCalls;
		int LastAttrib;
		int LastCursorX;
		int LastCursorY;
		cnc_long LastPrintfA;
		cnc_long LastPrintfB;
		cnc_long LastPrintfC;
		cnc_long LastPrintfD;
		MonoClass(void) {
			X = 0;
			Y = 0;
			Attrib = 0;
			Page = 0;
			ClearCalls = 0;
			CursorCalls = 0;
			PrintfCalls = 0;
			LastAttrib = 0;
			LastCursorX = 0;
			LastCursorY = 0;
			LastPrintfA = 0;
			LastPrintfB = 0;
			LastPrintfC = 0;
			LastPrintfD = 0;
		}
		static void Enable(void) { Enabled = 1; EnableCalls++; }
		static void Disable(void) { Enabled = 0; DisableCalls++; }
		static int Is_Enabled(void) { return Enabled; }
		static MonoClass * Get_Current(void) { return PageUsage[0]; }
		void Set_Default_Attribute(char attrib) { Attrib = attrib; LastAttrib = attrib; }
		void Clear(void) { ClearCalls++; }
		void Set_Cursor(int x, int y) { X = (char)x; Y = (char)y; LastCursorX = x; LastCursorY = y; CursorCalls++; }
		void Printf(char const *text, cnc_long a, cnc_long b, cnc_long c, cnc_long d) {
			PrintfCalls++;
			LastPrintfA = a;
			LastPrintfB = b;
			LastPrintfC = c;
			LastPrintfD = d;
		}
		static int Enabled;
		static MonoClass * PageUsage[16];
		static int EnableCalls;
		static int DisableCalls;
};

class LogicClass {
	public:
		int DebugDumpCalls;
		LogicClass(void) { DebugDumpCalls = 0; }
		void Debug_Dump(MonoClass *mono) { DebugDumpCalls++; }
};

class GraphicBufferClass {
	public:
		int DrawLineCalls;
		int LastX;
		int LastY;
		int LastX1;
		int LastY1;
		int LastColor;
		GraphicBufferClass(void) {
			DrawLineCalls = 0;
			LastX = 0;
			LastY = 0;
			LastX1 = 0;
			LastY1 = 0;
			LastColor = 0;
		}
		void Draw_Line(int x, int y, int x1, int y1, int color) {
			DrawLineCalls++;
			LastX = x;
			LastY = y;
			LastX1 = x1;
			LastY1 = y1;
			LastColor = color;
		}
};

extern int StubAircraftConstructCalls;
extern AircraftType StubLastAircraftType;
extern HousesType StubLastAircraftHouse;
extern int StubAircraftUnlimboCalls;
extern COORDINATE StubLastUnlimboCoord;
extern DirType StubLastUnlimboDir;
extern int StubAnimCalls;
extern AnimType StubLastAnim;
extern COORDINATE StubLastAnimCoord;

class AircraftClass {
	public:
		AircraftType Type;
		HousesType House;
		int Altitude;
		int UnlimboCalls;
		COORDINATE LastUnlimboCoord;
		DirType LastUnlimboDir;
		AircraftClass(AircraftType classid, HousesType house) {
			StubAircraftConstructCalls++;
			StubLastAircraftType = classid;
			StubLastAircraftHouse = house;
			Type = classid;
			House = house;
			Altitude = 0;
			UnlimboCalls = 0;
			LastUnlimboCoord = 0;
			LastUnlimboDir = DIR_N;
		}
		bool Unlimbo(COORDINATE coord, DirType facing=DIR_N) {
			StubAircraftUnlimboCalls++;
			StubLastUnlimboCoord = coord;
			StubLastUnlimboDir = facing;
			UnlimboCalls++;
			LastUnlimboCoord = coord;
			LastUnlimboDir = facing;
			return true;
		}
};

class AnimClass {
	public:
		AnimType Anim;
		COORDINATE Coord;
		AnimClass(AnimType animnum, COORDINATE coord) {
			StubAnimCalls++;
			StubLastAnim = animnum;
			StubLastAnimCoord = coord;
			Anim = animnum;
			Coord = coord;
		}
};

class BuildingClass {
	public:
		int UpdateBuildablesCalls;
		BuildingClass(void) { UpdateBuildablesCalls = 0; }
		void Update_Buildables(void) { UpdateBuildablesCalls++; }
};

class TeamClass {
	public:
		int Dummy;
		TeamClass(void) { Dummy = 0; }
};

class BuildingHeapClass {
	public:
		BuildingClass * Items[64];
		int ItemCount;
		BuildingHeapClass(void) { ItemCount = 0; }
		int Count(void) { return ItemCount; }
		BuildingClass * Ptr(int index) {
			if (index >= 0 && index < ItemCount) return Items[index];
			return 0;
		}
};

class TeamHeapClass {
	public:
		TeamClass * Items[64];
		int ItemCount;
		TeamHeapClass(void) { ItemCount = 0; }
		int Count(void) { return ItemCount; }
		TeamClass * Ptr(int index) {
			if (index >= 0 && index < ItemCount) return Items[index];
			return 0;
		}
};

class SelectedObjectsClass {
	public:
		ObjectClass * Items[16];
		int ItemCount;
		SelectedObjectsClass(void) { ItemCount = 0; }
		int Count(void) { return ItemCount; }
		ObjectClass * operator[](int index) { return Items[index]; }
};

class MapClass {
	public:
		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		TechnoTypeClass * PendingObject;
		HousesType PendingHouse;
		ObjectClass * PendingObjectPtr;
		int RecalcCalls;
		int RedrawCalls;
		bool LastRedrawArg;
		int CursorPosCalls;
		int CursorShapeCalls;
		int LastCursorShape;
		COORDINATE PixelCoord;
		bool CoordPixelResult;
		int PixelCalls;
		int CoordPixelCalls;
		MapClass(void) {
			MapCellX = 0;
			MapCellY = 0;
			MapCellWidth = 0;
			MapCellHeight = 0;
			PendingObject = 0;
			PendingHouse = HOUSE_NONE;
			PendingObjectPtr = 0;
			RecalcCalls = 0;
			RedrawCalls = 0;
			LastRedrawArg = false;
			CursorPosCalls = 0;
			CursorShapeCalls = 0;
			LastCursorShape = 0;
			PixelCoord = 0;
			CoordPixelResult = true;
			PixelCalls = 0;
			CoordPixelCalls = 0;
		}
		COORDINATE Pixel_To_Coord(int x, int y) { PixelCalls++; return PixelCoord; }
		bool Coord_To_Pixel(COORDINATE coord, int &x, int &y) {
			CoordPixelCalls++;
			x = (int)(coord & 0xFFFF);
			y = (int)((coord >> 16) & 0xFFFF);
			return CoordPixelResult;
		}
		void Recalc(void) { RecalcCalls++; }
		void Flag_To_Redraw(bool redraw) { RedrawCalls++; LastRedrawArg = redraw; }
		void Set_Cursor_Pos(void) { CursorPosCalls++; }
		void Set_Cursor_Shape(int shape) { CursorShapeCalls++; LastCursorShape = shape; }
};

class Keyboard {
	public:
		static void Clear(void) { ClearCalls++; }
		static int Check(void) { CheckCalls++; return CheckResult; }
		static int Get(void) { GetCalls++; return GetResult; }
		static int ClearCalls;
		static int CheckCalls;
		static int GetCalls;
		static int CheckResult;
		static int GetResult;
};

class CountDownTimerClass {
	public:
		cnc_long Remaining;
		int SetCalls;
		BaseTimerEnum TimerKind;
		CountDownTimerClass(BaseTimerEnum timer=BT_SYSTEM) {
			Remaining = 0;
			SetCalls = 0;
			TimerKind = timer;
		}
		cnc_long Time(void) { return Remaining; }
		void Set(cnc_long set) { Remaining = set; SetCalls++; }
};

class WeaponTypeClass {
	public:
		int Range;
		WeaponTypeClass(void) { Range = 0; }
};

/* Recorder knobs and counters for the free functions. */
extern int StubMouseX;
extern int StubMouseY;
extern int StubSoundCalls;
extern int StubExplosionCalls;
extern unsigned int StubExplosionStrength;
extern COORDINATE StubExplosionCoord;
extern WarheadType StubExplosionWarhead;
extern int StubGdiEndingCalls;
extern cnc_long StubHeapSize;
extern cnc_long StubRamFree;
extern cnc_long StubTotalRamFree;
extern int StubSetLogicPageCalls;

inline int Get_Mouse_X(void) { return StubMouseX; }
inline int Get_Mouse_Y(void) { return StubMouseY; }
inline void Sound_Callback(void) { StubSoundCalls++; }
inline void GDI_Ending(void) { StubGdiEndingCalls++; }
inline cnc_long Heap_Size(MemoryFlagType flag) { return StubHeapSize; }
inline cnc_long Ram_Free(MemoryFlagType flag) { return StubRamFree; }
inline cnc_long Total_Ram_Free(MemoryFlagType flag) { return StubTotalRamFree; }
inline COORDINATE Coord_Move(COORDINATE start, DirType facing, unsigned short distance) {
	return start + (((COORDINATE)facing) << 16) + (COORDINATE)distance;
}

/* Game globals the live lines reach (EXTERNS.H spellings). */
extern bool Debug_Flag;
extern bool Debug_Cheat;
extern bool Debug_Find_Path;
extern bool Debug_Icon;
extern bool Debug_Unshroud;
extern bool Debug_Instant_Build;
extern bool ScreenRecording;
extern int NetMonoMode;
extern int NewMonoMode;
extern int MonoPage;
extern MonoClass MonoArray[16];
extern int ScenarioInit;
extern HouseClass * PlayerPtr;
extern MapClass Map;
extern SelectedObjectsClass CurrentObject;
extern BuildingHeapClass Buildings;
extern TeamHeapClass Teams;
extern LogicClass Logic;
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass * LogicPage;
extern GameType GameToPlay;
extern WeaponTypeClass Weapons[WEAPON_COUNT];

inline void Set_Logic_Page(GraphicBufferClass & page) {
	LogicPage = &page;
	StubSetLogicPageCalls++;
}
inline void Explosion_Damage(COORDINATE coord, unsigned int strength, TechnoClass * source, WarheadType warhead) {
	StubExplosionCalls++;
	StubExplosionCoord = coord;
	StubExplosionStrength = strength;
	StubExplosionWarhead = warhead;
}

/* The module's own functions (FUNCTION.H:436-437). */
void Debug_Key(unsigned input);
void Self_Regulate(void);

#endif
