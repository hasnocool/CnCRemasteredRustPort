#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/TENMGR.CPP (cnc_tenmgr): the reached
// slice of the TEN arena SDK and connection machinery --
// tenAr* recorders with scripted results, CommBufferClass queues
// over scripted contents/counts, Session/Ten globals, and the
// debug/alert/mono/message-box sinks. The unit body sits under
// #if(TEN); the shipped DEFINES.H sets TEN 0, so this code is
// compiled out of the shipped build (measured 0 own live lines
// with --defines shipped); per the assignment this stub defines
// TEN 1 (the cnc_mcimovie precedent) so the shipped body
// translates. tenmgrstub.cpp is translated with the unit; lib.rs
// mirrors the record accessors.
#ifndef TENMGRSTUB_H
#define TENMGRSTUB_H

#define TEN 1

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

#define MAX_PLAYERS 8
#define CONNECTION_NONE (-1)
#define kTenArOptReadQueueSize 1

typedef struct GlobalPacketType {
	unsigned char Type;
	unsigned char Data[127];
} GlobalPacketType;

class CommBufferClass {
	public:
		int QueueId;
		int CtorA, CtorB, CtorC, CtorD;
		CommBufferClass(int a, int b, int c, int d);
		~CommBufferClass(void);
		int Num_Receive(void);
		void Init(void);
		int Queue_Receive(void *buf, size_t size, int *addr, int addrlen);
		int UnQueue_Receive(void *buf, int *buflen, int flags, int *addr, int *addrlen);
};

class ConnManClass {
	public:
		virtual ~ConnManClass(void) {}
		virtual int Service(void) { return 0; }
		virtual int Send_Private_Message(void *buf, int buflen, int ack_req, int conn_id) { (void)buf; (void)buflen; (void)ack_req; (void)conn_id; return 0; }
		virtual int Get_Private_Message(void *buf, int *buflen, int *conn_id) { (void)buf; (void)buflen; (void)conn_id; return 0; }
		virtual int Num_Connections(void) { return 0; }
		virtual int Connection_ID(int index) { (void)index; return CONNECTION_NONE; }
		virtual int Connection_Index(int id) { (void)id; return CONNECTION_NONE; }
		virtual int Global_Num_Send(void) { return 0; }
		virtual int Global_Num_Receive(void) { return 0; }
		virtual int Private_Num_Send(int id) { (void)id; return 0; }
		virtual int Private_Num_Receive(int id) { (void)id; return 0; }
		virtual void Reset_Response_Time(void) {}
		virtual cnc_ulong Response_Time(void) { return 0; }
		virtual void Set_Timing(cnc_ulong retrydelta, cnc_ulong maxretries, cnc_ulong timeout) { (void)retrydelta; (void)maxretries; (void)timeout; }
		virtual void Configure_Debug(int index, int type_offset, int type_size, char **names, int namestart, int namecount) { (void)index; (void)type_offset; (void)type_size; (void)names; (void)namestart; (void)namecount; }
		virtual void Mono_Debug_Print(int index, int refresh) { (void)index; (void)refresh; }
};

class SessionClass {
	public:
		int TenSize;
		int NetResponseTime;
		int TenPlayerID;
		SessionClass(void) : TenSize(0), NetResponseTime(0), TenPlayerID(0) {}
};
extern SessionClass Session;

class TenConnManClass;
extern TenConnManClass *Ten;
extern int GameActive;

class MonoClass {
	public:
		static bool Is_Enabled(void);
};
void Mono_Printf(char const *fmt, char const *arg);
void Prog_End(void);
void dprintf(char const *msg);

class WWMessageBoxClass {
	public:
		void Process(char const *message);
};
WWMessageBoxClass &WWMessageBox(void);

// TEN SDK surface (scripted recorders).
typedef void (*TenExitRoutine)(void);
typedef void (*TenDebugRoutine)(int, char *);
typedef void (*TenAlertRoutine)(int, int, char *);
typedef void (*TenPregameRoutine)(char *, char *, char *, char *, char *, char *);
typedef void (*TenIncomingRoutine)(int, void *, size_t);
typedef void (*TenPlayerEnteredRoutine)(int, int, char *, char *, char *, cnc_long, char *);

#ifdef __cplusplus
extern "C" {
#endif
void setExitRoutine(TenExitRoutine fn);
void setDebugMsgRoutine(TenDebugRoutine fn);
void tenArSetAlertMessageRoutine(TenAlertRoutine fn);
void tenArSetPregameHookRoutine(TenPregameRoutine fn);
void tenArSetIncomingPacketRoutine(TenIncomingRoutine fn);
void tenArSetPlayerEnteredRoutine(TenPlayerEnteredRoutine fn);
int tenArInitArena(char const *name);
void tenArExitArena(void);
void tenArIdleArena(void);
int tenArSendToOtherPlayers(void *buf, int buflen);
int tenArUnreliableSendToOtherPlayers(void *buf, int buflen);
int tenArSendToPlayer(int pid, void *buf, int buflen);
int tenArUnreliableSendToPlayer(int pid, void *buf, int buflen);
int tenArSetOption(int option, void *value, size_t size);
int tenArReturnGameOptions(char const *options);
int tenArReturnPlayerOptions(char const *options);
int verify(int cond);
int verifyNoErr(int rc);
#ifdef __cplusplus
}
#endif

struct TenmgrStubRecord {
	int TenInitResult;
	int InitArenaCalls;
	char LastArenaName[64];
	int IdleCalls;
	int IdleSawIgnore[8];
	int IdleIgnoreCount;
	int GlobalNumReceive;
	int PrivateNumReceive;
	int GlobalDrainPerIdle;
	int PrivateDrainPerIdle;
	unsigned char GlobalContent[256];
	int GlobalContentLen;
	int GlobalAddr;
	unsigned char PrivateContent[256];
	int PrivateContentLen;
	int PrivateAddr;
	int AddrLen;
	int QueueReceiveCalls;
	int LastQueueId;
	int LastQueueAddr;
	int LastQueueSize;
	int LastQueueResult;
	int UnQueueCalls;
	int LastUnQueueId;
	int InitQueueCalls[2];
	int CommBufferCtorCalls;
	int LastCtorQueueId;
	int LastCtorA, LastCtorB, LastCtorC, LastCtorD;
	int CommBufferDeleteCalls;
	int SendToOthersCalls;
	int UnreliableSendToOthersCalls;
	int SendToPlayerCalls;
	int LastSendPid;
	int UnreliableSendToPlayerCalls;
	int LastUnreliablePid;
	int SetOptionCalls;
	int LastOption;
	int LastOptionValue;
	int ReturnGameOptionsCalls;
	int ReturnPlayerOptionsCalls;
	int ExitArenaCalls;
	int VerifyCalls;
	int LastVerifyResult;
	int VerifyNoErrCalls;
	int LastVerifyNoErrRc;
	int RoutineExitSet;
	int RoutineDebugSet;
	int RoutineAlertSet;
	int RoutinePregameSet;
	int RoutineIncomingSet;
	int RoutinePlayerEnteredSet;
	TenExitRoutine ExitRoutine;
	TenDebugRoutine DebugRoutine;
	TenAlertRoutine AlertRoutine;
	TenPregameRoutine PregameRoutine;
	TenIncomingRoutine IncomingRoutine;
	TenPlayerEnteredRoutine PlayerEnteredRoutine;
	int MonoEnabled;
	int MonoPrintCalls;
	char LastMonoText[256];
	int MessageBoxCalls;
	char LastMessage[256];
	int ProgEndCalls;
	int DprintfCalls;
	char LastDprintf[128];
};

#ifdef __cplusplus
extern "C" {
#endif
struct TenmgrStubRecord *CNC_TENMGR_Record_Get(void);
void CNC_TENMGR_Record_Reset(void);
void CNC_TENMGR_InitResult_Set(int result);
void CNC_TENMGR_NumReceive_Set(int global_count, int private_count);
void CNC_TENMGR_Drain_Set(int global_drain, int private_drain);
void CNC_TENMGR_QueueContent_Set(int queue_id, unsigned char const *data, int len, int addr);
void CNC_TENMGR_AddrLen_Set(int value);
void CNC_TENMGR_Mono_Set(int enabled);
void CNC_TENMGR_GameActive_Set(int value);
void CNC_TENMGR_TenSize_Set(int value);
void CNC_TENMGR_NetResponse_Set(int value);
#ifdef __cplusplus
}
#endif

#endif
