// The closure `ipx95.cpp` needs from the object model, Red Alert copy.
//
// `REDALERT/IPX95.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured under the shipped build's flags (the WIN32
// verdict, task 1: `RedAlert.vcxproj:71` defines `WIN32` on the command line,
// so the file's `#ifdef WIN32` opens): the unit is 42 own live lines whose only
// external names are `BOOL` and `__stdcall` -- both spellings, not behaviour. So
// the closure is the same two words as the Tiberian Dawn twin, and the module is
// its constant-returning stub path, compiled in.
//
// The shipped source also defines `bool WindowsNT = false;`. `bool` is a
// language keyword and needs no closure entry; the translation carries the
// global. `HINSTANCE`, the `IPX*Type` typedefs and `LoadLibrary` appear only
// inside the shipped `#if (0)` blocks, so they are not closure -- the pre-pass
// asserts they stay out of the live output.
//
// Both words are supplied here as the Win32 headers spell them, so the closure is
// complete without reaching for `<windows.h>`.
#ifndef IPX95STUB_H
#define IPX95STUB_H

/* `BOOL`, `windows.h`'s. */
typedef int BOOL;

/* `__stdcall`, the Win32 calling convention. On this platform the calls are
** internal, so the annotation is a no-op -- which is what it is on x86_64
** Windows for every register-based convention anyway. */
#define __stdcall

#endif
