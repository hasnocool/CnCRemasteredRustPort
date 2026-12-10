// Shim for <profile.h>: TIMERINI.CPP includes it but only reaches
// PROFILE_RATE under #ifdef __SW_EP (not defined in the shipped build).
#ifndef PROFILE_W32_SHIM_H
#define PROFILE_W32_SHIM_H
#ifndef PROFILE_RATE
#define PROFILE_RATE 1000
#endif
#endif
