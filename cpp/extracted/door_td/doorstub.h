// The closure `door.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/DOOR.CPP` is `DoorClass`: a door's state machine -- closed,
// opening, open, closing -- driven by a `StageClass` that counts frames. The
// file includes `function.h`, the umbrella that pulls in the whole object
// model; the only name the unit's live lines reach through it is `StageClass`,
// which `STAGE.H` defines inline.
//
// The Tiberian Dawn `STAGE.H` is not the Red Alert one. It carries its clock in
// plain bytes -- `unsigned short Stage`, `unsigned char StageTimer`,
// `unsigned char Rate` -- and `Graphic_Logic()` decrements `StageTimer` once per
// frame. It does not instantiate `CDTimerClass<FrameTimerClass>`, so the Red
// Alert closure's `FrameTimerClass`, `Frame` global and `ftimer.h` repair have
// nothing to reach here; the TD `FTIMER.H` declares only `TCountDownTimerClass`,
// with direct (non-template) member access, and no dependent-base member use at
// all. `tools/prepare_door_td.py` measures that difference rather than assuming
// the Red Alert record.
//
// There is no stub `.cpp`: nothing in this closure carries behaviour outside a
// header, so `Frame`'s storage and the timer bodies the Red Alert twin needed
// have no analogue here.
//
// Widths: `unsigned short` (2 bytes) and `unsigned char` (1 byte) are the Win32
// widths this closure depends on, and both are fixed by the C++ standard on the
// target; no `long`, `unsigned long`, `__int64`, `COORDINATE` or `CELL` appears
// in the closure, so there is nothing further to pin.
#ifndef DOORSTUB_H
#define DOORSTUB_H

// `StageClass`, the module's own frame driver, inline in `STAGE.H`.
#include "stage.h"

#endif
