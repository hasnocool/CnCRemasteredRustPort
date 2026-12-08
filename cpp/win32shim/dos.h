// Win32 shim: <dos.h>
//
// CnC uses it from rawfile.cpp for the DOS date/time helpers, which are declared
// in io.h and implemented in cpp/win32shim/win32shim.cpp against POSIX.

#ifndef CNC_SHIM_DOS_H
#define CNC_SHIM_DOS_H
#include <io.h>
#endif
