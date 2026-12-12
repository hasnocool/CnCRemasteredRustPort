#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
/* scenstub.h -- closure REDALERT/SCENARIO.CPP needs from object model.
** Measured 1713 own live lines (shipped defines). Foreign types are
** recorders; scenario's own logic is code under test. Enums verbatim
** from DEFINES.H. House Prefix chars from HDATA.CPP voice prefix. */
#ifndef SCENSTUB_H
#define SCENSTUB_H
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <stdio.h>
#ifdef BIG_ENDIAN
#undef BIG_ENDIAN
#endif
#include "fixed.h"
#define BStart(a)
#define BEnd(a)
#define min(a,b) ((a)<(b)?(a):(b))
#define max(a,b) ((a)>(b)?(a):(b))
#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) (sizeof(a)/sizeof((a)[0]))
#endif
#define CELL_LEPTON_W 256
#define DESCRIP_MAX 44
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)
#define GRAYFADETIME (1 * TICKS_PER_SECOND)
#ifndef _MAX_FNAME
#define _MAX_FNAME 256
#endif
#ifndef _MAX_EXT
#define _MAX_EXT 256
#endif
typedef signed short CELL;
typedef unsigned short LEPTON;
typedef cnc_ulong COORD;
typedef enum GameType : char { GAME_NORMAL, GAME_LAN, GAME_INTERNET, GAME_MODEM, GAME_SKIRMISH, GAME_COUNT, GAME_FIRST=0 } GameType;
typedef enum DirType : char { DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W, DIR_NW, DIR_COUNT, DIR_FIRST=0 } DirType;
inline int Cell_X(CELL c){ return (int)(((unsigned short)c) & 0x7F); }
inline int Cell_Y(CELL c){ return (int)((((unsigned short)c) >> 7) & 0x7F); }
inline CELL XY_Cell(int x,int y){ return (CELL)(((unsigned short)(y&0x7F)<<7) | (unsigned short)(x&0x7F)); }
inline COORD Cell_Coord(CELL c){ return (COORD)c; }

typedef enum VQType {
	VQ_NONE=-1,
	VQ_AAGUN,
	VQ_MIG,
	VQ_SFROZEN,
	VQ_AIRFIELD,
	VQ_BATTLE,
	VQ_BMAP,
	VQ_BOMBRUN,
	VQ_DPTHCHRG,
	VQ_GRVESTNE,
	VQ_MONTPASS,
	VQ_MTNKFACT,
	VQ_CRONTEST,
	VQ_OILDRUM,
	VQ_ALLYEND,
	VQ_RADRRAID,
	VQ_SHIPYARD,
	VQ_SHORBOMB,
	VQ_SITDUCK,
	VQ_SLNTSRVC,
	VQ_SNOWBASE,
	VQ_EXECUTE,
	VQ_TITLE,				// Low res.
	VQ_NUKESTOK,
	VQ_V2ROCKET,
	VQ_SEARCH,
	VQ_BINOC,
	VQ_ELEVATOR,
	VQ_FROZEN,
	VQ_MCV,
	VQ_SHIPSINK,
	VQ_SOVMCV,
	VQ_TRINITY,
	VQ_ALLYMORF,
	VQ_APCESCPE,
	VQ_BRDGTILT,
	VQ_CRONFAIL,
	VQ_STRAFE,
	VQ_DESTROYR,
	VQ_DOUBLE,
	VQ_FLARE,
	VQ_SNSTRAFE,
	VQ_LANDING,
	VQ_ONTHPRWL,
	VQ_OVERRUN,
	VQ_SNOWBOMB,
	VQ_SOVCEMET,
	VQ_TAKE_OFF,
	VQ_TESLA,
	VQ_SOVIET8,
	VQ_SPOTTER,
	VQ_SCENE1,
	VQ_SCENE2,
	VQ_SCENE4,
	VQ_SOVFINAL,
	VQ_ASSESS,
	VQ_SOVIET10,
	VQ_DUD,
	VQ_MCV_LAND,
	VQ_MCVBRDGE,
	VQ_PERISCOP,
	VQ_SHORBOM1,
	VQ_SHORBOM2,
	VQ_SOVBATL,
	VQ_SOVTSTAR,
	VQ_AFTRMATH,
	VQ_SOVIET11,
	VQ_MASASSLT,
	VQ_REDINTRO,		// High res
	VQ_SOVIET1,
	VQ_SOVIET2,
	VQ_SOVIET3,
	VQ_SOVIET4,
	VQ_SOVIET5,
	VQ_SOVIET6,
	VQ_SOVIET7,
	VQ_INTRO_MOVIE,
	VQ_AVERTED,
	VQ_COUNTDWN,
	VQ_MOVINGIN,
	VQ_ALLIED10,
	VQ_ALLIED12,
	VQ_ALLIED5,
	VQ_ALLIED6,
	VQ_ALLIED8,
	VQ_TANYA1,
	VQ_TANYA2,
	VQ_ALLY10B,
	VQ_ALLY11,
	VQ_ALLY14,
	VQ_ALLY9,
	VQ_SPY,
	VQ_TOOFAR,
	VQ_SOVIET12,
	VQ_SOVIET13,
	VQ_SOVIET9,
	VQ_BEACHEAD,
	VQ_SOVIET14,
	VQ_SIZZLE,
	VQ_SIZZLE2,
	VQ_ANTEND,
	VQ_ANTINTRO,

	//2019/11/12 JAS - Added for Retaliation movies
	VQ_RETALIATION_ALLIED1,
	VQ_RETALIATION_ALLIED2,
	VQ_RETALIATION_ALLIED3,
	VQ_RETALIATION_ALLIED4,
	VQ_RETALIATION_ALLIED5,
	VQ_RETALIATION_ALLIED6,
	VQ_RETALIATION_ALLIED7,
	VQ_RETALIATION_ALLIED8,
	VQ_RETALIATION_ALLIED9,
	VQ_RETALIATION_ALLIED10,

	VQ_RETALIATION_SOVIET1,
	VQ_RETALIATION_SOVIET2,
	VQ_RETALIATION_SOVIET3,
	VQ_RETALIATION_SOVIET4,
	VQ_RETALIATION_SOVIET5,
	VQ_RETALIATION_SOVIET6,
	VQ_RETALIATION_SOVIET7,
	VQ_RETALIATION_SOVIET8,
	VQ_RETALIATION_SOVIET9,
	VQ_RETALIATION_SOVIET10,
	VQ_RETALIATION_WINA,
	VQ_RETALIATION_WINS,
	VQ_RETALIATION_ANTS,

	VQ_COUNT,
	VQ_FIRST=0
} VQType;

typedef enum DiffType : unsigned char {
	DIFF_EASY,
	DIFF_NORMAL,
	DIFF_HARD,

	DIFF_COUNT,
	DIFF_FIRST=0
} DiffType;

typedef enum ThemeType : char {
	THEME_QUIET=-3,
	THEME_PICK_ANOTHER=-2,
	THEME_NONE=-1,
	THEME_BIGF,
	THEME_CRUS,
	THEME_FAC1,
	THEME_FAC2,
	THEME_HELL,
	THEME_RUN1,
	THEME_SMSH,
	THEME_TREN,
	THEME_WORK,
	THEME_AWAIT,
	THEME_DENSE_R,
	THEME_FOGGER1A,
	THEME_MUD1A,
	THEME_RADIO2,
	THEME_ROLLOUT,
	THEME_SNAKE,
	THEME_TERMINAT,
	THEME_TWIN,
	THEME_VECTOR1A,

	THEME_MAP,
	THEME_SCORE,
	THEME_INTRO,
	THEME_CREDITS,

	THEME_2ND_HAND,
	THEME_ARAZOID,
	THEME_BACKSTAB,
	THEME_CHAOS2,
	THEME_SHUT_IT,
	THEME_TWINMIX1,
	THEME_UNDER3,
	THEME_VR2,

#ifdef FIXIT_CSII	//	checked - ajw 9/28/98
	THEME_BOG,
	THEME_FLOAT_V2,
	THEME_GLOOM,
	THEME_GRNDWIRE,
	THEME_RPT,
	THEME_SEARCH,
	THEME_TRACTION,
	THEME_WASTELND,
#endif

	THEME_COUNT,
	THEME_LAST=(int)THEME_COUNT-1,
	THEME_FIRST=0
} ThemeType;

typedef enum MissionType : char {
	MISSION_NONE=-1,

	MISSION_SLEEP,				// Do nothing whatsoever.
	MISSION_ATTACK,			// Attack nearest enemy.
	MISSION_MOVE,				// Guard location or unit.
	MISSION_QMOVE,				// A queue list movement mission.
	MISSION_RETREAT,			// Return home for R & R.
	MISSION_GUARD,				// Stay still.
	MISSION_STICKY,			// Stay still -- never recruit.
	MISSION_ENTER,				// Move into object cooperatively.
	MISSION_CAPTURE,			//	Move into in order to capture.
	MISSION_HARVEST,			// Hunt for and collect nearby Tiberium.
	MISSION_GUARD_AREA,		// Active guard of area.
	MISSION_RETURN,			// Head back to refinery.
	MISSION_STOP,				// Sit still.
	MISSION_AMBUSH,			// Wait until discovered.
	MISSION_HUNT,				// Active search and destroy.
	MISSION_UNLOAD,			// Search for and deliver cargo.
	MISSION_SABOTAGE,			//	Move into in order to destroy.
	MISSION_CONSTRUCTION,	// Building buildup operation.
	MISSION_DECONSTRUCTION,	// Building builddown operation.
	MISSION_REPAIR,			// Repair process mission.
	MISSION_RESCUE,
	MISSION_MISSILE,
	MISSION_HARMLESS,			// Sit around and don't appear like a threat.

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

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

typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,		//This is actually the red scheme used in the dialogs
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,

	PCOLOR_COUNT,
	PCOLOR_FIRST=0,
	PCOLOR_LAST=PCOLOR_COUNT-1
} PlayerColorType;

typedef enum ScenarioPlayerEnum : char
{
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_SPAIN,
	SCEN_PLAYER_GREECE,
	SCEN_PLAYER_USSR,
	SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

typedef enum ScenarioDirEnum : char
{
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST,
	SCEN_DIR_WEST,
	SCEN_DIR_COUNT,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarEnum : char
{
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A,
	SCEN_VAR_B,
	SCEN_VAR_C,
	SCEN_VAR_D,
	SCEN_VAR_COUNT,		// comes before the Lose value!
	SCEN_VAR_LOSE,
	SCEN_VAR_FIRST = 0
} ScenarioVarType;

typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,			// North
	FACING_NE,			// North-East
	FACING_E,			// East
	FACING_SE,			// South-East
	FACING_S,			// South
	FACING_SW,			// South-West
	FACING_W,			// West
	FACING_NW,			// North-West

	FACING_COUNT,			// Total of 8 directions (0..7).
	FACING_FIRST=0
} FacingType;

typedef enum WaypointEnum : unsigned char
{
	WAYPT_HOME = 98,				// Home-cell for this scenario
	WAYPT_REINF,					// cell where reinforcements arrive
	WAYPT_SPECIAL,					// Used by special airdrop reinforcements.
	WAYPT_COUNT
} WaypointType;


struct RemapControlType;
struct TriggerTypeClass;
struct TriggerClass;
struct CCFileClass;
struct HouseTypeClass;
struct PaletteClass;
/* ---- batch2 ---- */
#include <ctype.h>
#include <assert.h>
typedef int BOOL;
class ScenarioClass;
extern ScenarioClass Scen;
bool Read_Scenario(char * name);
bool Read_Scenario_INI(char * fname, bool fresh=false);
void Fill_In_Data(void);
void Clear_Scenario(void);
void Post_Load_Game(int load_multi);
bool Start_Scenario(char * name, bool briefing=true);
void Set_Scenario_Difficulty(int difficulty);
void Do_Win(void); void Do_Lose(void); void Do_Draw(void); void Do_Restart(void);
bool Restate_Mission(char const * name, int button1, int button2);
int BGMessageBox(char const * msg, int btn1, int btn2);
void Write_Scenario_INI(char * fname);
void Assign_Houses(void);
int Scan_Place_Object(struct ObjectClass * obj, CELL cell);
void Disect_Scenario_Name(char const * name, int & scenario, ScenarioPlayerType & player, ScenarioDirType & dir, ScenarioVarType & var);
extern int _build_tech[11];
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAX_PLAYERS 8
#define MAX_MULTI_GAMES 16
#define MPLAYER_NAME_MAX 12
#define TIMER_SECOND 60
#define TIMER_MINUTE (TIMER_SECOND*60)
#define FADE_PALETTE_FAST (TIMER_SECOND/8)
#define FADE_PALETTE_MEDIUM (TIMER_SECOND/4)
#define FADE_PALETTE_SLOW (TIMER_SECOND/2)
#define RESFACTOR 1
#define MZONEF_ALL 15
typedef enum UnitType : char { UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_MTANK2, UNIT_LTANK, UNIT_APC, UNIT_MINELAYER, UNIT_JEEP, UNIT_HARVESTER, UNIT_ARTY, UNIT_MRJ, UNIT_MGG, UNIT_MCV, UNIT_V2_LAUNCHER, UNIT_TRUCK, UNIT_COUNT, UNIT_FIRST=0 } UnitType;
typedef enum InfantryType : char { INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4, INFANTRY_E5, INFANTRY_E6, INFANTRY_COUNT, INFANTRY_FIRST=0 } InfantryType;
typedef enum StructType : char { STRUCT_NONE=-1, STRUCT_PILLBOX, STRUCT_COUNT, STRUCT_FIRST=0 } StructType;
typedef enum SpeedType : char { SPEED_NONE=-1, SPEED_FOOT, SPEED_TRACK, SPEED_WHEEL, SPEED_WINGED, SPEED_FLOAT, SPEED_COUNT, SPEED_FIRST=SPEED_FOOT } SpeedType;
typedef enum LandType : char { LAND_CLEAR, LAND_ROAD, LAND_WATER, LAND_ROCK, LAND_WALL, LAND_TIBERIUM, LAND_BEACH, LAND_RIVER, LAND_COUNT, LAND_NONE=-1, LAND_FIRST=0 } LandType;
typedef enum RTTIType : unsigned char { RTTI_NONE=0, RTTI_AIRCRAFT, RTTI_ANIM, RTTI_BUILDING, RTTI_BULLET, RTTI_INFANTRY, RTTI_UNIT, RTTI_VESSEL, RTTI_COUNT } RTTIType;
typedef enum TActionType : char { TACTION_NONE=-1, TACTION_ALLOWWIN, TACTION_LOSE, TACTION_SET_GLOBAL, TACTION_TEXT_TRIGGER, TACTION_COUNT, TACTION_FIRST=0 } TActionType;
typedef enum TMissionType : char { TMISSION_NONE=-1, TMISSION_SET_GLOBAL, TMISSION_COUNT, TMISSION_FIRST=0 } TMissionType;
typedef enum VoxType : char { VOX_NONE=-1, VOX_ACCOMPLISHED, VOX_FAIL, VOX_COUNT, VOX_FIRST=0 } VoxType;
typedef enum MouseType : char { MOUSE_NONE=-1, MOUSE_NORMAL, MOUSE_COUNT, MOUSE_FIRST=0 } MouseType;
typedef enum AttachType : char { ATTACH_NONE=-1, ATTACH_GENERAL, ATTACH_HOUSE, ATTACH_MAP, ATTACH_COUNT, ATTACH_FIRST=0 } AttachType;
typedef enum MPGameModeType : char { MULTI_NONE=-1, MULTI_AND, MULTI_LINKED, MULTI_ONLY, MULTI_COUNT, MULTI_FIRST=0 } MPGameModeType;
typedef enum KeyNumType : unsigned char { KN_NONE=0, KN_ESC=27, KN_RETURN=13, KN_LEFT=37, KN_RIGHT=39, KN_COUNT } KeyNumType;
#define TPF_CENTER 1
#define TPF_BUTTON 2
#define TPF_DROPSHADOW 4
#define TPF_VCR 8
#define TPF_6PT_GRAD 16
#define TPF_USE_GRAD_PAL 32
#define TXT_YES 1001
#define TXT_NO 1002
#define TXT_COMPUTER 1003
#define TXT_SCENARIO_WON 1004
#define TXT_SCENARIO_LOST 1005
#define TXT_RESTARTING 1006
#define TXT_TO_REPLAY 1007
struct INIClass {
  bool Load(void*){return false;} bool Load(void*, bool){return false;} bool Load(CCFileClass const&); bool Load(CCFileClass const&, bool); int Save(void*){return 0;}
  bool Clear(char const * = 0, char const * = 0){return true;}
  bool Is_Present(char const*, char const * = 0){return false;}
  int Get_Int(char const*, char const*, int d=0){return d;}
  bool Get_Bool(char const*, char const*, bool d=false){return d;}
  fixed Get_Fixed(char const*, char const*, fixed d){return d;}
  int Get_String(char const*, char const*, char const* d, char* b, int n){ if(b&&n>0){strncpy(b,d?d:"",n-1); b[n-1]=0;} return 0; }
  int Get_TextBlock(char const*, char*, int){return 0;}
  bool Put_Int(char const*, char const*, int, int=0){return true;}
  bool Put_Bool(char const*, char const*, bool){return true;}
  bool Put_Fixed(char const*, char const*, fixed){return true;}
  bool Put_String(char const*, char const*, char const*){return true;}
  bool Put_TextBlock(char const*, char const*){return true;}
};
struct CCINIClass : INIClass {
  bool Load(char const*){return false;} bool Load(CCFileClass const&); bool Load(CCFileClass const&, bool);
  HousesType Get_HousesType(char const*, char const*, HousesType d){return d;}
  VQType Get_VQType(char const*, char const*, VQType d){return d;}
  ThemeType Get_ThemeType(char const*, char const*, ThemeType d){return d;}
  bool Put_HousesType(char const*, char const*, HousesType){return true;}
  bool Put_VQType(char const*, char const*, VQType){return true;}
  bool Put_ThemeType(char const*, char const*, ThemeType){return true;}
};
extern CCINIClass RuleINI;
struct RulesClass {
  fixed ShroudRate; bool IsTGrowth; bool IsTSpread; int MaxPlayers; int CrateMinimum; int CrateMaximum; int MaxIQ; bool IsCompEasyBonus;
  RulesClass():ShroudRate(4),IsTGrowth(false),IsTSpread(false),MaxPlayers(8),CrateMinimum(0),CrateMaximum(0),MaxIQ(4),IsCompEasyBonus(false){}
  void General(CCINIClass&){} void Recharge(CCINIClass&){} void AI(CCINIClass&){}
  void Powerups(CCINIClass&){} void Land_Types(CCINIClass&){} void Themes(CCINIClass&){}
  void IQ(CCINIClass&){} void Objects(CCINIClass&){} void Difficulty(CCINIClass&){}
  void General(INIClass&){} void Recharge(INIClass&){} void AI(INIClass&){}
  void Powerups(INIClass&){} void Land_Types(INIClass&){} void Themes(INIClass&){}
  void IQ(INIClass&){} void Objects(INIClass&){} void Difficulty(INIClass&){}
};
extern RulesClass Rule;
struct GraphicBufferClass {
  GraphicBufferClass(){} GraphicBufferClass(int,int,void*){}
  void Clear(){} void Blit(GraphicBufferClass&){}
  int Get_Width(){return 0;} int Get_Height(){return 0;}
  unsigned char * Get_Data(){return nullptr;}
  void Set(int, int){} void Set(int, void(*)()){}
  void Print(char const*,int,int,int,int){}
  void Print(int,int,int,int,int,int){}
};
extern GraphicBufferClass VisiblePage, HidPage, SeenPage, SeenBuff, BlackPalette;
struct KeyboardClass { void Clear(){} bool Check(){return false;} int To_ASCII(KeyNumType){return 0;} };
extern KeyboardClass * Keyboard;
inline void Call_Back(){}
inline void Prog_End(char const* = nullptr, bool = false){}
inline bool Force_CD_Available(int){return true;}
inline bool Emergency_Exit(int = 0){return false;}
extern bool RunningAsDLL;
extern int GameActive, FontHeight, FontYSpacing, CountDownTimer, ScenarioCRC;
extern char * VQName[256];
inline int String_Pixel_Width(char const*){return 0;}
inline int Char_Pixel_Width(char){return 0;}
inline void GlyphX_Debug_Print(char const*){} inline void GlyphX_Debug_Print(CCFileClass&){}
inline void Format_Window_String(char*, int, int, int){} inline void Format_Window_String(char*){}
inline void Set_Font_Palette(){} inline void Set_Font_Palette(PaletteClass&){} inline void Set_Font_Palette(int){} inline void Set_Font_Palette(unsigned char*){}
inline char const * Map_Selection(){ return ""; }
inline void Load_Title_Screen(){}
inline void Load_Title_Screen(char const*, GraphicBufferClass*, unsigned char*){}
extern int NewINIFormat;
inline int Distance(int a,int b){return a>b?a-b:b-a;}
inline bool Is_Speaking(){return false;}
inline void Speak(VoxType){}
inline void Set_Logic_Page(){}
struct SurfacesRec { bool SurfacesRestored; SurfacesRec():SurfacesRestored(false){} };
extern SurfacesRec AllSurfaces;
struct ScoreRec { void Init(){} void Presentation(){ } };
extern ScoreRec Score;
struct BaseRec { void Init(){} void Read_INI(CCINIClass&){} };
extern BaseRec Base;
struct LogicRec { void Init(){} };
extern LogicRec Logic;
struct CurrentObjectRec { void Clear_All(){} };
extern CurrentObjectRec CurrentObject;
struct SpecialRec { bool IsTGrowth; bool IsTSpread; bool IsCaptureTheFlag; SpecialRec():IsTGrowth(false),IsTSpread(false),IsCaptureTheFlag(false){} };
extern SpecialRec Special;
extern bool Debug_Map;


/* ---- batch3 ---- */
inline int _stricmp(char const* a, char const* b){ return strcasecmp(a?a:"", b?b:""); }
#define TBLACK 0
#define TXT_MISSION 1008
#define TXT_WOL_DRAW 1009
struct ObjectClass { int CNC_UnlimboCalls; cnc_ulong CNC_LastUnlimboCoord; int What_Am_I(){ return 0; } bool Unlimbo(COORD c, DirType){ CNC_UnlimboCalls++; CNC_LastUnlimboCoord = c; return false; } static void Init(){} bool IsInLimbo; int Strength; ObjectClass():CNC_UnlimboCalls(0),CNC_LastUnlimboCoord(0),IsInLimbo(false),Strength(0){} };
struct TechnoClass : ObjectClass { void Set_Mission(MissionType){} void Set_Mission(){} };
struct HouseTypeClassRef { HousesType House; };
struct HouseClass {
  HousesType ActLike;
  int Credits;
  HouseTypeClassRef * Class;
  fixed CostBias;
  char IniName[32];
  HouseClass():ActLike(HOUSE_GREECE),Credits(0),Class(nullptr),CostBias(1),LastHandicap(-1),IsHuman(false),IsPlayerControl(false),Blockage(0),StartLocationOverride(0),Tiberium(0),FlagHome(0),IsActive(false),IsStarted(false),IQ(0),IsDefeated(false),Center(0){}
  int LastHandicap;
  void Assign_Handicap(DiffType d){ LastHandicap = (int)d; }
  int Available_Money(){ return Credits; }
  static HouseClass * As_Pointer(HousesType){ static HouseClass h; return &h; }
  bool IsHuman; bool IsPlayerControl; int Blockage; int StartLocationOverride; int Tiberium; int FlagHome;
  struct ControlRec { int TechLevel; int InitialCredits; ControlRec():TechLevel(0),InitialCredits(0){} } Control;
  static void Init(){}
  int Capacity; int FlagLocation;
  bool IsActive; bool IsStarted; int IQ; bool IsDefeated; COORD Center;
  static void Read_INI(CCINIClass&){}
  void Make_Ally(HouseClass*){} void Make_Ally(HousesType){}
  void Clobber_All(){}
  void Flag_Attach(ObjectClass*, bool){}
  void Init_Data(PlayerColorType, HousesType, int){}
  void Init_Data(PlayerColorType, HousesType){}
  void Update_Buildables(){}
  bool Is_Dead(){ return false; }
};
extern HouseClass * PlayerPtr;
template<class T> struct HeapStub {
  T items[2048]; int count; int length;
  HeapStub():count(0),length(2048){}
  int Count(){ return count; }
  int Length(){ return length; }
  T Ptr(int i){ return items[i]; }
  T operator[](int i){ return items[i]; }
  void Add(T* p){ if(count<2048) items[count++]=p; }
};
struct BuildingTypeClass { HousesType House; int Cost; StructType Type; bool IsCaptureable; BuildingTypeClass():House(HOUSE_GREECE),Cost(0),Type(STRUCT_PILLBOX),IsCaptureable(false){} static BuildingTypeClass & As_Reference(StructType){ static BuildingTypeClass b; return b; } };
struct BuildingClass : TechnoClass {
  BuildingTypeClass * Class; HousesType House;
  BuildingClass():Class(nullptr),House(HOUSE_GREECE){}
  void Update_Buildables(){}
  bool IsHuman; bool IsPlayerControl; int Blockage; int StartLocationOverride; int Tiberium; int FlagHome;
  struct ControlRec { int TechLevel; } Control;
  void Init_Data(PlayerColorType, HousesType, int){}
  void Init_Data(PlayerColorType, HousesType){}
  static void Init(){}
  static void Read_INI(CCINIClass&){}
  bool IsInLimbo; int Strength;
  void Attach_Trigger(struct TriggerClass*){}
  struct TriggerPtr { TriggerClass * P; bool Is_Valid(){return P!=nullptr;} TriggerClass * operator->(){return P;} } Trigger;
  int What_Am_I(){ return RTTI_BUILDING; }
  bool Unlimbo(COORD, DirType){ return false; }
};
struct HouseTypeClass;
struct CCFileClass;
struct UnitClass : TechnoClass { static void Read_INI(CCINIClass&){} UnitClass(){} UnitClass(UnitType, HouseClass*){} UnitClass(UnitType, HouseTypeClass*){} UnitClass(UnitType, int){} UnitClass(UnitType, HousesType){} static void Init(){} };
struct InfantryClass : TechnoClass { static void Read_INI(CCINIClass&){} InfantryType Type; InfantryClass():Type(INFANTRY_E1){} InfantryClass(InfantryType, HouseClass*){} InfantryClass(InfantryType, HouseTypeClass*){} InfantryClass(InfantryType, HousesType){} static void Init(){} };
struct VesselClass : TechnoClass { static void Init(){} static void Read_INI(CCINIClass&){} };
struct AircraftClass : TechnoClass { static void Init(){} static void Read_INI(CCINIClass&){} };
struct AnimClass { static void Init(){} }; struct BulletClass { static void Init(){} }; struct OverlayClass { static void Init(){} static void Read_INI(CCINIClass&){} }; struct SmudgeClass { static void Init(){} static void Read_INI(CCINIClass&){} }; struct TerrainClass { static void Init(){} static void Read_INI(CCINIClass&){} }; struct TemplateClass { static void Init(){} }; struct TeamClass { static void Init(){} };
struct FactoryClass { static void Init(){} };
struct GadgetClass { static void Set_Color_Scheme(RemapControlType*){} };
struct SystemTimerClass { int Get(){return 0;} };
struct InfantryTypeClass { bool IsCivilian; char GraphicName[8]; InfantryTypeClass():IsCivilian(false){ GraphicName[0]=0; } static InfantryTypeClass & As_Reference(InfantryType){ static InfantryTypeClass x; return x; } };
struct EventData { int Value; HousesType House; EventData():Value(0),House(HOUSE_GREECE){} };
struct TeamMissionRec { TMissionType Mission; EventData Data; TeamMissionRec():Mission(TMISSION_NONE){} };
struct TeamTypeClass { char * NamePtr; TeamMissionRec MissionList[16]; int MissionCount; TeamTypeClass():NamePtr(nullptr),MissionCount(0){} static TeamTypeClass * From_Name(char const*){ return nullptr; } static void Init(){} static void Read_INI(CCINIClass&){} };
struct WeaponTypeClass { int Burst; WeaponTypeClass():Burst(0){} static WeaponTypeClass * From_Name(char const*){ return nullptr; } static WeaponTypeClass * As_Pointer(WeaponTypeClass*){ return nullptr; } static WeaponTypeClass * As_Pointer(int){ return nullptr; } };

extern HeapStub<BuildingClass*> Buildings;
extern HeapStub<UnitClass*> Units;
extern HeapStub<InfantryClass*> Infantry;
extern HeapStub<VesselClass*> Vessels;
extern HeapStub<AircraftClass*> Aircraft;
extern HeapStub<HouseClass*> Houses;
extern HeapStub<TriggerTypeClass*> TriggerTypes;
extern HeapStub<InfantryTypeClass*> InfantryTypes;
struct TriggerListStub { void Add(TriggerClass*){} void Clear(){} };
extern TriggerListStub MapTriggers, LogicTriggers;
extern TriggerListStub HouseTriggers[32];
inline TriggerClass * Find_Or_Make(TriggerTypeClass*){ return nullptr; }
struct CarryoverClass {
  CarryoverClass(BuildingClass*){} CarryoverClass(UnitClass*){} CarryoverClass(InfantryClass*){} CarryoverClass(VesselClass*){}
  CarryoverClass * Get_Next(){ return nullptr; }
  void Remove(){}
  void Add_Tail(CarryoverClass&){}
  void * operator new(size_t n){ return malloc(n); }
  void Create(){}
};
extern CarryoverClass * Carryover;
struct PlayerRec { int Color; char Name[MPLAYER_NAME_MAX]; HousesType House; int ID; PlayerRec():Color(0),House(HOUSE_GREECE),ID(0){ Name[0]=0; } };
struct SessionPlayerPtr { PlayerRec Player; char Name[MPLAYER_NAME_MAX]; SessionPlayerPtr():Player(){ Player.Color=0; Name[0]=0; } };
struct SessionOptionsRec { int AIPlayers; int UnitCount; bool Goodies; int Credits; int BuiltBase; int Bases; SessionOptionsRec():AIPlayers(0),UnitCount(0),Goodies(false),Credits(0),BuiltBase(0),Bases(0){} };
struct MessagesRec { void Reset(){} };
struct SessionClass2 {
  GameType Type; bool Play; int GamesPlayed; int CurGame; char GameName[MPLAYER_NAME_MAX];
  bool ScenarioIsOfficial; int MaxPlayers; int NumPlayers;
  HeapStub<SessionPlayerPtr*> Players; SessionOptionsRec Options; MessagesRec Messages;
  SessionClass2():Type(GAME_NORMAL),Play(false),GamesPlayed(0),CurGame(0),ScenarioIsOfficial(false),MaxPlayers(0),NumPlayers(0){ GameName[0]=0; }
};

typedef SessionClass2 SessionClassReal;


/* ---- batch4 ---- */
struct TextButtonClass {
  TextButtonClass(){} int X; int Width;
  TextButtonClass(int, char const*, int, int, int){} TextButtonClass(int, char const*, int, int, int, int){} TextButtonClass(int, char const*, int, int, int, int, int){} TextButtonClass(int, char const*, int, int, int, int, int, int){}
  void Add(TextButtonClass&){} void Draw_All(){} KeyNumType Input(){return KN_NONE;}
  void Turn_On(){} void Turn_Off(){} void Flag_To_Redraw(){}
  bool Is_Disabled(){ return false; }
};
inline void Fancy_Text_Print(int,int,int,RemapControlType*,int,int){}
inline void Fancy_Text_Print(char const*,int,int,RemapControlType*,int,int){}
inline HousesType operator++(HousesType & h, int){ HousesType o=h; h=(HousesType)(((int)h)+1); return o; }
inline HousesType operator++(HousesType & h){ h=(HousesType)(((int)h)+1); return h; }
struct FrameTimerClass { int Value; FrameTimerClass():Value(0){} FrameTimerClass(int v):Value(v){} };
template<class T> struct TTimerClass {
  int Value; TTimerClass():Value(0){} TTimerClass(int v):Value(v){}
  TTimerClass & operator=(int v){ Value=v; return *this; }
  operator int() const { return Value; }
  bool operator==(int v) const { return Value==v; }
  bool operator!=(int v) const { return Value!=v; }
};
template<class T> struct CDTimerClass {
  int Value; int Duration;
  CDTimerClass():Value(0),Duration(0){} CDTimerClass(int v):Value(v),Duration(0){}
  CDTimerClass & operator=(int v){ Value=v; return *this; }
  operator int() const { return Value; }
  bool operator==(int v) const { return Value==v; }
  bool operator!=(int v) const { return Value!=v; }
  void Set(int d){ Duration=d; Value=d; }
  void Reset(){ Value=Duration; }
  bool Is_Expired(){ return Value==0; }
  void Start(){ Value=Duration; }
  void Stop(){ Value=0; }
};
struct RandomClass { cnc_ulong Seed; RandomClass():Seed(0){} };
struct PaletteClass { void Set(){} void Set(int, void(*)()){} unsigned char * Get_Data(){return nullptr;} };
struct RemapControlType { unsigned char R,G,B; };
struct OptionsClass {
  fixed Get_Saturation(){ return fixed(1,1); }
  fixed Get_Brightness(){ return fixed(1,1); }
  fixed Get_Tint(){ return fixed(0,1); }
  fixed Get_Contrast(){ return fixed(1,1); }
  void Adjust_Palette(PaletteClass&, PaletteClass&, fixed, fixed, fixed, fixed){}
  void Set(){}
  int Normalize_Volume(int v){ return v; } int Normalize_Volume(fixed){ return 0; }
};
struct ThemeClass { void Stop(){} void Queue_Song(ThemeType){} bool Is_Playing(){return false;} };
struct CellClass { TechnoClass * Cell_Techno(){ return nullptr; } bool IsVisible; bool IsMapped; int IsWaypoint; CellClass():IsVisible(false),IsMapped(false),IsWaypoint(0){} void Override_Land_Type(LandType){} };
struct SidebarClass { void Refresh(){ } void Add_Building(){ } void Activate(int){} };
struct MapClass : SidebarClass {
  int MapCellX, MapCellY, MapCellWidth, MapCellHeight;
  int TacPixelX; int TacLeptonWidth;
  CellClass cells[65536];
  MapClass():MapCellX(0),MapCellY(0),MapCellWidth(128),MapCellHeight(128){}
  bool In_Radar(CELL){ return true; }
  void Render(){}
  void Set_Default_Mouse(MouseType){}
  void Set_View_Dimensions(int,int,int,int){}
  void Flag_To_Redraw(bool=true){}
  void Zone_Reset(int=0){}
  int Intact_Bridge_Count(){ return 0; }
  int Overpass(){ return 0; }
  void Read_INI(CCINIClass&){}
  void Read_Binary(CCFileClass&, int*){} void Read_Binary(void*, int*){}
  void Write_INI(CCINIClass&){}
  void Place_Random_Crate(){}
  CELL Nearby_Location(CELL, int, int, SpeedType, int){} CELL Nearby_Location(CELL, SpeedType){ return 0; }
  void Init_Clear(){}
  void Set_Tactical_Position(COORD){}
  void All_To_Look(HouseClass*, bool){}
  CellClass & operator[](CELL c){ return cells[(unsigned short)c]; }
};
struct HouseTypeClass {
  char Prefix; fixed ArmorBias; fixed ROFBias;
  HouseTypeClass(char p=0):Prefix(p),ArmorBias(1),ROFBias(1){}
  static HouseTypeClass & As_Reference(HousesType h){
    static HouseTypeClass tbl[32];
    if(!tbl[0].Prefix){ tbl[(int)HOUSE_SPAIN+1].Prefix='S'; tbl[(int)HOUSE_GREECE+1].Prefix='G'; tbl[(int)HOUSE_USSR+1].Prefix='U'; tbl[(int)HOUSE_JP+1].Prefix='J'; tbl[(int)HOUSE_MULTI1+1].Prefix='M'; }
    return tbl[(int)h+1];
  }
};
struct CCFileClass { CCFileClass(char const*){} CCFileClass(){} bool Is_Available(){ return false; } };
inline bool CCINIClass::Load(CCFileClass const&){ return false; }
inline bool INIClass::Load(CCFileClass const&){ return false; }
inline bool INIClass::Load(CCFileClass const&, bool){ return false; }
inline bool CCINIClass::Load(CCFileClass const&, bool){ return false; }
extern SidebarClass Sidebar;

typedef enum TEventType : char { TEVENT_NONE=-1, TEVENT_GLOBAL_SET, TEVENT_GLOBAL_CLEAR, TEVENT_ALL_DESTROYED, TEVENT_DESTROYED, TEVENT_COUNT, TEVENT_FIRST=0 } TEventType;
typedef TEventType TriggerEventType;
/* trigger structs */
struct TriggerEventClass {
  TEventType Event; EventData Data;
  TriggerEventClass():Event(TEVENT_NONE){}
  void Reset(TriggerEventClass &){}
  void Reset(){}
};
struct TriggerActionClass { TActionType Action; EventData Data; struct TriggerRec { void Set_Raw(int){} TriggerRec & operator=(TriggerTypeClass*){ return *this; } } Trigger; TriggerActionClass():Action(TACTION_NONE){} };
struct TriggerTypeClass {
  TriggerEventClass Event1, Event2; TriggerActionClass Action1, Action2;
  HousesType House; bool IsPersistant; MPGameModeType ActionControl; MPGameModeType EventControl;
  TriggerTypeClass():House(HOUSE_GREECE),IsPersistant(false),ActionControl(MULTI_AND),EventControl(MULTI_AND){}
  enum { VOLATILE = 0 };
  static void Read_INI(CCINIClass&){}
  int Attaches_To(){ return ATTACH_GENERAL; }
  static void Init(){}
  static TriggerTypeClass * From_Name(char const*){ return nullptr; }
};
struct TriggerClass { TriggerTypeClass * Class; TriggerEventClass Event1, Event2; TriggerClass():Class(nullptr){} static void Init(){} };
struct TriggerHeap {
  TriggerClass * items[1024]; int count;
  TriggerHeap():count(0){}
  int Count(){ return count; }
  TriggerClass * Ptr(int i){ return items[i]; }
  void Add(TriggerClass*){}
  void Clear(){}
};
extern TriggerHeap Triggers;
extern PaletteClass OriginalPalette, GamePalette;
extern OptionsClass Options;
extern ThemeClass Theme;
extern SessionClass2 Session;
extern MapClass Map;
extern RemapControlType ColorRemaps[32];
inline FacingType operator++(FacingType & f, int){ FacingType o=f; f=(FacingType)(((int)f)+1); return o; }


/* ---- v1 helpers restored ---- */
inline void Hide_Mouse(){}
inline void Show_Mouse(){}
inline bool Get_Mouse_State(){ return false; }
inline void Play_Movie(VQType){}
inline void Play_Movie(VQType, ThemeType){}
inline int Random_Pick(int lo,int hi){ (void)hi; return lo; }
inline FacingType Random_Pick(FacingType lo, FacingType){ return lo; }
inline ScenarioVarType operator++(ScenarioVarType & n, int){ ScenarioVarType o=n; n=(ScenarioVarType)(((int)n)+1); return o; }
inline bool Percent_Chance(int){ return false; }
char * Text_String(int);
extern int RequiredCD, IsTanyaDead, SaveTanya, ScenarioInit;
extern bool SpawnedFromWChatStub;
#define TXT_OK 0
#define TXT_NONE -1
#define TXT_ACCOMPLISHED 0
/* ---- batch5 ---- */
inline int Lepton_To_Pixel(int v){ return v; }
inline void Multi_Score_Presentation(){}
inline WeaponTypeClass * Weapon_From_Name(char const*){ return nullptr; }
struct MFCD { static const void * Retrieve(char const*){ return nullptr; } };
struct WWMessageBox { bool Process(int,int,int){ return false; } bool Process(int,int){ return false; } };
inline void Set_Logic_Page(GraphicBufferClass &){}
inline void Play_Sample(void const*, int, int){}
extern char _ShapeBuffer[2048];
extern int BuildLevel;

#endif
