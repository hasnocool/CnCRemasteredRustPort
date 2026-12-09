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

// The unit's own header, narrowed to its closure.
//
// `REDALERT/WOL_GSUP.H` is entirely inside `#ifdef WOLAPI_INTEGRATION`, and the
// class it declares (`WOL_GameSetupDialog`) is part of the measured-dead
// region: the list of units in the plan records the whole body as compiled out
// because `WOLAPI_INTEGRATION` is never defined. What survives the preprocessor
// with the shipped definitions is the *tail* of `WOL_GSUP.CPP` -- the two
// functions below the `#endif` -- and nothing else. So this header carries only
// the declarations that tail needs, which is the whole of the closure: the
// module's own two function prototypes and the string header the tail includes.
#ifndef WOL_GSUP_H
#define WOL_GSUP_H
#include "wol_gsupstub.h"

bool bSpecialAftermathScenario( const char* szScenarioDescription );
int ScenarioIndex_From_Filename( const char* szScenarioFilename );

#endif
