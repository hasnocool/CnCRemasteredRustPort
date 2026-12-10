// tenmgrstub.cpp -- recorder definitions for REDALERT/TENMGR.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "tenmgrstub.h"
#include <cstdio>
#include <cstring>

static TenmgrStubRecord record;
static WWMessageBoxClass messageBox;
static int nextQueueId = 0;

SessionClass Session;
TenConnManClass *Ten = 0;
int GameActive = 0;

static long long hash_cstr(const char *s)
{
	unsigned long long h = 5381;
	if (s) for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
	return (long long)h;
}

CommBufferClass::CommBufferClass(int a, int b, int c, int d)
	: QueueId(nextQueueId++), CtorA(a), CtorB(b), CtorC(c), CtorD(d)
{
	record.CommBufferCtorCalls++;
	record.LastCtorQueueId = QueueId;
	record.LastCtorA = a; record.LastCtorB = b; record.LastCtorC = c; record.LastCtorD = d;
}

CommBufferClass::~CommBufferClass(void) { record.CommBufferDeleteCalls++; }

int CommBufferClass::Num_Receive(void)
{
	return QueueId == 0 ? record.GlobalNumReceive : record.PrivateNumReceive;
}

void CommBufferClass::Init(void)
{
	record.InitQueueCalls[QueueId]++;
	if (QueueId == 0) record.GlobalNumReceive = 0;
	else record.PrivateNumReceive = 0;
}

int CommBufferClass::Queue_Receive(void *buf, size_t size, int *addr, int addrlen)
{
	(void)buf; (void)addrlen;
	record.QueueReceiveCalls++;
	record.LastQueueId = QueueId;
	record.LastQueueAddr = addr ? *addr : 0;
	record.LastQueueSize = (int)size;
	record.LastQueueResult = 1;
	return 1;
}

int CommBufferClass::UnQueue_Receive(void *buf, int *buflen, int flags, int *addr, int *addrlen)
{
	(void)flags;
	record.UnQueueCalls++;
	record.LastUnQueueId = QueueId;
	const unsigned char *src = QueueId == 0 ? record.GlobalContent : record.PrivateContent;
	int len = QueueId == 0 ? record.GlobalContentLen : record.PrivateContentLen;
	int srca = QueueId == 0 ? record.GlobalAddr : record.PrivateAddr;
	if (buf && len > 0) memcpy(buf, src, (size_t)len);
	if (buflen) *buflen = len;
	if (addr) *addr = srca;
	if (addrlen) *addrlen = record.AddrLen;
	return 1;
}

bool MonoClass::Is_Enabled(void) { return record.MonoEnabled != 0; }

void Mono_Printf(char const *fmt, char const *arg)
{
	record.MonoPrintCalls++;
	if (fmt && arg) std::snprintf(record.LastMonoText, sizeof(record.LastMonoText), fmt, arg);
	else if (arg) std::snprintf(record.LastMonoText, sizeof(record.LastMonoText), "%s", arg);
}

void Prog_End(void) { record.ProgEndCalls++; }

void dprintf(char const *msg)
{
	record.DprintfCalls++;
	std::snprintf(record.LastDprintf, sizeof(record.LastDprintf), "%s", msg ? msg : "");
}

void WWMessageBoxClass::Process(char const *message)
{
	record.MessageBoxCalls++;
	std::snprintf(record.LastMessage, sizeof(record.LastMessage), "%s", message ? message : "");
}

WWMessageBoxClass &WWMessageBox(void) { return messageBox; }

extern "C" {
void setExitRoutine(TenExitRoutine fn) { record.RoutineExitSet = fn != 0; record.ExitRoutine = fn; }
void setDebugMsgRoutine(TenDebugRoutine fn) { record.RoutineDebugSet = fn != 0; record.DebugRoutine = fn; }
void tenArSetAlertMessageRoutine(TenAlertRoutine fn) { record.RoutineAlertSet = fn != 0; record.AlertRoutine = fn; }
void tenArSetPregameHookRoutine(TenPregameRoutine fn) { record.RoutinePregameSet = fn != 0; record.PregameRoutine = fn; }
void tenArSetIncomingPacketRoutine(TenIncomingRoutine fn) { record.RoutineIncomingSet = fn != 0; record.IncomingRoutine = fn; }
void tenArSetPlayerEnteredRoutine(TenPlayerEnteredRoutine fn) { record.RoutinePlayerEnteredSet = fn != 0; record.PlayerEnteredRoutine = fn; }
int tenArInitArena(char const *name)
{
	record.InitArenaCalls++;
	std::snprintf(record.LastArenaName, sizeof(record.LastArenaName), "%s", name ? name : "");
	return record.TenInitResult;
}
void tenArExitArena(void) { record.ExitArenaCalls++; }
void tenArIdleArena(void)
{
	record.IdleCalls++;
	record.GlobalNumReceive -= record.GlobalDrainPerIdle;
	if (record.GlobalNumReceive < 0) record.GlobalNumReceive = 0;
	record.PrivateNumReceive -= record.PrivateDrainPerIdle;
	if (record.PrivateNumReceive < 0) record.PrivateNumReceive = 0;
}
int tenArSendToOtherPlayers(void *buf, int buflen)
{
	(void)buf; (void)buflen;
	record.SendToOthersCalls++;
	return 0;
}
int tenArUnreliableSendToOtherPlayers(void *buf, int buflen)
{
	(void)buf; (void)buflen;
	record.UnreliableSendToOthersCalls++;
	return 0;
}
int tenArSendToPlayer(int pid, void *buf, int buflen)
{
	(void)buf; (void)buflen;
	record.SendToPlayerCalls++;
	record.LastSendPid = pid;
	return 0;
}
int tenArUnreliableSendToPlayer(int pid, void *buf, int buflen)
{
	(void)buf; (void)buflen;
	record.UnreliableSendToPlayerCalls++;
	record.LastUnreliablePid = pid;
	return 0;
}
int tenArSetOption(int option, void *value, size_t size)
{
	(void)size;
	record.SetOptionCalls++;
	record.LastOption = option;
	record.LastOptionValue = value ? *(int *)value : 0;
	return 0;
}
int tenArReturnGameOptions(char const *options)
{
	(void)options;
	record.ReturnGameOptionsCalls++;
	return 0;
}
int tenArReturnPlayerOptions(char const *options)
{
	(void)options;
	record.ReturnPlayerOptionsCalls++;
	return 0;
}
int verify(int cond)
{
	record.VerifyCalls++;
	record.LastVerifyResult = cond ? 1 : 0;
	return cond ? 1 : 0;
}
int verifyNoErr(int rc)
{
	record.VerifyNoErrCalls++;
	record.LastVerifyNoErrRc = rc;
	return rc == 0 ? 1 : 0;
}
} /* extern "C" */

extern "C" {
TenmgrStubRecord *CNC_TENMGR_Record_Get(void) { return &record; }
void CNC_TENMGR_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	record.AddrLen = 4;
	memset(&Session, 0, sizeof(Session));
	Ten = 0;
	GameActive = 0;
	nextQueueId = 0;
}
void CNC_TENMGR_InitResult_Set(int result) { record.TenInitResult = result; }
void CNC_TENMGR_NumReceive_Set(int global_count, int private_count)
{
	record.GlobalNumReceive = global_count;
	record.PrivateNumReceive = private_count;
}
void CNC_TENMGR_Drain_Set(int global_drain, int private_drain)
{
	record.GlobalDrainPerIdle = global_drain;
	record.PrivateDrainPerIdle = private_drain;
}
void CNC_TENMGR_QueueContent_Set(int queue_id, unsigned char const *data, int len, int addr)
{
	unsigned char *dst = queue_id == 0 ? record.GlobalContent : record.PrivateContent;
	int cap = queue_id == 0 ? (int)sizeof(record.GlobalContent) : (int)sizeof(record.PrivateContent);
	int n = len < cap ? len : cap;
	if (data && n > 0) memcpy(dst, data, (size_t)n);
	if (queue_id == 0) {
		record.GlobalContentLen = n;
		record.GlobalAddr = addr;
	} else {
		record.PrivateContentLen = n;
		record.PrivateAddr = addr;
	}
}
void CNC_TENMGR_AddrLen_Set(int value) { record.AddrLen = value; }
void CNC_TENMGR_Mono_Set(int enabled) { record.MonoEnabled = enabled; }
void CNC_TENMGR_GameActive_Set(int value) { GameActive = value; }
void CNC_TENMGR_TenSize_Set(int value) { Session.TenSize = value; }
void CNC_TENMGR_NetResponse_Set(int value) { Session.NetResponseTime = value; }
} /* extern "C" */
