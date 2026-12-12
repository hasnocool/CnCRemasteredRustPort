#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `REDALERT/MOUSE.CPP` needs from the object model.
//
// `REDALERT/MOUSE.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines shipped`:
// the unit is **132 own live lines**, and the `*Class` names its live lines
// reach are `MouseClass` (the module), `ScrollClass` (its base),
// `CDTimerClass` / `SystemTimerClass` (the static animation timer),
// `RawFileClass` and `MixFileClass` (the `MOUSE.SHP` load path), and
// `GraphicBufferClass` (two forward declarations in the `WIN32` block that
// carry no body).
//
// The base is de-virtualised here, the way `mousestub.h` for Tiberian Dawn
// flattens that mouse's `ScrollClass`:
//
//   * `ScrollClass` is reached through exactly three members -- `AI`,
//     `One_Time`, `Init_Clear`. They are declared here and defined in
//     `mousestub.cpp` as recorders, because the help/sidebar display state
//     behind them is outside this unit.
//   * `CDTimerClass<SystemTimerClass>` is `FTIMER.H:460-730` over
//     `JSHELL.H:356-372`'s `SystemTimerClass`. The shipped
//     `BasicTimerClass<T>` base is flattened into it: its only state is
//     `Started`, its only operation `Timer() - Started`. The reached surface is
//     the `set` constructor (`Timer = FrameRate`), the copy assignment, and the
//     `operator unsigned long` conversion (`Timer == 0`). `Started`/`DelayTime`
//     are pinned to `uint32_t` because the Win32 `unsigned long` is four bytes.
//     The tick source is `Get_Ticks()`, a closure hook defined in
//     `mousestub.cpp` over the harness-controlled `CNC_Mouse_Ticks`, so the
//     animation is observable without a live Win32 clock.
//   * `MouseType` is `DEFINES.H:2590-2636` verbatim -- `unsigned char`-backed,
//     `MOUSE_NORMAL` 0 through `MOUSE_CHRONO_DEST` 41, `MOUSE_COUNT` **42**.
//   * `RawFileClass` / `MixFileClass::Retrieve` / `Load_Alloc_Data` /
//     `Extract_Shape` / `Set_Mouse_Cursor` are the `MOUSE.SHP` load and cursor
//     calls; the bodies are recorders in `mousestub.cpp`.
//   * `Straw` / `Pipe` are the parameter types of the `Load`/`Save` the header
//     declares and `IOMAP.CPP` defines; the unit has no body for either.
#ifndef MOUSESTUB_H
#define MOUSESTUB_H

#include <assert.h>
#include <stdint.h>

/* `DEFINES.H:2590-2636`'s `MouseType`, verbatim. */
typedef enum MouseType : unsigned char {
	MOUSE_NORMAL,
	MOUSE_N,
	MOUSE_NE,
	MOUSE_E,
	MOUSE_SE,
	MOUSE_S,
	MOUSE_SW,
	MOUSE_W,
	MOUSE_NW,
	MOUSE_NO_N,
	MOUSE_NO_NE,
	MOUSE_NO_E,
	MOUSE_NO_SE,
	MOUSE_NO_S,
	MOUSE_NO_SW,
	MOUSE_NO_W,
	MOUSE_NO_NW,
	MOUSE_NO_MOVE,
	MOUSE_CAN_MOVE,
	MOUSE_ENTER,
	MOUSE_DEPLOY,
	MOUSE_CAN_SELECT,
	MOUSE_CAN_ATTACK,
	MOUSE_SELL_BACK,
	MOUSE_SELL_UNIT,
	MOUSE_REPAIR,
	MOUSE_NO_REPAIR,
	MOUSE_NO_SELL_BACK,
	MOUSE_RADAR_CURSOR,
	MOUSE_NUCLEAR_BOMB,
	MOUSE_AIR_STRIKE,
	MOUSE_DEMOLITIONS,
	MOUSE_AREA_GUARD,
	MOUSE_HEAL,
	MOUSE_DAMAGE,
	MOUSE_GREPAIR,
	MOUSE_STAY_ATTACK,
	MOUSE_NO_DEPLOY,
	MOUSE_NO_ENTER,
	MOUSE_NO_GREPAIR,
	MOUSE_CHRONO_SELECT,
	MOUSE_CHRONO_DEST,

	MOUSE_COUNT
} MouseType;

/* `KEY.H:534-650`'s `KeyNumType`; `AI` forwards it by reference. The two
** shipped values the wider input system relies on are kept. */
typedef enum KeyNumType {
	KN_NONE = 0,
	KN_BUTTON = 0x8000
} KeyNumType;

/* `STRAW.H` / `PIPE.H` parameter types for the `Load`/`Save` the header
** declares and `IOMAP.CPP` defines. Neither is reached by a body in this
** unit. */
class Straw {
};

class Pipe {
};

/* `JSHELL.H:356-372`'s frame clock the timer reads. The harness owns the
** counter; the countdown arithmetic below is the shipped one. */
cnc_long Get_Ticks(void);

class SystemTimerClass {
	public:
		cnc_long operator () (void) const {return(Get_Ticks());};
		operator cnc_long (void) const {return(Get_Ticks());};
};

/* `FTIMER.H:100-150`'s `BasicTimerClass<T>` and `FTIMER.H:460-730`'s
** `CDTimerClass<T>`, flattened into one class over the reached members. The
** shipped `BasicTimerClass` base's only state is `Started` and its only
** operation is `Timer() - Started`; both live here. The `set` constructor is
** the shipped body: `BasicTimerClass<T>(0)` sets `Started = Timer()`, and
** `DelayTime = set`. */
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0)
			: DelayTime((uint32_t)set)
			, Started((uint32_t)(int)Timer())
			, WasStarted(false)
		{}

		uint32_t Value(void) const
		{
			uint32_t remain = DelayTime;
			if (Started != 0xFFFFFFFFU) {
				uint32_t value = (uint32_t)((int)Timer() - (int)Started);
				if (value < remain) {
					return (remain - value);
				} else {
					return (0);
				}
			}
			return (remain);
		}

		operator cnc_ulong(void) const {return (Value());}

	private:
		T Timer;
		uint32_t DelayTime;
		uint32_t Started;
		bool WasStarted;
};

/* `SCROLL.H:41-81`'s base, flattened to the three reached members and the
** default constructor. The bodies are closure recorders in `mousestub.cpp`. */
class ScrollClass {
	public:
		ScrollClass(void) {}

		virtual void AI(KeyNumType &input, int x, int y);
		virtual void One_Time(void);
		virtual void Init_Clear(void);
};

/* The `MOUSE.SHP` load path (`RAWFILE.H:133-160`, `MIXFILE.H:41-56`,
** `FUNCTION.H:700`). */
class FileClass {
	public:
		virtual ~FileClass(void) {}
};

class RawFileClass : public FileClass {
	public:
		RawFileClass(char const *filename);
		virtual int Is_Available(int forced=false);

		char const *Name;
};

void * Load_Alloc_Data(FileClass &file);

/* `EXTERNS.H:62`: `typedef MixFileClass<CCFileClass> MFCD;`. Only the static
** `Retrieve` the unit calls is reached. */
class MFCD {
	public:
		static void const * Retrieve(char const *filename);
};

/* `WIN32LIB/SHAPE.H:154` and `WIN32LIB/MOUSE.H:119`. */
void * Extract_Shape(void const *buffer, int shape);
void * Set_Mouse_Cursor(int hotx, int hoty, void *cursor);

#endif
