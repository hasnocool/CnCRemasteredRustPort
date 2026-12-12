#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/TEVENT.CPP (cnc_tevent): the reached
// slice of the object model -- HouseClass/TeamClass/TeamTypeClass
// recorders over scripted tables, ScenarioClass globals, the
// CDTimerClass countdown, GadgetClass color scheme and the
// clip-text/fill-rect recorders Draw_It reaches. teventstub.cpp is
// translated with the unit; lib.rs mirrors the record accessors.
#ifndef TEVENTSTUB_H
#define TEVENTSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define TICKS_PER_MINUTE 900

typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND, HOUSE_UKRAINE,
	HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD, HOUSE_BAD,
	HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3,
	HOUSE_MULTI4, HOUSE_COUNT, HOUSE_FIRST = 0
} HousesType;

typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD, PCOLOR_LTBLUE, PCOLOR_RED, PCOLOR_GREEN, PCOLOR_ORANGE,
	PCOLOR_BLUE, PCOLOR_GREY, PCOLOR_BROWN, PCOLOR_TYPE, PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE, PCOLOR_COUNT, PCOLOR_FIRST = 0
} PlayerColorType;

typedef enum StructType : char {
	STRUCT_NONE = -1,
	STRUCT_ADVANCED_TECH, STRUCT_IRON_CURTAIN, STRUCT_WEAP, STRUCT_CHRONOSPHERE,
	STRUCT_PILLBOX, STRUCT_CAMOPILLBOX, STRUCT_RADAR, STRUCT_GAP, STRUCT_TURRET,
	STRUCT_AAGUN, STRUCT_FLAME_TURRET, STRUCT_CONST, STRUCT_REFINERY,
	STRUCT_STORAGE, STRUCT_HELIPAD, STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER,
	STRUCT_ADVANCED_POWER, STRUCT_SOVIET_TECH, STRUCT_HOSPITAL, STRUCT_BARRACKS,
	STRUCT_TENT, STRUCT_COUNT, STRUCT_FIRST = 0
} StructType;

#define STRUCTF_WEAP (1L << STRUCT_WEAP)
#define STRUCTF_CONST (1L << STRUCT_CONST)
#define STRUCTF_AIRSTRIP (1L << STRUCT_AIRSTRIP)
#define STRUCTF_BARRACKS (1L << STRUCT_BARRACKS)
#define STRUCTF_TENT (1L << STRUCT_TENT)

typedef int UnitType;
typedef int InfantryType;
typedef int AircraftType;

typedef enum NeedType : unsigned char {
	NEED_NONE, NEED_THEME, NEED_MOVIE, NEED_SOUND, NEED_SPEECH, NEED_INFANTRY,
	NEED_UNIT, NEED_AIRCRAFT, NEED_STRUCTURE, NEED_WAYPOINT, NEED_NUMBER,
	NEED_TRIGGER, NEED_TEAM, NEED_HOUSE, NEED_TIME, NEED_QUARRY, NEED_FORMATION,
	NEED_BOOL, NEED_SPECIAL, NEED_MISSION, NEED_HEX_NUMBER
} NeedType;

typedef int TextPrintType;
#define TPF_6PT_GRAD 0x0006
#define TPF_EFNT 0x0009
#define TPF_MEDIUM_COLOR 0x1000
#define TPF_BRIGHT_COLOR 0x2000
#define TPF_USE_GRAD_PAL 0x4000
#define TBLACK 0

class NoInitClass {};

class FrameTimerClass {};

template<class T> class CDTimerClass {
	public:
		CDTimerClass(void) : Value_(0), Active_(false) {}
		CDTimerClass(int value) : Value_(value), Active_(value != 0) {}
		CDTimerClass(NoInitClass const & x) : Value_(0), Active_(false) { (void)x; }
		CDTimerClass & operator=(int value) { Value_ = value; Active_ = value != 0; return *this; }
		bool operator!=(int value) const { return Value_ != value; }
		bool Is_Active(void) const { return Active_; }
		int Value_;
		bool Active_;
};

class TeamTypeClass {
	public:
		char Name[32];
		TeamTypeClass(void) { Name[0] = 0; }
		static TeamTypeClass * From_Name(char const * name);
};

class TeamTypeListClass {
	public:
		TeamTypeListClass(void) : Count_(0) { for (int i = 0; i < 16; i++) Items[i] = 0; }
		int Logical_ID(TeamTypeClass * ptr) const {
			for (int i = 0; i < Count_; i++) if (Items[i] == ptr) return i;
			return -1;
		}
		TeamTypeClass * Raw_Ptr(int id) const {
			if (id < 0 || id >= Count_) return 0;
			return Items[id];
		}
		TeamTypeClass * Items[16];
		int Count_;
};
extern TeamTypeListClass TeamTypes;

template<class T> class CCPtr {
	public:
		CCPtr(void) : Ptr_(0) {}
		CCPtr(NoInitClass const & x) : Ptr_(0) { (void)x; }
		void Set_Raw(int id) { Ptr_ = TeamTypes.Raw_Ptr(id); }
		CCPtr & operator=(T * ptr) { Ptr_ = ptr; return *this; }
		CCPtr & operator=(CCPtr const & other) { Ptr_ = other.Ptr_; return *this; }
		operator T * (void) const { return Ptr_; }
		bool operator==(CCPtr const & other) const { return Ptr_ == other.Ptr_; }
		bool operator!=(CCPtr const & other) const { return Ptr_ != other.Ptr_; }
		bool operator==(T * other) const { return Ptr_ == other; }
		bool operator!=(T * other) const { return Ptr_ != other; }
		T * Ptr_;
};

class ObjectClass {
	public:
		HousesType OwnerValue;
		ObjectClass(void) : OwnerValue(HOUSE_NONE) {}
		HousesType Owner(void) const { return OwnerValue; }
};

class HouseClass {
	public:
		int Money;
		cnc_ulong BScan;
		cnc_ulong ActiveBScan;
		cnc_ulong ActiveUScan;
		cnc_ulong ActiveIScan;
		cnc_ulong ActiveVScan;
		bool IsCivEvacuated;
		bool IsThieved;
		bool IsDiscovered;
		StructType JustBuiltStructure;
		UnitType JustBuiltUnit;
		InfantryType JustBuiltInfantry;
		AircraftType JustBuiltAircraft;
		cnc_ulong BuildingsLost;
		cnc_ulong UnitsLost;
		double PowerFractionValue;
		HouseClass(void)
			: Money(0), BScan(0), ActiveBScan(0), ActiveUScan(0), ActiveIScan(0),
			  ActiveVScan(0), IsCivEvacuated(false), IsThieved(false), IsDiscovered(false),
			  JustBuiltStructure(STRUCT_NONE), JustBuiltUnit(0), JustBuiltInfantry(0),
			  JustBuiltAircraft(0), BuildingsLost(0), UnitsLost(0), PowerFractionValue(0) {}
		static HouseClass * As_Pointer(HousesType house);
		int Available_Money(void) const { return Money; }
		double Power_Fraction(void) const { return PowerFractionValue; }
};

class TeamClass {
	public:
		CCPtr<TeamTypeClass> Class;
		bool EmptyFlag;
		bool IsLeaveMap;
		TeamClass(void) : EmptyFlag(false), IsLeaveMap(false) {}
		bool Is_Empty(void) const { return EmptyFlag; }
};

class TeamListClass {
	public:
		TeamListClass(void) : Count_(0) { for (int i = 0; i < 16; i++) Items[i] = 0; }
		int Count(void) const { return Count_; }
		TeamClass * Ptr(int index) const { return (index >= 0 && index < Count_) ? Items[index] : 0; }
		TeamClass * Items[16];
		int Count_;
};
extern TeamListClass Teams;

class ScenarioClass {
	public:
		bool GlobalFlags[30];
		CDTimerClass<FrameTimerClass> MissionTimer;
		int BridgeCount;
		ScenarioClass(void) : MissionTimer(0), BridgeCount(0) { memset(GlobalFlags, 0, sizeof(GlobalFlags)); }
};
extern ScenarioClass Scen;

class RemapControlType {
	public:
		int Shadow;
		RemapControlType(void) : Shadow(0) {}
};
extern RemapControlType ColorRemaps[PCOLOR_COUNT];

class GadgetClass {
	public:
		static RemapControlType * Get_Color_Scheme(void);
};

class GraphicBufferClass {
	public:
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
};
extern GraphicBufferClass * LogicPage;

void Conquer_Clip_Text_Print(char const *text, int x, int y, RemapControlType *scheme, int color, int flags, int width, int *tabs);

extern int NewINIFormat;

#ifdef __cplusplus
extern "C" {
#endif
int stricmp(char const *a, char const *b);
#ifdef __cplusplus
}
#endif

struct TeventStubRecord {
	int FillRectCalls;
	int LastFillColor;
	int ClipTextCalls;
	char LastClipText[64];
	int SchemeShadow;
};

extern "C" {
TeventStubRecord *CNC_TEVENT_Record_Get(void);
void CNC_TEVENT_Record_Reset(void);
void CNC_TEVENT_Scheme_Set(int shadow);
}

#endif
