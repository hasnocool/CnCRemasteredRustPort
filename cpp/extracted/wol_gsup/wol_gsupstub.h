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

// The closure `WOL_GSUP.CPP`'s live tail reaches, and nothing else.
//
// Measured, with the shipped preprocessor definitions (`-DTRUE_FALSE_DEFINED
// -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS`), the
// unit's live code is sixteen lines: `bSpecialAftermathScenario` and the live
// part of `ScenarioIndex_From_Filename`. The whole class -- 3,300-odd lines --
// is inside `#ifdef WOLAPI_INTEGRATION`, which the shipped project never
// defines; under the definitions it is not the compiled file, so its names are
// not part of this unit's closure.
//
// The live tail's only external name is `strcmp`, which the C library provides
// and the translation routes onto `cnc_support::libcshim`'s `cnc_strcmp`. The
// stub exists so the extraction compiles against the shipped spellings rather
// than a guessed one: `<string.h>`'s `strcmp(const char *, const char *)`, the
// C library's 32-bit `int` return, pinned here.
#ifndef WOL_GSUPSTUB_H
#define WOL_GSUPSTUB_H

// `<string.h>` is the SDK's own header and is present on this host, so the stub
// does not need to re-declare `strcmp`: including it is what the shipped source
// does, and spelling it twice is a redeclaration. The closure is therefore this
// header's documentation plus the standard include.
#include <string.h>

#endif
