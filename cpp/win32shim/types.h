// Win32 shim: <types.h>
//
// Windows spells POSIX's <sys/types.h> without the `sys/`. MPLIB and MPMGRD
// include it.

#ifndef CNC_SHIM_TYPES_H
#define CNC_SHIM_TYPES_H
#include <sys/types.h>
#endif // CNC_SHIM_TYPES_H