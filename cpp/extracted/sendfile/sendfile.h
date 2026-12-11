// Extraction header for `REDALERT/SENDFILE.CPP`.
//
// The vendor tree has no `SENDFILE.H`: the unit's externs
// (`Receive_Remote_File`, `Send_Remote_File`,
// `Get_Scenario_File_From_Host`) are declared
// in `EXTERNS.H`, and the whole `.CPP` is inside `#if (0)//PG`
// (`SENDFILE.CPP:42` to end of file), so nothing is declared in the
// shipped build. This header carries only the K1 include point at
// `sendfilestub.h` (empty closure, see there) so the extraction
// compiles and the dead body in `sendfile.cpp` stays visible.
#ifndef SENDFILE_H
#define SENDFILE_H
#include "sendfilestub.h"

#endif
