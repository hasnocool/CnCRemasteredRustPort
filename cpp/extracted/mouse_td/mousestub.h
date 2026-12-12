#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `mouse.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/MOUSE.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines shipped`:
// the unit is **126 own live lines**, and the `*Class` names its live lines
// reach are `MouseClass` (the module), `ScrollClass` (its base),
// `CountDownTimerClass` (the type of the static animation timer),
// `RawFileClass` and `MixFileClass` (the `MOUSE.SHP` load path), and
// `VectorClass<CellClass>` (the one `sizeof` in `One_Time`).
//
// The base is de-virtualised here, the way `checkboxstub.h` de-virtualises
// `ToggleClass` and `flasherstub.h` flattens the flasher's closure:
//
//   * `ScrollClass` is reached through exactly three members -- `AI`
//     (`SCROLL.CPP:88-216`, whose scrolling body is compiled out by `#if 0`, so
//     the live body is one `HelpClass::AI` forward), `One_Time` and
//     `Init_Clear`. They are declared here and defined in `mousestub.cpp` as
//     recorders, because the help/sidebar display state behind them is outside
//     this unit.
//   * `CountDownTimerClass` is `WIN32LIB/TIMER.H:97-160`'s countdown over
//     `WIN32LIB/TIMER.CPP`'s tick arithmetic, flattened to the three reached
//     members (`Set`, `Start`, `Time`) and the constructor. The tick source is
//     `Get_Ticks()`, a closure hook defined in `mousestub.cpp` over the
//     harness-controlled `CNC_Mouse_Ticks`, so the animation is observable
//     without a live Win32 clock.
//   * `MouseType` is `DEFINES.H:1708-1745` verbatim -- `char`-backed,
//     `MOUSE_NORMAL` 0 through `MOUSE_AREA_GUARD` 33, `MOUSE_COUNT` **34**.
//   * `RawFileClass` / `MixFileClass::Retrieve` / `Load_Alloc_Data` /
//     `Extract_Shape` / `Set_Mouse_Cursor` are the `MOUSE.SHP` load and cursor
//     calls; the bodies are recorders in `mousestub.cpp`.
//
// `One_Time` also carries one raw vtable read:
//
//   `VTable = ((void **)(((char *)this) + sizeof(VectorClass<CellClass>) - 4))[0];`
//
// That is an address-dependent pointer read whose value this unit never reads.
// It is isolated in `Mouse_VTable_From_This`, a closure hook defined in
// `mousestub.cpp` with the shipped expression and the shipped Win32
// `sizeof(VectorClass*)` layout, so the module's own line is a call rather than
// a pointer cast. `VectorClass` is pinned to the Win32 layout the expression was
// written for (vptr, data pointer, count, one flag bit = 16 bytes); the derived
// `-4` is therefore 12.
#ifndef MOUSESTUB_H
#define MOUSESTUB_H

#include <stdint.h>

/* `DEFINES.H:1708-1745`'s `MouseType`, verbatim. */
typedef enum MouseType : char {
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
	MOUSE_ION_CANNON,
	MOUSE_NUCLEAR_BOMB,
	MOUSE_AIR_STRIKE,
	MOUSE_DEMOLITIONS,
	MOUSE_AREA_GUARD,
	MOUSE_COUNT
} MouseType;

/* `KEY.H:534-650`'s `KeyNumType`; `AI` forwards it by reference. The two
** shipped values the wider input system relies on are kept. */
typedef enum KeyNumType {
	KN_NONE = 0,
	KN_BUTTON = 0x8000
} KeyNumType;

/* `WIN32LIB/TIMER.CPP`'s tick source. The harness owns the counter; the
** countdown arithmetic below is the shipped one. */
cnc_long Get_Ticks(void);

/* `WIN32LIB/TIMER.H:97-160` + `TIMER.CPP` / `TIMERDWN.CPP`, flattened to the
** reached surface. `Started`/`Accumulated` are `TimerClass`'s, `DelayTime` is
** the countdown's. */
class CountDownTimerClass {
	public:
		CountDownTimerClass(void) {
			Started = 0;
			Accumulated = 0;
			DelayTime = 0;
		}

		/* `CountDownTimerClass::Set` -> `DelayTime = value;
		** TimerClass::Reset(start)` -> `Started = 0; Accumulated = 0;` and, when
		** asked, `Start()`. */
		cnc_long Set(cnc_long set, bool start=true) {
			DelayTime = set;
			Started = 0;
			Accumulated = 0;
			if (start) {
				Start();
			}
			return(Time());
		}

		/* `TimerClass::Start`: only an unstarted timer re-arms. */
		cnc_long Start(void) {
			if (!Started) {
				Started = Get_Ticks()+1;
			}
			return(Time());
		}

		/* `CountDownTimerClass::Time` over `TimerClass::Time`: accumulate the
		** elapsed ticks, then subtract from the delay and clamp at zero. */
		cnc_long Time(void) {
			if (Started) {
				cnc_long ticks = Get_Ticks();
				Accumulated += ticks - (Started-1);
				Started = ticks+1;
			}
			cnc_long remain = DelayTime - Accumulated;
			if (remain < 0) {
				remain = 0;
			}
			return(remain);
		}

	protected:
		cnc_long Started;
		cnc_long Accumulated;
		cnc_long DelayTime;
};

/* `VECTOR.H:83`'s `VectorClass<T>`, kept so the shipped `sizeof` expression is
** the shipped one. On the Win32 target the layout is vptr (4) + data pointer
** (4) + count (4) + one flag bit in an `unsigned` (4) = 16 bytes, so its
** `sizeof`-4 is 12; on this 64-bit host the same source expression is 24-4=20.
** The value is stored in the never-read `MouseClass::VTable`, which is why the
** Rust side pins the write opaque instead of repeating the read. */
class CellClass {
};

template<class T> class VectorClass {
	public:
		virtual ~VectorClass(void) {}
		T *Vector;
		unsigned VectorMax;
		unsigned IsAllocated:1;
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

/* The `MOUSE.SHP` load path (`RAWFILE.H:133-160`, `MIXFILE.H:41-55`,
** `FUNCTION.H:519`). */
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

class MixFileClass {
	public:
		static void const * Retrieve(char const *filename);
};

/* `WIN32LIB/SHAPE.H:157` and `WIN32LIB/MOUSE.H:119`. */
void * Extract_Shape(void const *buffer, int shape);
void * Set_Mouse_Cursor(int hotx, int hoty, void *cursor);

/* The isolated `One_Time` vtable read (see the header comment). */
void * Mouse_VTable_From_This(void *that);

#endif
