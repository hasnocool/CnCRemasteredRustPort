// The closure `REDALERT/MPMGRD.CPP` needs from the multiplayer runtime.
//
// `MPMGRD.CPP` is the Red Alert `MPlayerManClass`: the private/global packet
// queues over the MGen VxD, connection bookkeeping and the INI-independent
// message routing. It includes `mpmgrd.h`, which includes `connmgr.h`, plus the
// DOS multiplayer headers (`types.h`, `rtq.h`, `services.h`, `mplib.h`,
// `mplpc.h`). Measured with `tools/measure_units.py --defines shipped`: the
// unit is **240 own live lines** and reaches `ConnManClass` (the empty abstract
// base), `MPlayerManClass` (the module) and no game-object class.
//
// `ConnManClass` (`CONNMGR.H`) is a pure-virtual shell with no data members:
// every method is abstract and both the constructor and destructor are empty.
// De-virtualised, it is an empty base. `MPlayerManClass`'s methods are not
// declared `virtual` in its own header, so making the base concrete changes
// nothing in the translation.
//
// The DOS headers are not part of the shipped source tree; what the unit
// reaches from them is:
//
//   * `RTQ_NODE` -- the VxD node: a datum pointer and an up-counter word. The
//     unit writes its `packet` through `rtqDatum` and sizes the payload with
//     `rtqUpCtr`. The constructor compares `sizeof(RTQ_NODE)` against what
//     `MGenGetMasterNode` reports.
//   * `TGAMEDEF` -- only `numPlayers` is read (`Find_Num_Connections`).
//   * the MGen/LPC entry points: `MGenGetMasterNode`, `MGenMoveTo`,
//     `MGenGetQueueCtr`, `MGenFlushNodes`, `LPCGetMPAddr`,
//     `PostWindowsMessage`, `Yield`, `GetGameDef`.
//
// The queue engine is not this unit's arithmetic; the synthetic model in
// `mpmgrdstub.cpp` supplies it, identically to the Rust side's `#[no_mangle]`
// implementation, so the differential harness drives both through the same
// inputs.
#ifndef MPMGRDSTUB_H
#define MPMGRDSTUB_H

#include <stddef.h>
#include <stdint.h>

/* `WIN32LIB/WWSTD.H`'s 32-bit spellings, which the DOS headers supplied. */
typedef uint32_t DWORD;
typedef uint16_t WORD;

/* The VxD node (`RTQ.H`): the unit reaches these two fields only. */
struct RTQ_NODE {
	void * rtqDatum;
	WORD rtqUpCtr;
};
typedef struct RTQ_NODE RTQ_NODE;

/* `MPLPC.H`'s game definition; `Find_Num_Connections` reads one field. */
struct TGAMEDEF {
	int numPlayers;
};

/*
** `CONNMGR.H:75-137`, de-virtualised: the shipped class is abstract with no
** data members and an empty constructor and destructor. The one enum is kept
** because the module's default arguments name `CONNECTION_NONE`.
*/
class ConnManClass
{
	public:
		enum IPXConnTag {
			CONNECTION_NONE = -1
		};

		ConnManClass (void) {};
		~ConnManClass () {};
};

/* The MGen VxD and LPC services (`MPLIB.H`, `MPLPC.H`). */
void Yield(void);
void PostWindowsMessage(void);
int MGenGetQueueCtr(int qNo);
RTQ_NODE * MGenMoveTo(int qFrom, int qTo);
RTQ_NODE * MGenGetMasterNode(unsigned * size);
int MGenFlushNodes(int qFrom, int qTo);
int LPCGetMPAddr(void);
void GetGameDef(TGAMEDEF * game_def, int * size);

#endif
