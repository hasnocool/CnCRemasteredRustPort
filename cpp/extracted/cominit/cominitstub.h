#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
//
// Copyright 2020 Electronic Arts Inc.
//
// TiberianDawn.DLL and RedAlert.dll and corresponding source code is free
// software: you can redistribute it and/or modify it under the terms of
// the GNU General Public License as published by the Free Software Foundation,
// either version 3 of the License, or (at your option) any later version.

// TiberianDawn.DLL and RedAlert.dll and corresponding source code is distributed
// in the hope that it will be useful, but with permitted additional restrictions
// under Section 7 of the GPL. See the GNU General Public License in LICENSE.TXT
// distributed with this program. You should have received a copy of the
// GNU General Public License along with permitted additional restrictions
// with this program. If not, see https://github.com/electronicarts/CnC_Remastered_Collection

// The closure COMINIT.CPP reaches, and nothing else. Measured: with the shipped
// preprocessor definitions (`-DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG
// -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS`) over the shipped file, the unit's
// live code is nine lines whose only external names are `HRESULT`,
// `OleInitialize`, `OleUninitialize` and `NULL` -- all four the SDK's, spelled
// here as the shipped `objbase.h` spells them:
//
//   HRESULT -- `objbase.h` includes `winerror.h`, which is where the SDK spells
//   the typedef (`typedef long HRESULT;`, a 32-bit signed value). The win32shim
//   is measured to declare neither `HRESULT` nor either function, which is why
//   the measurement protocol stubs `objbase.h`; this stub carries the three
//   names it stands in for.
//
//   OleInitialize(ppv) / OleUninitialize() -- the OLE-2 entry points the SDK
//   declares in `ole2.h`, which `objbase.h` includes. `OleInitialize` takes one
//   `void *` (the reserved pointer `NULL` is passed at every call site) and
//   returns `HRESULT`; `OleUninitialize` takes nothing and returns `void`.
//
// Both are *declarations* here, of the two functions the shipped program links
// from `ole32.dll`; `cominitstub.cpp` defines them under those exact names,
// counting each call so the harness can prove both the constructor and the
// destructor paths reached them. `NULL` is the SDK's `#define NULL 0`, pinned
// so the stub does not depend on which standard header happened to be included
// first.
#ifndef COMINITSTUB_H
#define COMINITSTUB_H

#ifndef NULL
#define NULL 0
#endif

typedef cnc_long HRESULT;

#ifdef __cplusplus
extern "C" {
#endif

HRESULT OleInitialize(void *pvReserved);
void OleUninitialize(void);

#ifdef __cplusplus
}
#endif

#endif
