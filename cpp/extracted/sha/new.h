// Win32 shim: <new.h>
//
// The C++98/03 `<new.h>` companion to `<new>`: the global allocation
// functions, placement new, and the new_handler protocol. CnC includes it from
// `sha.h`. Nothing here is Windows-specific, so the declarations are the
// standard ones.

#ifndef CNC_SHIM_NEW_H
#define CNC_SHIM_NEW_H

#include <cstddef>
#include <new>

// <new> already provides placement new/delete, the nothrow forms, and the
// new_handler protocol, so this shim is effectively an alias. It exists only so
// the Windows-style include in sha.h resolves; re-declaring anything here would
// be a redefinition.

#endif // CNC_SHIM_NEW_H