// The exact external closure of NULLMGR.CPP: none for the .CPP unit.
//
// `REDALERT/NULLMGR.CPP` is wrapped whole in `#if (0)//PG` (line 49 to
// the closing `#endif` at line 2617, end of file): every
// `NullModemClass` method definition lives inside that guard, and the
// guard precedes `#include "function.h"`, so no live code in the unit
// references any external symbol. Measured with
// `tools/measure_units.py REDALERT/NULLMGR.CPP`: **0 own live lines**,
// class set `[]`, umbrella-stripped and full expansions both 0.
//
// `REDALERT/NULLMGR.H` is NOT inside `#if (0)`: it declares
// `NullModemClass` in the shipped build, but declarations only, no
// definitions, so it adds no live code to the .CPP unit. The live
// translation of the .CPP unit is therefore an empty translation unit:
// no function, no global, and no external closure.
//
// This header exists to carry the K1 include point (included from
// `nullmgr.h` in place of `nullconn.h`/`connmgr.h`/`commlib.h`) and to
// record the measurement's empty closure instead of silently dropping
// the umbrella route. The types below are the minimum `nullmgr.h`
// needs to parse as declarations: the `ConnManClass` base with its
// `CONNECTION_NONE = -1` (`CONNMGR.H:71-81`), the three modem enums
// verbatim (`SESSION.H:132-151`), and forward declarations for the
// pointer-only types. No member is defined here; the dead `#if (0)`
// bodies are retained in `nullmgr.cpp` so the measured fact stays
// visible at the source.
#ifndef NULLMGRSTUB_H
#define NULLMGRSTUB_H

class NullModemConnClass;
class GadgetClass;
struct SerialSettingsType;
struct PORT;

/* `KEY.H:534` -- only the name is reached (a static member declaration). */
typedef int KeyNumType;

/* `SESSION.H:132-151`, verbatim. */
typedef enum DetectPortType {
	PORT_VALID = 0,
	PORT_INVALID,
	PORT_IRQ_INUSE
} DetectPortType;

typedef enum DialStatusType {
	DIAL_CONNECTED			= 0,
	DIAL_NO_CARRIER,
	DIAL_BUSY,
	DIAL_ERROR,
	DIAL_NO_DIAL_TONE,
	DIAL_CANCELED
} DialStatusType;

typedef enum DialMethodType {
	DIAL_TOUCH_TONE = 0,
	DIAL_PULSE,
	DIAL_METHODS
} DialMethodType;

/* `CONNMGR.H:71-81` -- the base class, declarations only. */
class ConnManClass
{
	public:
		enum IPXConnTag {
			CONNECTION_NONE = -1
		};

		ConnManClass (void) {};
		virtual ~ConnManClass () {};

		virtual int Service (void) = 0;
		virtual int Send_Private_Message (void *buf, int buflen,
			int ack_req = 1, int conn_id = CONNECTION_NONE) = 0;
		virtual int Get_Private_Message (void *buf, int *buflen,
			int *conn_id) = 0;
		virtual int Num_Connections(void) = 0;
		virtual int Connection_ID(int index) = 0;
		virtual int Connection_Index(int id) = 0;
		virtual int Global_Num_Send(void) = 0;
		virtual int Global_Num_Receive(void) = 0;
		virtual int Private_Num_Send(int id = CONNECTION_NONE) = 0;
		virtual int Private_Num_Receive(int id = CONNECTION_NONE) = 0;
		virtual void Reset_Response_Time(void) = 0;
		virtual unsigned long Response_Time(void) = 0;
		virtual void Set_Timing (unsigned long retrydelta,
			unsigned long maxretries, unsigned long timeout) = 0;
		virtual void Configure_Debug(int index, int type_offset, int type_size,
			char **names, int namestart, int namecount) = 0;
};

#endif
