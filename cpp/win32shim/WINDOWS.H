// Win32 shim: <WINDOWS.H> (uppercase spelling).
//
// CnC's ccdde.cpp includes the header in capitals, which is a different file
// name on a case-sensitive filesystem. Alias it to the real shim.

#ifndef CNC_SHIM_WINDOWS_H_UPPER
#define CNC_SHIM_WINDOWS_H_UPPER
#include <windows.h>
#endif
