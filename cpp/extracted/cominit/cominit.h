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

#ifndef COMINIT_HEADER
#define COMINIT_HEADER
#include "cominitstub.h"

//
// Link with this to automatically initialize COM at startup
//  - See cominit.cpp for more info
//

// The file-scope instance's linkage, so the harness can construct and destroy
// the same object the shipped program does rather than a look-alike.
extern "C" {
extern int s_ole_initialize_calls;
extern int s_ole_uninitialize_calls;
extern void *s_ole_initialize_last_ppv;
}

class ComInit
{
 public:
         ComInit();
        ~ComInit();
};

// The file-scope instance itself. It is the shipped initialisation (load time)
// and destruction (unload time), and it is what the harness compares against;
// the counting entry points above let it see each path.
extern ComInit Global_COM_Initializer;

#endif
