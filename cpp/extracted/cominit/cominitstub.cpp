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

// The two OLE-2 entry points `cominitstub.h` declares, defined here as the
// shipped program's link to `ole32.dll` would provide them -- and counting each
// call, so the differential harness can see the constructor path and the
// destructor path separately on both sides instead of trusting that a call was
// made.
//
// `OleInitialize`'s `HRESULT` is `S_OK` (0), which is what `ole2.h` documents
// for a successful initialisation; the shipped body discards it, and the Rust
// side's ABI wrapper answers with the same value, so the harness can compare
// them.
#include "cominitstub.h"

extern "C" {

int s_ole_initialize_calls = 0;
int s_ole_uninitialize_calls = 0;
void *s_ole_initialize_last_ppv = 0;

HRESULT OleInitialize(void *pvReserved)
{
	++s_ole_initialize_calls;
	s_ole_initialize_last_ppv = pvReserved;
	return 0;
}

void OleUninitialize(void)
{
	++s_ole_uninitialize_calls;
}

}
