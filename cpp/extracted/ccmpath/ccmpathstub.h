// The closure `CCMPATH.CPP` needs, and it is nearly nothing.
//
// `REDALERT/CCMPATH.CPP` is the multiplayer path's connection control: init,
// shutdown, connect, destroy. It is wrapped whole in `#if(MPATH)`, and the
// shipped build pins that macro to **0** (`REDALERT/DEFINES.H:179` -- "Define
// this to 1 to enable MPath-specific code"). So the measured live unit is only
// the four `#else` fallback bodies:
//
// * `Init_MPATH` -- `return (1);`
// * `Shutdown_MPATH` -- empty
// * `Connect_MPATH` -- `return;`
// * `Destroy_MPATH_Connection` -- `id = id; error = error;`
//
// and those four reach nothing outside themselves: no `Session`, no `MPath`,
// no object model at all. The class set the measurement names is empty. The
// stub therefore carries only the pinned macro and the four declarations the
// preprocessor has to have seen by the time the definitions are read -- which
// is exactly what `ccmpath.h` supplies, with the include of this stub right
// after the guard (K1), the shape the recipe names.
//
// There is no vtable, no inline assembly, and no foreign object model anywhere
// in the live unit, so nothing here is a de-virtualisation: the umbrella is
// dropped because the live code cannot reach it, not because a base had to be
// flattened.
#ifndef CCMPATHSTUB_H
#define CCMPATHSTUB_H

/* `REDALERT/DEFINES.H:179`, verbatim: the shipped build compiles the whole
** unit's `#if(MPATH)` halves out. Pinning it here is what makes the extraction
** the shipped translation unit and not a hypothetical one. */
#define MPATH	0

/* `FUNCTION.H`'s declarations of the unit's own four functions. */
int Init_MPATH(void);
void Shutdown_MPATH(void);
void Connect_MPATH(void);
void Destroy_MPATH_Connection(int id, int error);

#endif
