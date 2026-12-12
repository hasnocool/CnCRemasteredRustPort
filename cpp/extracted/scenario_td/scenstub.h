#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure TIBERIANDAWN/SCENARIO.CPP needs from the object model.
//
// TD SCENARIO.CPP is free functions over globals (no ScenarioClass):
// Start_Scenario, Set_Scenario_Difficulty, Read_Scenario, Fill_In_Data,
// Clear_Scenario, Do_Win, Do_Lose, Do_Restart, Restate_Mission,
// Fixup_Scenario. Measured with `tools/measure_units.py --defines
// shipped`: 325 own live lines. This stub carries the reached slice as
// recorders (scenstub.cpp, mirrored by the crate's rec_* hooks):
// Map/Score/Logic/Base init + presentation, the class Init() calls,
// movie/theme playback, text/mouse/palette leaves, the message box,
// CDTimer/speech loops, building/base-node registries, and the type
// tables Fixup_Scenario patches. NEWMENU is defined as shipped
// (DEFINES.H:72-73, DEMO undefined).
#ifndef SCENSTUB_H
#define SCENSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

#ifndef NEWMENU
#define NEWMENU 1
#endif

#define TICKS_PER_SECOND 15
#define TIMER_SECOND 60
#define FADE_PALETTE_FAST (TIMER_SECOND/8)
#define MAX_MULTI_GAMES 4
#define ICON_PIXEL_W 24
#define ICON_LEPTON_W 256
#define STRUCTF_REPAIR (1L << 12)

#define TXT_NONE 0
#define TXT_YES 18
#define TXT_NO 19
#define TXT_SCENARIO_WON 22
#define TXT_SCENARIO_LOST 23
#define TXT_OK 37
#define TXT_OBJECTIVE 646
#define TXT_MISSION 647
#define TXT_TO_REPLAY 656
#define TXT_RESTARTING 706

#define WHITE 255
#define VOX_ACCOMPLISHED 0
#define VOX_FAIL 1
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define TBLACK 0
#define TPF_VCR 0x0005
#define TPF_CENTER 0x0100

typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_COUNT
} HousesType;

typedef enum DiffType : unsigned char {
	DIFF_EASY, DIFF_NORMAL, DIFF_HARD, DIFF_COUNT, DIFF_FIRST=0
} DiffType;

typedef enum ThemeType : char {
	THEME_PICK_ANOTHER=-2, THEME_NONE=-1, THEME_AOI=14, THEME_COUNT=15
} ThemeType;

typedef enum GameType : unsigned char {
	GAME_NORMAL, GAME_IPX, GAME_SERIAL, GAME_MODEM, GAME_COUNT
} GameType;

typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_WEAP=0, STRUCT_AIRSTRIP=11, STRUCT_COUNT=66
} StructType;

typedef enum WeaponType : char {
	WEAPON_NONE=-1, WEAPON_DRAGON=4, WEAPON_OBELISK_LASER=20, WEAPON_COUNT=21
} WeaponType;

typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_FIRST=0, INFANTRY_COUNT=20
} InfantryType;

inline InfantryType operator++(InfantryType & index, int)
{
	InfantryType old = index;
	index = (InfantryType)((int)index + 1);
	return old;
}

typedef enum AircraftType : char {
	AIRCRAFT_NONE=-1, AIRCRAFT_ORCA=4, AIRCRAFT_COUNT=5
} AircraftType;

typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_APC=6, UNIT_COUNT=23
} UnitType;

typedef enum ScenarioVarType : char {
	SCEN_VAR_NONE=-1, SCEN_VAR_A, SCEN_VAR_B, SCEN_VAR_C, SCEN_VAR_D,
	SCEN_VAR_COUNT, SCEN_VAR_LOSE, SCEN_VAR_FIRST=0
} ScenarioVarType;

typedef enum ScenarioPlayerType : char {
	SCENPLAYER_NONE=-1, SCENPLAYER_GOOD, SCENPLAYER_BAD, SCENPLAYER_COUNT
} ScenarioPlayerType;

typedef enum ScenarioDirType : char {
	SCENDIR_NONE=-1, SCENDIR_NORTH, SCENDIR_EAST, SCENDIR_SOUTH, SCENDIR_WEST,
	SCENDIR_COUNT
} ScenarioDirType;

typedef enum MouseType : unsigned char {
	MOUSE_NORMAL=0, MOUSE_COUNT
} MouseType;

inline int Lepton_To_Pixel(int lepton)
{
	return ((lepton * ICON_PIXEL_W) + (ICON_LEPTON_W / 2) - ((lepton < 0) ? (ICON_LEPTON_W - 1) : 0)) / ICON_LEPTON_W;
}

class GraphicViewPortClass {
	public:
		void Clear(void);
};

class HouseTypeClass {
	public:
		HousesType House;
};

class HouseClass {
	public:
		HouseTypeClass const * Class;
		HousesType ActLike;
		int Credits;
		int NukePieces;
		void Assign_Handicap(DiffType difficulty);
		static void Init(void);
};

class CDTimerClass {
	public:
		void Set(int duration);
		bool Time(void);
};

class ThemeClass {
	public:
		void Queue_Song(ThemeType theme);
};

class OptionsClass {
	public:
		void Set(void);
};

class ScoreClass {
	public:
		void Init(void);
		void Presentation(void);
};

class LogicClass {
	public:
		void Init(void);
};

class MapClass {
	public:
		int TacPixelX;
		int TacPixelY;
		int TacLeptonWidth;
		int TacLeptonHeight;
		int MapCellWidth;
		int MapCellHeight;
		void Set_View_Dimensions(int x, int y, int w, int h);
		int Get_Tab_Height(void);
		void Set_Default_Mouse(MouseType mouse);
		void Flag_To_Redraw(bool flag);
		void Player_Names(int flag);
		void Init_Clear(void);
		void Render(void);
};

class BaseNodeClass {
	public:
		StructType Type;
};

class BaseNodeListClass {
	public:
		int Count(void);
		void Delete(int index);
};

class BaseClass {
	public:
		BaseNodeListClass Nodes;
		BaseNodeClass * Get_Node(int index);
		void Init(void);
};

class BuildingTypeClass {
	public:
		StructType Type;
		int MaxStrength;
		static BuildingTypeClass & As_Reference(StructType type);
};

class BuildingClass {
	public:
		unsigned IsInLimbo;
		HouseClass * House;
		BuildingTypeClass const * Class;
		void Update_Buildables(void);
		void Limbo(void);
		static void Init(void);
};

class BuildingListClass {
	public:
		int Count(void);
		BuildingClass * Ptr(int index);
};

class UnitTypeClass {
	public:
		cnc_ulong Pre;
		static UnitTypeClass & As_Reference(UnitType type);
};

class AircraftTypeClass {
	public:
		WeaponType Primary;
		static AircraftTypeClass & As_Reference(AircraftType type);
};

class InfantryTypeClass {
	public:
		bool IsFraidyCat;
		bool IsAvoidingTiberium;
		static InfantryTypeClass & As_Reference(InfantryType type);
};

class ObjectClass { public: static void Init(void); };
class TeamTypeClass { public: static void Init(void); };
class TeamClass { public: static void Init(void); };
class TriggerClass { public: static void Init(void); };
class AircraftClass { public: static void Init(void); };
class AnimClass { public: static void Init(void); };
class BulletClass { public: static void Init(void); };
class InfantryClass { public: static void Init(void); };
class OverlayClass { public: static void Init(void); };
class SmudgeClass { public: static void Init(void); };
class TemplateClass { public: static void Init(void); };
class TerrainClass { public: static void Init(void); };
class UnitClass { public: static void Init(void); };
class FactoryClass { public: static void Init(void); };

class CurrentObjectClass {
	public:
		void Clear_All(void);
};

struct SpecialStub {
	unsigned IsJurassic;
	unsigned ModernBalance;
};

class Keyboard {
	public:
		static void Clear(void);
};

class CCMessageBox {
	public:
		CCMessageBox(void);
		CCMessageBox(int caption);
		int Process(int msg, int b1, int b2 = 0);
		int Process(char const * msg, int b1, int b2 = 0);
};

class CCFileClass {
	public:
		CCFileClass(char const * name);
		bool Is_Available(void);
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass VisiblePage;
extern HouseClass * PlayerPtr;
extern MapClass Map;
extern CDTimerClass CountDownTimer;
extern ThemeClass Theme;
extern OptionsClass Options;
extern ScoreClass Score;
extern LogicClass Logic;
extern BaseClass Base;
extern BuildingListClass Buildings;
extern CurrentObjectClass CurrentObject;
extern SpecialStub Special;

extern int ScenarioInit;
extern unsigned int Scenario;
bool Start_Scenario(char * root, bool briefing = true);
bool Read_Scenario(char * root);
void Fill_In_Data(void);
void Clear_Scenario(void);
extern ScenarioPlayerType ScenPlayer;
extern ScenarioDirType ScenDir;
extern ScenarioVarType ScenVar;
extern char ScenarioName[64];
extern char BriefingText[512];
extern char IntroMovie[32];
extern char BriefMovie[32];
extern char ActionMovie[32];
extern char WinMovie[32];
extern char LoseMovie[32];
extern ThemeType TransitTheme;
extern HousesType Whom;
extern bool AreThingiesEnabled;
extern GameType GameToPlay;
extern bool GameActive;
extern int RequiredCD;
extern cnc_long EndCountDown;
extern int CrateCount;
extern cnc_long CrateTimer;
extern bool CrateMaker;
extern cnc_long TutorFlags[2];
extern StructType SabotagedType;
extern int CarryOverMoney;
extern bool InMainLoop;
extern bool InterpolationPaletteChanged;
extern unsigned char * InterpolationPalette;
extern unsigned char * Palette;
extern unsigned char * GamePalette;
extern char MPlayerGameName[64];
extern int MPlayerGamesPlayed;
extern int MPlayerCurGame;
extern bool PlaybackGame;
extern bool RunningAsDLL;
extern int PreserveVQAScreen;

void CCDebugString(char const * text);
void Play_Movie(char const * name);
void Play_Movie(char const * name, ThemeType theme);
bool Read_Scenario_Ini(char * root);
void Set_Scenario_Name(char * buffer, unsigned scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);
void GDI_Ending(void);
void Nod_Ending(void);
void Map_Selection(void);
void Multi_Score_Presentation(void);
void Prog_End(char const * message);
void Fade_Palette_To(unsigned char * palette, int speed, void (*callback)(void));
void Call_Back(void);
void Show_Mouse(void);
void Hide_Mouse(void);
int Get_Mouse_State(void);
void Set_Palette(unsigned char * palette);
void Set_Logic_Page(GraphicViewPortClass & page);
void Invalidate_Cached_Icons(void);
void Fancy_Text_Print(int text, int x, int y, unsigned fore, unsigned back, int flags);
void Speak(int vox);
void Stop_Speaking(void);
bool Is_Speaking(void);
void GlyphX_Debug_Print(char const * text);

#endif
