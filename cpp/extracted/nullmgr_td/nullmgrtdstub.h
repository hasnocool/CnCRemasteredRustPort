// The exact external closure of NULLMGR.CPP: none for the .CPP unit.
//
// `TIBERIANDAWN/NULLMGR.CPP` is wrapped whole in `#if (0)` (line 57 to
// the closing `#endif` at end of file): every `NullModemClass` method
// definition lives inside that guard. Measured with
// `tools/measure_units.py --defines shipped TIBERIANDAWN/NULLMGR.CPP`:
// **0 own live lines**, class set `[]`.
//
// `TIBERIANDAWN/NULLMGR.H` is NOT inside `#if (0)`: it declares
// `NullModemClass` in the shipped build, but declarations only, no
// definitions, so it adds no live code to the .CPP unit. The live
// translation of the .CPP unit is therefore an empty translation unit:
// no function, no global, and no external closure.
//
// Unlike the Red Alert unit, the TD guard follows the umbrella includes
// (`function.h`, `wincomm.h`, `modemreg.h`, `tcpip.h` at lines 50-54),
// so the extraction routes those includes at this stub. The types below
// exist only so `nullmgr_td.h` parses as declarations: the
// `ConnManClass` base with its `CONNECTION_NONE = -1`
// (`CONNMGR.H:71-145`), the three modem enums verbatim
// (`SESSION.H:127-145`), and forward declarations for the pointer-only
// types. They are wrapped in `NULLMGRTD_STUB_TYPES`, which only
// `nullmgr_td.h` defines around its include: the .CPP unit includes
// this stub without the macro and therefore sees the measured empty
// closure, exactly as the shipped unit's live lines see nothing. No
// member is defined here beyond the base's empty constructor and
// destructor; the dead `#if (0)` bodies are retained in
// `nullmgr_td.cpp` so the measured fact stays visible at the source.
#ifndef NULLMGRTDSTUB_H
#define NULLMGRTDSTUB_H

#ifdef NULLMGRTD_STUB_TYPES

class NullModemConnClass;
class GadgetClass;
struct SerialSettingsType;
struct PORT;

/* Win32 handle type named by `NULLMGR.H` (`HANDLE PortHandle`). */
typedef void *HANDLE;

/* `KEY.H` -- only the name is reached (a static member declaration). */
typedef int KeyNumType;

/* `SESSION.H:127-145`, verbatim. */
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
	DIAL_CANCELED
} DialStatusType;

typedef enum DialMethodType {
	DIAL_TOUCH_TONE = 0,
	DIAL_PULSE,
	DIAL_METHODS
} DialMethodType;

/* `CONNMGR.H:71-145` -- the base class, declarations only. */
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
			char **names, int maxnames) = 0;
		virtual void Mono_Debug_Print(int index, int refresh) = 0;
};

#endif /* NULLMGRTD_STUB_TYPES */

#endif
