// The Win32 DDEML surface `TIBERIANDAWN/DDE.CPP` reaches -- the Tiberian Dawn copy.
//
// `DDE.CPP` includes <windows.h> (the repo shim, type-only) and "dde.h".
// The shim carries none of the DDEML types or entry points, so this stub
// supplies exactly the live surface, transcribed from the shipped calls:
//
//   * handle types `HSZ`, `HCONV`, `HDDEDATA`, `PCONVCONTEXT` and `LPBYTE`
//     (all pointer-sized handles in <windows.h>/<dde.h>);
//   * `DdeUninitialize`, `DdeConnect`, `DdeDisconnect`,
//     `DdeClientTransaction` -- the four entry points the live bodies call;
//   * `CF_TEXT` (1) and `XTYP_POKE` (0x0190), the format/transaction codes
//     `Poke_Server` passes;
//   * `TRUE`/`FALSE` (1/0), which the real <windows.h> provides and the
//     repo shim does not.
//
// The entry points are defined in `ddestub.cpp` as recorders: they store
// every argument and return a handle/result the harness sets through the
// `CNC_DDE_TD_*_Set` setters, so the differential harness observes the calls
// without a Windows DDEML. The `#if (0)` bodies in the shipped file
// (the real `DdeInitialize` constructor path, `Register_Server` and the
// `dde_callback` switch) name further DDEML entry points; they are dead
// in every shipped build and are not supplied.
#ifndef DDESTUB_TD_H
#define DDESTUB_TD_H

#include <windows.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef void *HSZ;
typedef void *HCONV;
typedef void *HDDEDATA;
typedef void *PCONVCONTEXT;
typedef unsigned char *LPBYTE;
typedef DWORD *LPDWORD;

#define CF_TEXT 1
#define XTYP_POKE 0x0190

BOOL DdeUninitialize(DWORD idInst);
HCONV DdeConnect(DWORD idInst, HSZ hszService, HSZ hszTopic, PCONVCONTEXT pcc);
BOOL DdeDisconnect(HCONV hConv);
HDDEDATA DdeClientTransaction(LPBYTE pData, DWORD cbDataSize, HCONV hConv,
	HSZ hszItem, UINT wFmt, UINT wType, DWORD dwTimeout, LPDWORD pdwResult);

/* The recorder the stub TU and the harness share (one definition per TU,
** identical tokens). */
struct CNC_DDE_TD_Record {
	int UninitCalls;
	unsigned long UninitId;
	int UninitResult;
	int ConnectCalls;
	unsigned long ConnectId;
	void *ConnectName;
	void *ConnectTopic;
	void *ConnectContext;
	void *ConnectResult;
	int DisconnectCalls;
	void *DisconnectHandle;
	int DisconnectResult;
	int TransactCalls;
	unsigned long TransactLen;
	void *TransactConv;
	void *TransactTopic;
	unsigned TransactFormat;
	unsigned TransactType;
	unsigned long TransactTimeout;
	void *TransactResult;
	unsigned char TransactData[64];
	int TransactDataLen;
};

extern "C" {
CNC_DDE_TD_Record *CNC_DDE_TD_Record_Get(void);
void CNC_DDE_TD_Record_Reset(void);
void CNC_DDE_TD_Connect_Result_Set(void *handle);
void CNC_DDE_TD_Transact_Result_Set(void *result);
void CNC_DDE_TD_Disconnect_Result_Set(int result);
void CNC_DDE_TD_Uninit_Result_Set(int result);
}

#endif
