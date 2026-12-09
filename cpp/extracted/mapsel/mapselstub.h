// The closure `mapsel.cpp` needs from the object model.
//
// `REDALERT/MAPSEL.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is **110 own live lines** and its
// class set is `CDTimerClass`, `PaletteClass`, `SystemTimerClass`. The live
// bodies are `Map_Selection` (`return NULL;` -- the whole map-selection UI is
// inside the shipped `#if (0)`), `Mouse_Over_Spot`, `Cycle_Call_Back_Delay`
// and `Set_Mouse`.
//
// The closure those bodies reach is:
//
//   * `CDTimerClass<SystemTimerClass>` -- the fading pulse timer. The shipped
//     bodies are `FTIMER.H:124-...` (basic timer) and `FTIMER.H:460-...`
//     (count-down timer), transcribed here over the one instantiation the unit
//     uses. `unsigned long` is pinned to `uint32_t`: it is four bytes on the
//     shipped Win32 build and eight on this host, and the countdown wraps.
//   * `SystemTimerClass` -- `JSHELL.H:364-375`, reduced to the one cast the
//     timer uses; the tick comes from `Get_System_Tick_Count`, declared here
//     and defined in `mapselstub.cpp` for the C++ harness.
//   * `PaletteClass` -- `PALETTEC.H:45-77`: the 256-entry array and the
//     indexing the pulse writes through. `Set` is a recorder here: its shipped
//     body fades and pushes through DirectDraw, which is not this unit's
//     arithmetic; the differential harness observes the palette contents and
//     the number of pushes instead.
//   * `RGBClass` -- `RGB.H:85-133`: the three 0..63 guns and the shipped
//     `Adjust` body (`RGB.CPP:67-87`).
//   * `GamePalette`, `WHITE` = 15 (`WIN32LIB/WWSTD.H:321-338`), `BlackColor`
//     (`RGB.CPP:44`).
//   * `MouseType` -- `DEFINES.H:2590`, the two values the unit names.
//   * `RESFACTOR` -- `DEFINES.H:222`: the Win32 build doubles the cursor
//     position.
//   * `Get_Mouse_X`/`Get_Mouse_Y` (`WIN32LIB/MOUSE.H:120-121`) and
//     `Call_Back_Delay` (`FUNCTION.H:928`), declared only; `mapselstub.cpp`
//     supplies them for the C++ harness.
#ifndef MAPSELSTUB_H
#define MAPSELSTUB_H

#include <stddef.h>
#include <stdint.h>

/* `DEFINES.H:222`: this is the Win32 build's multiplier. */
#define RESFACTOR 2

/* `DEFINES.H:2590-2632`'s `MouseType : unsigned char`, narrowed to the two
** enumerators the unit names. `MOUSE_COUNT` is 42. */
enum MouseType : unsigned char {
	MOUSE_NORMAL = 0,
	MOUSE_CAN_ATTACK = 22,
	MOUSE_COUNT = 42
};

/* `WIN32LIB/WWSTD.H:321-338`'s `ColorType`, the one value the unit reads. */
enum ColorType : unsigned short {
	WHITE = 15
};

/* `RGB.H:85-133`'s `RGBClass`, with the guns this unit reads and the two
** bodies it calls. The fields are private in the shipped header and are made
** readable here so the differential harness can compare them. */
class RGBClass {
	public:
		RGBClass(void) : Red(0), Green(0), Blue(0) {};
		RGBClass(unsigned char red, unsigned char green, unsigned char blue) :
				Red((unsigned char)(red>>2)),
				Green((unsigned char)(green>>2)),
				Blue((unsigned char)(blue>>2))
			{};
		RGBClass & operator = (RGBClass const & rgb) {
			if (this == &rgb) return(*this);
			Red = rgb.Red;
			Green = rgb.Green;
			Blue = rgb.Blue;
			return(*this);
		};
		void Adjust(int ratio, RGBClass const & rgb);

		unsigned char Red;
		unsigned char Green;
		unsigned char Blue;
};

/* `PALETTEC.H:45-77`'s `PaletteClass`, narrowed to the reached members. The
** array is zeroed on construction so both sides of the harness start from the
** same palette; the shipped default constructor leaves it uninitialised. */
class PaletteClass {
	public:
		enum {
			COLOR_COUNT=256
		};

		PaletteClass(void) : SetCalls(0) {};

		RGBClass & operator[] (unsigned index)
			{ return(Palette[index % COLOR_COUNT]); };
		const RGBClass & operator[] (unsigned index) const
			{ return(Palette[index % COLOR_COUNT]); };

		/* The shipped body fades and pushes through DirectDraw; the fade is
		** not this unit's arithmetic. Record the push instead. */
		void Set(void) { SetCalls++; };

		int SetCalls;

	protected:
		RGBClass Palette[COLOR_COUNT];
};

extern PaletteClass GamePalette;
extern RGBClass const BlackColor;

/* The tick source the timer class reads, defined in `mapselstub.cpp`. */
int32_t Get_System_Tick_Count(void);

/* `JSHELL.H:364-375`'s `SystemTimerClass`, over the one tick source. */
class SystemTimerClass {
	public:
		int32_t operator () (void) const { return(Get_System_Tick_Count()); };
		operator int32_t (void) const { return(Get_System_Tick_Count()); };
};

/* `DEFINES.H:3116`: the shipped tick rate. */
#define TIMER_SECOND 60

/* `FTIMER.H:84-89`. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `FTIMER.H:101-196`'s `BasicTimerClass<T>`, over the one instantiation. */
template<class T>
class BasicTimerClass {
	public:
		BasicTimerClass(uint32_t set=0) : Started((uint32_t)Timer()-set) {};
		BasicTimerClass(NoInitClass const & ) {};

		~BasicTimerClass(void) {};

		uint32_t Value(void) const { return((uint32_t)Timer()-Started); };

		operator uint32_t(void) const { return((uint32_t)Timer()-Started); };

		uint32_t operator () (void) const { return((uint32_t)Timer()-Started); };

	protected:
		T Timer;
		uint32_t Started;
};

/* `FTIMER.H:460-...`'s `CDTimerClass<T>`, bodies verbatim. */
template<class T>
class CDTimerClass : public BasicTimerClass<T> {
	public:
		CDTimerClass(uint32_t set=0) :
			BasicTimerClass<T>(0),
			DelayTime(set),
			WasStarted(false)
		{};
		CDTimerClass(NoInitClass const & x) :
			BasicTimerClass<T>(x),
			WasStarted(false)
		{};

		~CDTimerClass(void) {};

		uint32_t Value(void) const {
			uint32_t remain = DelayTime;
			if (BasicTimerClass<T>::Started != 0xFFFFFFFFU) {
				uint32_t value = BasicTimerClass<T>::Value();
				if (value < remain) {
					return(remain - value);
				} else {
					return(0);
				}
			}
			return(remain);
		};

		operator uint32_t(void) const { return(Value()); };

		uint32_t operator () (void) const { return(Value()); };

		void Stop(void) {
			if (BasicTimerClass<T>::Started != 0xFFFFFFFFU) {
				DelayTime = *this;
				BasicTimerClass<T>::Started = 0xFFFFFFFFU;
			}
		};

		void Start(void) {
			WasStarted = true;
			if (BasicTimerClass<T>::Started == 0xFFFFFFFFU) {
				BasicTimerClass<T>::Started = BasicTimerClass<T>::Timer();
			}
		};

		bool Is_Active(void) const { return(BasicTimerClass<T>::Started != 0xFFFFFFFFU); };

		bool Was_Started(void) const { return WasStarted; };

	private:
		uint32_t DelayTime;
		bool WasStarted;
};

/* `WIN32LIB/MOUSE.H:120-121` and `FUNCTION.H:928`, declared only; the
** definitions live in `mapselstub.cpp`. */
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void Call_Back_Delay(int time);

#endif
