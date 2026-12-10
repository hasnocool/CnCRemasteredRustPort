// Recorder shim for <mmsystem.h> (WIN32LIB/TIMERINI.CPP closure). The
// multimedia timer functions are recorders in timerinistub.cpp (identical
// semantics in the generated stub TU); CNC_TIMERINI_W32_* controls drive
// both sides identically. Constant values are the shipped ones.
#ifndef MMSYSTEM_W32_SHIM_H
#define MMSYSTEM_W32_SHIM_H
#include <windows.h>
#include <stdint.h>
#ifndef TIME_PERIODIC
#define TIME_PERIODIC 1
#define TIME_KILL_SYNCHRONOUS 0x0100
#endif
typedef unsigned int MMRESULT;
MMRESULT timeBeginPeriod(UINT uPeriod);
MMRESULT timeEndPeriod(UINT uPeriod);
MMRESULT timeSetEvent(UINT uDelay, UINT uResolution, void (__stdcall *lpFunction)(UINT, UINT, uint32_t, uint32_t, uint32_t), uint32_t dwUser, UINT fuEvent);
MMRESULT timeKillEvent(UINT uTimerID);
#endif
