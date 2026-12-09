// The closure `mission.cpp` needs -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/MISSION.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **179 own live
// lines**, and the class set its own lines spell is
// `['MissionClass', 'ObjectClass']`. `MissionClass` is the module; its base
// `ObjectClass` is the only foreign class the live bodies reach, and only
// through two members:
//
//   * `ObjectClass::AI()` (`OBJECT.H:190`), the base AI the mission AI runs
//     first. Its shipped body (`OBJECT.CPP`) is the object-model runtime, not
//     this unit's arithmetic; the de-virtualised base records the call in
//     `AICalls` instead, so the differential harness compares the shipped
//     ordering (`AI` before the mission switch) without the game.
//   * `Strength` (`OBJECT.H:127`), the `short` the mission switch gates on.
//
// The rest of the closure is the mission enum and the clock:
//
//   * `MissionType` (`DEFINES.H:485-513`) -- all 22 enumerators plus
//     `MISSION_NONE=-1`, `MISSION_COUNT=22` and `MISSION_FIRST=0`;
//   * `TCountDownTimerClass` (`FTIMER.H:41-87`), the private `Timer` the unit
//     constructs, expires, and re-arms; the Win32 `long` is pinned to four
//     bytes (`cnc_long`), so the timer's counters are the shipped width;
//   * `TICKS_PER_SECOND` 15 (`DEFINES.H:2146`), so every mission stub returns
//     `TICKS_PER_SECOND * 30` = 450 and `TICKS_PER_MINUTE` is 900;
//   * `TARGET` (`DEFINES.H:1651`), the `unsigned short` the two ignored
//     `Override_Mission` parameters are typed with;
//   * `stricmp`, the MSVC CRT case-insensitive compare `Mission_From_Name`
//     uses;
//   * `Frame` (`EXTERNS.H:112`), the clock the countdown timer reads.
//
// The `Missions` name table is the unit's own static member and is translated
// from `mission.cpp`, not supplied here.
#ifndef MISSIONSTUB_H
#define MISSIONSTUB_H

#include <stdint.h>

/* `DEFINES.H:485-513`, verbatim, in the shipped order. */
typedef enum MissionType : signed char {
	MISSION_NONE=-1,

	MISSION_SLEEP,				// Do nothing whatsoever.
	MISSION_ATTACK,			// Attack nearest enemy.
	MISSION_MOVE,				// Guard location or unit.
	MISSION_RETREAT,			// Return home for R & R.
	MISSION_GUARD,				// Stay still.
	MISSION_STICKY,			// Stay still -- never recruit.
	MISSION_ENTER,				// Move into object cooperatively.
	MISSION_CAPTURE,			//	Move into in order to capture.
	MISSION_HARVEST,			// Hunt for and collect nearby Tiberium.
	MISSION_GUARD_AREA,		// Active guard of area.
	MISSION_RETURN,			// Head back to refinery.
	MISSION_STOP,				// Sit still.
	MISSION_AMBUSH,			// Wait until discovered.
	MISSION_HUNT,				// Active search and destroy.
	MISSION_TIMED_HUNT,		// Wait a while, then go into HUNT (multiplayer AI)
	MISSION_UNLOAD,			// Search for and deliver cargo.
	MISSION_SABOTAGE,			//	Move into in order to destroy.
	MISSION_CONSTRUCTION,	// Building buildup operation.
	MISSION_DECONSTRUCTION,	// Building builddown operation.
	MISSION_REPAIR,			// Repair process mission.
	MISSION_RESCUE,
	MISSION_MISSILE,

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

/* `DEFINES.H:2146-2147`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* `DEFINES.H:1651`: `typedef unsigned short TARGET`. */
typedef unsigned short TARGET;

/* `EXTERNS.H:112`'s `extern long Frame`, pinned to the Win32 four-byte width. */
typedef int32_t cnc_long;
extern cnc_long Frame;

/* `FTIMER.H:41-87`, verbatim apart from the trailing members. */
class TCountDownTimerClass {
	public:
		TCountDownTimerClass(cnc_long set=0) {
			Set(set);
		}

		~TCountDownTimerClass(void) {}

		operator cnc_long(void) const {return Time();}

		void Set(cnc_long set) {
			Started = Frame;
			DelayTime = set;
		}

		void Clear(void) {
			Started = -1;
			DelayTime = 0;
		}

		cnc_long Get_Start(void) const {return(Started);}
		cnc_long Get_Delay(void) const {return(DelayTime);}
		bool Active(void) const {return(Started != -1);}
		int Expired(void) const {return (Time() == 0);}

		cnc_long Time(void) const {
			cnc_long remain = DelayTime - (Frame-Started);
			if (remain < 0) remain = 0;
			return(remain);
		}

		TCountDownTimerClass &operator=(cnc_long set) {
			Set(set);
			return(*this);
		}

	protected:
		cnc_long Started;
		cnc_long DelayTime;
};

/* `OBJECT.H:58`'s `ObjectClass`, de-virtualised to the two reached members.
** The shipped `AI` body is the object-model runtime this unit forwards to,
** not its own; the recorder keeps the call observable. `Strength` is the
** shipped `short` (`OBJECT.H:127`). */
class ObjectClass {
	public:
		ObjectClass(void) : Strength(0), AICalls(0) {}

		void AI(void) {
			AICalls++;
		}

		short Strength;

		/* The differential harness's observation of the base `AI` call. */
		int AICalls;
};

/* `stricmp` is the MSVC CRT `char` case-insensitive compare; the stub TU
** carries the same body the Rust side routes to `cnc_strcasecmp`. */
int stricmp(char const *a, char const *b);

#endif
