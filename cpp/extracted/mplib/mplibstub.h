// The closure `REDALERT/MPLIB.CPP` needs from the DOS/VxD headers.
//
// `MPLIB.CPP` includes `types.h` (the repo shim), `mgenord.h`, `magic.h`,
// `rtq.h`, `<mem.h>` and `<i86.h>` (repo shims), `<assert.h>` and
// `mplib.h`. The vendor headers `mgenord.h`/`magic.h`/`rtq.h`/`mplib.h`
// are absent from the shipped tree (only empty files exist in
// `cpp/measure_stubs/`), so this stub supplies exactly the reached
// surface, transcribed from the shipped calls:
//
//   * `union REGS` in the DJGPP spelling the unit uses (`regs.w.ax`,
//     `regs.x.eax/ebx/ecx`): the word view and the dword view over the
//     same eight slots;
//   * `int386(intnum, inregs, outregs)` -- defined in `mplibstub.cpp`
//     as a recorder: it stores the interrupt number and the input
//     registers, then writes the harness-configured output registers;
//   * `RTQ_NODE` -- the VxD node shape `cnc_mpmgrd`'s stub spells
//     (`rtqDatum` pointer plus `rtqUpCtr` word); the unit reaches only
//     the pointer cast;
//   * the `MGENVXD_*_ORD` / `MGENVXD_DEVICE_ID` /
//     `DPMIAPI_POST_WINDOWS_ORD` constants the unit shifts into `eax`.
//
// The vendor header that carried the constant values is absent, so the
// values below are stub-chosen (distinct ordinals, device id `0x4D47`).
// Both halves of the differential harness compile this same header, so
// what is compared is the unit's own logic -- the `ORD << 16 | DEVICE`
// framing, which registers each entry point writes, and which register
// it returns -- with the VxD reply supplied by the recorder.
#ifndef MPLIBSTUB_H
#define MPLIBSTUB_H

#include <stdint.h>

struct WORDREGS {
	uint16_t ax;
	uint16_t bx;
	uint16_t cx;
	uint16_t dx;
	uint16_t si;
	uint16_t di;
	uint16_t cflag;
	uint16_t interrupt;
};
struct DWORDREGS {
	uint32_t eax;
	uint32_t ebx;
	uint32_t ecx;
	uint32_t edx;
	uint32_t esi;
	uint32_t edi;
	uint32_t cs;
	uint32_t flg;
};
union REGS {
	struct WORDREGS w;
	struct DWORDREGS x;
};
typedef union REGS REGISTERS;

int int386(int intnum, union REGS *inregs, union REGS *outregs);

struct RTQ_NODE {
	void *rtqDatum;
	uint16_t rtqUpCtr;
};
typedef struct RTQ_NODE RTQ_NODE;

#define MGENVXD_DEVICE_ID 0x4D47
#define DPMIAPI_POST_WINDOWS_ORD 1
#define MGENVXD_GETQUEUECTR_ORD 2
#define MGENVXD_MOVENODE_ORD 3
#define MGENVXD_GETNODE_ORD 4
#define MGENVXD_MASTERNODE_ORD 5
#define MGENVXD_FLUSHNODE_ORD 6
#define MGENVXD_MCOUNT_ORD 7
#define MGENVXD_SANITYCHECK_ORD 8

/* The recorder the stub TU and the harness share (one definition per TU,
** identical tokens). */
struct CNC_MPLIB_Record {
	int Int386Calls;
	int LastInt;
	uint32_t InEax;
	uint32_t InEbx;
	uint32_t InEcx;
	uint32_t InEdx;
	uint32_t InAx;
	uint32_t OutEax;
	uint32_t OutEbx;
	uint32_t OutEcx;
	uint32_t OutEdx;
};

extern "C" {
CNC_MPLIB_Record *CNC_MPLIB_Record_Get(void);
void CNC_MPLIB_Record_Reset(void);
void CNC_MPLIB_Int386_OutEax_Set(uint32_t value);
void CNC_MPLIB_Int386_OutEbx_Set(uint32_t value);
void CNC_MPLIB_Int386_OutEcx_Set(uint32_t value);
void CNC_MPLIB_Int386_OutEdx_Set(uint32_t value);
}

#endif
