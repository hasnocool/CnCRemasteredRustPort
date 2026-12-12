#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/QUEUE.CPP: recorder implementations of every
// dependency QUEUE.CPP reaches. Semantics mirror the Rust patch postlude.
#include "queue.h"
#include <stdarg.h>

int32_t Frame = 0;
bool GameActive = false;
cnc_ulong ScenarioCRC = 0;
bool Debug_Print_Events = false;
SpecialDialogType SpecialDialog = SDLG_NONE;
SessionClass Session;
OptionsClass Options;
RuleClass Rule;
ScenarioClass Scen;
MapClass Map;
LogicClass Logic;
InfantryHeapClass Infantry;
UnitHeapClass Units;
VesselHeapClass Vessels;
BuildingHeapClass Buildings;
HouseHeapClass Houses;
AnimHeapClass Anims;
static KeyboardClass KeyboardObj;
KeyboardClass *Keyboard = &KeyboardObj;
static HouseClass PlayerHouseObj;
HouseClass *PlayerPtr = &PlayerHouseObj;
static HouseClass HouseObjs[HOUSE_COUNT];
static HouseTypeClass HouseTypeObjs[HOUSE_COUNT];
static struct HouseInitTag {
	HouseInitTag(void) {
		static const char *names[HOUSE_COUNT] = {
			"Spain","Greece","USSR","England","Ukraine","Germany","France","Turkey",
			"GoodGuy","BadGuy","Neutral","JP",
			"Multi1","Multi2","Multi3","Multi4","Multi5","Multi6","Multi7","Multi8"};
		for (int i = 0; i < HOUSE_COUNT; i++) {
			HouseTypeObjs[i].House = (HousesType)i;
			strncpy(HouseTypeObjs[i].IniName, names[i], 31); HouseTypeObjs[i].IniName[31]='\0';
			HouseObjs[i].Class = &HouseTypeObjs[i];
			strncpy(HouseObjs[i].IniName, names[i], 31); HouseObjs[i].IniName[31]='\0';
			HouseObjs[i].ID = (unsigned int)i;
			HouseObjs[i].ActLike = (HousesType)i;
		}
	}
} HouseInitObj;

HouseClass * HouseClass::As_Pointer(HousesType h) {
	if ((int)h < 0 || (int)h >= HOUSE_COUNT) return 0;
	return &HouseObjs[h];
}
static int ParanoidCount = 0;
void HouseClass::Computer_Paranoid(void) { ParanoidCount++; }
char const * MissionClass::Mission_Name(MissionType order) {
	static const char *names[] = {"Sleep","Attack","Move","QMove","Retreat","Guard","Sticky","Enter","Capture","Harvest","Guard Area","Return","Stop","Ambush","Hunt","Unload","Sabotage","Construction","Deconstruction","Repair","Rescue","Missile","Harmless"};
	if ((int)order < 0 || (int)order >= 23) return "None";
	return names[(int)order];
}
static int MasterFlag = 0;
bool SessionClass::Am_I_Master(void) { return MasterFlag != 0; }

/* ---- EventClass ---- */
unsigned char EventClass::EventLength[EventClass::LAST_EVENT] = {
	0, size_of(EventClass, Data.General), size_of(EventClass, Data.MegaMission),
	size_of(EventClass, Data.MegaMission_F), size_of(EventClass, Data.Target),
	size_of(EventClass, Data.Target), 0, 0,
	size_of(EventClass, Data.Place), 0, size_of(EventClass, Data.General),
	size_of(EventClass, Data.Specific), size_of(EventClass, Data.Specific.Type),
	size_of(EventClass, Data.Specific.Type), size_of(EventClass, Data.Target),
	size_of(EventClass, Data.Special), 0, size_of(EventClass, Data.Anim),
	size_of(EventClass, Data.Target), size_of(EventClass, Data.Target),
	size_of(EventClass, Data.SellCell), size_of(EventClass, Data.Options), 0, 0,
	size_of(EventClass, Data.FrameInfo.Delay), size_of(EventClass, Data.FrameInfo),
	0, size_of(EventClass, Data.NavCom), size_of(EventClass, Data.Variable.Size),
	size_of(EventClass, Data.Timing), size_of(EventClass, Data.ProcessTime), 0, 0
};
char *EventClass::EventNames[EventClass::LAST_EVENT] = {
	"EMPTY","ALLY","MEGAMISSION","MEGAMISSION_F","IDLE","SCATTER","DESTRUCT",
	"DEPLOY","PLACE","OPTIONS","GAMESPEED","PRODUCE","SUSPEND","ABANDON",
	"PRIMARY","SPECIAL_PLACE","EXIT","ANIMATION","REPAIR","SELL","SELLCELL",
	"SPECIAL","FRAMESYNC","MESSAGE","RESPONSE_TIME","FRAMEINFO","SAVEGAME",
	"ARCHIVE","ADDPLAYER","TIMING","PROCESS_TIME","PROPOSE_DRAW","RETRACT_DRAW"
};
EventClass::EventClass(void) { Type = EMPTY; Frame = 0; ID = 0; IsExecuted = 0; memset(&Data, 0, sizeof(Data)); }
EventClass::EventClass(EventType type) { Type = EMPTY; Frame = 0; ID = 0; IsExecuted = 0; memset(&Data, 0, sizeof(Data)); ID = PlayerPtr->ID; Type = type; Frame = ::Frame; }
EventClass::EventClass(TargetClass src, MissionType mission, TargetClass target, TargetClass destination) {
	Type = EMPTY; Frame = 0; ID = 0; IsExecuted = 0; memset(&Data, 0, sizeof(Data));
	ID = PlayerPtr->ID; Type = MEGAMISSION; Frame = ::Frame;
	Data.MegaMission.Whom = src; Data.MegaMission.Mission = mission;
	Data.MegaMission.Target = target; Data.MegaMission.Destination = destination;
}
EventClass::EventClass(TargetClass src, MissionType mission, TargetClass target, TargetClass destination, SpeedType speed, MPHType maxspeed) {
	Type = EMPTY; Frame = 0; ID = 0; IsExecuted = 0; memset(&Data, 0, sizeof(Data));
	ID = PlayerPtr->ID; Type = MEGAMISSION_F; Frame = ::Frame;
	Data.MegaMission_F.Whom = src; Data.MegaMission_F.Mission = mission;
	Data.MegaMission_F.Target = TargetClass(target); Data.MegaMission_F.Destination = TargetClass(destination);
	Data.MegaMission_F.Speed = speed; Data.MegaMission_F.MaxSpeed = maxspeed;
}
static int ExecRecType[512]; static unsigned int ExecRecFrame[512]; static unsigned int ExecRecId[512];
static int ExecRecWhom[512]; static int ExecRecMission[512]; static int ExecRecN = 0;
void EventClass::Execute(void) {
	if (ExecRecN < 512) {
		ExecRecType[ExecRecN] = (int)Type; ExecRecFrame[ExecRecN] = Frame; ExecRecId[ExecRecN] = ID;
		ExecRecWhom[ExecRecN] = (int)Data.MegaMission.Whom.As_Target();
		ExecRecMission[ExecRecN] = (int)Data.MegaMission.Mission;
		ExecRecN++;
	}
}

/* ---- QueueClass<T,size> (QUEUE.H bodies) ---- */
template<class T, int size> QueueClass<T,size>::QueueClass(void) : Count(0), Head(0), Tail(0) { Init(); }
template<class T, int size> void QueueClass<T,size>::Init(void) { Count = 0; Head = 0; Tail = 0; }
template<class T, int size> int QueueClass<T,size>::Add(T const &q) {
	if (Count < size) { Array[Tail] = q; Tail = (Tail + 1) & (size - 1); Count = Count + 1; return 1; }
	return 0;
}
template<class T, int size> int QueueClass<T,size>::Next(void) {
	if (Count) { Head = (Head + 1) & (size - 1); Count = Count - 1; }
	return Count;
}
template<class T, int size> T & QueueClass<T,size>::operator[](int index) { return Array[(Head + index) & (size - 1)]; }
template<class T, int size> T & QueueClass<T,size>::First(void) { return Array[Head]; }
template<class T, int size> int QueueClass<T,size>::Get_Head(void) { return Head; }
template<class T, int size> int QueueClass<T,size>::Get_Tail(void) { return Tail; }
template<class T, int size> T * QueueClass<T,size>::Get_Array(void) { return Array; }
template class QueueClass<EventClass, MAX_EVENTS>;
template class QueueClass<EventClass, (MAX_EVENTS * 64)>;
QueueClass<EventClass, MAX_EVENTS> OutList;
QueueClass<EventClass, (MAX_EVENTS * 64)> DoList;

/* ---- ConnMan recorder ---- */
static int ConnIDs[8]; static int ConnNum = 0;
static int ConnServiceCount = 0; static int ConnSendCount = 0;
static int ConnLastLen = 0; static int ConnLastAck = 0;
static unsigned char ConnSentBuf[65536]; static int ConnSentLen = 0;
static cnc_ulong ConnRespTime = 0; static int ConnPrivNumSend = 0;
static cnc_ulong ConnTimingRetry = 0; static int ConnTimingRetries = 0; static cnc_ulong ConnTimingTimeout = 0;
struct InMsg { unsigned char Data[4096]; int Len; int Id; };
static InMsg InQueue[16]; static int InHead = 0; static int InTail = 0;
int ConnManClass::Num_Connections(void) const { return ConnNum; }
int ConnManClass::Connection_ID(int index) const { return (index >= 0 && index < ConnNum) ? ConnIDs[index] : -1; }
int ConnManClass::Connection_Index(int id) const { for (int i=0;i<ConnNum;i++) if (ConnIDs[i]==id) return i; return -1; }
void ConnManClass::Service(void) { ConnServiceCount++; }
int ConnManClass::Get_Private_Message(char *buf, int *len, int *id) {
	if (InHead >= InTail) return 0;
	memcpy(buf, InQueue[InHead].Data, InQueue[InHead].Len);
	*len = InQueue[InHead].Len; *id = InQueue[InHead].Id; InHead++; return 1;
}
void ConnManClass::Send_Private_Message(void *buf, int len, int ack_req) {
	ConnSendCount++; ConnLastLen = len; ConnLastAck = ack_req;
	if (len > 0) { int n = len < 65536 ? len : 65536; memcpy(ConnSentBuf, buf, n); ConnSentLen = n; }
}
int ConnManClass::Private_Num_Send(void) const { return ConnPrivNumSend; }
cnc_ulong ConnManClass::Response_Time(void) const { return ConnRespTime; }
void ConnManClass::Set_Timing(cnc_ulong retry, int maxretries, cnc_ulong timeout) {
	ConnTimingRetry = retry; ConnTimingRetries = maxretries; ConnTimingTimeout = timeout;
}
void ConnManClass::Reset_Response_Time(void) {}
void ConnManClass::Configure_Debug(int, int, int, char **, int, int) {}
void ConnManClass::Mono_Debug_Print(int, int) {}

/* ---- keyboard / mouse / mono / misc recorders ---- */
static unsigned short KbdCheckVal = 0; static unsigned short KbdGetVal = 0;
unsigned short KeyboardClass::Check(void) const { return KbdCheckVal; }
unsigned short KeyboardClass::Get(void) { return KbdGetVal; }
static int MouseXVal = 0; static int MouseYVal = 0;
int Get_Mouse_X(void) { return MouseXVal; }
int Get_Mouse_Y(void) { return MouseYVal; }
static int MonoEnableN = 0; static int MonoDisableN = 0; static bool MonoEnabled = false;
static int MonoPrintN = 0; static char MonoLast[512];
void MonoClass::Enable(void) { MonoEnableN++; MonoEnabled = true; }
void MonoClass::Disable(void) { MonoDisableN++; MonoEnabled = false; }
bool MonoClass::Is_Enabled(void) { return MonoEnabled; }
int Mono_Printf(char const *string, ...) {
	char buf[512]; va_list ap; va_start(ap, string);
	vsnprintf(buf, sizeof(buf), string, ap); va_end(ap);
	strncpy(MonoLast, buf, 511); MonoLast[511]='\0'; MonoPrintN++;
	return (int)strlen(buf);
}
static int MonoCursorX = 0; static int MonoCursorY = 0;
void Mono_Set_Cursor(int x, int y) { MonoCursorX = x; MonoCursorY = y; (void)MonoCursorX; (void)MonoCursorY; }
void Mono_Clear_Screen(void) {}
static int MsgBoxN = 0; static int MsgBoxLast = 0;
int WWMessageBox::Process(int msg, int, int, int, bool) { MsgBoxN++; MsgBoxLast = msg; return 0; }
int WWMessageBox::Process(char const *, int, int, int, bool) { MsgBoxN++; MsgBoxLast = -2; return 0; }
int WWMessageBox::Process(char const *, char const *, char const *, char const *, bool) { MsgBoxN++; MsgBoxLast = -3; return 0; }
char const * Text_String(int string) { return string == TXT_COMPUTER ? "Computer" : ""; }
static int ProgEndN = 0; static int EmergencyExitN = 0; static int EmergencyExitLast = 0;
void Prog_End(char const *, bool) { ProgEndN++; }
void Emergency_Exit(int code) { EmergencyExitN++; EmergencyExitLast = code; }
static int CallBackN = 0;
void Call_Back(void) { CallBackN++; }
static int ReconnectDlgN = 0; static int RDReconn = 0; static int RDFresh = 0; static int RDOldest = 0; static cnc_ulong RDTime = 0;
void Net_Reconnect_Dialog(int reconn, int fresh, int oldest_index, cnc_ulong timeval) {
	ReconnectDlgN++; RDReconn = reconn; RDFresh = fresh; RDOldest = oldest_index; RDTime = timeval;
}
static int DestroyConnN = 0;
void Destroy_Connection(int id, int) {
	DestroyConnN++;
	for (int i = 0; i < ConnNum; i++) if (ConnIDs[i] == id) {
		for (int j = i; j < ConnNum - 1; j++) ConnIDs[j] = ConnIDs[j+1];
		ConnNum--; break;
	}
}
static int ReconnectModemVal = 0;
int Reconnect_Modem(void) { return ReconnectModemVal; }
static int KbdProcessN = 0; static int KbdProcessLast = 0;
void Keyboard_Process(KeyNumType &input) { KbdProcessN++; KbdProcessLast = (int)input; }
void Register_Game_End_Time(void) {}
void Send_Statistics_Packet(void) {}
bool Save_Game(int, char const *, bool) { return true; }

/* ---- record file (in-memory) ---- */
static unsigned char RecBuf[1 << 20]; static int RecLen = 0; static int RecWritePos = 0; static int RecReadPos = 0;
int CCFileClass::Write(void const *buf, int size) {
	if (size <= 0) return 0;
	if (RecWritePos + size > (1 << 20)) size = (1 << 20) - RecWritePos;
	memcpy(RecBuf + RecWritePos, buf, size); RecWritePos += size;
	if (RecWritePos > RecLen) RecLen = RecWritePos;
	return size;
}
int CCFileClass::Read(void *buf, int size) {
	if (size <= 0 || RecReadPos >= RecLen) return 0;
	int n = size; if (RecReadPos + n > RecLen) n = RecLen - RecReadPos;
	memcpy(buf, RecBuf + RecReadPos, n); RecReadPos += n; return n;
}

/* ---- map ---- */
static int MapInputN = 0; static int MapRenderN = 0; static int MapRedrawN = 0;
static int MapInputKey = 0; static int MapInputX = 0; static int MapInputY = 0;
void MapClass::Input(KeyNumType &input, int &x, int &y) { MapInputN++; input = (KeyNumType)MapInputKey; x = MapInputX; y = MapInputY; }
void MapClass::Render(void) { MapRenderN++; }
void MapClass::Flag_To_Redraw(bool) { MapRedrawN++; }

/* ---- CNC controls ---- */
void CNC_Queue_ResetAll(void) {
	Frame = 0; GameActive = false; ScenarioCRC = 0; Debug_Print_Events = false; SpecialDialog = SDLG_NONE;
	PlayerHouseObj = HouseClass(); PlayerPtr = &PlayerHouseObj;
	for (int i = 0; i < HOUSE_COUNT; i++) {
		HouseObjs[i].IsHuman = false; HouseObjs[i].IsGiverUpper = false;
		HouseObjs[i].Credits = 0; HouseObjs[i].Power = 0; HouseObjs[i].Drain = 0; HouseObjs[i].IQ = 0; HouseObjs[i].RemapColor = 0;
	}
	Session = SessionClass(); Options = OptionsClass(); Rule = RuleClass(); Scen = ScenarioClass();
	MasterFlag = 0; ParanoidCount = 0;
	ConnNum = 0; ConnServiceCount = 0; ConnSendCount = 0; ConnLastLen = 0; ConnLastAck = 0; ConnSentLen = 0;
	ConnRespTime = 0; ConnPrivNumSend = 0; ConnTimingRetry = 0; ConnTimingRetries = 0; ConnTimingTimeout = 0;
	InHead = 0; InTail = 0;
	KbdCheckVal = 0; KbdGetVal = 0; MouseXVal = 0; MouseYVal = 0;
	MonoEnableN = 0; MonoDisableN = 0; MonoEnabled = false; MonoPrintN = 0; MonoLast[0]='\0';
	MsgBoxN = 0; MsgBoxLast = 0; ProgEndN = 0; EmergencyExitN = 0; EmergencyExitLast = 0;
	CallBackN = 0; ReconnectDlgN = 0; DestroyConnN = 0; ReconnectModemVal = 0;
	KbdProcessN = 0; KbdProcessLast = 0;
	RecLen = 0; RecWritePos = 0; RecReadPos = 0;
	MapInputN = 0; MapRenderN = 0; MapRedrawN = 0; MapInputKey = 0; MapInputX = 0; MapInputY = 0;
	ExecRecN = 0;
	Infantry.Num = 0; Units.Num = 0; Vessels.Num = 0; Buildings.Num = 0; Houses.Num = 0; Anims.Num = 0;
	for (int i = 0; i < LAYER_COUNT; i++) Map.Layer[i].Num = 0;
	Logic.Num = 0;
	CNC_Queue_ListsReset();
}
void CNC_Queue_SetFrame(int v) { Frame = v; }
int CNC_Queue_GetFrame(void) { return Frame; }
void CNC_Queue_SetGameActive(int v) { GameActive = v != 0; }
int CNC_Queue_GetGameActive(void) { return GameActive ? 1 : 0; }
void CNC_Queue_SetScenarioCRC(cnc_ulong v) { ScenarioCRC = v; }
cnc_ulong CNC_Queue_GetScenarioCRC(void) { return ScenarioCRC; }
void CNC_Queue_SetDebugPrintEvents(int v) { Debug_Print_Events = v != 0; }
void CNC_Queue_SetSpecialDialog(int v) { SpecialDialog = (SpecialDialogType)v; }
void CNC_Queue_PlayerSetId(int id) { PlayerPtr->ID = (unsigned int)id; }
void CNC_Queue_PlayerSetHouseClass(int house) { if (house >= 0 && house < HOUSE_COUNT) PlayerPtr->Class = &HouseTypeObjs[house]; }
void CNC_Queue_SetTrapPrintCRC(cnc_long v) { Session.TrapPrintCRC = v; }
int CNC_Queue_EventDataOffset(void) { return (int)offsetof(EventClass, Data); }
int CNC_Queue_FrameInfoSize(void) { return (int)size_of(EventClass, Data.FrameInfo); }
int CNC_Queue_PlayerGetId(void) { return (int)PlayerPtr->ID; }
void CNC_Queue_HouseSet(int house, int ishuman, int id, int credits, int power, int drain, int iq, int remap, int actlike, const char *ini) {
	if (house < 0 || house >= HOUSE_COUNT) return;
	HouseClass *h = &HouseObjs[house];
	h->IsHuman = ishuman != 0; h->ID = (unsigned int)id; h->Credits = credits; h->Power = power; h->Drain = drain;
	h->IQ = iq; h->RemapColor = remap; h->ActLike = (HousesType)actlike;
	if (ini) { strncpy(h->IniName, ini, 31); h->IniName[31]='\0'; }
}
void CNC_Queue_HouseGet(int house, int *ishuman, int *id, int *credits, int *power, int *drain, int *giver, char *ini, int inicap) {
	if (house < 0 || house >= HOUSE_COUNT) return;
	HouseClass *h = &HouseObjs[house];
	*ishuman = h->IsHuman ? 1 : 0; *id = (int)h->ID; *credits = h->Credits; *power = h->Power; *drain = h->Drain; *giver = h->IsGiverUpper ? 1 : 0;
	if (ini && inicap > 0) { strncpy(ini, h->IniName, inicap - 1); ini[inicap-1]='\0'; }
}
void CNC_Queue_SessionSet(int type, int protocol, int maxahead, int sendrate, int maxplayers, int numplayers, int play, int record, int attract, int loadgame) {
	Session.Type = (GameType)type; Session.CommProtocol = (CommProtocolType)protocol;
	Session.MaxAhead = (cnc_ulong)maxahead; Session.FrameSendRate = (cnc_ulong)sendrate;
	Session.MaxPlayers = maxplayers; Session.NumPlayers = numplayers; Session.Play = play; Session.Record = record;
	Session.Attract = (unsigned int)attract; Session.LoadGame = loadgame;
}
void CNC_Queue_SessionGet(int *type, int *protocol, int *maxahead, int *numplayers, int *play, int *loadgame, int *emergency) {
	*type = (int)Session.Type; *protocol = (int)Session.CommProtocol; *maxahead = (int)Session.MaxAhead;
	*numplayers = Session.NumPlayers; *play = Session.Play; *loadgame = Session.LoadGame; *emergency = Session.EmergencySave;
}
void CNC_Queue_SessionSetMaster(int v) { MasterFlag = v; }
static NodeNameType PlayerNodes[8];
void CNC_Queue_SessionAddPlayer(const char *name, int id, int processtime) {
	int i = Session.Players.Num; if (i >= 8) return;
	strncpy(PlayerNodes[i].Name, name ? name : "", 31); PlayerNodes[i].Name[31]='\0';
	PlayerNodes[i].Player.ID = (HousesType)id; PlayerNodes[i].Player.ProcessTime = processtime;
	Session.Players.Items[i] = &PlayerNodes[i]; Session.Players.Num = i + 1;
}
void CNC_Queue_SessionClearPlayers(void) { Session.Players.Num = 0; }
int CNC_Queue_SessionPlayerCount(void) { return Session.Players.Num; }
int CNC_Queue_SessionPlayerProcessTime(int i) { return (i>=0 && i<Session.Players.Num) ? Session.Players.Items[i]->Player.ProcessTime : 0; }
void CNC_Queue_SetOptionsGameSpeed(int v) { Options.GameSpeed = v; }
void CNC_Queue_SetRuleMaxIQ(int v) { Rule.MaxIQ = v; }
void CNC_Queue_SetScenSeed(cnc_ulong v) { Scen.RandomNumber.Seed = v; }
void CNC_Queue_ConnSetup(int n, const int *ids) {
	ConnNum = n < 8 ? n : 8;
	for (int i = 0; i < ConnNum; i++) ConnIDs[i] = ids ? ids[i] : i;
}
void CNC_Queue_ConnPushIncoming(const void *buf, int len, int id) {
	if (InTail >= 16) return;
	int n = len < 4096 ? len : 4096;
	memcpy(InQueue[InTail].Data, buf, n); InQueue[InTail].Len = len; InQueue[InTail].Id = id; InTail++;
}
void CNC_Queue_ConnClearIncoming(void) { InHead = 0; InTail = 0; }
int CNC_Queue_ConnNumConnections(void) { return ConnNum; }
int CNC_Queue_ConnServiceCount(void) { return ConnServiceCount; }
int CNC_Queue_ConnSendCount(void) { return ConnSendCount; }
int CNC_Queue_ConnLastSendLen(void) { return ConnLastLen; }
int CNC_Queue_ConnLastAck(void) { return ConnLastAck; }
int CNC_Queue_ConnSentBytes(void *buf, int cap) { int n = ConnSentLen < cap ? ConnSentLen : cap; memcpy(buf, ConnSentBuf, n); return ConnSentLen; }
void CNC_Queue_SetResponseTime(cnc_ulong v) { ConnRespTime = v; }
void CNC_Queue_SetPrivateNumSend(int v) { ConnPrivNumSend = v; }
void CNC_Queue_ConnGetTiming(cnc_ulong *retry, int *maxretries, cnc_ulong *timeout) { *retry = ConnTimingRetry; *maxretries = ConnTimingRetries; *timeout = ConnTimingTimeout; }
void CNC_Queue_KeyboardSet(int checkval, int getval) { KbdCheckVal = (unsigned short)checkval; KbdGetVal = (unsigned short)getval; }
void CNC_Queue_MouseSet(int x, int y) { MouseXVal = x; MouseYVal = y; }
int CNC_Queue_CallBackCount(void) { return CallBackN; }
int CNC_Queue_ReconnectDialogCount(void) { return ReconnectDlgN; }
int CNC_Queue_ReconnectDialogLast(int *reconn, int *fresh, int *oldest, cnc_ulong *timeval) {
	*reconn = RDReconn; *fresh = RDFresh; *oldest = RDOldest; *timeval = RDTime; return ReconnectDlgN;
}
int CNC_Queue_DestroyConnCount(void) { return DestroyConnN; }
int CNC_Queue_ReconnectModemSet(int v) { int o = ReconnectModemVal; ReconnectModemVal = v; return o; }
int CNC_Queue_MonoEnableCount(void) { return MonoEnableN; }
int CNC_Queue_MonoDisableCount(void) { return MonoDisableN; }
int CNC_Queue_MonoIsEnabled(void) { return MonoEnabled ? 1 : 0; }
int CNC_Queue_MonoPrintCount(void) { return MonoPrintN; }
int CNC_Queue_MonoLastText(char *buf, int cap) { if (cap>0){ strncpy(buf, MonoLast, cap-1); buf[cap-1]='\0'; } return (int)strlen(MonoLast); }
int CNC_Queue_MsgBoxCount(void) { return MsgBoxN; }
int CNC_Queue_MsgBoxLast(void) { return MsgBoxLast; }
int CNC_Queue_ProgEndCount(void) { return ProgEndN; }
int CNC_Queue_EmergencyExitCount(void) { return EmergencyExitN; }
int CNC_Queue_EmergencyExitLast(void) { return EmergencyExitLast; }
int CNC_Queue_KeyboardProcessCount(void) { return KbdProcessN; }
int CNC_Queue_KeyboardProcessLast(void) { return KbdProcessLast; }
void CNC_Queue_RecFileReset(void) { RecLen = 0; RecWritePos = 0; RecReadPos = 0; }
void CNC_Queue_RecFileRewind(void) { RecReadPos = 0; }
int CNC_Queue_RecFileLen(void) { return RecLen; }
int CNC_Queue_RecFileBytes(void *buf, int cap) { int n = RecLen < cap ? RecLen : cap; memcpy(buf, RecBuf, n); return RecLen; }
void CNC_Queue_ExecRecordReset(void) { ExecRecN = 0; }
int CNC_Queue_ExecCount(void) { return ExecRecN; }
int CNC_Queue_ExecType(int i) { return (i>=0&&i<ExecRecN)?ExecRecType[i]:0; }
int CNC_Queue_ExecFrame(int i) { return (i>=0&&i<ExecRecN)?(int)ExecRecFrame[i]:0; }
int CNC_Queue_ExecId(int i) { return (i>=0&&i<ExecRecN)?(int)ExecRecId[i]:0; }
int CNC_Queue_ExecWhom(int i) { return (i>=0&&i<ExecRecN)?ExecRecWhom[i]:0; }
int CNC_Queue_ExecMission(int i) { return (i>=0&&i<ExecRecN)?ExecRecMission[i]:0; }
void CNC_Queue_HeapClear(void) { Infantry.Num=0; Units.Num=0; Vessels.Num=0; Buildings.Num=0; Houses.Num=0; Anims.Num=0; for(int i=0;i<LAYER_COUNT;i++) Map.Layer[i].Num=0; Logic.Num=0; }
void CNC_Queue_HeapAddInfantry(void *p) { if (Infantry.Num<64) Infantry.Items[Infantry.Num++]=(InfantryClass*)p; }
void CNC_Queue_HeapAddUnit(void *p) { if (Units.Num<64) Units.Items[Units.Num++]=(UnitClass*)p; }
void CNC_Queue_HeapAddVessel(void *p) { if (Vessels.Num<64) Vessels.Items[Vessels.Num++]=(VesselClass*)p; }
void CNC_Queue_HeapAddBuilding(void *p) { if (Buildings.Num<64) Buildings.Items[Buildings.Num++]=(BuildingClass*)p; }
void CNC_Queue_HeapAddHouse(void *p) { if (Houses.Num<64) Houses.Items[Houses.Num++]=(HouseClass*)p; }
void CNC_Queue_HeapAddAnim(void *p) { if (Anims.Num<64) Anims.Items[Anims.Num++]=(AnimClass*)p; }
void CNC_Queue_LayerAdd(int layer, void *p) { if (layer>=0&&layer<LAYER_COUNT&&Map.Layer[layer].Num<64) Map.Layer[layer].Items[Map.Layer[layer].Num++]=(ObjectClass*)p; }
void CNC_Queue_LogicAdd(void *p) { if (Logic.Num<64) Logic.Items[Logic.Num++]=(ObjectClass*)p; }
int CNC_Queue_MapInputCount(void) { return MapInputN; }
int CNC_Queue_MapRenderCount(void) { return MapRenderN; }
int CNC_Queue_MapRedrawCount(void) { return MapRedrawN; }
void CNC_Queue_MapInputSet(int key, int x, int y) { MapInputKey=key; MapInputX=x; MapInputY=y; }

/* ---- queue list controls ---- */
void CNC_Queue_ListsReset(void) { OutList.Init(); DoList.Init(); }
int CNC_Queue_OutCount(void) { return OutList.Count; }
int CNC_Queue_DoCount(void) { return DoList.Count; }
static EventClass *OutAt(int i) { return &OutList[i]; }
static EventClass *DoAt(int i) { return &DoList[i]; }
int CNC_Queue_OutType(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Type:0; }
int CNC_Queue_DoType(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Type:0; }
unsigned int CNC_Queue_OutFrame(int i) { return (i>=0&&i<OutList.Count)?OutList[i].Frame:0; }
unsigned int CNC_Queue_DoFrame(int i) { return (i>=0&&i<DoList.Count)?DoList[i].Frame:0; }
unsigned int CNC_Queue_OutId(int i) { return (i>=0&&i<OutList.Count)?OutList[i].ID:0; }
unsigned int CNC_Queue_DoId(int i) { return (i>=0&&i<DoList.Count)?DoList[i].ID:0; }
int CNC_Queue_OutExecuted(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].IsExecuted:0; }
int CNC_Queue_DoExecuted(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].IsExecuted:0; }
int CNC_Queue_OutWhom(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Whom.As_Target():0; }
int CNC_Queue_DoWhom(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Whom.As_Target():0; }
int CNC_Queue_OutMission(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Mission:0; }
int CNC_Queue_DoMission(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Mission:0; }
int CNC_Queue_OutTarget(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Target.As_Target():0; }
int CNC_Queue_DoTarget(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Target.As_Target():0; }
int CNC_Queue_OutDest(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Destination.As_Target():0; }
int CNC_Queue_DoDest(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Destination.As_Target():0; }
int CNC_Queue_OutSpeed(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission_F.Speed:0; }
int CNC_Queue_OutMaxSpeed(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission_F.MaxSpeed:0; }
cnc_ulong CNC_Queue_DoCRC(int i) { return (i>=0&&i<DoList.Count)?DoList[i].Data.FrameInfo.CRC:0; }
int CNC_Queue_DoCmdCount(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.FrameInfo.CommandCount:0; }
int CNC_Queue_DoDelay(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.FrameInfo.Delay:0; }
void CNC_Queue_DoAddRaw(int type, unsigned int frame, unsigned int id, int executed) {
	EventClass ev; memset(&ev.Data,0,sizeof(ev.Data));
	ev.Type=(EventClass::EventType)type; ev.Frame=frame; ev.ID=id; ev.IsExecuted=(unsigned)executed;
	DoList.Add(ev);
}
void CNC_Queue_OutAddRaw(int type, unsigned int frame, unsigned int id, int executed) {
	EventClass ev; memset(&ev.Data,0,sizeof(ev.Data));
	ev.Type=(EventClass::EventType)type; ev.Frame=frame; ev.ID=id; ev.IsExecuted=(unsigned)executed;
	OutList.Add(ev);
}
void CNC_Queue_DoSetFrameInfo(int i, cnc_ulong crc, int cmdcount, int delay) {
	if (i<0||i>=DoList.Count) return;
	DoList[i].Data.FrameInfo.CRC=crc; DoList[i].Data.FrameInfo.CommandCount=(unsigned short)cmdcount; DoList[i].Data.FrameInfo.Delay=(unsigned char)delay;
}
void CNC_Queue_EventWriteFields(void *evp, int type, unsigned int frame, unsigned int id, int executed, int whom, int mission, int target, int dest) {
	EventClass ev; memset(&ev.Data,0,sizeof(ev.Data));
	ev.Type=(EventClass::EventType)type; ev.Frame=frame; ev.ID=id; ev.IsExecuted=(unsigned)executed;
	ev.Data.MegaMission.Whom=TargetClass((TARGET)whom); ev.Data.MegaMission.Mission=(MissionType)mission;
	ev.Data.MegaMission.Target=TargetClass((TARGET)target); ev.Data.MegaMission.Destination=TargetClass((TARGET)dest);
	memcpy(evp,&ev,sizeof(EventClass));
}
void CNC_Queue_EventReadFields(const void *evp, int *type, unsigned int *frame, unsigned int *id, int *executed, int *whom, int *mission, int *target, int *dest) {
	const EventClass *ev=(const EventClass*)evp;
	*type=(int)ev->Type; *frame=ev->Frame; *id=ev->ID; *executed=(int)ev->IsExecuted;
	*whom=(int)ev->Data.MegaMission.Whom.As_Target(); *mission=(int)ev->Data.MegaMission.Mission;
	*target=(int)ev->Data.MegaMission.Target.As_Target(); *dest=(int)ev->Data.MegaMission.Destination.As_Target();
}
