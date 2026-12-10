// The closure `ipx95_td.cpp` needs from the object model.
//
// `TIBERIANDAWN/IPX95.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the
// shipped file, the unit is 33 live lines whose only external names are `BOOL` and
// `__stdcall` -- both spellings, not behaviour. So the closure is two words and
// the module is fifteen constant-returning functions.
//
// And it is a *complete* unit, not a slice: the shipped source defines exactly the
// five `IPX_*` wrappers plus the ten `extern "C"` stubs that stand in for the
// Win95 IPX API, and every one of them survives the preprocessor. The file's own
// comment says what it is: "Stub in old IPX here ST - 12/20/2018" -- the path the
// game takes when the IPX protocol is unavailable, compiled in.
//
// Both words are supplied here as the Win32 headers spell them, so the closure is
// complete without reaching for `<windows.h>`.
#ifndef IPX95TDSTUB_H
#define IPX95TDSTUB_H

/* `BOOL`, `windows.h`'s. */
typedef int BOOL;

/* `__stdcall`, the Win32 calling convention. On this platform the calls are
** internal, so the annotation is a no-op -- which is what it is on x86_64
** Windows for every register-based convention anyway. */
#define __stdcall

#endif