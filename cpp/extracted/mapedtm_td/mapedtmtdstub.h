#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for TIBERIANDAWN/MAPEDTM.CPP (cnc_mapedtm_td): the
// reached slice of the team-dialog machinery -- TeamTypeClass /
// TeamTypes with scripted allocation failure, the ListClass team
// and mission lists, gadget/dialog recorders with a scripted
// Input() queue, the techno-type tables Team_Members enumerates,
// and the HiddenPage staging buffer. The unit body sits under
// #ifdef SCENARIO_EDITOR, which the shipped build never defines
// (measured 0 own live lines with --defines shipped); this stub
// defines it (the cnc_mcimovie precedent) so the shipped body
// translates. mapedtmtdstub.cpp is translated with the unit;
// lib.rs mirrors the record accessors.
#ifndef MAPEDTMTDSTUB_H
#define MAPEDTMTDSTUB_H

#define SCENARIO_EDITOR 1

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <ctype.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define TXT_NONE 0
#define TXT_OK 100
#define TXT_CANCEL 101
#define TBLACK 0
#define BLACK 0
#define TPF_CENTER 0x0001
#define TPF_RIGHT 0x0002
#define TPF_6PT_GRAD 0x0004
#define TPF_USE_GRAD_PAL 0x0008
#define TPF_NOSHADOW 0x0010
#define TPF_DROPSHADOW 0x0020
#define BOXSTYLE_GREEN_DOWN 1
#define WINDOW_EDITOR 7
#define WINDOWX 0
#define WINDOWY 1
#define WINDOWWIDTH 2
#define WINDOWHEIGHT 3
#define TEAMTYPE_MAX 60

typedef int KeyNumType;
#define KN_BUTTON 0x8000
#define KN_ESC 0x1B
#define KN_RETURN 0x0D
#define KN_LMOUSE 0x0201
#define KN_RMOUSE 0x0202
#define KN_RLSE_BIT 0x4000

typedef enum HousesType : char {
	HOUSE_NONE = -1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST = HOUSE_GOOD
} HousesType;

typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1, SCEN_PLAYER_GDI, SCEN_PLAYER_NOD, SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER, SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;
extern ScenarioPlayerType ScenPlayer;

typedef enum TeamMissionType : char {
	TMISSION_NONE = -1,
	TMISSION_ATTACKBASE,
	TMISSION_ATTACKUNITS,
	TMISSION_ATTACKCIVILIANS,
	TMISSION_RAMPAGE,
	TMISSION_DEFENDBASE,
	TMISSION_MOVE,
	TMISSION_MOVECELL,
	TMISSION_RETREAT,
	TMISSION_GUARD,
	TMISSION_LOOP,
	TMISSION_ATTACKTARCOM,
	TMISSION_UNLOAD,
	TMISSION_COUNT,
	TMISSION_FIRST = 0
} TeamMissionType;

typedef struct TeamMissionTag {
	TeamMissionType Mission;
	int Argument;
} TeamMissionStruct;

class RemapControlType {
	public:
		int Idx;
		RemapControlType(void) : Idx(0) {}
};
extern RemapControlType *CC_GREEN;
extern RemapControlType *CC_TAN;

class ObjectTypeClass {
	public:
		int Idx;
		char IniName[32];
		int Name;
		ObjectTypeClass(void) : Idx(0), Name(0) { IniName[0] = '\0'; }
		int Full_Name(void) const { return Name; }
};
class TechnoTypeClass : public ObjectTypeClass {
	public:
		void Display(int x, int y, int window, HousesType house) const;
};

typedef int InfantryType;
#define INFANTRY_FIRST 0
#define INFANTRY_COUNT 20
typedef int AircraftType;
#define AIRCRAFT_FIRST 0
#define AIRCRAFT_COUNT 5
typedef int UnitType;
#define UNIT_FIRST 0
#define UNIT_COUNT 22
#define MAX_TEAM_CLASSES (INFANTRY_COUNT + AIRCRAFT_COUNT + UNIT_COUNT)

class InfantryTypeClass {
	public:
		static TechnoTypeClass const &As_Reference(int id);
};
class AircraftTypeClass {
	public:
		static TechnoTypeClass const &As_Reference(int id);
};
class UnitTypeClass {
	public:
		static TechnoTypeClass const &As_Reference(int id);
};

class HouseTypeClass {
	public:
		char Suffix[16];
		HouseTypeClass(void) { Suffix[0] = '\0'; }
		static HouseTypeClass const &As_Reference(HousesType house);
};

class TeamTypeClass {
	public:
		enum TeamTypeClassEnums {
			MAX_TEAM_CLASSCOUNT = 5,
			MAX_TEAM_MISSIONS = 20
		};
		char IniName[9];
		int Name;
		bool IsActive;
		bool IsRoundAbout;
		bool IsLearning;
		bool IsSuicide;
		bool IsAutocreate;
		bool IsMercenary;
		bool IsPrebuilt;
		bool IsReinforcable;
		bool IsTransient;
		int RecruitPriority;
		int InitNum;
		int MaxAllowed;
		int Fear;
		HousesType House;
		int MissionCount;
		TeamMissionStruct MissionList[MAX_TEAM_MISSIONS];
		int ClassCount;
		TechnoTypeClass const *Class[MAX_TEAM_CLASSCOUNT];
		int DesiredNum[MAX_TEAM_CLASSCOUNT];
		TeamTypeClass(void);
		static void *operator new(size_t size) throw();
		static void operator delete(void *ptr);
		void Remove(void);
		void Set_Name(char const *buf);
		static char const *Name_From_Mission(TeamMissionType mission);
};

class TeamTypesClass {
	public:
		int Count_;
		TeamTypeClass *Items[64];
		TeamTypesClass(void) : Count_(0) {}
		int Count(void) { return Count_; }
		TeamTypeClass *Ptr(int index) { return Items[index]; }
};
extern TeamTypesClass TeamTypes;

class GadgetClass {
	public:
		int Id;
		int OnOff;
		GadgetClass(void) : Id(0), OnOff(0) {}
		void Turn_On(void);
		void Turn_Off(void);
		void Flag_To_Redraw(void) {}
		void Draw_Me(bool forced) { (void)forced; }
		void Draw_All(void);
		KeyNumType Input(void);
		void Add_Tail(GadgetClass &gadget);
};

typedef GadgetClass ControlClass;

class ListClass : public GadgetClass {
	public:
		char const *Items[64];
		int Count_;
		int SelectedIndex;
		int Tabs[2];
		ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(char const *item);
		void Remove_Item(char const *item);
		char const *Get_Item(int index);
		int Count(void) { return Count_; }
		int Current_Index(void);
		void Set_Selected_Index(int index);
		void Set_Tabs(int *tabs);
};

class TextButtonClass : public GadgetClass {
	public:
		int ButtonId;
		int TextId;
		long long TextHash;
		int X, Y, W, H;
		TextButtonClass(int id, int text, int flags, int x, int y, int w, int h);
		TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h);
		TextButtonClass(int id, char const *text, int flags, int x, int y, int w);
};

class EditClass : public GadgetClass {
	public:
		enum EditType {
			ALPHANUMERIC = 0,
			NUMERIC = 1
		};
		int ButtonId;
		int Kind;
		int MaxLen;
		int X, Y, W, H;
		EditClass(int id, char *buf, int len, int flags, int x, int y, int w, int h, int kind);
		void Set_Text(char const *text, int maxlen);
};

class GraphicBufferClass {
	public:
		unsigned char Data[64];
		GraphicBufferClass(void) { memset(Data, 0, sizeof(Data)); }
		void Clear(void);
};
extern GraphicBufferClass HiddenPage;

class GraphicViewPortClass {
	public:
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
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

class TickCountClass {
	public:
		cnc_long Time(void);
};
extern TickCountClass TickCount;

struct SurfacesType {
	bool SurfacesRestored;
};
extern SurfacesType AllSurfaces;

extern int WindowList[16][4];
extern int WinW;
extern int WinH;

int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void *Set_Logic_Page(void *page);
void Fancy_Text_Print(int text, int x, int y, RemapControlType *fore, int back, int flags);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags, int quant);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Draw_Box(int x, int y, int w, int h, int style, bool filled);
void Change_Window(int window);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
void Flag_To_Redraw(bool redraw);
void const *Hires_Retrieve(char const *filename);

class CCMessageBoxClass {
	public:
		void Process(char const *message);
};
CCMessageBoxClass &CCMessageBox(void);

class MouseClass {
	public:
		void Render(void);
};

class ObjectClass {
	public:
		int Idx;
		ObjectClass(void) : Idx(0) {}
};

class MapEditClass : public MouseClass {
	public:
		TeamTypeClass *CurTeam;
		int Changed;
		MapEditClass(void) : CurTeam(0), Changed(0) {}
		void Handle_Teams(char const *caption);
		int Select_Team(char const *caption);
		int Edit_Team(void);
		int Team_Members(HousesType house);
		void Draw_Member(TechnoTypeClass const *ptr, int index, int quant, HousesType house, int pic_x, int pic_y);
		void Build_Mission_List(int missioncount, TeamMissionStruct *missions, char missionbuf[TeamTypeClass::MAX_TEAM_MISSIONS][20], ListClass *list);
		bool Verify_House(HousesType house, ObjectTypeClass const *objtype);
		void Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id);
};

struct MapedtmTdStubRecord {
	int NewTeamFails;
	int NewCalls;
	int DeleteCalls;
	int RemoveCalls;
	int LastRemoveIdx;
	int SetNameCalls;
	long long LastSetNameHash;
	int MessageBoxCalls;
	char LastMessage[128];
	int VerifyHouseCalls;
	int LastVerifyHouse;
	int LastVerifyObjIdx;
	int VerifyHouseResult;
	int SetHouseButtonsCalls;
	int LastHouseButtonsHouse;
	int LastHouseButtonsBase;
	int TeamCountScripted;
	int InputSeq[32];
	int InputSeqLen;
	int InputPos;
	int InputCalls;
	int CallBackCalls;
	int HideMouseCalls;
	int ShowMouseCalls;
	int HidClearCalls;
	int FlagRedrawCalls;
	int RenderCalls;
	int DialogBoxCalls;
	int LastBoxX, LastBoxY, LastBoxW, LastBoxH;
	int DrawCaptionCalls;
	int LastCaptionText;
	int FancyCalls;
	long long LastFancyTextHash;
	int LastFancyX, LastFancyY, LastFancyBack, LastFancyFlags, LastFancyQuant;
	int SetLogicPageCalls;
	int TextButtonCtorCalls;
	int EditCtorCalls;
	int ListCtorCalls;
	int AddTailCalls;
	int AddItemCalls;
	long long LastAddItemHash;
	int RemoveItemCalls;
	long long LastRemovedItemHash;
	int GetItemCalls;
	int SetTabsCalls;
	int LastTabs[4];
	int DrawAllCalls;
	int TurnOnCalls;
	int TurnOffCalls;
	int DisplayCalls;
	int LastDisplayIdx, LastDisplayX, LastDisplayY, LastDisplayWindow, LastDisplayHouse;
	int DrawBoxCalls;
	int LastDrawBoxX, LastDrawBoxY, LastDrawBoxW, LastDrawBoxH, LastDrawBoxStyle;
	int ChangeWindowCalls;
	int LastChangeWindow;
	int FillRectCalls;
	int LastFillX1, LastFillY1, LastFillX2, LastFillY2, LastFillColor;
	int HiresCalls;
	long long LastHiresHash;
	int EditSetTextCalls;
	int LastEditSetTextId;
	long long LastEditSetTextHash;
	int LastEditSetTextLen;
	int TeamListIndex;
	int Mission1Index;
	int Mission2Index;
	long long TickValue;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapedtmTdStubRecord *CNC_MAPEDTM_TD_Record_Get(void);
void CNC_MAPEDTM_TD_Record_Reset(void);
void CNC_MAPEDTM_TD_NewFails_Set(int value);
void CNC_MAPEDTM_TD_Input_Set(int index, int keynum);
void CNC_MAPEDTM_TD_Input_Clear(void);
void CNC_MAPEDTM_TD_Tick_Set(cnc_long value);
void CNC_MAPEDTM_TD_Mouse_Set(int x, int y);
void CNC_MAPEDTM_TD_Win_Set(int w, int h);
void CNC_MAPEDTM_TD_Team_Set(int idx, int field, long long value);
void CNC_MAPEDTM_TD_TeamName_Set(int idx, char const *name);
long long CNC_MAPEDTM_TD_Team_Get(int idx, int field);
void CNC_MAPEDTM_TD_TypeName_Set(int global_idx, char const *name);
TeamTypeClass *CNC_MAPEDTM_TD_Team_Ptr(int idx);
void CNC_MAPEDTM_TD_VerifyHouse_Set(int result);
void CNC_MAPEDTM_TD_ListIndex_Set(int which, int idx);
void CNC_MAPEDTM_TD_Surfaces_Set(int value);
void CNC_MAPEDTM_TD_ScenPlayer_Set(int value);
#ifdef __cplusplus
}
#endif

#endif
