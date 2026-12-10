// The behaviour the CCDDE closure carries -- recorders, not Windows.
//
// `CCDDE.CPP`'s `Instance_Class` calls reach DDEML, its heartbeat
// reads `GameTimer.Time()`, and its packet handling reports through
// `CCDebugString`. Those are session/display machinery, not this
// unit's arithmetic. This file supplies them for the C++ side of the
// differential harness, recording what was asked for so the Rust
// side can be compared against it without a Windows desktop.
// Configured results default to NULL/0 (the zeroed recorder): the
// harness sets them explicitly through the setters below.
//
// `Instance_Class`'s bodies below are the shipped live bodies from
// `TIBERIANDAWN/DDE.CPP` verbatim (the constructor and
// `Enable_Callback` gain recorder taps; the state changes are the
// shipped ones).
#include "ccdde_td.h"

#include <string.h>

static CNC_CCDDE_TD_Record Record;

HWND MainWindow = NULL;
TimerClass GameTimer;
bool GameTimerInUse = false;
BOOL TimerSystemOn = FALSE;

extern "C" CNC_CCDDE_TD_Record *CNC_CCDDE_TD_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_CCDDE_TD_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

extern "C" void CNC_CCDDE_TD_Connect_Result_Set(void *handle)
{
	Record.ConnectResult = handle;
}

extern "C" void CNC_CCDDE_TD_Transact_Result_Set(void *result)
{
	Record.TransactResult = result;
}

extern "C" void CNC_CCDDE_TD_Disconnect_Result_Set(int result)
{
	Record.DisconnectResult = result;
}

extern "C" void CNC_CCDDE_TD_Uninit_Result_Set(int result)
{
	Record.UninitResult = result;
}

extern "C" void CNC_CCDDE_TD_Timer_Ticks_Set(long ticks)
{
	Record.TimerTicks = ticks;
}

extern "C" void CNC_CCDDE_TD_GameTimerInUse_Set(int in_use)
{
	GameTimerInUse = in_use != 0;
}

void CCDebugString(char *string)
{
	int slot = Record.DebugCalls;
	Record.DebugCalls++;
	if (slot < 8 && string) {
		unsigned long i = 0;
		while (string[i] && i < sizeof(Record.DebugMsgs[slot]) - 1) {
			Record.DebugMsgs[slot][i] = string[i];
			i++;
		}
		Record.DebugMsgs[slot][i] = 0;
	}
}

unsigned int ntohl(unsigned int value)
{
	return __builtin_bswap32(value);
}

unsigned int htonl(unsigned int value)
{
	return __builtin_bswap32(value);
}

BOOL DdeUninitialize(DWORD idInst)
{
	Record.UninitCalls++;
	Record.UninitId = idInst;
	return Record.UninitResult;
}

HCONV DdeConnect(DWORD idInst, HSZ hszService, HSZ hszTopic, PCONVCONTEXT pcc)
{
	Record.ConnectCalls++;
	Record.ConnectId = idInst;
	Record.ConnectName = hszService;
	Record.ConnectTopic = hszTopic;
	Record.ConnectContext = pcc;
	return Record.ConnectResult;
}

BOOL DdeDisconnect(HCONV hConv)
{
	Record.DisconnectCalls++;
	Record.DisconnectHandle = hConv;
	return Record.DisconnectResult;
}

HDDEDATA DdeClientTransaction(LPBYTE pData, DWORD cbDataSize, HCONV hConv,
	HSZ hszItem, UINT wFmt, UINT wType, DWORD dwTimeout, LPDWORD pdwResult)
{
	unsigned long n = cbDataSize;
	Record.TransactCalls++;
	Record.TransactLen = cbDataSize;
	Record.TransactConv = hConv;
	Record.TransactTopic = hszItem;
	Record.TransactFormat = wFmt;
	Record.TransactType = wType;
	Record.TransactTimeout = dwTimeout;
	Record.TransactDataLen = (n > sizeof(Record.TransactData)) ? (int)sizeof(Record.TransactData) : (int)n;
	if (pData && Record.TransactDataLen > 0) {
		memcpy(Record.TransactData, pData, Record.TransactDataLen);
	}
	(void)pdwResult;
	return Record.TransactResult;
}

/* --- TimerClass: shipped bodies from WIN32LIB/TIMER.CPP, with
** `Get_Ticks` reading the recorder's tick source in place of the
** Windows timer thread. --- */

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	if (on && TimerSystemOn) Start();
}

long TimerClass::Get_Ticks(void)
{
	return Record.TimerTicks;
}

long TimerClass::Time(void)
{
	if (Started) {
		long ticks = Get_Ticks();
		Accumulated += ticks - (Started - 1);
		Started = ticks + 1;
	}
	return Accumulated;
}

long TimerClass::Stop(void)
{
	long time = Time();
	Started = 0;
	return time;
}

long TimerClass::Start(void)
{
	if (!Started) {
		Started = Get_Ticks() + 1;
	}
	return Time();
}

long TimerClass::Set(long value, BOOL start)
{
	Started = 0;
	Accumulated = value;
	if (start) return Start();
	return Time();
}

/* --- Instance_Class: the shipped live bodies from TIBERIANDAWN/DDE.CPP
** (constructor tap only; the body still touches no field). --- */

DWORD Instance_Class::id_inst;
BOOL Instance_Class::process_pokes;
char Instance_Class::ascii_name[32];

Instance_Class::Instance_Class(LPSTR name1, LPSTR name2)
{
	Record.InstCtorCalls++;
	if (name1) {
		unsigned long i = 0;
		while (name1[i] && i < sizeof(Record.InstCtorName1) - 1) {
			Record.InstCtorName1[i] = name1[i];
			i++;
		}
		Record.InstCtorName1[i] = 0;
	}
	if (name2) {
		unsigned long i = 0;
		while (name2[i] && i < sizeof(Record.InstCtorName2) - 1) {
			Record.InstCtorName2[i] = name2[i];
			i++;
		}
		Record.InstCtorName2[i] = 0;
	}
	name1; name2;
	return;
}

Instance_Class::~Instance_Class()
{
	DdeUninitialize(id_inst);
}

BOOL Instance_Class::Enable_Callback(BOOL flag)
{
	Record.EnableCbCalls++;
	Record.EnableCbLast = flag;
	return (process_pokes = flag);
}

BOOL Instance_Class::Test_Server_Running(HSZ name)
{
	if (Open_Poke_Connection(name) == TRUE) {
		Close_Poke_Connection();
		return TRUE;
	} else {
		return FALSE;
	}
}

BOOL Instance_Class::Open_Poke_Connection(HSZ name)
{
	conv_handle = DdeConnect(
		id_inst,
		name,
		poke_topic,
		(PCONVCONTEXT)NULL);
	if (conv_handle == NULL) {
		return FALSE;
	} else {
		return TRUE;
	}
}

BOOL Instance_Class::Close_Poke_Connection(void)
{
	if (conv_handle) {
		HCONV temp_handle = conv_handle;
		conv_handle = NULL;
		return DdeDisconnect(temp_handle);
	} else {
		return TRUE;
	}
}

#define POKE_TIMEOUT 60*1000

BOOL Instance_Class::Poke_Server(LPBYTE poke_data, DWORD poke_length)
{
	if (DdeClientTransaction(
		poke_data,
		poke_length,
		conv_handle,
		poke_topic,
		CF_TEXT,
		XTYP_POKE,
		POKE_TIMEOUT,
		(LPDWORD)NULL) == 0) {
		return FALSE;
	} else {
		return TRUE;
	}
}
