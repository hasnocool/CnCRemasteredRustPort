// The closure `REDALERT/W95TRACE.CPP` needs beyond its own header.
//
// `W95TRACE.CPP` includes <windows.h> (the repo shim), <stdio.h>,
// <stdarg.h>, <process.h> (the empty stub in `cpp/measure_stubs/`) and
// "w95trace.h". Measured with `tools/measure_units.py --defines
// shipped`: **3 own live lines** -- the whole implementation sits
// under `#if 0` (`W95TRACE.CPP:29-125`), so the only live code is the
// empty variadic function `OutputDebugStringW95`. The repo windows.h
// shim spells no `LPCTSTR`; this stub supplies it (the ANSI spelling,
// matching the shim's `LPCSTR`). The DBWIN body stays dead -- the
// pre-pass never lifts the `#if 0` guard.
#ifndef W95TRACESTUB_H
#define W95TRACESTUB_H

#ifndef LPCTSTR
typedef char const *LPCTSTR;
#endif

#endif
