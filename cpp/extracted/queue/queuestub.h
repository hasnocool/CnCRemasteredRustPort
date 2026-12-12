#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure REDALERT/QUEUE.CPP needs, narrowed to the reached slice with
// shipped spellings/values (DEFINES.H, SESSION.H, VERSION.H, TARGET.H,
// KEYBOARD.H, MSGBOX.H, MONOC.H, FTIMER.H). Stateful dependencies are
// recorders with identical semantics in queuestub.cpp and in the Rust
// patch postlude; CNC_Queue_* controls drive both sides in the harness.
#ifndef QUEUESTUB_H
#define QUEUESTUB_H
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

#define size_of(typ,id) sizeof(((typ*)0)->id)
#define MAX_EVENTS 256
#define MAX_PLAYERS 8
#define MODEM_MIN_MAX_AHEAD 5
#define NETWORK_MIN_MAX_AHEAD 2
#define LAYER_COUNT 4
#define TICKS_PER_MINUTE 3600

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
typedef int32_t TARGET;
#define TARGET_MANTISSA 24
#define TARGET_EXPONENT 8
#define TARGET_NONE ((TARGET)0)
typedef union {
	TARGET Target;
	struct { unsigned Mantissa:TARGET_MANTISSA; unsigned Exponent:TARGET_EXPONENT; } Sub;
} TARGET_COMPOSITE;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_ANIM, RTTI_ANIMTYPE,
	RTTI_BUILDING, RTTI_BUILDINGTYPE, RTTI_BULLET, RTTI_BULLETTYPE, RTTI_CELL,
	RTTI_FACTORY, RTTI_HOUSE, RTTI_HOUSETYPE, RTTI_INFANTRY, RTTI_INFANTRYTYPE,
	RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE, RTTI_SPECIAL,
	RTTI_TEAM, RTTI_TEAMTYPE, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAIN,
	RTTI_TERRAINTYPE, RTTI_TRIGGER, RTTI_TRIGGERTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_VESSEL, RTTI_VESSELTYPE, RTTI_COUNT
} RTTIType;

typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;
inline HousesType operator++(HousesType &h) { h = (HousesType)((int)h + 1); return h; }
inline HousesType operator++(HousesType &h, int) { HousesType o = h; h = (HousesType)((int)h + 1); return o; }

typedef enum MissionType : char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_QMOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE,
	MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH,
	MISSION_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_HARMLESS, MISSION_COUNT, MISSION_FIRST=0
} MissionType;

typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0, MPH_VERY_SLOW=5, MPH_KINDA_SLOW=6, MPH_SLOW=8,
	MPH_SLOW_ISH=10, MPH_MEDIUM_SLOW=12, MPH_MEDIUM=18, MPH_MEDIUM_FAST=30,
	MPH_MEDIUM_FASTER=35, MPH_FAST=40, MPH_ROCKET=60, MPH_VERY_FAST=100,
	MPH_LIGHT_SPEED=255
} MPHType;

typedef enum SpeedType : char {
	SPEED_NONE=-1, SPEED_FOOT, SPEED_TRACK, SPEED_WHEEL, SPEED_WINGED,
	SPEED_FLOAT, SPEED_COUNT, SPEED_FIRST=SPEED_FOOT
} SpeedType;

typedef enum FacingType : char {
	FACING_NONE=-1, FACING_N, FACING_NE, FACING_E, FACING_SE, FACING_S,
	FACING_SW, FACING_W, FACING_NW, FACING_COUNT, FACING_FIRST=0
} FacingType;

typedef enum GameType {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_SKIRMISH, GAME_TEN, GAME_MPATH, GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum CommProtocolType {
	COMM_PROTOCOL_SINGLE_NO_COMP=0, COMM_PROTOCOL_SINGLE_E_COMP,
	COMM_PROTOCOL_MULTI_E_COMP, COMM_PROTOCOL_COUNT
} CommProtocolType;

typedef enum SpecialDialogType : unsigned char {
	SDLG_NONE, SDLG_OPTIONS, SDLG_SURRENDER, SDLG_SPECIAL
} SpecialDialogType;

typedef unsigned short KeyNumType;
#define KA_ESC 0x1B
#define KN_ESC 0x1B
typedef unsigned char PlayerColorType;

/* Narrow type enums only stored / cast-to in Print_CRCs. */
typedef int AnimType;
typedef int StructType;
typedef int BulletType;
typedef int InfantryType;
typedef int UnitType;
typedef int AircraftType;
typedef int VesselType;
typedef int OverlayType;
typedef int SmudgeType;
typedef int TemplateType;
typedef int TerrainType;

class SpecialClass {
	public:
		unsigned IsShadowGrow:1; unsigned IsSpeedBuild:1; unsigned IsFromInstall:1;
		unsigned IsCaptureTheFlag:1; unsigned IsInert:1; unsigned IsThreePoint:1;
		unsigned IsTGrowth:1; unsigned IsTSpread:1; unsigned IsFromWChat:1;
		unsigned UseMCVDeploy:1; unsigned IsMCVDeploy:1; unsigned IsEarlyWin:1;
		unsigned ModernBalance:1;
		unsigned char SaveLoadPadding[128];
};
struct NoInitClass {};

class xTargetClass {
	protected:
		TARGET_COMPOSITE Target;
	public:
		operator RTTIType(void) const { return (RTTIType)Target.Sub.Exponent; }
		int operator==(xTargetClass &tgt) { return tgt.Target.Target == Target.Target ? 1 : 0; }
		int operator==(xTargetClass const &tgt) const { return tgt.Target.Target == Target.Target ? 1 : 0; }
		TARGET As_TARGET(void) const { return Target.Target; }
		TARGET As_Target(void) const { return Target.Target; }
		unsigned Value(void) const { return Target.Sub.Mantissa; }
		void Invalidate(void) { Target.Sub.Exponent = RTTI_NONE; Target.Sub.Mantissa = (unsigned)-1; }
		bool Is_Valid(void) const { return Target.Sub.Exponent != RTTI_NONE; }
};
class TargetClass : public xTargetClass {
	public:
		TargetClass(void) { Invalidate(); }
		TargetClass(NoInitClass const &) {}
		TargetClass(RTTIType rtti, int id) { Target.Sub.Exponent = rtti; Target.Sub.Mantissa = id; }
		TargetClass(CELL cell) { Target.Sub.Exponent = RTTI_CELL; Target.Sub.Mantissa = cell; }
		TargetClass(TARGET target) { Target.Target = target; }
};

/* ---- timers (FTIMER.H narrowed: countdown value only) ---- */
class SystemTimerClass {};
class FrameTimerClass {};
template<class T> class CDTimerClass {
	public:
		cnc_ulong DelayTime;
		bool WasStarted;
		CDTimerClass(cnc_ulong set=0) : DelayTime(set), WasStarted(false) {}
		operator cnc_ulong(void) const { return DelayTime; }
		cnc_ulong operator()(void) const { return DelayTime; }
		CDTimerClass & operator=(cnc_ulong v) { DelayTime = v; WasStarted = false; return *this; }
		cnc_ulong Value(void) const { return DelayTime; }
		void Stop(void) {}
		void Start(void) {}
		bool Is_Active(void) const { return WasStarted; }
		bool Was_Started(void) const { return WasStarted; }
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
		unsigned int ID;
		bool IsHuman;
		HousesType ActLike;
		int RemapColor;
		int Credits;
		int Power;
		int Drain;
		int IQ;
		bool IsGiverUpper;
		HouseClass(void) : Class(0), ID(0), IsHuman(false), ActLike(HOUSE_NONE), RemapColor(0), Credits(0), Power(0), Drain(0), IQ(0), IsGiverUpper(false) { IniName[0] = '\0'; }
		static HouseClass * As_Pointer(HousesType h);
		void Computer_Paranoid(void);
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
class AircraftTypeClass { public: AircraftType Type; char IniName[9]; AircraftTypeClass(void):Type(0){IniName[0]='\0';} };
class VesselTypeClass { public: VesselType Type; char IniName[9]; VesselTypeClass(void):Type(0){IniName[0]='\0';} };
class BuildingTypeClass { public: StructType Type; char IniName[9]; BuildingTypeClass(void):Type(0){IniName[0]='\0';} };

class InfantryClass : public ObjectClass {
	public:
		FacingType PrimaryFacing; int Speed; TARGET NavCom; MissionType Mission; TARGET TarCom;
		InfantryTypeClass *Class;
		InfantryClass(void):PrimaryFacing(FACING_NONE),Speed(0),NavCom(0),Mission(MISSION_NONE),TarCom(0),Class(0){}
		MissionType Get_Mission(void) const { return Mission; }
		TARGET As_Target(void) const { return 0; }
		operator InfantryType(void) const { return (InfantryType)IType; }
};
class UnitClass : public ObjectClass {
	public:
		FacingType PrimaryFacing; FacingType SecondaryFacing;
		UnitTypeClass *Class;
		UnitClass(void):PrimaryFacing(FACING_NONE),SecondaryFacing(FACING_NONE),Class(0){}
		MissionType Get_Mission(void) const { return MISSION_NONE; }
		TARGET As_Target(void) const { return 0; }
		operator UnitType(void) const { return (UnitType)IType; }
};
class VesselClass : public ObjectClass {
	public:
		FacingType PrimaryFacing; int Speed; TARGET NavCom; MissionType Mission; TARGET TarCom; int Strength;
		VesselTypeClass *Class;
		VesselClass(void):PrimaryFacing(FACING_NONE),Speed(0),NavCom(0),Mission(MISSION_NONE),TarCom(0),Strength(0),Class(0){}
		MissionType Get_Mission(void) const { return Mission; }
		TARGET As_Target(void) const { return 0; }
		operator VesselType(void) const { return (VesselType)IType; }
};
class BuildingClass : public ObjectClass {
	public:
		FacingType PrimaryFacing;
		BuildingTypeClass *Class;
		BuildingClass(void):PrimaryFacing(FACING_NONE),Class(0){}
		MissionType Get_Mission(void) const { return MISSION_NONE; }
		TARGET As_Target(void) const { return 0; }
		operator StructType(void) const { return (StructType)IType; }
};
class AircraftClass : public ObjectClass { public: operator AircraftType(void) const { return (AircraftType)IType; } };
class AnimClass : public ObjectClass {
	public:
		TARGET xObject; int OwnerHouse; int Loops;
		AnimClass(void):xObject(0),OwnerHouse(0),Loops(0){}
		operator AnimType(void) const { return (AnimType)IType; }
};
class BulletClass : public ObjectClass { public: operator BulletType(void) const { return (BulletType)IType; } };
class OverlayClass : public ObjectClass { public: operator OverlayType(void) const { return (OverlayType)IType; } };
class SmudgeClass : public ObjectClass { public: operator SmudgeType(void) const { return (SmudgeType)IType; } };
class TemplateClass : public ObjectClass { public: operator TemplateType(void) const { return (TemplateType)IType; } };
class TerrainClass : public ObjectClass { public: operator TerrainType(void) const { return (TerrainType)IType; } };

class MissionClass {
	public:
		static char const * Mission_Name(MissionType order);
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
typedef StubHeapClass<VesselClass> VesselHeapClass;
typedef StubHeapClass<BuildingClass> BuildingHeapClass;
typedef StubHeapClass<HouseClass> HouseHeapClass;
typedef StubHeapClass<AnimClass> AnimHeapClass;
extern InfantryHeapClass Infantry;
extern UnitHeapClass Units;
extern VesselHeapClass Vessels;
extern BuildingHeapClass Buildings;
extern HouseHeapClass Houses;
extern AnimHeapClass Anims;

class LayerClass {
	public:
		ObjectClass *Items[64];
		int Num;
		LayerClass(void) : Num(0) { for (int i=0;i<64;i++) Items[i]=0; }
		int Count(void) const { return Num; }
		ObjectClass * operator[](int index) const { return Items[index]; }
};
class LogicClass {
	public:
		ObjectClass *Items[64];
		int Num;
		LogicClass(void) : Num(0) { for (int i=0;i<64;i++) Items[i]=0; }
		int Count(void) const { return Num; }
		ObjectClass * operator[](int index) const { return Items[index]; }
};
class MapClass {
	public:
		LayerClass Layer[LAYER_COUNT];
		void Input(KeyNumType &input, int &x, int &y);
		void Render(void);
		void Flag_To_Redraw(bool redraw);
};
extern MapClass Map;
extern LogicClass Logic;

/* ---- session / options / rule / scenario ---- */
class CCFileClass {
	public:
		int Write(void const *buf, int size);
		int Read(void *buf, int size);
};
struct NodeNamePlayer {
	HousesType ID;
	int ProcessTime;
	NodeNamePlayer(void) : ID(HOUSE_NONE), ProcessTime(0) {}
};
struct NodeNameType {
	char Name[32];
	NodeNamePlayer Player;
	NodeNameType(void) { Name[0]='\0'; }
};
class PlayerVectorClass {
	public:
		NodeNameType *Items[8];
		int Num;
		PlayerVectorClass(void) : Num(0) { for (int i=0;i<8;i++) Items[i]=0; }
		int Count(void) const { return Num; }
		NodeNameType * operator[](int index) const { return Items[index]; }
};
class SessionClass {
	public:
		GameType Type;
		CommProtocolType CommProtocol;
		cnc_ulong MaxAhead;
		cnc_ulong FrameSendRate;
		int DesiredFrameRate;
		int ProcessTicks;
		int ProcessFrames;
		int LoadGame;
		int EmergencySave;
		int Record;
		int Play;
		unsigned int Attract;
		int MaxPlayers;
		int NumPlayers;
		cnc_long TrapPrintCRC;
		CCFileClass RecordFile;
		PlayerVectorClass Players;
		char LastMessage[128];
		SessionClass(void) : Type(GAME_NORMAL), CommProtocol(COMM_PROTOCOL_MULTI_E_COMP), MaxAhead(0), FrameSendRate(1), DesiredFrameRate(0), ProcessTicks(0), ProcessFrames(0), LoadGame(0), EmergencySave(0), Record(0), Play(0), Attract(0), MaxPlayers(0), NumPlayers(0), TrapPrintCRC(0) { LastMessage[0]='\0'; }
		bool Am_I_Master(void);
};
extern SessionClass Session;
class OptionsClass { public: int GameSpeed; OptionsClass(void):GameSpeed(0){} };
extern OptionsClass Options;
class RuleClass { public: int MaxIQ; int MessageDelay; RuleClass(void):MaxIQ(0),MessageDelay(0){} };
extern RuleClass Rule;
class RandomClass {
	public:
		cnc_ulong Seed;
		RandomClass(void) : Seed(0) {}
		operator cnc_ulong(void) const { return Seed; }
};
class ScenarioClass { public: RandomClass RandomNumber; };
extern ScenarioClass Scen;

/* ---- connection manager (recorder; state in queuestub.cpp) ---- */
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
		void Configure_Debug(int a, int b, int c, char **names, int d, int e);
		void Mono_Debug_Print(int a, int b);
};

/* ---- keyboard ---- */
class KeyboardClass {
	public:
		unsigned short Check(void) const;
		unsigned short Get(void);
};
extern KeyboardClass *Keyboard;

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
class WWMessageBox {
	public:
		int Caption;
		WWMessageBox(int caption=0) : Caption(caption) {}
		int Process(int msg, int b1=0, int b2=0, int b3=0, bool preserve=false);
		int Process(char const *msg, int b1=0, int b2=0, int b3=0, bool preserve=false);
		int Process(char const *msg, char const *b1, char const *b2=0, char const *b3=0, bool preserve=false);
};
char const * Text_String(int string);
void Prog_End(char const *why, bool fatal);
void Emergency_Exit(int code);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void Call_Back(void);
void Net_Reconnect_Dialog(int reconn, int fresh, int oldest_index, cnc_ulong timeval);
void Destroy_Connection(int id, int error);
int Reconnect_Modem(void);
void Keyboard_Process(KeyNumType &input);
void Register_Game_End_Time(void);
void Send_Statistics_Packet(void);
bool Save_Game(int id, char const *descr, bool bargraph=false);

/* ---- globals (EXTERNS.H) ---- */
extern int32_t Frame;
extern bool GameActive;
extern cnc_ulong ScenarioCRC;
extern bool Debug_Print_Events;
extern SpecialDialogType SpecialDialog;

/* TXT_* values reached (CONQUER.H). */
#define TXT_PACKET_TOO_LATE 268
#define TXT_COMPUTER 294
#define TXT_SYSTEM_NOT_RESPONDING 266
#define TXT_SCENARIOS_DO_NOT_MATCH 267
#define TXT_QUEUE_FULL 335
#define TXT_OUT_OF_SYNC 267
#define TXT_ASK_EMERGENCY_SAVE_NOT_RESPONDING 270
#define TXT_ASK_EMERGENCY_SAVE_HUNG_UP 271
#define TXT_MULTIPLAYER_GAME 272
#define TXT_YES 1
#define TXT_NO 2
#define TXT_NONE 0
#define TXT_OK 3
#define TXT_CONTINUE 4
#define TXT_STOP 5

/* ---- harness controls (identical semantics on the Rust side) ---- */
extern "C" {
void CNC_Queue_ResetAll(void);
void CNC_Queue_SetFrame(int v);
int CNC_Queue_GetFrame(void);
void CNC_Queue_SetGameActive(int v);
int CNC_Queue_GetGameActive(void);
void CNC_Queue_SetScenarioCRC(cnc_ulong v);
cnc_ulong CNC_Queue_GetScenarioCRC(void);
void CNC_Queue_SetDebugPrintEvents(int v);
void CNC_Queue_SetSpecialDialog(int v);
void CNC_Queue_PlayerSetId(int id);
void CNC_Queue_PlayerSetHouseClass(int house);
void CNC_Queue_SetTrapPrintCRC(cnc_long v);
int CNC_Queue_EventDataOffset(void);
int CNC_Queue_FrameInfoSize(void);
int CNC_Queue_PlayerGetId(void);
void CNC_Queue_HouseSet(int house, int ishuman, int id, int credits, int power, int drain, int iq, int remap, int actlike, const char *ini);
void CNC_Queue_HouseGet(int house, int *ishuman, int *id, int *credits, int *power, int *drain, int *giver, char *ini, int inicap);
void CNC_Queue_SessionSet(int type, int protocol, int maxahead, int sendrate, int maxplayers, int numplayers, int play, int record, int attract, int loadgame);
void CNC_Queue_SessionGet(int *type, int *protocol, int *maxahead, int *numplayers, int *play, int *loadgame, int *emergency);
void CNC_Queue_SessionSetMaster(int v);
void CNC_Queue_SessionAddPlayer(const char *name, int id, int processtime);
void CNC_Queue_SessionClearPlayers(void);
int CNC_Queue_SessionPlayerCount(void);
int CNC_Queue_SessionPlayerProcessTime(int i);
void CNC_Queue_SetOptionsGameSpeed(int v);
void CNC_Queue_SetRuleMaxIQ(int v);
void CNC_Queue_SetScenSeed(cnc_ulong v);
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
void CNC_Queue_KeyboardSet(int checkval, int getval);
void CNC_Queue_MouseSet(int x, int y);
int CNC_Queue_CallBackCount(void);
int CNC_Queue_ReconnectDialogCount(void);
int CNC_Queue_ReconnectDialogLast(int *reconn, int *fresh, int *oldest, cnc_ulong *timeval);
int CNC_Queue_DestroyConnCount(void);
int CNC_Queue_ReconnectModemSet(int v);
int CNC_Queue_MonoEnableCount(void);
int CNC_Queue_MonoDisableCount(void);
int CNC_Queue_MonoIsEnabled(void);
int CNC_Queue_MonoPrintCount(void);
int CNC_Queue_MonoLastText(char *buf, int cap);
int CNC_Queue_MsgBoxCount(void);
int CNC_Queue_MsgBoxLast(void);
int CNC_Queue_ProgEndCount(void);
int CNC_Queue_EmergencyExitCount(void);
int CNC_Queue_EmergencyExitLast(void);
int CNC_Queue_KeyboardProcessCount(void);
int CNC_Queue_KeyboardProcessLast(void);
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
void CNC_Queue_HeapClear(void);
void CNC_Queue_HeapAddInfantry(void *p);
void CNC_Queue_HeapAddUnit(void *p);
void CNC_Queue_HeapAddVessel(void *p);
void CNC_Queue_HeapAddBuilding(void *p);
void CNC_Queue_HeapAddHouse(void *p);
void CNC_Queue_HeapAddAnim(void *p);
void CNC_Queue_LayerAdd(int layer, void *p);
void CNC_Queue_LogicAdd(void *p);
int CNC_Queue_MapInputCount(void);
int CNC_Queue_MapRenderCount(void);
int CNC_Queue_MapRedrawCount(void);
void CNC_Queue_MapInputSet(int key, int x, int y);
}
#endif
