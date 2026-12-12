#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// `MENUS.CPP`'s entry point. The shipped unit has no header of its own: it
// includes `function.h` (the umbrella) and `ccdde.h`. Measured: 165 own live
// lines, class set `['ControlClass', 'TextButtonClass']` -- with
// `SCENARIO_EDITOR` undefined the whole editor menu block (`Setup_Menu`,
// `Check_Menu`, `Do_Menu`) is compiled out, and the only live definition is
// `Main_Menu`.
//
// `Main_Menu` is the main-menu dialog: it builds eight `TextButtonClass`
// buttons, links them under `startbtn` with `Add_Tail`, tracks the current
// button with `Turn_On`/`Turn_Off`/`Flag_To_Redraw`, paints the title and
// dialog on the first pass (and again when a DirectDraw restore sets
// `AllSurfaces.SurfacesRestored`), dispatches the input key, and returns the
// button index (relative to `BUTTON_EXPAND`). Everything it calls that is not
// that arithmetic is the closure in `menusstub.h`.
#ifndef MENUS_H
#define MENUS_H

#include "menusstub.h"

int Main_Menu(cnc_ulong timeout);

#endif
