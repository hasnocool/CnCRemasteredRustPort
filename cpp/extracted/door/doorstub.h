#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `door.cpp` needs from the object model.
//
// `REDALERT/DOOR.CPP` is `DoorClass`: a door's state machine driven by a
// `StageClass` that counts frames. The stage's timer is
// `CDTimerClass<BasicTimerClass<FrameTimerClass>>`, and `FrameTimerClass` is two
// one-liners over an `extern long Frame`. Both are declared in `JSHELL.H` --
// which reaches `<conio.h>`, the DOS console header, for the `getch`/`kbhit` the
// keyboard class uses. `door.cpp` uses neither, so the two spellings are here.
//
// `Frame` is the game's frame counter, which `CONQUER.CPP` increments once per
// frame. It is process-wide here, as it is there, and its storage is in
// `doorstub.cpp`.
//
// The header does *not* carry the C++ defect that used to block this unit: the
// 19 unqualified `BasicTimerClass<T>` member uses in `ftimer.h` are repaired by
// `tools/prepare_door.py`, which qualifies exactly the lines the compiler names.
#ifndef DOORSTUB_H
#define DOORSTUB_H

// `Frame` first: `FrameTimerClass`'s bodies read it, and `STAGE.H` needs the
// class.
extern cnc_long Frame;

class FrameTimerClass
{
	public:
		cnc_long operator () (void) const {return(Frame);};
		operator cnc_long (void) const {return(Frame);};
};

// `NoInitClass`, `FTIMER.H`'s, spelled first: the header's own definition comes
// later than the classes that need it, and the shipped build gets away with it
// only because `function.h` includes them in an order that happens to work.
struct NoInitClass {
	public:
		void operator () (void) const {};
};
#define NOINITCLASS

// `BasicTimerClass` and `CDTimerClass`, which `STAGE.H`'s timer member needs.
#include "ftimer.h"

// `StageClass`, the module's own driver, is inline in `STAGE.H`.
#include "stage.h"

#endif