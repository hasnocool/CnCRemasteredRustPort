#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The behaviour the DDE closure carries -- recorders, not DDEML.
//
// `DDE.CPP`'s live bodies call four DDEML entry points. Those are Windows
// session machinery, not this unit's arithmetic. This file supplies them
// for the C++ side of the differential harness, recording what was asked
// for so the Rust side can be compared against it without a Windows
// desktop. Configured results default to NULL/0 (the zeroed recorder):
// the harness sets them explicitly through the setters below.
#include "dde.h"

#include <string.h>

static CNC_DDE_Record Record;

extern "C" CNC_DDE_Record *CNC_DDE_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_DDE_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

extern "C" void CNC_DDE_Connect_Result_Set(void *handle)
{
	Record.ConnectResult = handle;
}

extern "C" void CNC_DDE_Transact_Result_Set(void *result)
{
	Record.TransactResult = result;
}

extern "C" void CNC_DDE_Disconnect_Result_Set(int result)
{
	Record.DisconnectResult = result;
}

extern "C" void CNC_DDE_Uninit_Result_Set(int result)
{
	Record.UninitResult = result;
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
	cnc_ulong n = cbDataSize;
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
