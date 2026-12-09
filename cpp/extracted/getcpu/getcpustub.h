// The exact external closure of GETCPU.CPP, supplied by CPUID.ASM in the game.
// Definitions live in the differential harness and in cnc_getcpu's Rust port:
// both implement CPUID.ASM's vendor order, family mask, and MMX feature bit.
// VendorID is the shipped 19-byte symbol (`"Not available"` plus six NULs).
#ifndef GETCPUSTUB_H
#define GETCPUSTUB_H

#define bool int

extern "C" {
bool __cdecl Detect_MMX_Availability(void);
extern char CPUType;
extern char VendorID[19];
}

#endif
