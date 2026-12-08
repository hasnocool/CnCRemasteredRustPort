// The globals `function.h` supplied and the `MixFileClass` module reaches.
//
// `REDALERT/MIXFILE.CPP` includes `function.h`, the umbrella header that drags
// in the whole object model, for exactly ten symbols: four globals it consults
// (`Force_CD_Available`, `RequiredCD`, `RunningAsDLL`) or calls
// (`Prog_End`, `Emergency_Exit`) and the file layer's own includes. The
// unresolved ones are declared here instead, which is the same move the
// win32shim makes for the Win32 API: a reader never reaches the CD check or the
// emergency exit, so their decision points are the stubs the shim already
// provides elsewhere.
#ifndef MIXFILEGLOBALS_H
#define MIXFILEGLOBALS_H

#include <stdlib.h>

extern "C" {
bool Force_CD_Available(int cd);
bool RunningAsDLL = false;
int RequiredCD = -1;
}

inline bool Force_CD_Available(int /*cd*/) { return true; }
inline void Prog_End(char const * /*why*/, bool /*fatal*/) {}
inline void Emergency_Exit(int code) { std::exit(code); }

#endif // MIXFILEGLOBALS_H