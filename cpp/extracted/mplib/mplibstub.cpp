// The behaviour the MPLIB closure carries -- a recorder, not a VxD.
//
// `MPLIB.CPP`'s nine entry points are register wrappers over `int386`:
// each writes a subset of the register union, calls `int386`, and
// returns one field. The absent MGen VxD is not this unit's arithmetic;
// this file supplies the same surface for the C++ side of the
// differential harness, recording the interrupt number and the input
// registers and writing back the harness-configured output registers
// (all zero until set, matching the zeroed recorder). The Rust side
// implements the identical recorder in the translation.
#include "mplibstub.h"

#include <string.h>

static CNC_MPLIB_Record Record;

extern "C" CNC_MPLIB_Record *CNC_MPLIB_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_MPLIB_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

extern "C" void CNC_MPLIB_Int386_OutEax_Set(uint32_t value)
{
	Record.OutEax = value;
}

extern "C" void CNC_MPLIB_Int386_OutEbx_Set(uint32_t value)
{
	Record.OutEbx = value;
}

extern "C" void CNC_MPLIB_Int386_OutEcx_Set(uint32_t value)
{
	Record.OutEcx = value;
}

extern "C" void CNC_MPLIB_Int386_OutEdx_Set(uint32_t value)
{
	Record.OutEdx = value;
}

int int386(int intnum, union REGS *inregs, union REGS *outregs)
{
	Record.Int386Calls++;
	Record.LastInt = intnum;
	if (inregs != NULL) {
		Record.InEax = inregs->x.eax;
		Record.InEbx = inregs->x.ebx;
		Record.InEcx = inregs->x.ecx;
		Record.InEdx = inregs->x.edx;
		Record.InAx = inregs->w.ax;
	}
	if (outregs != NULL) {
		outregs->x.eax = Record.OutEax;
		outregs->x.ebx = Record.OutEbx;
		outregs->x.ecx = Record.OutEcx;
		outregs->x.edx = Record.OutEdx;
	}
	return 0;
}
