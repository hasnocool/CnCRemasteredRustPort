#include "wol_gsup.h"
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

// `REDALERT/WOL_GSUP.CPP`, reduced to the code the shipped build actually
// compiles. Measured: the file is 3,499 lines, and 3,465 of them are inside
// `#ifdef WOLAPI_INTEGRATION`, the dialog class. `REDALERT/RedAlert.vcxproj`
// never defines that symbol, so what the shipped build compiles is the tail
// below it.
//
// The `#ifdef WOLAPI_INTEGRATION` region of the shipped file (its dialog class,
// about 3,450 lines) is represented by this guard rather than quoted: the
// shipped preprocessor definitions never define the symbol, so the region
// contributes no live code to this unit. The guard is kept so the extraction has
// the same shape as the shipped file -- and so the translation, which sees only
// what the preprocessor sees, sees exactly what the shipped build does.
#ifdef WOLAPI_INTEGRATION
#include "function.h"
#include "IconList.h"
#include <time.h>
#include "WolStrng.h"
#include "wsproto.h"
#include "BigCheck.h"
#include "ToolTip.h"

#endif

//***********************************************************************************************
bool bSpecialAftermathScenario( const char* szScenarioDescription )
{
	//	Returns true if szScenarioDescription matches one of the descriptions for Aftermath multiplayer
	//	scenarios that have special Aftermath-only units *embedded* within them.
	if( strcmp( szScenarioDescription, "Booby Traps (Mega 8 players)" ) == 0 ||
		strcmp( szScenarioDescription, "Central Conflict Extreme (Mega 8 players)" ) == 0 ||
		strcmp( szScenarioDescription, "Circles of Death (Mega 8 players)" ) == 0 ||
		strcmp( szScenarioDescription, "Holy Grounds (Mega 8 players)" ) == 0 ||
		strcmp( szScenarioDescription, "Island Wars Extreme (Mega 8 players)" ) == 0 ||
		strcmp( szScenarioDescription, "King of the Hills Extreme (Mega 8 players)" ) == 0 ||
		strcmp( szScenarioDescription, "The Hills Have Eyes (Mega 8 players)" ) == 0 )
		return true;
	return false;
}

//***********************************************************************************************
int ScenarioIndex_From_Filename( const char* szScenarioFilename )
{
#if (0)//PG
	//	Returns the scenario index that matches the scenario filename, or -1 if no match found.
	for( int index = 0; index < Session.Scenarios.Count(); index++ )
	{
		if( _stricmp( szScenarioFilename, Session.Scenarios[index]->Get_Filename() ) == 0 )
			return index;
	}
#endif
	return -1;
}
