// The closure `TIBERIANDAWN/CCDDE.CPP` needs beyond its own header -- the
// Red Alert copy.
//
// `CCDDE.CPP` includes <WINDOWS.H> (the repo shim, type-only),
// "ccdde.h" (which includes "dde.h"), <stdio.h> and <timer.h>. Measured
// with `tools/measure_units.py --defines shipped`: the unit is 130 own
// live lines; the `*Class` set reaching it is `DDEServerClass` (the
// module), `DDE_Class`/`Instance_Class` (the DDE client/server object
// the ctor allocates and `Send_Data_To_DDE_Server` pokes through) and
// `TimerClass` (the heartbeat clock).
//
// This stub carries, flattened to the reached surface:
//
//   * the Win32 DDEML types and entry points `Instance_Class`'s live
//     bodies call (`HSZ`/`HCONV`/`HDDEDATA`/`PCONVCONTEXT`/`LPBYTE`/
//     `LPDWORD`, `DdeUninitialize`, `DdeConnect`, `DdeDisconnect`,
//     `DdeClientTransaction`, `CF_TEXT`, `XTYP_POKE`, `TRUE`/`FALSE`),
//     identical to `cnc_dde`'s `ddestub.h`;
//   * `Instance_Class`'s shipped live bodies (`DDE.CPP`): the
//     early-return constructor (plus recorder taps on the two name
//     arguments and on `Enable_Callback`'s flag -- the shipped
//     bodies' state changes are unchanged), the `DdeUninitialize` destructor,
//     `Enable_Callback`, `Test_Server_Running`,
//     `Open_Poke_Connection`, `Close_Poke_Connection` and
//     `Poke_Server`. The `#if (0)` bodies (`Register_Server`, the
//     `dde_callback` switch, the static `callback` definition) stay
//     dead and are not supplied; `cnc_dde` translates that unit.
//   * `TimerClass` (`WIN32LIB/TIMER.H`/`TIMER.CPP`) flattened to the
//     ctor and `Time()` the module reaches, with the shipped
//     `Start`/`Stop`/`Set` bodies behind them. `Get_Ticks` reads the
//     recorder's tick source instead of the Windows timer thread.
//   * the externs the module declares itself (`MainWindow`,
//     `GameTimer`, `GameTimerInUse`, `CCDebugString`), with
//     `CCDebugString` as a recorder, and `ntohl`/`htonl` (the module
//     relies on <windows.h> transitively providing them).
//
// The entry points and externs are defined in `ccddestub.cpp` as
// recorders with harness-set results, translated with the module so
// the Rust side owns the same recorder state the C++ harness reads.
#ifndef CCDDESTUB_TD_H
#define CCDDESTUB_TD_H

#include <windows.h>
#include <cstdint>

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
typedef uint32_t *LPDWORD;

#define CF_TEXT 1
#define XTYP_POKE 0x0190

BOOL DdeUninitialize(uint32_t idInst);
HCONV DdeConnect(uint32_t idInst, HSZ hszService, HSZ hszTopic, PCONVCONTEXT pcc);
BOOL DdeDisconnect(HCONV hConv);
HDDEDATA DdeClientTransaction(LPBYTE pData, uint32_t cbDataSize, HCONV hConv,
	HSZ hszItem, UINT wFmt, UINT wType, uint32_t dwTimeout, LPDWORD pdwResult);

unsigned int ntohl(unsigned int value);
unsigned int htonl(unsigned int value);

typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer = BT_SYSTEM, BOOL start = FALSE);
		~TimerClass(void) {}
		int32_t Time(void);
		int32_t Start(void);
		int32_t Stop(void);
		int32_t Set(int32_t value, BOOL start = TRUE);

	protected:
		int32_t Started;
		int32_t Accumulated;

	private:
		BaseTimerEnum TickType;
		int32_t Get_Ticks(void);
};

extern BOOL TimerSystemOn;
extern HWND MainWindow;
extern TimerClass GameTimer;
extern bool GameTimerInUse;
void CCDebugString(char *string);

/* The recorder the stub TU and the harness share (one definition per TU,
** identical tokens). */
struct CNC_CCDDE_TD_Record {
	int DebugCalls;
	char DebugMsgs[8][128];
	int UninitCalls;
	uint32_t UninitId;
	int UninitResult;
	int ConnectCalls;
	uint32_t ConnectId;
	void *ConnectName;
	void *ConnectTopic;
	void *ConnectContext;
	void *ConnectResult;
	int DisconnectCalls;
	void *DisconnectHandle;
	int DisconnectResult;
	int TransactCalls;
	uint32_t TransactLen;
	void *TransactConv;
	void *TransactTopic;
	unsigned TransactFormat;
	unsigned TransactType;
	uint32_t TransactTimeout;
	void *TransactResult;
	unsigned char TransactData[64];
	int TransactDataLen;
	int InstCtorCalls;
	char InstCtorName1[32];
	char InstCtorName2[32];
	int EnableCbCalls;
	int EnableCbLast;
	int32_t TimerTicks;
};

extern "C" {
CNC_CCDDE_TD_Record *CNC_CCDDE_TD_Record_Get(void);
void CNC_CCDDE_TD_Record_Reset(void);
void CNC_CCDDE_TD_Connect_Result_Set(void *handle);
void CNC_CCDDE_TD_Transact_Result_Set(void *result);
void CNC_CCDDE_TD_Disconnect_Result_Set(int result);
void CNC_CCDDE_TD_Uninit_Result_Set(int result);
void CNC_CCDDE_TD_Timer_Ticks_Set(int32_t ticks);
void CNC_CCDDE_TD_GameTimerInUse_Set(int in_use);
}

#endif
