// The state the control's closure carries -- the sticky pointer and the
// recorded peer notification, not paint.
//
// `CONTROL.CPP` never draws and never reads the cursor. The only state outside
// the object is the gadget input system's `StuckOn` pointer (`GADGET.CPP:64`)
// and the notification the base `Peer_To_Peer` delivers to the `Peer` link
// (`CONTROL.CPP:119-121`). Both live here, and this TU is translated with the
// module so the Rust side owns the same pieces of state.
//
// The record layout is repeated verbatim in `cpp/harness/control_td_diff.cpp`
// (one definition per translation unit, identical tokens). The accessors are
// plain C symbols both sides declare.
#include "control.h"

/* `GADGET.H:135`'s empty base, recording the notification the module sends
** through `Peer` (`CONTROL.CPP:119-121`). */
void GadgetClass::Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from)
{
	CNC_Control_Peer_Notify(flags, key, from.ID);
}

/* `GADGET.CPP:64`, body verbatim. */
GadgetClass *GadgetClass::StuckOn = 0;

struct CNC_Control_PeerRecord {
	int Calls;
	unsigned Flags[4];
	int Key[4];
	unsigned FromID[4];
};

static CNC_Control_PeerRecord PeerRecord;

/* `GADGET.H:135`'s base body is empty; the module's call is what the harness
** has to observe, so the notification is recorded with its arguments. */
void CNC_Control_Peer_Notify(unsigned flags, int key, unsigned from_id)
{
	int i = PeerRecord.Calls;
	if (i < 4) {
		PeerRecord.Flags[i] = flags;
		PeerRecord.Key[i] = key;
		PeerRecord.FromID[i] = from_id;
	}
	PeerRecord.Calls++;
}

extern "C" const CNC_Control_PeerRecord *CNC_Control_Peer_Record_Get(void)
{
	return &PeerRecord;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Control_Peer_Record_Reset(void)
{
	PeerRecord.Calls = 0;
	for (int i = 0; i < 4; i++) {
		PeerRecord.Flags[i] = 0xFFFFFFFFu;
		PeerRecord.Key[i] = -1;
		PeerRecord.FromID[i] = 0xFFFFFFFFu;
	}
}

extern "C" void CNC_Control_Stuck_Reset(void)
{
	GadgetClass::StuckOn = 0;
}

extern "C" void *CNC_Control_Stuck_Get(void)
{
	return GadgetClass::StuckOn;
}
