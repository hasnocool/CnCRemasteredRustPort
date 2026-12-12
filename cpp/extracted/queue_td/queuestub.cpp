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
GameType GameToPlay = GAME_NORMAL;
int PlaybackGame = 0;
int RecordGame = 0;
int AllowAttract = 0;
CommProtocolType CommProtocol = COMM_PROTOCOL_SINGLE_NO_COMP;
cnc_ulong FrameSendRate = 1;
cnc_ulong MPlayerMaxAhead = 0;
int MPlayerMax = 0;
int MPlayerCount = 0;
unsigned char MPlayerLocalID = 0;
unsigned char MPlayerID[MAX_PLAYERS];
HousesType MPlayerHouses[MAX_PLAYERS];
char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
int TheirProcessTime[MAX_PLAYERS - 1];
int DesiredFrameRate = 0;
int ProcessTicks = 0;
int ProcessFrames = 0;
char *MetaPacket = 0;
int MetaSize = 0;
SpecialDialogType SpecialDialog = SDLG_NONE;
int NewMaxAheadFrame1 = 0;
int NewMaxAheadFrame2 = 0;
bool GameStatisticsPacketSent = false;
bool ConnectionLost = false;
OptionsClass Options;
MapClass Map;
InfantryHeapClass Infantry;
UnitHeapClass Units;
BuildingHeapClass Buildings;
ConnManClass Ipx;
CCFileClass RecordFile;
static WWMouseClass WWMouseObj;
WWMouseClass *WWMouse = &WWMouseObj;
GraphicViewPortClass HidPage;
SurfaceMonitorClass AllSurfaces;
static HouseClass HouseObjs[HOUSE_COUNT];
static HouseTypeClass HouseTypeObjs[HOUSE_COUNT];
HouseClass *PlayerPtr = &HouseObjs[0];
HouseHeapClass::HouseHeapClass(void) : Num(0) {
	for (int i = 0; i < 64; i++) Items[i] = 0;
}
int HouseHeapClass::Count(void) const { return Num; }
void * HouseHeapClass::Active_Ptr(int index) const { return (index>=0 && index<Num) ? (void*)Items[index] : 0; }
int HouseHeapClass::ID(HouseClass *p) const {
	for (int i = 0; i < Num; i++) if (Items[i] == p) return i;
	return -1;
}
HouseHeapClass Houses;
static struct HouseInitTag {
	HouseInitTag(void) {
		static const char *names[HOUSE_COUNT] = {
			"GoodGuy","BadGuy","Neutral","JP",
			"Multi1","Multi2","Multi3","Multi4","Multi5","Multi6"};
		for (int i = 0; i < HOUSE_COUNT; i++) {
			HouseTypeObjs[i].House = (HousesType)i;
			strncpy(HouseTypeObjs[i].IniName, names[i], 31); HouseTypeObjs[i].IniName[31]='\0';
			HouseObjs[i].Class = &HouseTypeObjs[i];
			strncpy(HouseObjs[i].IniName, names[i], 31); HouseObjs[i].IniName[31]='\0';
			Houses.Items[i] = &HouseObjs[i];
		}
		Houses.Num = HOUSE_COUNT;
		for (int i = 0; i < MAX_PLAYERS; i++) {
			MPlayerID[i] = 0;
			MPlayerHouses[i] = HOUSE_NONE;
			MPlayerNames[i][0] = '\0';
		}
		for (int i = 0; i < MAX_PLAYERS - 1; i++) TheirProcessTime[i] = 0;
	}
} HouseInitObj;
HouseClass * HouseClass::As_Pointer(HousesType h) {
	if ((int)h < 0 || (int)h >= HOUSE_COUNT) return 0;
	return &HouseObjs[h];
}
cnc_long CountDownTimerClass::Set(cnc_long set, int start) { DelayTime = set; Started = start != 0; return set; }
cnc_long CountDownTimerClass::Time(void) const { return DelayTime; }
cnc_long CountDownTimerClass::Reset(int start) { DelayTime = 0; Started = start != 0; return 0; }
cnc_long CountDownTimerClass::Stop(void) { Started = false; return Time(); }
cnc_long CountDownTimerClass::Start(void) { Started = true; return Time(); }
/* ---- EventClass ---- */
unsigned char EventClass::EventLength[EventClass::LAST_EVENT] = {
	0, size_of(EventClass, Data.General), size_of(EventClass, Data.MegaMission),
	size_of(EventClass, Data.Target), size_of(EventClass, Data.Target), 0, 0,
	size_of(EventClass, Data.Place), 0, size_of(EventClass, Data.General),
	size_of(EventClass, Data.Specific), size_of(EventClass, Data.Specific.Type),
	size_of(EventClass, Data.Specific.Type), size_of(EventClass, Data.Target),
	size_of(EventClass, Data.Special), 0, size_of(EventClass, Data.Anim),
	size_of(EventClass, Data.Target), size_of(EventClass, Data.Target),
	size_of(EventClass, Data.Options), 0, 0,
	size_of(EventClass, Data.FrameInfo.Delay), size_of(EventClass, Data.FrameInfo),
	size_of(EventClass, Data.NavCom), size_of(EventClass, Data.Timing),
	size_of(EventClass, Data.ProcessTime)
};
char *EventClass::EventNames[EventClass::LAST_EVENT] = {
	"EMPTY","ALLY","MEGAMISSION","IDLE","SCATTER","DESTRUCT","DEPLOY","PLACE",
	"OPTIONS","GAMESPEED","PRODUCE","SUSPEND","ABANDON","PRIMARY",
	"SPECIAL_PLACE","EXIT","ANIMATION","REPAIR","SELL","SPECIAL","FRAMESYNC",
	"MESSAGE","RESPONSE_TIME","FRAMEINFO","ARCHIVE","TIMING","PROCESS_TIME"
};
EventClass::EventClass(void) { memset(this, 0, sizeof(*this)); Type = EMPTY; }
EventClass::EventClass(EventType type) { memset(this, 0, sizeof(*this)); ID = Houses.ID(PlayerPtr); Type = type; Frame = ::Frame; }
EventClass::EventClass(TARGET src, MissionType mission, TARGET target, TARGET destination) {
	memset(this, 0, sizeof(*this));
	ID = Houses.ID(PlayerPtr); Type = MEGAMISSION; Frame = ::Frame;
	Data.MegaMission.Whom = src; Data.MegaMission.Mission = mission;
	Data.MegaMission.Target = target; Data.MegaMission.Destination = destination;
}
static int ExecRecType[512]; static unsigned int ExecRecFrame[512]; static unsigned int ExecRecId[512];
static int ExecRecWhom[512]; static int ExecRecMission[512]; static int ExecRecMPlayer[512]; static int ExecRecN = 0;
void EventClass::Execute(void) {
	if (ExecRecN < 512) {
		ExecRecType[ExecRecN] = (int)Type; ExecRecFrame[ExecRecN] = Frame; ExecRecId[ExecRecN] = ID;
		ExecRecWhom[ExecRecN] = (int)Data.MegaMission.Whom;
		ExecRecMission[ExecRecN] = (int)Data.MegaMission.Mission;
		ExecRecMPlayer[ExecRecN] = (int)MPlayerID;
		ExecRecN++;
	}
}

/* ---- QueueClass<T,size> (QUEUE.H bodies) ---- */
template<class T, int size> QueueClass<T,size>::QueueClass(void) : Count(0), Head(0), Tail(0) { Init(); }
template<class T, int size> void QueueClass<T,size>::Init(void) { Count = 0; Head = 0; Tail = 0; }
template<class T, int size> int QueueClass<T,size>::Add(T const &q) {
	if (Count < size) { Array[Tail] = q; Tail = (Tail + 1) & (size - 1); Count = Count + 1; return 1; }
	Mono_Printf("Queue Add failed Count %d size %d tail %d head %d \n", Count, size, Tail, Head);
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
template class QueueClass<EventClass, (MAX_EVENTS * 8)>;
QueueClass<EventClass, MAX_EVENTS> OutList;
QueueClass<EventClass, (MAX_EVENTS * 8)> DoList;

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
void ConnManClass::Configure_Debug(int, int, int, char **, int) {}
void ConnManClass::Mono_Debug_Print(int, int) {}

/* ---- keyboard / mouse / mono / misc recorders ---- */
static int KbdCheckKeyNumVal = 0; static int KbdGetKeyVal = 0;
static int KbdCheckKeyVal = 0; static int KbdGetKeyNumVal = 0;
int Check_Key_Num(void) { return KbdCheckKeyNumVal; }
int Get_Key(void) { return KbdGetKeyVal; }
int Check_Key(void) { return KbdCheckKeyVal; }
int Get_Key_Num(void) { return KbdGetKeyNumVal; }
static int MouseXVal = 0; static int MouseYVal = 0;
int Get_Mouse_X(void) { return MouseXVal; }
int Get_Mouse_Y(void) { return MouseYVal; }
static int EraseMouseN = 0;
void WWMouseClass::Erase_Mouse(GraphicViewPortClass *page, int erase) { (void)page; (void)erase; EraseMouseN++; }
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
int CCMessageBox::Process(int msg, int, int, int, bool) { MsgBoxN++; MsgBoxLast = msg; return 0; }
int CCMessageBox::Process(char const *, int, int, int, bool) { MsgBoxN++; MsgBoxLast = -2; return 0; }
int CCMessageBox::Process(char const *, char const *, char const *, char const *, bool) { MsgBoxN++; MsgBoxLast = -3; return 0; }
static int DebugStringN = 0; static char DebugStringLast[512];
void CCDebugString(char const *msg) {
	DebugStringN++;
	strncpy(DebugStringLast, msg ? msg : "", 511); DebugStringLast[511]='\0';
}
static int CallBackN = 0;
void Call_Back(void) { CallBackN++; }
static int ReconnectDlgN = 0; static int RDReconn = 0; static int RDFresh = 0; static int RDOldest = 0; static int RDTime = 0;
void Net_Reconnect_Dialog(int reconn, int fresh, int oldest_index, int timeval) {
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
static int KbdProcessN = 0; static int KbdProcessLast = 0;
void Keyboard_Process(KeyNumType &input) { KbdProcessN++; KbdProcessLast = (int)input; }
static int StatsN = 0;
void Register_Game_End_Time(void) { StatsN++; }
void Send_Statistics_Packet(void) { StatsN++; }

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
	Frame = 0; GameActive = false; ScenarioCRC = 0; SpecialDialog = SDLG_NONE;
	PlayerPtr = &HouseObjs[0];
	for (int i = 0; i < HOUSE_COUNT; i++) {
		HouseObjs[i].IsHuman = false; HouseObjs[i].IGaveUp = false; HouseObjs[i].RemapColor = 0;
	}
	GameToPlay = GAME_NORMAL; PlaybackGame = 0; RecordGame = 0; AllowAttract = 0;
	CommProtocol = COMM_PROTOCOL_SINGLE_NO_COMP; FrameSendRate = 1; MPlayerMaxAhead = 0;
	MPlayerMax = 0; MPlayerCount = 0; MPlayerLocalID = 0;
	for (int i = 0; i < MAX_PLAYERS; i++) { MPlayerID[i] = 0; MPlayerHouses[i] = HOUSE_NONE; MPlayerNames[i][0] = '\0'; }
	for (int i = 0; i < MAX_PLAYERS - 1; i++) TheirProcessTime[i] = 0;
	DesiredFrameRate = 0; ProcessTicks = 0; ProcessFrames = 0;
	MetaPacket = 0; MetaSize = 0;
	NewMaxAheadFrame1 = 0; NewMaxAheadFrame2 = 0;
	GameStatisticsPacketSent = false; ConnectionLost = false;
	Options = OptionsClass();
	AllSurfaces.SurfacesRestored = 0;
	ConnNum = 0; ConnServiceCount = 0; ConnSendCount = 0; ConnLastLen = 0; ConnLastAck = 0; ConnSentLen = 0;
	ConnRespTime = 0; ConnPrivNumSend = 0; ConnTimingRetry = 0; ConnTimingRetries = 0; ConnTimingTimeout = 0;
	InHead = 0; InTail = 0;
	KbdCheckKeyNumVal = 0; KbdGetKeyVal = 0; KbdCheckKeyVal = 0; KbdGetKeyNumVal = 0;
	MouseXVal = 0; MouseYVal = 0; EraseMouseN = 0;
	MonoEnableN = 0; MonoDisableN = 0; MonoEnabled = false; MonoPrintN = 0; MonoLast[0]='\0';
	MsgBoxN = 0; MsgBoxLast = 0; DebugStringN = 0; DebugStringLast[0]='\0';
	CallBackN = 0; ReconnectDlgN = 0; DestroyConnN = 0;
	KbdProcessN = 0; KbdProcessLast = 0; StatsN = 0;
	RecLen = 0; RecWritePos = 0; RecReadPos = 0;
	MapInputN = 0; MapRenderN = 0; MapRedrawN = 0; MapInputKey = 0; MapInputX = 0; MapInputY = 0;
	ExecRecN = 0;
	Infantry.Num = 0; Units.Num = 0; Buildings.Num = 0;
	CNC_Queue_ListsReset();
}
void CNC_Queue_SetFrame(int v) { Frame = v; }
int CNC_Queue_GetFrame(void) { return Frame; }
void CNC_Queue_SetGameActive(int v) { GameActive = v != 0; }
int CNC_Queue_GetGameActive(void) { return GameActive ? 1 : 0; }
void CNC_Queue_SetScenarioCRC(cnc_ulong v) { ScenarioCRC = v; }
cnc_ulong CNC_Queue_GetScenarioCRC(void) { return ScenarioCRC; }
void CNC_Queue_SetSpecialDialog(int v) { SpecialDialog = (SpecialDialogType)v; }
void CNC_Queue_SetPlayerHouse(int idx) { if (idx >= 0 && idx < HOUSE_COUNT) PlayerPtr = &HouseObjs[idx]; }
int CNC_Queue_GetPlayerHouseId(void) { return Houses.ID(PlayerPtr); }
void CNC_Queue_HouseSet(int house, int ishuman, int igaveup, int remap, const char *ini) {
	if (house < 0 || house >= HOUSE_COUNT) return;
	HouseClass *h = &HouseObjs[house];
	h->IsHuman = ishuman != 0; h->IGaveUp = igaveup != 0; h->RemapColor = remap;
	if (ini) { strncpy(h->IniName, ini, 31); h->IniName[31]='\0'; }
}
void CNC_Queue_HouseGet(int house, int *ishuman, int *igaveup, int *remap, char *ini, int inicap) {
	if (house < 0 || house >= HOUSE_COUNT) return;
	HouseClass *h = &HouseObjs[house];
	*ishuman = h->IsHuman ? 1 : 0; *igaveup = h->IGaveUp ? 1 : 0; *remap = h->RemapColor;
	if (ini && inicap > 0) { strncpy(ini, h->IniName, inicap - 1); ini[inicap-1]='\0'; }
}
void CNC_Queue_GlobalsSet(int gametoplay, int playback, int record, int attract, int protocol, int sendrate, int maxahead, int mplayermax, int mplayercount, int localid, int desiredrate, int processticks, int processframes) {
	GameToPlay = (GameType)gametoplay; PlaybackGame = playback; RecordGame = record; AllowAttract = attract;
	CommProtocol = (CommProtocolType)protocol; FrameSendRate = (cnc_ulong)sendrate; MPlayerMaxAhead = (cnc_ulong)maxahead;
	MPlayerMax = mplayermax; MPlayerCount = mplayercount; MPlayerLocalID = (unsigned char)localid;
	DesiredFrameRate = desiredrate; ProcessTicks = processticks; ProcessFrames = processframes;
}
void CNC_Queue_GlobalsGet(int *gametoplay, int *playback, int *record, int *protocol, int *maxahead, int *mplayercount, int *localid) {
	*gametoplay = (int)GameToPlay; *playback = PlaybackGame; *record = RecordGame;
	*protocol = (int)CommProtocol; *maxahead = (int)MPlayerMaxAhead; *mplayercount = MPlayerCount; *localid = (int)MPlayerLocalID;
}
void CNC_Queue_SetMPlayerId(int i, int v) { if (i >= 0 && i < MAX_PLAYERS) MPlayerID[i] = (unsigned char)v; }
void CNC_Queue_SetMPlayerHouse(int i, int v) { if (i >= 0 && i < MAX_PLAYERS) MPlayerHouses[i] = (HousesType)v; }
void CNC_Queue_SetMPlayerName(int i, const char *name) {
	if (i < 0 || i >= MAX_PLAYERS) return;
	strncpy(MPlayerNames[i], name ? name : "", MPLAYER_NAME_MAX - 1); MPlayerNames[i][MPLAYER_NAME_MAX-1]='\0';
}
void CNC_Queue_SetTheirProcessTime(int i, int v) { if (i >= 0 && i < MAX_PLAYERS - 1) TheirProcessTime[i] = v; }
void CNC_Queue_SetMeta(void *buf, int size) { MetaPacket = (char*)buf; MetaSize = size; }
void CNC_Queue_SetNewMaxAhead(int f1, int f2) { NewMaxAheadFrame1 = f1; NewMaxAheadFrame2 = f2; }
void CNC_Queue_SetOptionsGameSpeed(int v) { Options.GameSpeed = v; }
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
void CNC_Queue_KeyboardSet(int checkkeynum, int getkey, int checkkey, int getkeynum) {
	KbdCheckKeyNumVal = checkkeynum; KbdGetKeyVal = getkey; KbdCheckKeyVal = checkkey; KbdGetKeyNumVal = getkeynum;
}
void CNC_Queue_MouseSet(int x, int y) { MouseXVal = x; MouseYVal = y; }
int CNC_Queue_CallBackCount(void) { return CallBackN; }
int CNC_Queue_ReconnectDialogCount(void) { return ReconnectDlgN; }
int CNC_Queue_ReconnectDialogLast(int *reconn, int *fresh, int *oldest, int *timeval) {
	*reconn = RDReconn; *fresh = RDFresh; *oldest = RDOldest; *timeval = RDTime; return ReconnectDlgN;
}
int CNC_Queue_DestroyConnCount(void) { return DestroyConnN; }
int CNC_Queue_MonoEnableCount(void) { return MonoEnableN; }
int CNC_Queue_MonoDisableCount(void) { return MonoDisableN; }
int CNC_Queue_MonoIsEnabled(void) { return MonoEnabled ? 1 : 0; }
int CNC_Queue_MonoPrintCount(void) { return MonoPrintN; }
int CNC_Queue_MonoLastText(char *buf, int cap) { if (cap>0){ strncpy(buf, MonoLast, cap-1); buf[cap-1]='\0'; } return (int)strlen(MonoLast); }
int CNC_Queue_MsgBoxCount(void) { return MsgBoxN; }
int CNC_Queue_MsgBoxLast(void) { return MsgBoxLast; }
int CNC_Queue_DebugStringCount(void) { return DebugStringN; }
int CNC_Queue_DebugStringLast(char *buf, int cap) { if (cap>0){ strncpy(buf, DebugStringLast, cap-1); buf[cap-1]='\0'; } return (int)strlen(DebugStringLast); }
int CNC_Queue_KeyboardProcessCount(void) { return KbdProcessN; }
int CNC_Queue_KeyboardProcessLast(void) { return KbdProcessLast; }
int CNC_Queue_EraseMouseCount(void) { return EraseMouseN; }
int CNC_Queue_StatsCount(void) { return StatsN; }
void CNC_Queue_SetSurfacesRestored(int v) { AllSurfaces.SurfacesRestored = v; }
int CNC_Queue_GetSurfacesRestored(void) { return AllSurfaces.SurfacesRestored; }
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
int CNC_Queue_ExecMPlayerId(int i) { return (i>=0&&i<ExecRecN)?ExecRecMPlayer[i]:0; }
void CNC_Queue_HeapClear(void) { Infantry.Num=0; Units.Num=0; Buildings.Num=0; }
void CNC_Queue_HeapAddInfantry(void *p) { if (Infantry.Num<64) Infantry.Items[Infantry.Num++]=(InfantryClass*)p; }
void CNC_Queue_HeapAddUnit(void *p) { if (Units.Num<64) Units.Items[Units.Num++]=(UnitClass*)p; }
void CNC_Queue_HeapAddBuilding(void *p) { if (Buildings.Num<64) Buildings.Items[Buildings.Num++]=(BuildingClass*)p; }
int CNC_Queue_MapInputCount(void) { return MapInputN; }
int CNC_Queue_MapRenderCount(void) { return MapRenderN; }
int CNC_Queue_MapRedrawCount(void) { return MapRedrawN; }
void CNC_Queue_MapInputSet(int key, int x, int y) { MapInputKey=key; MapInputX=x; MapInputY=y; }

/* ---- queue list controls ---- */
void CNC_Queue_ListsReset(void) { OutList.Init(); DoList.Init(); }
int CNC_Queue_OutCount(void) { return OutList.Count; }
int CNC_Queue_DoCount(void) { return DoList.Count; }
int CNC_Queue_OutType(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Type:0; }
int CNC_Queue_DoType(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Type:0; }
unsigned int CNC_Queue_OutFrame(int i) { return (i>=0&&i<OutList.Count)?OutList[i].Frame:0; }
unsigned int CNC_Queue_DoFrame(int i) { return (i>=0&&i<DoList.Count)?DoList[i].Frame:0; }
unsigned int CNC_Queue_OutId(int i) { return (i>=0&&i<OutList.Count)?OutList[i].ID:0; }
unsigned int CNC_Queue_DoId(int i) { return (i>=0&&i<DoList.Count)?DoList[i].ID:0; }
int CNC_Queue_OutExecuted(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].IsExecuted:0; }
int CNC_Queue_DoExecuted(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].IsExecuted:0; }
int CNC_Queue_OutWhom(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Whom:0; }
int CNC_Queue_DoWhom(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Whom:0; }
int CNC_Queue_OutMission(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Mission:0; }
int CNC_Queue_DoMission(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Mission:0; }
int CNC_Queue_OutTarget(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Target:0; }
int CNC_Queue_DoTarget(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Target:0; }
int CNC_Queue_OutDest(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].Data.MegaMission.Destination:0; }
int CNC_Queue_DoDest(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.MegaMission.Destination:0; }
int CNC_Queue_OutMPlayerId(int i) { return (i>=0&&i<OutList.Count)?(int)OutList[i].MPlayerID:0; }
int CNC_Queue_DoMPlayerId(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].MPlayerID:0; }
cnc_ulong CNC_Queue_DoCRC(int i) { return (i>=0&&i<DoList.Count)?DoList[i].Data.FrameInfo.CRC:0; }
int CNC_Queue_DoCmdCount(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.FrameInfo.CommandCount:0; }
int CNC_Queue_DoDelay(int i) { return (i>=0&&i<DoList.Count)?(int)DoList[i].Data.FrameInfo.Delay:0; }
void CNC_Queue_DoAddRaw(int type, unsigned int frame, unsigned int id, int mplayerid, int executed) {
	EventClass ev; memset(&ev,0,sizeof(ev));
	ev.Type=(EventClass::EventType)type; ev.Frame=frame; ev.ID=id; ev.MPlayerID=(unsigned char)mplayerid; ev.IsExecuted=(unsigned)executed;
	DoList.Add(ev);
}
void CNC_Queue_OutAddRaw(int type, unsigned int frame, unsigned int id, int mplayerid, int executed) {
	EventClass ev; memset(&ev,0,sizeof(ev));
	ev.Type=(EventClass::EventType)type; ev.Frame=frame; ev.ID=id; ev.MPlayerID=(unsigned char)mplayerid; ev.IsExecuted=(unsigned)executed;
	OutList.Add(ev);
}
void CNC_Queue_DoSetFrameInfo(int i, cnc_ulong crc, int cmdcount, int delay) {
	if (i<0||i>=DoList.Count) return;
	DoList[i].Data.FrameInfo.CRC=crc; DoList[i].Data.FrameInfo.CommandCount=(unsigned short)cmdcount; DoList[i].Data.FrameInfo.Delay=(unsigned char)delay;
}
void CNC_Queue_EventWriteFields(void *evp, int type, unsigned int frame, unsigned int id, int mplayerid, int executed, int whom, int mission, int target, int dest) {
	EventClass ev; memset(&ev,0,sizeof(ev));
	ev.Type=(EventClass::EventType)type; ev.Frame=frame; ev.ID=id; ev.MPlayerID=(unsigned char)mplayerid; ev.IsExecuted=(unsigned)executed;
	ev.Data.MegaMission.Whom=(TARGET)whom; ev.Data.MegaMission.Mission=(MissionType)mission;
	ev.Data.MegaMission.Target=(TARGET)target; ev.Data.MegaMission.Destination=(TARGET)dest;
	memcpy(evp,&ev,sizeof(EventClass));
}
void CNC_Queue_EventReadFields(const void *evp, int *type, unsigned int *frame, unsigned int *id, int *mplayerid, int *executed, int *whom, int *mission, int *target, int *dest) {
	const EventClass *ev=(const EventClass*)evp;
	*type=(int)ev->Type; *frame=ev->Frame; *id=ev->ID; *mplayerid=(int)ev->MPlayerID; *executed=(int)ev->IsExecuted;
	*whom=(int)ev->Data.MegaMission.Whom; *mission=(int)ev->Data.MegaMission.Mission;
	*target=(int)ev->Data.MegaMission.Target; *dest=(int)ev->Data.MegaMission.Destination;
}
int CNC_Queue_EventDataOffset(void) { return (int)offsetof(EventClass, Data); }
int CNC_Queue_FrameInfoSize(void) { return (int)size_of(EventClass, Data.FrameInfo); }
