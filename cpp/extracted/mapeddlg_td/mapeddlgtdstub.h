#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for TIBERIANDAWN/MAPEDDLG.CPP (cnc_mapeddlg_td): the
// reached slice of the scenario-dialog machinery -- MouseClass
// scenario state, HouseClass/TriggerClass/TeamTypeClass tables,
// gadget and dialog recorders with a scripted Input() queue, the
// LogicPage drawing recorders, and a scripted MASTER.INI buffer
// with a mini profile-string parser. The unit body sits under
// #ifdef SCENARIO_EDITOR, which the shipped build never defines
// (measured 0 own live lines with --defines shipped); this stub
// defines it (the cnc_mcimovie precedent) so the shipped body
// translates. mapeddlgtdstub.cpp is translated with the unit;
// lib.rs mirrors the record accessors.
#ifndef MAPEDDLGTDSTUB_H
#define MAPEDDLGTDSTUB_H

#define SCENARIO_EDITOR 1

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef cnc_long COORDINATE;
typedef signed short LEPTON;
typedef int CELL;
typedef int KeyNumType;

#define MAP_CELL_W 96
#define MAP_CELL_H 96
#define MAP_CELL_TOTAL 256
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define WAYPT_HOME 26
#define WAYPT_REINF 27
#define WAYPT_COUNT 28
#define TEMPLATE_NONE -1
#define TRIGGER_MAX 60
#define TXT_NONE 0
#define TXT_OK 100
#define TXT_CANCEL 101
#define TXT_UP 102
#define TXT_DOWN 103
#define TXT_LEFT 104
#define TXT_RIGHT 105
#define TXT_YES 106
#define TXT_NO 107
#define TBLACK 0
#define BLACK 0
#define WHITE 15
#define BLUE 12
#define RED 11
#define YELLOW 13
#define PURPLE 14
#define GREY 8
#define LTGREY 7
#define BROWN 6
#define DKGREEN 9
#define CC_GREEN_SHADOW 5
#define TPF_CENTER 0x0001
#define TPF_RIGHT 0x0002
#define TPF_6POINT 0x0004
#define TPF_6PT_GRAD 0x0008
#define TPF_USE_GRAD_PAL 0x0010
#define TPF_NOSHADOW 0x0020
#define TPF_DROPSHADOW 0x0040

#define KN_BUTTON 0x8000
#define KN_ESC 0x1B
#define KN_RETURN 0x0D
#define KN_LMOUSE 0x0201
#define KN_RMOUSE 0x0202
#define KN_RLSE_BIT 0x4000

inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0xFF) | ((y & 0xFF) << 8)); }
inline int Cell_X(CELL cell) { return cell & 0xFF; }
inline int Cell_Y(CELL cell) { return (cell >> 8) & 0xFF; }
inline LEPTON Coord_X(COORDINATE coord) { return (LEPTON)(short)(coord & 0xFFFF); }
inline LEPTON Coord_Y(COORDINATE coord) { return (LEPTON)(short)((coord >> 16) & 0xFFFF); }
inline int Coord_XCell(COORDINATE coord) { return (int)(unsigned char)(Coord_X(coord) >> 8); }
inline int Coord_YCell(COORDINATE coord) { return (int)(unsigned char)(Coord_Y(coord) >> 8); }
inline CELL Coord_Cell(COORDINATE coord) { return XY_Cell(Coord_XCell(coord), Coord_YCell(coord)); }
inline COORDINATE XY_Coord(LEPTON x, LEPTON y) { return (COORDINATE)(((cnc_long)(unsigned short)y << 16) | (unsigned short)x); }
inline COORDINATE Cell_Coord(CELL cell) { return XY_Coord((LEPTON)((Cell_X(cell) << 8) + 128), (LEPTON)((Cell_Y(cell) << 8) + 128)); }

typedef int HousesType;
enum {
	HOUSE_NONE = -1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST = HOUSE_GOOD
};

typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1, SCEN_PLAYER_GDI, SCEN_PLAYER_NOD, SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER, SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

typedef enum ScenarioDirType : char {
	SCEN_DIR_NONE = -1, SCEN_DIR_EAST, SCEN_DIR_WEST, SCEN_DIR_COUNT,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarType : char {
	SCEN_VAR_NONE = -1, SCEN_VAR_A, SCEN_VAR_B, SCEN_VAR_C, SCEN_VAR_D,
	SCEN_VAR_COUNT, SCEN_VAR_LOSE, SCEN_VAR_FIRST = 0
} ScenarioVarType;

typedef int TheaterType;
enum {
	THEATER_NONE = -1, THEATER_TEMPERATE, THEATER_WINTER, THEATER_DESERT,
	THEATER_JUNGLE, THEATER_COUNT, THEATER_FIRST = THEATER_TEMPERATE
};
extern TheaterType Theater;

typedef int SourceType;
enum {
	SOURCE_NONE = -1, SOURCE_NORTH, SOURCE_EAST, SOURCE_SOUTH, SOURCE_WEST,
	SOURCE_AIR, SOURCE_COUNT, SOURCE_FIRST = SOURCE_NORTH
};

typedef int EventType;
enum {
	EVENT_NONE = -1, EVENT_FIRST = 0, EVENT_CREDITS, EVENT_TIME,
	EVENT_UNUSED, EVENT_COUNT
};

enum LandTypeEnum {
	LAND_CLEAR = 0, LAND_WATER, LAND_TIBERIUM, LAND_ROCK,
	LAND_WALL, LAND_BEACH, LAND_ROUGH, LAND_RIVER, LAND_COUNT
};
struct GroundInfo {
	int Color;
	GroundInfo(void) : Color(0) {}
};
extern GroundInfo Ground[LAND_COUNT];
extern int BuildLevel;
extern int MPlayerLocalID;
extern int MPlayerCount;
int Build_MPlayerID(int count, HousesType house);

class HouseTypeClass {
	public:
		char IniName[32];
		char Suffix[16];
		int Color;
		HousesType House;
		HouseTypeClass(void) : Color(0), House(HOUSE_NONE) { IniName[0] = '\0'; Suffix[0] = '\0'; }
		static HouseTypeClass const &As_Reference(HousesType house);
		static HousesType From_Name(char const *name);
};

class HouseClass {
	public:
		int Idx;
		HouseTypeClass const *Class;
		bool IsHuman;
		cnc_long Credits;
		SourceType Edge;
		HouseClass(void) : Idx(0), Class(0), IsHuman(false), Credits(0), Edge(SOURCE_NONE) {}
		HouseClass(HousesType house);
		static HouseClass *As_Pointer(HousesType house);
};
extern HouseClass *PlayerPtr;

class TeamTypeClass {
	public:
		int Idx;
		char IniName[9];
		TeamTypeClass(void) : Idx(0) { IniName[0] = '\0'; }
		void Fill_In(char *name, char *entry);
		static char const *INI_Name(void) { return "TeamTypes"; }
};

class TriggerClass {
	public:
		enum ActionType : char {
			ACTION_NONE = -1, ACTION_FIRST = 0, ACTION_1, ACTION_2,
			ACTION_3, ACTION_4, ACTION_COUNT
		};
		enum PersistantType : char {
			VOLATILE = 0, SEMIPERSISTANT, PERSISTANT
		};
		int Idx;
		char IniName[32];
		EventType Event;
		ActionType Action;
		cnc_long Data;
		HousesType House;
		TeamTypeClass *Team;
		PersistantType IsPersistant;
		TriggerClass(void);
		static void *operator new(size_t size) throw();
		static void operator delete(void *ptr);
		char const *Get_Name(void) const { return IniName; }
		void Set_Name(char const *name);
		void Remove(void);
		void Fill_In(char *name, char *entry);
		static char const *Name_From_Event(EventType event);
		static char const *Name_From_Action(ActionType action);
		static EventType Event_From_Name(char const *name);
		static bool Event_Need_Data(EventType event);
		static bool Event_Need_House(EventType event);
		static bool Event_Need_Object(EventType event);
		static bool Action_Need_Team(ActionType action);
		static char const *INI_Name(void) { return "Triggers"; }
};

class TriggersClass {
	public:
		int Count_;
		TriggerClass *Items[16];
		TriggersClass(void) : Count_(0) {}
		int Count(void) { return Count_; }
		TriggerClass *Ptr(int index) { return Items[index]; }
};
extern TriggersClass Triggers;

template<class T>
class DynamicVectorClass {
	public:
		T Items[16];
		int Count_;
		DynamicVectorClass(void) : Count_(0) {}
		void Add(T item) { if (Count_ < 16) Items[Count_++] = item; }
		void Clear(void);
		int Count(void) { return Count_; }
};

extern DynamicVectorClass<TriggerClass *> HouseTriggers[16];

class RemapControlType {
	public:
		int Shadow;
		int Color;
		RemapControlType(void) : Shadow(0), Color(0) {}
};
#define CC_GREEN 21
#define CC_TAN 22

class ObjectClass {
	public:
		int Idx;
		HousesType OwnerHouse;
		ObjectClass(void) : Idx(0), OwnerHouse(HOUSE_NONE) {}
		HousesType Owner(void) const { return OwnerHouse; }
};

class TerrainTypeClass {
	public:
		unsigned char Theater;
		TerrainTypeClass(void) : Theater(0) {}
		static void Init(TheaterType theater);
};
class TerrainClass {
	public:
		int Idx;
		TerrainTypeClass *Class;
		TerrainClass(void) : Idx(0), Class(0) {}
		static void operator delete(void *ptr);
};
class TemplateTypeClass {
	public:
		unsigned char Theater;
		TemplateTypeClass(void) : Theater(0) {}
		static TemplateTypeClass const &As_Reference(int id);
		static void Init(TheaterType theater);
};
class OverlayTypeClass { public: static void Init(TheaterType theater); };
class UnitTypeClass { public: static void Init(TheaterType theater); };
class InfantryTypeClass { public: static void Init(TheaterType theater); };
class BuildingTypeClass { public: static void Init(TheaterType theater); };
class BulletTypeClass { public: static void Init(TheaterType theater); };
class AnimTypeClass { public: static void Init(TheaterType theater); };
class AircraftTypeClass { public: static void Init(TheaterType theater); };
class SmudgeTypeClass { public: static void Init(TheaterType theater); };
void Init_Theater(TheaterType theater);

class CellClass {
	public:
		int TType;
		int TIcon;
		int IsWaypoint;
		int LandTypeVal;
		ObjectClass *Occupier;
		TerrainClass *Terrain;
		CellClass(void) : TType(TEMPLATE_NONE), TIcon(0), IsWaypoint(0), LandTypeVal(0), Occupier(0), Terrain(0) {}
		ObjectClass *Cell_Occupier(void) { return Occupier; }
		int Land_Type(void) { return LandTypeVal; }
		TerrainClass *Cell_Terrain(void) { return Terrain; }
};
extern CellClass CellTable[MAP_CELL_TOTAL];

class CCFileClass {
	public:
		char NameBuf[64];
		CCFileClass(void) { NameBuf[0] = '\0'; }
		char const *Set_Name(char const *name);
		bool Is_Available(void);
		int Read(void *buffer, int size);
		void Close(void);
};

struct SurfacesType {
	bool SurfacesRestored;
};
extern SurfacesType AllSurfaces;

int WWGetPrivateProfileString(char const *section, char const *key, char const *def,
	char *out, int size, char const *inibuf);

struct TDFileTag { int Dummy; };
typedef struct TDFileTag TDFile;
FILE *td_fopen(char const *name, char const *mode);
int td_fclose(FILE *fp);
#define fopen td_fopen
#define fclose td_fclose

class GadgetClass {
	public:
		int Id;
		int OnOff;
		GadgetClass(void) : Id(0), OnOff(0) {}
		void Turn_On(void);
		void Turn_Off(void);
		void Zap(void);
		void Flag_To_Redraw(void) {}
		void Flag_List_To_Redraw(void);
		void Draw_Me(bool forced) { (void)forced; }
		void Draw_All(void);
		KeyNumType Input(void);
		void Add_Tail(GadgetClass &gadget);
};

class ControlClass : public GadgetClass {
	public:
		int X;
		int Y;
		int Width;
		int Height;
		ControlClass(void) : X(0), Y(0), Width(0), Height(0) {}
};

class TextButtonClass : public ControlClass {
	public:
		int ButtonId;
		int TextId;
		long long TextHash;
		TextButtonClass(int id, int text, int flags, int x, int y, int w, int h);
		TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h);
};

class EditClass : public ControlClass {
	public:
		enum EditType {
			ALPHANUMERIC = 0,
			NUMERIC = 1
		};
		int ButtonId;
		int Kind;
		char *Buf;
		EditClass(int id, char *buf, int len, int flags, int x, int y, int w, int h, int kind);
		void Set_Text(char const *text, int maxlen);
		char const *Get_Text(void);
};

class ListClass : public ControlClass {
	public:
		char const *Items[64];
		int Count_;
		int SelectedIndex;
		int Tabs[4];
		ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(char const *item);
		void Remove_Item(char const *item);
		char const *Get_Item(int index);
		int Count(void) { return Count_; }
		int Current_Index(void);
		void Set_Selected_Index(int index);
		void Set_Tabs(int *tabs);
};

class CheckListClass : public ControlClass {
	public:
		char const *Items[32];
		int Count_;
		int SelectedIndex;
		int CheckedMask;
	int CheckedMaskOverride;
		int Tabs[4];
		CheckListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(char const *item);
		void Remove_Item(char const *item);
		char const *Get_Item(int index);
		int Count(void) { return Count_; }
		void Check_Item(int index, bool check);
		bool Is_Checked(int index);
		void Set_Selected_Index(int index);
		void Set_Tabs(int *tabs);
};

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass HiddenPage;

class GraphicViewPortClass {
	public:
		bool Lock(void);
		void Unlock(void);
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
		void Draw_Rect(int x1, int y1, int x2, int y2, int color);
		void Put_Pixel(int x, int y, int color);
		void Draw_Line(int x1, int y1, int x2, int y2, int color);
};
extern GraphicViewPortClass *LogicPage;
extern void *SeenBuff;

class KeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
		KeyboardClass(void) : MouseQX(0), MouseQY(0) {}
};
extern KeyboardClass *_Kbd;

class MapClass {
	public:
		CellClass &operator[](CELL cell);
};

class MouseClass : public MapClass {
	public:
		COORDINATE TacticalCoord;
		int Scenario;
		ScenarioPlayerType ScenPlayer;
		ScenarioDirType ScenDir;
		ScenarioVarType ScenVar;
		char ScenarioName[64];
		CELL Waypoint[WAYPT_COUNT];
		MouseClass(void)
			: TacticalCoord(0), Scenario(0), ScenPlayer(SCEN_PLAYER_GDI),
			  ScenDir(SCEN_DIR_WEST), ScenVar(SCEN_VAR_A)
		{
			ScenarioName[0] = '\0';
			for (int i = 0; i < WAYPT_COUNT; i++) Waypoint[i] = -1;
		}
		void Render(void);
		void Set_Tactical_Position(COORDINATE coord);
};

class MapEditClass : public MouseClass {
	public:
		int Changed;
		TriggerClass *CurTrigger;
		TeamTypeClass *CurTeam;
		HousesType LastHouse;
		MapEditClass(void) : Changed(0), CurTrigger(0), CurTeam(0), LastHouse(HOUSE_GOOD) {}
		int New_Scenario(void);
		int Load_Scenario(void);
		int Save_Scenario(void);
		int Pick_Scenario(char const *caption, int *scen_nump, ScenarioPlayerType *playerp, ScenarioDirType *dirp, ScenarioVarType *varp, int multi);
		int Size_Map(int x, int y, int w, int h);
		int Scenario_Dialog(void);
		void Handle_Triggers(void);
		int Select_Trigger(void);
		int Edit_Trigger(void);
		int Import_Triggers(void);
		int Import_Teams(void);
		void Handle_Teams(char const *caption);
		void Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id);
};

extern int ScenarioInit;
extern int MapCellX;
extern int MapCellY;
extern int MapCellWidth;
extern int MapCellHeight;

class BaseClass {
	public:
		HousesType House;
		BaseClass(void) : House(HOUSE_NONE) {}
};
extern BaseClass Base;

class PaletteClass {
	public:
		int Dummy;
		PaletteClass(void) : Dummy(0) {}
};
extern PaletteClass GamePalette;
void Set_Palette(PaletteClass &palette);

int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void *Set_Logic_Page(void *page);
void Fancy_Text_Print(char const *text, int x, int y, int fore, int back, int flags);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
void Flag_To_Redraw(bool redraw);
void Flag_Cell(CELL cell);
void Clear_Scenario(void);
void Init_Clear(void);
void Fill_In_Data(void);
int Read_Scenario_Ini(char const *name);
void Write_Scenario_Ini(char const *name);
void Set_Scenario_Name(char *buffer, int scen_num, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);
void const *Hires_Retrieve(char const *filename);

class CCMessageBoxClass {
	public:
		void Process(char const *message);
		int Process(char const *message, int yes, int no);
};
CCMessageBoxClass &CCMessageBox(void);

struct MapeddlgTdStubRecord {
	int NewTriggerFails;
	int NewCalls;
	int DeleteCalls;
	int RemoveTriggerCalls;
	int EditTriggerResultUnused;
	int FillInCalls;
	long long LastFillInNameHash;
	int FillInHouse;
	int FillInEvent;
	int FillInAction;
	int NameFromEventCalls;
	int NameFromActionCalls;
	int EventFromNameCalls;
	int EventNeedDataMask;
	int EventNeedHouseMask;
	int EventNeedObjectMask;
	int ActionNeedTeamMask;
	int HouseTriggersAddCalls;
	int DynVecAddCalls;
	int DynVecClearCalls;
	int MessageBoxCalls;
	int MessageBoxResult;
	char LastMessage[128];
	int HouseCtorCalls;
	int LastHouseCtorIdx;
	int HouseAsPointerCalls;
	int LastHouseArg;
	int ClearScenarioCalls;
	int InitClearCalls;
	int FillInDataCalls;
	int ReadIniCalls;
	int ReadIniResult;
	long long LastReadIniHash;
	int WriteIniCalls;
	long long LastWriteIniHash;
	int SetScenarioNameCalls;
	int LastSetScenNum;
	int LastSetScenPlayer;
	int LastSetScenDir;
	int LastSetScenVar;
	int InitTheaterCalls;
	int LastInitTheater;
	int TypeInitCalls;
	int TerrainDeleteCalls;
	int LastDeletedTerrainIdx;
	int TemplateAsRefCalls;
	int LockCalls;
	int UnlockCalls;
	int DrawRectCalls;
	int LastRectX1;
	int LastRectY1;
	int LastRectX2;
	int LastRectY2;
	int LastRectColor;
	int FillRectCalls;
	int LastFillX1;
	int LastFillY1;
	int LastFillX2;
	int LastFillY2;
	int LastFillColor;
	int PutPixelCalls;
	int LastPutPixelX;
	int LastPutPixelY;
	int LastPutPixelColor;
	int DrawLineCalls;
	int DialogBoxCalls;
	int LastBoxX;
	int LastBoxY;
	int LastBoxW;
	int LastBoxH;
	int DrawCaptionCalls;
	int LastCaptionText;
	int FancyCalls;
	long long LastFancyTextHash;
	int LastFancyX;
	int LastFancyY;
	int LastFancyFore;
	int LastFancyBack;
	int LastFancyFlags;
	int SetLogicPageCalls;
	int HidClearCalls;
	int FlagRedrawCalls;
	int FlagCellCalls;
	int LastFlagCell;
	int RenderCalls;
	int CallBackCalls;
	int HideMouseCalls;
	int ShowMouseCalls;
	int InputSeq[32];
	int InputSeqLen;
	int InputPos;
	int InputCalls;
	int TextButtonCtorCalls;
	int EditCtorCalls;
	int ListCtorCalls;
	int CheckListCtorCalls;
	int AddTailCalls;
	int AddItemCalls;
	long long LastAddItemHash;
	int RemoveItemCalls;
	int GetItemCalls;
	int CheckItemCalls;
	int IsCheckedCalls;
	int CheckedMask;
	int CheckedMaskOverride;
	int SetTabsCalls;
	int LastTabs[4];
	int ZapCalls;
	int DrawAllCalls;
	int FlagListRedrawCalls;
	int TurnOnCalls;
	int TurnOffCalls;
	int SetSelectedIndexCalls;
	int LastSelectedIndex;
	int ListIndexOverride;
	int SetTextCalls;
	int GetTextCalls;
	int SetHouseButtonsCalls;
	int LastHouseButtonsHouse;
	int LastHouseButtonsBase;
	int HandleTeamsCalls;
	int FileAvailableResult;
	int FileReadCalls;
	int FileCloseCalls;
	long long LastFileNameHash;
	int IniGetStringCalls;
	int FopenCalls;
	int FopenResult;
	int FcloseCalls;
	int BuildMPlayerIDCalls;
	int LastBuildMPlayerArg;
	int BuildMPlayerIDResult;
	int SetPaletteCalls;
	int SetTacticalCalls;
	long long LastTacticalCoord;
	int SurfacesSet;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapeddlgTdStubRecord *CNC_MAPEDDLG_TD_Record_Get(void);
void CNC_MAPEDDLG_TD_Record_Reset(void);
void CNC_MAPEDDLG_TD_NewTriggerFails_Set(int value);
void CNC_MAPEDDLG_TD_FillIn_Set(int house, int event, int action);
void CNC_MAPEDDLG_TD_NeedMask_Set(int which, int mask);
void CNC_MAPEDDLG_TD_Input_Set(int index, int keynum);
void CNC_MAPEDDLG_TD_Input_Clear(void);
void CNC_MAPEDDLG_TD_Mouse_Set(int x, int y);
void CNC_MAPEDDLG_TD_MessageBox_Set(int result);
void CNC_MAPEDDLG_TD_ReadIni_Set(int result);
void CNC_MAPEDDLG_TD_ListIndex_Set(int value);
void CNC_MAPEDDLG_TD_Scen_Set(int field, long long value);
void CNC_MAPEDDLG_TD_ScenName_Set(char const *name);
void CNC_MAPEDDLG_TD_House_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_TD_HouseName_Set(int idx, char const *name);
void CNC_MAPEDDLG_TD_Trigger_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_TD_TriggerName_Set(int idx, char const *name);
void CNC_MAPEDDLG_TD_Cell_Set(int cell, int field, long long value);
void CNC_MAPEDDLG_TD_Object_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_TD_Terrain_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_TD_Template_Set(int idx, int theater_mask);
void CNC_MAPEDDLG_TD_FileAvailable_Set(int result);
void CNC_MAPEDDLG_TD_Fopen_Set(int result);
void CNC_MAPEDDLG_TD_Ini_Set(char const *text);
void CNC_MAPEDDLG_TD_BuildMPlayerID_Set(int result);
void CNC_MAPEDDLG_TD_CheckedMask_Set(int mask);
void CNC_MAPEDDLG_TD_Surfaces_Set(int value);
void CNC_MAPEDDLG_TD_SetCurTeam(int idx);
void CNC_MAPEDDLG_TD_SetPlayerPtr(int idx);
TriggerClass *CNC_MAPEDDLG_TD_Trigger_Ptr(int idx);
TeamTypeClass *CNC_MAPEDDLG_TD_Team_Ptr(int idx);
ObjectClass *CNC_MAPEDDLG_TD_Object_Ptr(int idx);
HouseClass *CNC_MAPEDDLG_TD_House_Ptr(int idx);
#ifdef __cplusplus
}
#endif

#endif
