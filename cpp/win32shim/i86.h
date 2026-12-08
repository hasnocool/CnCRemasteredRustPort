// Win32 shim: <i86.h>
//
// Inline-assembly helpers for the 80x86 (outp, inp, _disable, _enable).
// MPLIB includes it to drive a sound library; nothing in the migrated modules
// calls these, so they are declared for parsing only.

#ifndef CNC_SHIM_I86_H
#define CNC_SHIM_I86_H

#ifdef __cplusplus
extern "C" {
#endif

unsigned char inp(unsigned short port);
unsigned short inpw(unsigned short port);
unsigned long inpd(unsigned short port);
int outp(unsigned short port, unsigned char value);
int outpw(unsigned short port, unsigned short value);
int outpd(unsigned short port, unsigned long value);
void _disable(void);
void _enable(void);

#ifdef __cplusplus
}
#endif

#endif
