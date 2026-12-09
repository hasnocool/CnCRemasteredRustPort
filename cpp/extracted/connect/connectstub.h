// The closure `connect.cpp` needs from the object model -- the Tiberian Dawn
// `ConnectionClass`.
//
// `TIBERIANDAWN/CONNECT.CPP` includes `function.h`, the umbrella that pulls in
// the whole game. Measured: the unit is 44 own live lines, and the two
// `*Class` names it reaches are `ConnectionClass` (the module's own class) and
// `TimerClass` (the clock `Time` reads). Neither is the game object model.
//
// `ConnectionClass` is declared by the module's own `connect.h`; this stub
// carries only the clock:
//
//   * `TimerClass::Time` is `WIN32LIB/TIMER.H:97`: the current time in
//     60ths of a second. The shipped class returns `long`; on Win32 that is a
//     32-bit value and the connection stores it in `unsigned long`, also 32
//     bits, so the width is pinned to `uint32_t` here.
//   * `TickCount` is the global clock `TIMER.H:143` declares and `CONNECT.CPP`
//     reads through `Time`.
//
// The value is the harness's input, so the body is supplied by
// `connectstub.cpp` (the second translation unit) rather than by the unit.
#ifndef CONNECTSTUB_H
#define CONNECTSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `WIN32LIB/TIMER.H`'s clock, narrowed to the one member this unit calls. */
class TimerClass {
	public:
		uint32_t Time(void);
};

/* `TIMER.H:143`'s global clock; `CONNECT.CPP:207-209` re-declares it. */
extern TimerClass TickCount;

#endif
