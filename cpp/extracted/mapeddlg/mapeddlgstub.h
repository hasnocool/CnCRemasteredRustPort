#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for REDALERT/MAPEDDLG.CPP (cnc_mapeddlg): the reached
// slice of the scenario-dialog machinery -- Scen/Session state,
// HouseClass/HouseStaticClass tables, trigger types, gadget and
// dialog recorders with a scripted Input() queue, and the
// LogicPage drawing recorders. The unit body sits under
// #ifdef SCENARIO_EDITOR, which the shipped build never defines
// (measured 0 own live lines with --defines shipped); this stub
// defines it (the cnc_mcimovie precedent) so the shipped body
// translates. mapeddlgstub.cpp is translated with the unit;
// lib.rs mirrors the record accessors.
#ifndef MAPEDDLGSTUB_H
#define MAPEDDLGSTUB_H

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

#define RESFACTOR 1
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL 256
#define WAYPT_HOME 98
#define WAYPT_REINF 99
#define WAYPT_COUNT 100
#define DESCRIP_MAX 44
#define _MAX_FNAME 13
#define _MAX_EXT 4
#define TEMPLATE_NONE -1
#define ATTACH_OBJECT 1
#define ATTACH_CELL 2
#define TXT_OK 100
#define TXT_CANCEL 101
#define TXT_SIZE_MAP 102
#define TXT_SCENARIO_OPTIONS 103
#define TXT_TRIGGER_EDITOR 104
#define TBLACK 0
#define BLACK 0
#define WHITE 15
#define BLUE 12
#define DKGREEN 9
#define TPF_CENTER 0x0001
#define TPF_RIGHT 0x0002
#define TPF_EFNT 0x0010
#define TPF_EBUTTON 0x0020
#define TPF_NOSHADOW 0x0040
#define TPF_DROPSHADOW 0x0080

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
	HOUSE_NONE = -1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_COUNT, HOUSE_FIRST = 0
};

typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1, SCEN_PLAYER_SPAIN, SCEN_PLAYER_GREECE,
	SCEN_PLAYER_USSR, SCEN_PLAYER_JP, SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER, SCEN_PLAYER_COUNT, SCEN_PLAYER_FIRST = 0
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
	THEATER_NONE = -1, THEATER_TEMPERATE, THEATER_SNOW, THEATER_INTERIOR,
	THEATER_COUNT, THEATER_FIRST = 0
};
extern TheaterType LastTheater;

typedef int VQType;
enum { VQ_FIRST = 0, VQ_COUNT = 3 };
extern char const *VQName[VQ_COUNT];

typedef int ThemeType;
enum {
	THEME_NONE = -1, THEME_FIRST = 0, THEME_1, THEME_2, THEME_COUNT
};

typedef int SourceType;
enum { SOURCE_FIRST = 0, SOURCE_NORTH, SOURCE_SOUTH, SOURCE_WEST };
extern char const *SourceName[4];

enum LandTypeEnum {
	LAND_CLEAR = 0, LAND_WATER, LAND_TIBERIUM, LAND_ROCK,
	LAND_WALL, LAND_BEACH, LAND_ROUGH, LAND_RIVER, LAND_COUNT
};
extern int GroundColor[LAND_COUNT];

struct TheaterInfo {
	char Name[32];
	TheaterInfo(void) { Name[0] = '\0'; }
};
extern TheaterInfo Theaters[THEATER_COUNT];

class ThemeClass {
	public:
		char const *Full_Name(ThemeType theme);
};
extern ThemeClass Theme;

struct RulesInfo {
	int MaxIQ;
};
extern RulesInfo Rule;

class HouseTypeClass {
	public:
		char IniName[32];
		HousesType House;
		HouseTypeClass(void) : House(HOUSE_NONE) { IniName[0] = '\0'; }
		static HouseTypeClass const &As_Reference(HousesType house);
};

struct HouseStaticClass {
	int InitialCredits;
	int TechLevel;
	int Edge;
	int MaxUnit;
	int MaxInfantry;
	int IQ;
	cnc_long Allies;
	HouseStaticClass(void) : InitialCredits(0), TechLevel(0), Edge(0), MaxUnit(0), MaxInfantry(0), IQ(0), Allies(0) {}
};

class HouseClass {
	public:
		int Idx;
		HouseTypeClass const *Class;
		bool IsHuman;
		bool IsPlayerControl;
		cnc_long Allies;
		int RemapColor;
		HouseStaticClass Control;
		HouseClass(void) : Idx(0), Class(0), IsHuman(false), IsPlayerControl(false), Allies(0), RemapColor(0) {}
		HouseClass(HousesType house);
		static HouseClass *As_Pointer(HousesType house);
};
extern HouseClass *PlayerPtr;

class TriggerTypeClass {
	public:
		int Idx;
		char IniName[32];
		TriggerTypeClass(void);
		static void *operator new(size_t size) throw();
		static void operator delete(void *ptr);
		bool Edit(void);
		cnc_long As_Target(void);
		int Attaches_To(void);
};

template<class T>
class CCPtr {
	public:
		T *Ptr;
		CCPtr(void) : Ptr(0) {}
		CCPtr(T *p) : Ptr(p) {}
		T *operator->(void) const { return Ptr; }
		T &operator*(void) const { return *Ptr; }
		operator T*(void) const { return Ptr; }
};

class TriggerTypesClass {
	public:
		int Count_;
		TriggerTypeClass *Items[16];
		TriggerTypesClass(void) : Count_(0) {}
		int Count(void) { return Count_; }
		CCPtr<TriggerTypeClass> Ptr(int index) { return CCPtr<TriggerTypeClass>(Items[index]); }
};
extern TriggerTypesClass TriggerTypes;

class RemapControlType {
	public:
		int Shadow;
		int Color;
		RemapControlType(void) : Shadow(0), Color(0) {}
};
extern RemapControlType ColorRemaps[16];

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
class VesselTypeClass { public: static void Init(TheaterType theater); };
class SmudgeTypeClass { public: static void Init(TheaterType theater); };
void Init_Theater(TheaterType theater);
void Reset_Theater_Shapes(void);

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

class ScenarioClass {
	public:
		char ScenarioName[64];
		int Scenario;
		TheaterType Theater;
		char Description[DESCRIP_MAX];
		VQType IntroMovie;
		VQType BriefMovie;
		VQType ActionMovie;
		VQType WinMovie;
		VQType LoseMovie;
		bool IsToInherit;
		bool IsToCarryOver;
		bool IsTanyaEvac;
		bool IsEndOfGame;
		bool IsInheritTimer;
		bool IsNoSpyPlane;
		bool IsSkipScore;
		bool IsNoMapSel;
		bool IsOneTimeOnly;
		bool IsTruckCrate;
		bool IsMoneyTiberium;
		ThemeType TransitTheme;
		CELL Waypoint[WAYPT_COUNT];
		ScenarioClass(void)
			: Scenario(0), Theater(THEATER_TEMPERATE), IntroMovie(0), BriefMovie(0),
			  ActionMovie(0), WinMovie(0), LoseMovie(0), IsToInherit(false),
			  IsToCarryOver(false), IsTanyaEvac(false), IsEndOfGame(false),
			  IsInheritTimer(false), IsNoSpyPlane(false), IsSkipScore(false),
			  IsNoMapSel(false), IsOneTimeOnly(false), IsTruckCrate(false),
			  IsMoneyTiberium(false), TransitTheme(THEME_NONE)
		{
			ScenarioName[0] = '\0';
			Description[0] = '\0';
			for (int i = 0; i < WAYPT_COUNT; i++) Waypoint[i] = -1;
		}
		void Set_Scenario_Name(int scen_num, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);
};
extern ScenarioClass Scen;
void Disect_Scenario_Name(char const *name, int &scen_num, ScenarioPlayerType &player, ScenarioDirType &dir, ScenarioVarType &var);

struct NodeNameType {
	char Name[32];
	struct PlayerInfo {
		HousesType House;
		int Color;
		PlayerInfo(void) : House(HOUSE_NONE), Color(0) {}
	} Player;
	NodeNameType(void) { Name[0] = '\0'; }
};

class PlayerListClass {
	public:
		NodeNameType *Items[8];
		int Count_;
		PlayerListClass(void) : Count_(0) {}
		void Add(NodeNameType *node) { if (Count_ < 8) Items[Count_++] = node; }
};

class SessionClass {
	public:
		PlayerListClass Players;
		int NumPlayers;
		char Handle[32];
		HousesType House;
		int ColorIdx;
		SessionClass(void) : NumPlayers(0), House(HOUSE_NONE), ColorIdx(0) { Handle[0] = '\0'; }
};
extern SessionClass Session;
void Clear_Vector(PlayerListClass *list);

class PaletteClass {
	public:
		void Set(void);
};
extern PaletteClass GamePalette;

class BaseClass {
	public:
		HousesType House;
		BaseClass(void) : House(HOUSE_NONE) {}
};
extern BaseClass Base;

class GadgetClass {
	public:
		int Id;
		int OnOff;
		GadgetClass(void) : Id(0), OnOff(0) {}
		void Turn_On(void);
		void Turn_Off(void);
		void Flag_To_Redraw(void) {}
		void Flag_List_To_Redraw(void);
		void Draw_Me(bool forced) { (void)forced; }
		void Draw_All(void);
		void Draw_All(bool forced);
		KeyNumType Input(void);
		void Add_Tail(GadgetClass &gadget);
		static RemapControlType *Get_Color_Scheme(void);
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
		TextButtonClass(int id, char const *text, int flags, int x, int y, int w);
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
		EditClass(int id, char *buf, int len, int flags, int x, int y, int w);
		void Set_Text(char const *text, int maxlen);
		char const *Get_Text(void);
};

class ListClass : public ControlClass {
	public:
		char const *Items[32];
		int Count_;
		int SelectedIndex;
		ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(char const *item);
		int Count(void) { return Count_; }
		int Current_Index(void);
		void Set_Selected_Index(int index);
};

class DropListClass : public ControlClass {
	public:
		char const *Items[64];
		int Count_;
		int SelectedIndex;
		DropListClass(int id, char *textbuf, int maxlen, int flags, int x, int y, int w, int h, void const *up, void const *down);
		void Add_Item(char const *item);
		int Current_Index(void);
		void Set_Selected_Index(int index);
		void Collapse(void);
};

class CheckBoxClass : public ControlClass {
	public:
		bool IsOn;
		CheckBoxClass(int id, int x, int y);
		void Turn_On(void);
		void Turn_Off(void);
};

class CheckListClass : public ControlClass {
	public:
		char const *Items[16];
		int Count_;
		int SelectedIndex;
		int CheckedMask;
		CheckListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(char const *item);
		void Check_Item(int index, bool check);
		bool Is_Checked(int index);
		void Set_Selected_Index(int index);
};

class SliderClass : public ControlClass {
	public:
		int Value;
		int Maximum;
		SliderClass(int id, int x, int y, int w, int h);
		void Set_Maximum(int maximum);
		void Set_Value(int value);
		int Get_Value(void);
};

class StaticButtonClass : public ControlClass {
	public:
		StaticButtonClass(int id, char const *text, int flags, int x, int y);
		void Set_Text(char const *text);
		void Draw_Me(void);
};

template<class T>
class TListClass : public ControlClass {
	public:
		T Items[16];
		int Count_;
		int SelectedIndex;
		TListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(T item);
		int Count(void) { return Count_; }
		T &operator[](int index) { return Items[index]; }
		void Set_Selected_Index(int index);
		void Set_Selected_Index(TriggerTypeClass *trigger);
		T &Current_Item(void);
};

void PNBubble_Sort(CCPtr<TriggerTypeClass> *arr, int count);

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass HidPage;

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
extern KeyboardClass *Keyboard;

class MFCD {
	public:
		static void const *Retrieve(char const *filename);
};

class MapClass {
	public:
		CellClass &operator[](CELL cell);
};

class MouseClass : public MapClass {
	public:
		COORDINATE TacticalCoord;
		MouseClass(void) : TacticalCoord(0) {}
		void Render(void);
		void Set_Tactical_Position(COORDINATE coord);
};

class MapEditClass : public MouseClass {
	public:
		int Changed;
		TriggerTypeClass *CurTrigger;
		HousesType LastHouse;
		MapEditClass(void) : Changed(0), CurTrigger(0), LastHouse(HOUSE_GOOD) {}
		int New_Scenario(void);
		int Load_Scenario(void);
		int Save_Scenario(void);
		int Pick_Scenario(char const *caption, int &scen_nump, ScenarioPlayerType &playerp, ScenarioDirType &dirp, ScenarioVarType &varp);
		int Size_Map(int x, int y, int w, int h);
		int Scenario_Dialog(void);
		void Handle_Triggers(void);
		int Select_Trigger(void);
};

// MSVC-era for-init variables reused after their loops in
// Scenario_Dialog (pre-standard scope leak); clang rejects the
// reuse, so the stub provides namespace-scope fallbacks.
extern VQType v;
extern HousesType h;

extern int ScenarioInit;
extern int MapCellX;
extern int MapCellY;
extern int MapCellWidth;
extern int MapCellHeight;

int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void *Set_Logic_Page(void *page);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags, int quant);
void Plain_Text_Print(char const *text, int x, int y, int fore, int back, int flags);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Draw_Caption(char const *text, int x, int y, int w);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
void Flag_To_Redraw(bool redraw);
void Flag_Cell(CELL cell);
void Detach_This_From_All(cnc_long target, bool all);
void Clear_Scenario(void);
void Fill_In_Data(void);
int Read_Scenario_INI(char const *name);
void Write_Scenario_INI(char const *name);

class WWMessageBoxClass {
	public:
		void Process(char const *message);
};
WWMessageBoxClass &WWMessageBox(void);

struct MapeddlgStubRecord {
	int NewTriggerFails;
	int NewCalls;
	int DeleteCalls;
	int EditTriggerCalls;
	int LastEditTriggerIdx;
	int EditTriggerResult;
	int AttachesResult;
	int DetachAllCalls;
	long long LastDetachTarget;
	int MessageBoxCalls;
	char LastMessage[128];
	int HouseCtorCalls;
	int LastHouseCtorIdx;
	int HouseAsPointerCalls;
	int LastHouseArg;
	int ClearScenarioCalls;
	int FillInDataCalls;
	int ReadScenarioINICalls;
	int ReadScenarioResult;
	long long LastReadScenarioHash;
	int WriteScenarioINICalls;
	long long LastWriteScenarioHash;
	int ClearVectorCalls;
	int GamePaletteSetCalls;
	int SetScenarioNameCalls;
	int LastSetScenNum;
	int LastSetScenPlayer;
	int LastSetScenDir;
	int LastSetScenVar;
	int DisectCalls;
	int InitTheaterCalls;
	int LastInitTheater;
	int ResetTheaterShapesCalls;
	int TypeInitCalls;
	int TerrainDeleteCalls;
	int LastDeletedTerrainIdx;
	int TemplateAsRefCalls;
	int LockCalls;
	int LogicLockResult;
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
	long long LastCaptionHash;
	int FancyCalls;
	long long LastFancyTextHash;
	int LastFancyX;
	int LastFancyY;
	int LastFancyBack;
	int LastFancyFlags;
	int LastFancyQuant;
	int PlainTextCalls;
	long long LastPlainTextHash;
	int LastPlainX;
	int LastPlainY;
	int LastPlainFore;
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
	int DropListCtorCalls;
	int CheckBoxCtorCalls;
	int CheckListCtorCalls;
	int SliderCtorCalls;
	int StaticButtonCtorCalls;
	int TListCtorCalls;
	int AddTailCalls;
	int AddItemCalls;
	long long LastAddItemHash;
	int CheckItemCalls;
	int IsCheckedCalls;
	int SliderSetValueCalls;
	int LastSliderValue;
	int SliderSetMaximumCalls;
	int LastSliderMaximum;
	int CollapseCalls;
	int MFCDCalls;
	long long LastMFCDHash;
	int SetTextCalls;
	int GetTextCalls;
	int DrawMeCalls;
	int DrawAllCalls;
	int FlagListRedrawCalls;
	int TurnOnCalls;
	int TurnOffCalls;
	int SetSelectedIndexCalls;
	int LastSelectedIndex;
	int ListIndexOverride;
	int SortCalls;
	int SetTacticalCalls;
	long long LastTacticalCoord;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapeddlgStubRecord *CNC_MAPEDDLG_Record_Get(void);
void CNC_MAPEDDLG_Record_Reset(void);
void CNC_MAPEDDLG_NewTriggerFails_Set(int value);
void CNC_MAPEDDLG_EditTrigger_Set(int result);
void CNC_MAPEDDLG_Attaches_Set(int result);
void CNC_MAPEDDLG_Input_Set(int index, int keynum);
void CNC_MAPEDDLG_Input_Clear(void);
void CNC_MAPEDDLG_Mouse_Set(int x, int y);
void CNC_MAPEDDLG_LogicLock_Set(int result);
void CNC_MAPEDDLG_ReadScenario_Set(int result);
void CNC_MAPEDDLG_ListIndex_Set(int value);
void CNC_MAPEDDLG_Scen_Set(int field, long long value);
void CNC_MAPEDDLG_ScenName_Set(char const *name);
void CNC_MAPEDDLG_ScenDescription_Set(char const *text);
void CNC_MAPEDDLG_House_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_HouseControl_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_HouseName_Set(int idx, char const *name);
void CNC_MAPEDDLG_Trigger_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_TriggerName_Set(int idx, char const *name);
void CNC_MAPEDDLG_TheaterName_Set(int idx, char const *name);
void CNC_MAPEDDLG_Cell_Set(int cell, int field, long long value);
void CNC_MAPEDDLG_Object_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_Terrain_Set(int idx, int field, long long value);
void CNC_MAPEDDLG_Template_Set(int idx, int theater_mask);
void CNC_MAPEDDLG_Session_Set(int field, long long value);
void CNC_MAPEDDLG_SessionHandle_Set(char const *name);
void CNC_MAPEDDLG_Rule_Set(int value);
void CNC_MAPEDDLG_LastTheater_Set(int value);
TriggerTypeClass *CNC_MAPEDDLG_Trigger_Ptr(int idx);
ObjectClass *CNC_MAPEDDLG_Object_Ptr(int idx);
HouseClass *CNC_MAPEDDLG_House_Ptr(int idx);
#ifdef __cplusplus
}
#endif

#endif
