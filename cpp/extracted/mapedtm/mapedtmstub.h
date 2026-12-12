#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for REDALERT/MAPEDTM.CPP (cnc_mapedtm): the reached
// slice of the team-dialog machinery -- TeamTypeClass/TeamTypes
// with scripted Edit results, the TListClass<CCPtr<TeamTypeClass>>
// team list with name sorting, gadget/dialog recorders with a
// scripted Input() queue, the techno-type tables Team_Members
// enumerates, and the SysMemPage staging buffer. The unit body
// sits under #ifdef SCENARIO_EDITOR, which the shipped build never
// defines (measured 0 own live lines with --defines shipped); this
// stub defines it (the cnc_mcimovie precedent) so the shipped body
// translates. mapedtmstub.cpp is translated with the unit; lib.rs
// mirrors the record accessors.
#ifndef MAPEDTMSTUB_H
#define MAPEDTMSTUB_H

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

#define TXT_OK 100
#define TXT_CANCEL 101
#define TXT_TEAM_EDIT 200
#define TXT_TEAM_MEMBERS 201
#define TBLACK 0
#define BLACK 0
#define TPF_CENTER 0x0001
#define TPF_TEXT 0x0002
#define TPF_BUTTON 0x0004
#define TPF_EFNT 0x0008
#define TPF_EBUTTON 0x0010
#define TPF_NOSHADOW 0x0020
#define TPF_8POINT 0x0040
#define TPF_DROPSHADOW 0x0080
#define PCOLOR_BROWN 7
#define BOXSTYLE_DOWN 1
#define WINDOW_EDITOR 7
#define WINDOWX 0
#define WINDOWY 1
#define WINDOWWIDTH 2
#define WINDOWHEIGHT 3

typedef int KeyNumType;
#define MAX_TEAM_CLASSES 16
#define KN_BUTTON 0x8000
#define KN_ESC 0x1B
#define KN_RETURN 0x0D
#define KN_LMOUSE 0x0201
#define KN_RMOUSE 0x0202
#define KN_RLSE_BIT 0x4000

typedef enum HousesType : char {
	HOUSE_NONE = -1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_COUNT,
	HOUSE_FIRST = 0
} HousesType;

class RemapControlType {
	public:
		int Idx;
		RemapControlType(void) : Idx(0) {}
};
extern RemapControlType ColorRemaps[16];
extern RemapControlType *SchemeDummy;

class TechnoTypeClass {
	public:
		int Idx;
		char NameBuf[64];
		TechnoTypeClass(void) : Idx(0) { NameBuf[0] = '\0'; }
		const char *Full_Name(void) const { return NameBuf; }
		void Display(int x, int y, int window, HousesType house) const;
};

typedef int InfantryType;
#define INFANTRY_FIRST 0
#define INFANTRY_COUNT 3
typedef int AircraftType;
#define AIRCRAFT_FIRST 0
#define AIRCRAFT_COUNT 2
typedef int UnitType;
#define UNIT_FIRST 0
#define UNIT_COUNT 4
typedef int VesselType;
#define VESSEL_FIRST 0
#define VESSEL_COUNT 2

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
class VesselTypeClass {
	public:
		static TechnoTypeClass const &As_Reference(int id);
};

typedef TechnoTypeClass ObjectTypeClass;

class TeamTypeClass {
	public:
		enum TeamTypeClassEnums {
			MAX_TEAM_CLASSCOUNT = 5,
			MAX_TEAM_MISSIONS = 20
		};
		struct TeamMember {
			TechnoTypeClass const *Class;
			int Quantity;
			TeamMember(void) : Class(0), Quantity(0) {}
		};
		char Name[64];
		bool IsActive;
		int Idx;
		int ClassCount;
		TeamMember Members[MAX_TEAM_CLASSCOUNT];
		TeamTypeClass(void);
		static void *operator new(size_t size) throw();
		static void operator delete(void *ptr);
		bool Edit(void);
		cnc_long As_Target(void);
};

template<class T>
class CCPtr {
	public:
		T *Ptr;
		CCPtr(void) : Ptr(0) {}
		CCPtr(T *p) : Ptr(p) {}
};

class TeamTypesClass {
	public:
		int Count_;
		TeamTypeClass *Items[16];
		TeamTypesClass(void) : Count_(0) {}
		int Count(void) { return Count_; }
		CCPtr<TeamTypeClass> Ptr(int index) { return CCPtr<TeamTypeClass>(Items[index]); }
};
extern TeamTypesClass TeamTypes;

class GadgetClass {
	public:
		bool IsPressed;
		int OnOff;
		GadgetClass(void) : IsPressed(false), OnOff(0) {}
		void Turn_On(void) { OnOff = 1; }
		void Turn_Off(void) { OnOff = 0; }
		void Flag_To_Redraw(void) {}
		void Flag_List_To_Redraw(void) {}
		void Draw_Me(bool forced) { (void)forced; }
		void Draw_All(void);
		KeyNumType Input(void);
		void Add_Tail(GadgetClass &gadget);
		static RemapControlType *Get_Color_Scheme(void) { return SchemeDummy; }
};

typedef GadgetClass ControlClass;

template<class T>
class TListClass : public GadgetClass {
	public:
		T Items[16];
		int Count_;
		int SelectedIndex;
		int Tabs[4];
		TListClass(void) : Count_(0), SelectedIndex(0) { Tabs[0] = Tabs[1] = Tabs[2] = Tabs[3] = 0; }
		TListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(T item);
		int Count(void) { return Count_; }
		T &operator[](int index) { return Items[index]; }
		void Set_Selected_Index(int index) { SelectedIndex = index; }
		void Set_Selected_Index(TeamTypeClass *team);
		TeamTypeClass *Current_Item(void);
		void Set_Tabs(int *tabs);
};

void PNBubble_Sort(CCPtr<TeamTypeClass> *arr, int count);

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

class GraphicBufferClass {
	public:
		unsigned char Data[65536];
		GraphicBufferClass(void) { memset(Data, 0, sizeof(Data)); }
		unsigned char *Get_Buffer(void) { return Data; }
		void Clear(void);
};
extern GraphicBufferClass SysMemPage;
extern GraphicBufferClass HidPage;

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
		void Clear(void);
};
extern KeyboardClass *Keyboard;

extern int WindowList[16][4];
extern int WinW;
extern int WinH;
extern cnc_long TickCount;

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
void Detach_This_From_All(cnc_long target, bool all);

class WWMessageBoxClass {
	public:
		void Process(char const *message);
		void Process(int message, int button);
};
WWMessageBoxClass &WWMessageBox(void);

class MFCD {
	public:
		static void const *Retrieve(char const *filename);
};

class MouseClass {
	public:
		void Render(void);
};

class MapEditClass : public MouseClass {
	public:
		TeamTypeClass *CurTeam;
		int Changed;
		MapEditClass(void) : CurTeam(0), Changed(0) {}
		void Handle_Teams(char const *caption);
		int Select_Team(char const *caption);
		int Team_Members(HousesType house);
		void Draw_Member(TechnoTypeClass const *ptr, int index, int quant, HousesType house);
};

struct MapedtmStubRecord {
	int EditResult;
	int NewTeamFails;
	int EditCalls;
	int LastEditIdx;
	int NewCalls;
	int DeleteCalls;
	int DetachAllCalls;
	long long LastDetachTarget;
	int MessageBoxCalls;
	char LastMessage[128];
	int TeamCountScripted;
	int InputSeq[16];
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
	int MFCDCalls;
	char LastMFCDName[64];
	int SetLogicPageCalls;
	int TextButtonCtorCalls;
	int ListCtorCalls;
	int AddTailCalls;
	int AddItemCalls;
	int SetTabsCalls;
	int LastTabs[4];
	int SortCalls;
	int DrawAllCalls;
	int DisplayCalls;
	int LastDisplayIdx, LastDisplayX, LastDisplayY, LastDisplayWindow, LastDisplayHouse;
	int DrawBoxCalls;
	int LastDrawBoxX, LastDrawBoxY, LastDrawBoxW, LastDrawBoxH, LastDrawBoxStyle;
	int ChangeWindowCalls;
	int LastChangeWindow;
	int FillRectCalls;
	int LastFillX1, LastFillY1, LastFillX2, LastFillY2, LastFillColor;
	cnc_long TickValue;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapedtmStubRecord *CNC_MAPEDTM_Record_Get(void);
void CNC_MAPEDTM_Record_Reset(void);
void CNC_MAPEDTM_Edit_Set(int result);
void CNC_MAPEDTM_NewFails_Set(int value);
void CNC_MAPEDTM_Input_Set(int index, int keynum);
void CNC_MAPEDTM_Input_Clear(void);
void CNC_MAPEDTM_Tick_Set(cnc_long value);
void CNC_MAPEDTM_Mouse_Set(int x, int y);
void CNC_MAPEDTM_Win_Set(int w, int h);
void CNC_MAPEDTM_Team_Set(int idx, int field, long long value);
void CNC_MAPEDTM_TeamName_Set(int idx, char const *name);
long long CNC_MAPEDTM_Team_Get(int idx, int field);
void CNC_MAPEDTM_TypeName_Set(int global_idx, char const *name);
TeamTypeClass *CNC_MAPEDTM_Team_Ptr(int idx);
#ifdef __cplusplus
}
#endif

#endif
