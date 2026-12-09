// WOLSTRNGSTUB.H -- the closure `REDALERT/WOLSTRNG.CPP` actually reaches.
//
// Measured: the live unit is 187 `const char[]` definitions and nothing else.
// There is no function, no class and no external name, so under the shipped
// preprocessor definitions the unit's dependency closure is **empty**. The
// umbrella `function.h` it includes is not what this unit uses; it is routed at
// this stub so the extraction does not drag in the object model.
//
// The only thing that has to be supplied is the build symbol that selects the
// language table. The shipped project defines `ENGLISH`; `compile_commands.json`
// and the harness pass it, and the `#ifdef ENGLISH` region in the source is the
// 187-entry table this crate carries. The German and French tables below the
// `#else` are compiled out and are deliberately kept in the extraction so a
// reader can see that they are.
//
// This file exists to say that, and to be the guard header's one include.
#ifndef WOLSTRNGSTUB_H
#define WOLSTRNGSTUB_H

#if !defined(ENGLISH)
#error "WOLSTRNG defines its table under #ifdef ENGLISH; the shipped build defines it"
#endif

#endif
