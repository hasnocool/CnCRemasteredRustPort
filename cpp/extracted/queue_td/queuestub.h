#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/QUEUE.CPP needs, narrowed to the reached slice with
// shipped spellings/values (DEFINES.H, SESSION.H, EXTERNS.H, FTIMER.H,
// WIN32LIB/TIMER.H). Stateful dependencies are recorders with identical
// semantics in queuestub.cpp and in the Rust patch postlude;
// CNC_Queue_* controls drive both sides in the harness.
#ifndef QUEUESTUB_TD_H
#define QUEUESTUB_TD_H
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define size_of(typ,id) sizeof(((typ*)0)->id)
#define MAX_EVENTS 256
#define MAX_PLAYERS 6
#define MPLAYER_NAME_MAX 12
#define MODEM_MIN_MAX_AHEAD 5
#define NETWORK_MIN_MAX_AHEAD 2

template<class T> static T MAX(T a, T b) { return a > b ? a : b; }
template<class T> static T MIN(T a, T b) { return a < b ? a : b; }
static inline cnc_ulong max(cnc_ulong a, cnc_ulong b) { return a > b ? a : b; }
static inline cnc_ulong max(cnc_ulong a, int b) { return a > (cnc_ulong)b ? a : (cnc_ulong)b; }
static inline int max(int a, int b) { return a > b ? a : b; }
static inline cnc_long cnc_queue_max_long(cnc_long a, cnc_long b) { return a > b ? a : b; }
static inline cnc_ulong min(cnc_ulong a, cnc_ulong b) { return a < b ? a : b; }
static inline int min(int a, int b) { return a < b ? a : b; }

typedef int16_t CELL;
typedef uint32_t COORDINATE;
typedef uint16_t TARGET;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;
inline HousesType operator++(HousesType &h) { h = (HousesType)((int)h + 1); return h; }
inline HousesType operator++(HousesType &h, int) { HousesType o = h; h = (HousesType)((int)h + 1); return o; }

typedef enum MissionType : char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_RETREAT,
	MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE, MISSION_HARVEST,
	MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT,
	MISSION_TIMED_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_COUNT, MISSION_FIRST=0
} MissionType;

typedef enum FacingType : char {
	FACING_NONE=-1, FACING_N, FACING_NE, FACING_E, FACING_SE, FACING_S,
	FACING_SW, FACING_W, FACING_NW, FACING_COUNT, FACING_FIRST=0
} FacingType;

typedef enum GameType {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum CommProtocolType : unsigned char {
	COMM_PROTOCOL_SINGLE_NO_COMP=0, COMM_PROTOCOL_SINGLE_E_COMP,
	COMM_PROTOCOL_MULTI_E_COMP, COMM_PROTOCOL_COUNT
} CommProtocolType;

typedef enum SpecialDialogType : unsigned char {
	SDLG_NONE, SDLG_OPTIONS, SDLG_SURRENDER, SDLG_SPECIAL
} SpecialDialogType;

typedef unsigned short KeyNumType;
#define KA_ESC 0x1B
#define KN_ESC 0x1B

typedef int AnimType;
typedef int StructType;
typedef int BulletType;
typedef int InfantryType;
typedef int UnitType;
typedef int AircraftType;
typedef int OverlayType;
typedef int SmudgeType;
typedef int TemplateType;
typedef int TerrainType;

class SpecialClass {
	public:
		unsigned IsEasy:1; unsigned IsGross:1; unsigned IsSpeedBuild:1;
		unsigned IsDefenderAdvantage:1; unsigned IsVisibleTarget:1;
		unsigned IsVariation:1; unsigned IsJurassic:1; unsigned IsJuvenile:1;
		unsigned IsSmartDefense:1; unsigned IsTreeTarget:1; unsigned IsMCVDeploy:1;
		unsigned IsVisceroids:1; unsigned IsMonoEnabled:1; unsigned IsInert:1;
		unsigned IsShowPath:1; unsigned IsThreePoint:1; unsigned IsTGrowth:1;
		unsigned IsTSpread:1; unsigned IsTFast:1; unsigned IsRoad:1;
		unsigned IsScatter:1; unsigned IsCaptureTheFlag:1; unsigned IsNamed:1;
		unsigned IsFromInstall:1; unsigned IsSeparate:1; unsigned IsFromWChat:1;
		unsigned IsEarlyWin:1; unsigned ModernBalance:1;
		unsigned char SaveLoadPadding[128];
};
struct NoInitClass {};

/* ---- timers (FTIMER.H / WIN32LIB/TIMER.H narrowed) ---- */
extern int32_t Frame;
class CountDownTimerClass {
	public:
		cnc_long DelayTime;
		bool Started;
		CountDownTimerClass(void) : DelayTime(0), Started(false) {}
		cnc_long Set(cnc_long set, int start);
		cnc_long Time(void) const;
		cnc_long Reset(int start);
		cnc_long Stop(void);
		cnc_long Start(void);
};
class TCountDownTimerClass {
	public:
		cnc_long Started;
		cnc_long DelayTime;
		TCountDownTimerClass(cnc_long set=0) { Set(set); }
		operator cnc_long(void) const { return Time(); }
		void Set(cnc_long set) { Started = Frame; DelayTime = set; }
		void Clear(void) { Started = -1; DelayTime = 0; }
		cnc_long Get_Start(void) const { return Started; }
		cnc_long Get_Delay(void) const { return DelayTime; }
		bool Active(void) const { return Started != -1; }
		int Expired(void) const { return Time() == 0; }
		cnc_long Time(void) const { cnc_long remain = DelayTime - (Frame - Started); if (remain < 0) remain = 0; return remain; }
};

/* ---- houses ---- */
class HouseTypeClass {
	public:
		HousesType House;
		char IniName[32];
		int Type;
		HouseTypeClass(void) : House(HOUSE_NONE), Type(0) { IniName[0] = '\0'; }
		char const * Name(void) const { return IniName; }
};
class HouseClass {
	public:
		HouseTypeClass *Class;
		char IniName[32];
		bool IsHuman;
		bool IGaveUp;
		int RemapColor;
		HouseClass(void) : Class(0), IsHuman(false), IGaveUp(false), RemapColor(0) { IniName[0] = '\0'; }
		static HouseClass * As_Pointer(HousesType h);
};
extern HouseClass *PlayerPtr;

/* ---- objects and heaps ---- */
class ObjectClass {
	public:
		COORDINATE Coord;
		RTTIType IRTTI;
		HousesType IOwner;
		int IType;
		ObjectClass(void) : Coord(0), IRTTI(RTTI_NONE), IOwner(HOUSE_NONE), IType(0) {}
		RTTIType What_Am_I(void) const { return IRTTI; }
		HousesType Owner(void) const { return IOwner; }
};
class InfantryTypeClass { public: InfantryType Type; char IniName[9]; InfantryTypeClass(void):Type(0){IniName[0]='\0';} };
class UnitTypeClass { public: UnitType Type; char IniName[9]; UnitTypeClass(void):Type(0){IniName[0]='\0';} };
class BuildingTypeClass { public: StructType Type; char IniName[9]; BuildingTypeClass(void):Type(0){IniName[0]='\0';} };

class InfantryClass : public ObjectClass {
	public:
		FacingType PrimaryFacing; MissionType Mission;
		InfantryTypeClass *Class;
		InfantryClass(void):PrimaryFacing(FACING_NONE),Mission(MISSION_NONE),Class(0){}
		MissionType Get_Mission(void) const { return Mission; }
};
class UnitClass : public ObjectClass {
	public:
		FacingType PrimaryFacing; FacingType SecondaryFacing; MissionType Mission;
		UnitTypeClass *Class;
		UnitClass(void):PrimaryFacing(FACING_NONE),SecondaryFacing(FACING_NONE),Mission(MISSION_NONE),Class(0){}
		MissionType Get_Mission(void) const { return Mission; }
};
class BuildingClass : public ObjectClass {
	public:
		FacingType PrimaryFacing; MissionType Mission;
		BuildingTypeClass *Class;
		BuildingClass(void):PrimaryFacing(FACING_NONE),Mission(MISSION_NONE),Class(0){}
		MissionType Get_Mission(void) const { return Mission; }
};

template<class T> class StubHeapClass {
	public:
		T *Items[64];
		int Num;
		StubHeapClass(void) : Num(0) { for (int i=0;i<64;i++) Items[i]=0; }
		int Count(void) const { return Num; }
		void * Active_Ptr(int index) const { return (index>=0 && index<Num) ? (void*)Items[index] : 0; }
};
typedef StubHeapClass<InfantryClass> InfantryHeapClass;
typedef StubHeapClass<UnitClass> UnitHeapClass;
typedef StubHeapClass<BuildingClass> BuildingHeapClass;
extern InfantryHeapClass Infantry;
extern UnitHeapClass Units;
extern BuildingHeapClass Buildings;

class HouseHeapClass {
	public:
		HouseClass *Items[64];
		int Num;
		HouseHeapClass(void);
		int Count(void) const;
		void * Active_Ptr(int index) const;
		int ID(HouseClass *p) const;
};
extern HouseHeapClass Houses;

class MapClass {
	public:
		void Input(KeyNumType &input, int &x, int &y);
		void Render(void);
		void Flag_To_Redraw(bool redraw);
};
extern MapClass Map;

class CCFileClass {
	public:
		int Write(void const *buf, int size);
		int Read(void *buf, int size);
};
class OptionsClass { public: int GameSpeed; OptionsClass(void):GameSpeed(0){} };
extern OptionsClass Options;

/* ---- connection manager (recorder; state in queuestub.cpp) ---- */
struct CommHeaderType { unsigned char Pad[16]; };
class ConnManClass {
	public:
		enum ConnManTag { CONNECTION_NONE = -1 };
		int Num_Connections(void) const;
		int Connection_ID(int index) const;
		int Connection_Index(int id) const;
		void Service(void);
		int Get_Private_Message(char *buf, int *len, int *id);
		void Send_Private_Message(void *buf, int len, int ack_req);
		int Private_Num_Send(void) const;
		cnc_ulong Response_Time(void) const;
		void Set_Timing(cnc_ulong retry, int maxretries, cnc_ulong timeout);
		void Reset_Response_Time(void);
		void Configure_Debug(int a, int b, int c, char **names, int d);
		void Mono_Debug_Print(int a, int b);
};
extern ConnManClass Ipx;

/* ---- keyboard / mouse / surfaces ---- */
int Check_Key(void);
int Get_Key_Num(void);
int Check_Key_Num(void);
int Get_Key(void);
class GraphicViewPortClass {};
class WWMouseClass {
	public:
		void Erase_Mouse(GraphicViewPortClass *page, int erase);
};
extern WWMouseClass *WWMouse;
extern GraphicViewPortClass HidPage;
class SurfaceMonitorClass {
	public:
		int SurfacesRestored;
		SurfaceMonitorClass(void) : SurfacesRestored(0) {}
};
extern SurfaceMonitorClass AllSurfaces;

/* ---- mono / message box / free functions ---- */
class MonoClass {
	public:
		static void Enable(void);
		static void Disable(void);
		static bool Is_Enabled(void);
};
int Mono_Printf(char const *string, ...);
void Mono_Set_Cursor(int x, int y);
void Mono_Clear_Screen(void);
class CCMessageBox {
	public:
		int Caption;
		CCMessageBox(int caption=0) : Caption(caption) {}
		int Process(int msg, int b1=0, int b2=0, int b3=0, bool preserve=false);
		int Process(char const *msg, int b1=0, int b2=0, int b3=0, bool preserve=false);
		int Process(char const *msg, char const *b1, char const *b2=0, char const *b3=0, bool preserve=false);
};
void CCDebugString(char const *msg);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void Call_Back(void);
void Net_Reconnect_Dialog(int reconn, int fresh, int oldest_index, int timeval);
void Destroy_Connection(int id, int error);
void Keyboard_Process(KeyNumType &input);
void Register_Game_End_Time(void);
void Send_Statistics_Packet(void);

/* ---- flat TD globals (EXTERNS.H) ---- */
extern bool GameActive;
extern cnc_ulong ScenarioCRC;
extern GameType GameToPlay;
extern int PlaybackGame;
extern int RecordGame;
extern int AllowAttract;
extern CommProtocolType CommProtocol;
extern cnc_ulong FrameSendRate;
extern cnc_ulong MPlayerMaxAhead;
extern int MPlayerMax;
extern int MPlayerCount;
extern unsigned char MPlayerLocalID;
extern unsigned char MPlayerID[MAX_PLAYERS];
extern HousesType MPlayerHouses[MAX_PLAYERS];
extern char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
extern int TheirProcessTime[MAX_PLAYERS - 1];
extern int DesiredFrameRate;
extern int ProcessTicks;
extern int ProcessFrames;
extern char *MetaPacket;
extern int MetaSize;
extern CCFileClass RecordFile;
extern SpecialDialogType SpecialDialog;
extern int NewMaxAheadFrame1;
extern int NewMaxAheadFrame2;
extern bool GameStatisticsPacketSent;
extern bool ConnectionLost;

/* TXT_* values reached (TD CONQUER.H). */
#define TXT_NONE 0
#define TXT_YES 18
#define TXT_NO 19
#define TXT_OK 37
#define TXT_STOP 183
#define TXT_SYSTEM_NOT_RESPONDING 333
#define TXT_OUT_OF_SYNC 334
#define TXT_PACKET_TOO_LATE 335
#define TXT_SCENARIOS_DO_NOT_MATCH 681
#define TXT_CONTINUE 684
#define TXT_QUEUE_FULL 685

/* ---- harness controls (identical semantics on the Rust side) ---- */
extern "C" {
void CNC_Queue_ResetAll(void);
void CNC_Queue_SetFrame(int v);
int CNC_Queue_GetFrame(void);
void CNC_Queue_SetGameActive(int v);
int CNC_Queue_GetGameActive(void);
void CNC_Queue_SetScenarioCRC(cnc_ulong v);
cnc_ulong CNC_Queue_GetScenarioCRC(void);
void CNC_Queue_SetSpecialDialog(int v);
void CNC_Queue_SetPlayerHouse(int idx);
int CNC_Queue_GetPlayerHouseId(void);
void CNC_Queue_HouseSet(int house, int ishuman, int igaveup, int remap, const char *ini);
void CNC_Queue_HouseGet(int house, int *ishuman, int *igaveup, int *remap, char *ini, int inicap);
void CNC_Queue_GlobalsSet(int gametoplay, int playback, int record, int attract, int protocol, int sendrate, int maxahead, int mplayermax, int mplayercount, int localid, int desiredrate, int processticks, int processframes);
void CNC_Queue_GlobalsGet(int *gametoplay, int *playback, int *record, int *protocol, int *maxahead, int *mplayercount, int *localid);
void CNC_Queue_SetMPlayerId(int i, int v);
void CNC_Queue_SetMPlayerHouse(int i, int v);
void CNC_Queue_SetMPlayerName(int i, const char *name);
void CNC_Queue_SetTheirProcessTime(int i, int v);
void CNC_Queue_SetMeta(void *buf, int size);
void CNC_Queue_SetNewMaxAhead(int f1, int f2);
void CNC_Queue_SetOptionsGameSpeed(int v);
void CNC_Queue_ConnSetup(int n, const int *ids);
void CNC_Queue_ConnPushIncoming(const void *buf, int len, int id);
void CNC_Queue_ConnClearIncoming(void);
int CNC_Queue_ConnNumConnections(void);
int CNC_Queue_ConnServiceCount(void);
int CNC_Queue_ConnSendCount(void);
int CNC_Queue_ConnLastSendLen(void);
int CNC_Queue_ConnLastAck(void);
int CNC_Queue_ConnSentBytes(void *buf, int cap);
void CNC_Queue_SetResponseTime(cnc_ulong v);
void CNC_Queue_SetPrivateNumSend(int v);
void CNC_Queue_ConnGetTiming(cnc_ulong *retry, int *maxretries, cnc_ulong *timeout);
void CNC_Queue_KeyboardSet(int checkkeynum, int getkey, int checkkey, int getkeynum);
void CNC_Queue_MouseSet(int x, int y);
int CNC_Queue_CallBackCount(void);
int CNC_Queue_ReconnectDialogCount(void);
int CNC_Queue_ReconnectDialogLast(int *reconn, int *fresh, int *oldest, int *timeval);
int CNC_Queue_DestroyConnCount(void);
int CNC_Queue_MonoEnableCount(void);
int CNC_Queue_MonoDisableCount(void);
int CNC_Queue_MonoIsEnabled(void);
int CNC_Queue_MonoPrintCount(void);
int CNC_Queue_MonoLastText(char *buf, int cap);
int CNC_Queue_MsgBoxCount(void);
int CNC_Queue_MsgBoxLast(void);
int CNC_Queue_DebugStringCount(void);
int CNC_Queue_DebugStringLast(char *buf, int cap);
int CNC_Queue_KeyboardProcessCount(void);
int CNC_Queue_KeyboardProcessLast(void);
int CNC_Queue_EraseMouseCount(void);
int CNC_Queue_StatsCount(void);
void CNC_Queue_SetSurfacesRestored(int v);
int CNC_Queue_GetSurfacesRestored(void);
void CNC_Queue_RecFileReset(void);
void CNC_Queue_RecFileRewind(void);
int CNC_Queue_RecFileLen(void);
int CNC_Queue_RecFileBytes(void *buf, int cap);
void CNC_Queue_ExecRecordReset(void);
int CNC_Queue_ExecCount(void);
int CNC_Queue_ExecType(int i);
int CNC_Queue_ExecFrame(int i);
int CNC_Queue_ExecId(int i);
int CNC_Queue_ExecWhom(int i);
int CNC_Queue_ExecMission(int i);
int CNC_Queue_ExecMPlayerId(int i);
void CNC_Queue_HeapClear(void);
void CNC_Queue_HeapAddInfantry(void *p);
void CNC_Queue_HeapAddUnit(void *p);
void CNC_Queue_HeapAddBuilding(void *p);
int CNC_Queue_MapInputCount(void);
int CNC_Queue_MapRenderCount(void);
int CNC_Queue_MapRedrawCount(void);
void CNC_Queue_MapInputSet(int key, int x, int y);
}
#endif
