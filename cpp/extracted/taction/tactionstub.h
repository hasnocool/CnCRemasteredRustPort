#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for REDALERT/TACTION.CPP (cnc_taction): the reached
// slice of the object model -- HouseClass/TeamType/TriggerType
// recorders over scripted tables, the global object lists
// (Buildings/Units/Infantry/Aircraft/Triggers), Map/Scen/Rule/
// Session recorder surfaces, and the media/UI free-function
// recorders the action switch reaches. tactionstub.cpp is
// translated with the unit; lib.rs mirrors the record accessors.
#ifndef TACTIONSTUB_H
#define TACTIONSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

#ifndef assert
#define assert(x) ((void)(x))
#endif

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define TICKS_PER_MINUTE 900
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define MZONE_NORMAL 0
#define MZONE_CRUSHER 1
#define MZONE_COUNT 2

typedef cnc_long TARGET;
typedef signed short CELL;
typedef cnc_long COORDINATE;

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
	STRUCT_TENT, STRUCT_KENNEL, STRUCT_REPAIR, STRUCT_BIO_LAB, STRUCT_MISSION,
	STRUCT_SHIP_YARD, STRUCT_SUB_PEN, STRUCT_MSLO, STRUCT_COUNT, STRUCT_FIRST = 0
} StructType;

typedef int UnitType;
typedef int InfantryType;
typedef int AircraftType;
typedef int ThemeType;
typedef int VocType;
typedef int VoxType;
typedef int SpecialWeaponType;
typedef int QuarryType;
typedef int VQType;

#define THEME_NONE (-1)
#define MISSION_MISSILE 42
#define WARHEAD_AP 1
#define STATE_ENDGAME 7
#define ANIM_LZ_SMOKE 9
#define TEVENT_ANY 8
#define RTTI_SPECIAL 20

typedef enum NeedType : unsigned char {
	NEED_NONE, NEED_THEME, NEED_MOVIE, NEED_SOUND, NEED_SPEECH, NEED_INFANTRY,
	NEED_UNIT, NEED_AIRCRAFT, NEED_STRUCTURE, NEED_WAYPOINT, NEED_NUMBER,
	NEED_TRIGGER, NEED_TEAM, NEED_HOUSE, NEED_TIME, NEED_QUARRY, NEED_FORMATION,
	NEED_BOOL, NEED_SPECIAL, NEED_MISSION, NEED_HEX_NUMBER
} NeedType;

typedef enum GameType : unsigned char {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_TEN, GAME_MPATH, GAME_SKIRMISH, GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef int TextPrintType;
#define TPF_6PT_GRAD 0x0006
#define TPF_EFNT 0x0009
#define TPF_FULLSHADOW 0x0040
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
		void Start(void) { Active_ = true; }
		void Stop(void) { Active_ = false; }
		operator int(void) const { return Value_; }
		int Value_;
		bool Active_;
};

template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : Count_(0) { for (int i = 0; i < 64; i++) Items[i] = 0; }
		int Count(void) const { return Count_; }
		void Add(T item) { if (Count_ < 64) Items[Count_++] = item; }
		void Delete(int index) {
			if (index < 0 || index >= Count_) return;
			for (int i = index; i + 1 < Count_; i++) Items[i] = Items[i + 1];
			Count_--;
		}
		T & operator[](int index) { return Items[index]; }
		T const & operator[](int index) const { return Items[index]; }
		T Ptr(int index) const { return (index >= 0 && index < Count_) ? Items[index] : (T)0; }
		T Raw_Ptr(int id) const { return (id >= 0 && id < Count_) ? Items[id] : (T)0; }
		T Items[64];
		int Count_;
};

class TeamTypeClass {
	public:
		char Name[32];
		TeamTypeClass(void) { Name[0] = 0; }
		static TeamTypeClass * From_Name(char const * name);
		void Create_One_Of(void);
		void Destroy_All_Of(void);
};

class TriggerTypeClass {
	public:
		char Name[32];
		TriggerTypeClass(void) { Name[0] = 0; }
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

class TriggerTypeListClass {
	public:
		TriggerTypeListClass(void) : Count_(0) { for (int i = 0; i < 16; i++) Items[i] = 0; }
		int Logical_ID(TriggerTypeClass * ptr) const {
			for (int i = 0; i < Count_; i++) if (Items[i] == ptr) return i;
			return -1;
		}
		TriggerTypeClass * Raw_Ptr(int id) const {
			if (id < 0 || id >= Count_) return 0;
			return Items[id];
		}
		TriggerTypeClass * Items[16];
		int Count_;
};
extern TriggerTypeListClass TriggerTypes;

template<class T> class CCPtr {
	public:
		CCPtr(void) : Ptr_(0) {}
		CCPtr(NoInitClass const & x) : Ptr_(0) { (void)x; }
		void Set_Raw(int id);
		CCPtr & operator=(T * ptr) { Ptr_ = ptr; return *this; }
		CCPtr & operator=(CCPtr const & other) { Ptr_ = other.Ptr_; return *this; }
		operator T * (void) const { return Ptr_; }
		T * operator->(void) const { return Ptr_; }
		T & operator*(void) const { return *Ptr_; }
		bool Is_Valid(void) const { return Ptr_ != 0; }
		bool operator==(CCPtr const & other) const { return Ptr_ == other.Ptr_; }
		bool operator!=(CCPtr const & other) const { return Ptr_ != other.Ptr_; }
		bool operator==(T * other) const { return Ptr_ == other; }
		bool operator!=(T * other) const { return Ptr_ != other; }
		T * Ptr_;
};
template<> inline void CCPtr<TeamTypeClass>::Set_Raw(int id) { Ptr_ = TeamTypes.Raw_Ptr(id); }
template<> inline void CCPtr<TriggerTypeClass>::Set_Raw(int id) { Ptr_ = TriggerTypes.Raw_Ptr(id); }

class HouseTypeClass {
	public:
		HousesType House;
		HouseTypeClass(void) : House(HOUSE_NONE) {}
};

class SuperWeaponClass {
	public:
		void Enable(bool one_time, bool forced);
};

class HouseClass {
	public:
		HouseTypeClass * Class;
		QuarryType PreferredTarget;
		bool IsBaseBuilding;
		bool IsHuman;
		bool IsVisionary;
		int State;
		bool IsAlerted;
		SuperWeaponClass SuperWeapon[8];
		HouseClass(void)
			: Class(0), PreferredTarget(0), IsBaseBuilding(false), IsHuman(false), IsVisionary(false),
			  State(0), IsAlerted(false) {}
		static HouseClass * As_Pointer(HousesType house);
		void Begin_Production(void);
		void Do_All_To_Hunt(void);
		void Flag_To_Win(void);
		void Flag_To_Lose(void);
};
extern HouseClass * PlayerPtr;

class TriggerClass {
	public:
		CCPtr<TriggerTypeClass> Class;
		TriggerClass(void) {}
		TARGET As_Target(void) const;
		void Spring(int event, int house, int object, bool forced);
};
extern DynamicVectorClass<TriggerClass *> Triggers;
TriggerClass * Find_Or_Make(TriggerTypeClass * ttype);
void Detach_This_From_All(TARGET target);

class TechnoClass {
	public:
		int Strength;
		TriggerClass * Trigger;
		TechnoClass(void) : Strength(0), Trigger(0) {}
		void Take_Damage(int damage, int distance, int warhead, int attacker, bool force);
};

class BuildingClass : public TechnoClass {
	public:
		StructType Type;
		BuildingClass(void) : Type(STRUCT_NONE) {}
		bool operator==(StructType type) const { return Type == type; }
		void Assign_Mission(int mission);
};
class UnitClass : public TechnoClass {};
class InfantryClass : public TechnoClass {};
class AircraftClass : public TechnoClass {};

extern DynamicVectorClass<BuildingClass *> Buildings;
extern DynamicVectorClass<UnitClass *> Units;
extern DynamicVectorClass<InfantryClass *> Infantry;
extern DynamicVectorClass<AircraftClass *> Aircraft;

class CellClass {
	public:
		int Zones[MZONE_COUNT];
		CellClass(void) { for (int i = 0; i < MZONE_COUNT; i++) Zones[i] = 0; }
};

class SidebarColumnStub {
	public:
		void Flag_To_Redraw(void);
};

class MapClass {
	public:
		CellClass Cells[MAP_CELL_TOTAL];
		SidebarColumnStub Column[2];
		MapClass(void) {}
		CellClass & operator[](int cell) { return Cells[cell]; }
		CellClass const & operator[](int cell) const { return Cells[cell]; }
		void Encroach_Shadow(HouseClass * house);
		void Sight_From(CELL cell, int radius, HouseClass * house, bool show);
		void Map_Cell(CELL cell, HouseClass * house);
		void Redraw_Tab(void);
		void Flag_To_Redraw(bool redraw);
		void Destroy_Bridge_At(CELL cell);
		void Add(int rtti, int id);
};
extern MapClass Map;

class ScenarioClass {
	public:
		CELL Waypoint[100];
		CDTimerClass<FrameTimerClass> MissionTimer;
		ScenarioClass(void) : MissionTimer(0) { memset(Waypoint, 0, sizeof(Waypoint)); }
		void Set_Global_To(int index, bool value);
		bool GlobalFlags[30];
};
extern ScenarioClass Scen;

class RuleClass {
	public:
		int MessageDelay;
		int GapShroudRadius;
		RuleClass(void) : MessageDelay(0), GapShroudRadius(0) {}
};
extern RuleClass Rule;

class MessageListClass {
	public:
		void Add_Message(void *source, int id, char *text, int color, int flags, int delay);
};

class SessionClass {
	public:
		MessageListClass Messages;
		GameType Type;
		SessionClass(void) : Type(GAME_NORMAL) {}
};
extern SessionClass Session;

class ThemeClass {
	public:
		void Queue_Song(ThemeType theme);
};
extern ThemeClass Theme;

class PaletteClass {
	public:
		void Set(void);
};
extern PaletteClass GamePalette;

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass SeenPage;

class AnimClass {
	public:
		AnimClass(int type, COORDINATE coord);
		int Type;
		COORDINATE Coord;
};

class ObjectClass {
	public:
		bool IsActive;
		int Strength;
		ObjectClass(void) : IsActive(true), Strength(0) {}
		void Take_Damage(int damage, int distance, int warhead, int attacker, bool force);
};

COORDINATE Cell_Coord(CELL cell);
bool Do_Reinforcements(TeamTypeClass * team);
bool Is_Target_TeamType(TARGET target);
TeamTypeClass * As_TeamType(TARGET target);
bool Is_Target_TriggerType(TARGET target);
TriggerTypeClass * As_TriggerType(TARGET target);
void Sidebar_Glyphx_Add(int rtti, int id, HouseClass * house);
void Hide_Mouse(void);
void Show_Mouse(void);
void Play_Movie(VQType movie, ThemeType theme, bool clrscrn, bool immediate);
void Sound_Effect(VocType sound);
void Speak(VoxType speech);

extern int ScenarioInit;
extern int NewINIFormat;
extern char * TutorialText[1024];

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
class GraphicBufferPage {
	public:
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
};
extern GraphicBufferPage * LogicPage;
void Conquer_Clip_Text_Print(char const *text, int x, int y, RemapControlType *scheme, int color, int flags, int width, int *tabs);

#ifdef __cplusplus
extern "C" {
#endif
int stricmp(char const *a, char const *b);
#ifdef __cplusplus
}
#endif

struct TactionStubRecord {
	int CreateTeamCalls;
	int DestroyTeamCalls;
	int BeginProductionCalls;
	int DoAllHuntCalls;
	int FlagWinCalls;
	int FlagLoseCalls;
	int SetGlobalCalls;
	int LastGlobalIndex;
	int LastGlobalValue;
	int EncroachCalls;
	int SightCalls;
	int LastSightRadius;
	int MapCellCalls;
	int RedrawTabCalls;
	int MapFlagRedrawCalls;
	int DestroyBridgeCalls;
	int LastBridgeCell;
	int MapAddCalls;
	int ColumnRedrawCalls;
	int MissionStartCalls;
	int MissionStopCalls;
	int PlayMovieCalls;
	int LastMovie;
	int SoundCalls;
	int LastSound;
	int QueueSongCalls;
	int LastSong;
	int SpeakCalls;
	int LastSpeech;
	int HideMouseCalls;
	int ShowMouseCalls;
	int SeenClearCalls;
	int PaletteSetCalls;
	int AddMessageCalls;
	int LastMessageId;
	int LastMessageColor;
	int LastMessageDelay;
	int SidebarGlyphxCalls;
	int TakeDamageCalls;
	int LastDamage;
	int AssignMissionCalls;
	int AnimCalls;
	int LastAnimType;
	cnc_long LastAnimCoord;
	int SpringCalls;
	int DetachAllCalls;
	int DoReinforcementsCalls;
	int DoReinforcementsResult;
	int SuperEnableCalls;
	int SuperEnableOneTime;
	int FillRectCalls;
	int LastFillColor;
	int ClipTextCalls;
	char LastClipText[64];
	int SchemeShadow;
	int IsTargetTeamResult;
	int IsTargetTriggerResult;
};

extern "C" {
TactionStubRecord *CNC_TACTION_Record_Get(void);
void CNC_TACTION_Record_Reset(void);
void CNC_TACTION_Scheme_Set(int shadow);
void CNC_TACTION_Reinforcements_Set(int result);
void CNC_TACTION_IsTarget_Set(int team_result, int trigger_result);
}

#endif
