// The closure `mission.cpp` needs -- the Red Alert copy.
//
// `REDALERT/MISSION.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **217 own live
// lines**, and the class set its own lines spell is
// `['CCINIClass', 'MissionClass', 'MissionControlClass', 'ObjectClass']`.
// `MissionClass` and `MissionControlClass` are the module's own classes; the
// other two are foreign collaborators:
//
//   * `ObjectClass` (`OBJECT.H:58`, over `ABSTRACT.H:42`) -- de-virtualised to
//     the four reached members: `RTTI`/`What_Am_I` (the paralysis test),
//     `Height` (same test), `Strength` (the AI gate) and the base `AI` call,
//     which is recorded rather than run (the object-model runtime is not this
//     unit's arithmetic).
//   * `CCINIClass` (`CCINI.H:49`, over `INIClass`) -- the three readers
//     `MissionControlClass::Read_INI` reaches: `Is_Present` (`INI.H:73`),
//     `Get_Bool` (`INI.CPP:1080-1100`) and `Get_Fixed` (`INI.CPP:1225-1234`).
//     The table is the fixture; the readers keep the shipped semantics
//     (present-entry test, the `Y/T/1` / `N/F/0` switches, and the ASCII
//     `fixed` parse).
//
// The rest of the closure:
//
//   * `MissionType` (`DEFINES.H:485-513`) -- 23 enumerators plus
//     `MISSION_NONE=-1`, `MISSION_COUNT=23`, `MISSION_FIRST=0`, including the
//     Red Alert-only `MISSION_QMOVE` and `MISSION_HARMLESS`;
//   * `RTTIType` (`DEFINES.H:421-456`), verbatim;
//   * `fixed` (`FIXED.H:81-206`) -- the integer and ASCII constructors, the
//     `== 0` comparison, and the `int * fixed` product `Normal_Delay`/
//     `AA_Delay` use; the value is the shipped 16.16 word;
//   * `TICKS_PER_SECOND` 15 (`DEFINES.H:2146`);
//   * `Missions` (`EXTERNS.H:367`, defined by `CONST.CPP:80-103`) -- the
//     23-slot name table, including `"QMove"` and `"Harmless"`;
//   * `MissionControl` (`GLOBALS.CPP:222`) -- the `MISSION_COUNT`-slot
//     mission-control table the recruitable test indexes;
//   * `assert` -- the shipped release build defines `NDEBUG`, which makes
//     `<assert.h>` discard the expression; the translator's injected prelude
//     includes `<assert.h>` before this file, so the macro is replaced here
//     the way `radiostub.h` does it, and the eight shipped bodies stay
//     verbatim;
//   * `BStart`/`BEnd` -- `DEFINES.H:2822-2823`, empty under the shipped build.
//
// `MissionControlClass` itself is the module's own class and is declared by
// `mission.h`; the table's `extern` declaration is appended to that header
// after the class, because a complete type is needed.
#ifndef MISSIONSTUB_H
#define MISSIONSTUB_H

#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

/* `DEFINES.H:421-456`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_CELL,
	RTTI_FACTORY,
	RTTI_HOUSE,
	RTTI_HOUSETYPE,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_SPECIAL,
	RTTI_TEAM,
	RTTI_TEAMTYPE,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAIN,
	RTTI_TERRAINTYPE,
	RTTI_TRIGGER,
	RTTI_TRIGGERTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_VESSEL,
	RTTI_VESSELTYPE,

	RTTI_COUNT
} RTTIType;

/* `DEFINES.H:485-513`, verbatim, in the shipped order. */
typedef enum MissionType : signed char {
	MISSION_NONE=-1,

	MISSION_SLEEP,				// Do nothing whatsoever.
	MISSION_ATTACK,			// Attack nearest enemy.
	MISSION_MOVE,				// Guard location or unit.
	MISSION_QMOVE,				// A queue list movement mission.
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
	MISSION_UNLOAD,			// Search for and deliver cargo.
	MISSION_SABOTAGE,			//	Move into in order to destroy.
	MISSION_CONSTRUCTION,	// Building buildup operation.
	MISSION_DECONSTRUCTION,	// Building builddown operation.
	MISSION_REPAIR,			// Repair process mission.
	MISSION_RESCUE,
	MISSION_MISSILE,
	MISSION_HARMLESS,			// Sit around and don't appear like a threat.

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

/* `DEFINES.H:2146-2147`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* `DEFINES.H:2822-2823`, empty under the shipped build. */
#define BStart(a)
#define BEnd(a)
#define BENCH_MISSION 0

/* `NDEBUG` discards the shipped asserts; the translator's prelude includes
** `<assert.h>` first, so the macro is replaced with the same no-op. */
#include <assert.h>
#ifdef assert
#undef assert
#endif
#define assert(expr) ((void)0)

/* `DEFINES.H:587`: `typedef long TARGET`, pinned to the Win32 four bytes. */
typedef int32_t cnc_long;
typedef uint32_t cnc_ulong;
typedef cnc_long TARGET;

/* `JSHELL.H:342`'s frame clock, pinned to the Win32 four bytes. */
extern cnc_long Frame;

/* `FTIMER.H`'s no-initialise tag. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `JSHELL.H:345-350`. */
class FrameTimerClass
{
	public:
		cnc_long operator () (void) const {return(Frame);};
		operator cnc_long (void) const {return(Frame);};
};

/* `FTIMER.H:101-121,148-180,460-491,518-575`, flattened to one class: the
** base's `Timer`/`Started` pair and the countdown's `DelayTime`/`WasStarted`.
** The counters are the shipped four-byte unsigned; `Timer == 0` is the
** conversion and `Timer = n` the `unsigned long` constructor. */
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0)
			: DelayTime(set)
			, WasStarted(false)
		{
			Started = (cnc_ulong)((cnc_long)Timer() - (cnc_long)0);
		}

		CDTimerClass(NoInitClass const & x)
			: DelayTime(0)
			, WasStarted(false)
		{
			(void)x;
			Started = 0;
		}

		~CDTimerClass(void) {}

		cnc_ulong Value(void) const {
			cnc_ulong remain = DelayTime;
			if (Started != 0xFFFFFFFFU) {
				cnc_ulong value = (cnc_ulong)((cnc_long)Timer() - (cnc_long)Started);
				if (value < remain) {
					return(remain - value);
				} else {
					return(0);
				}
			}
			return(remain);
		}

		operator cnc_ulong(void) const {return(Value());}
		cnc_ulong operator () (void) const {return(Value());}

		void Stop(void) {
			if (Started != 0xFFFFFFFFU) {
				DelayTime = Value();
				Started = 0xFFFFFFFFU;
			}
		}

		void Start(void) {
			WasStarted = true;
			if (Started == 0xFFFFFFFFU) {
				Started = (cnc_ulong)(cnc_long)Timer();
			}
		}

		bool Is_Active(void) const {return(Started != 0xFFFFFFFFU);}
		bool Was_Started(void) const {return(WasStarted);}

		T Timer;
		cnc_ulong Started;
		cnc_ulong DelayTime;
		bool WasStarted;
};

/* `stricmp` is the MSVC CRT `char` case-insensitive compare; the stub TU
** carries the same body the Rust side routes to `cnc_strcasecmp`. */
int stricmp(char const *a, char const *b);

/* `FIXED.H:81-206`, flattened to the reached members. The value is the
** shipped 16.16 word: whole part in the high half, fraction in the low. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		fixed(void) {}

		fixed(fixed const & rvalue) {Raw = rvalue.Raw;}

		fixed(int value) {Raw = (unsigned int)value << 16;}

		fixed(unsigned int value) {Raw = (unsigned int)value << 16;}

		/* `FIXED.CPP:85-155`, the ASCII parse, over the raw word. */
		fixed(char const * ascii)
		{
			if (ascii == NULL) {
				Raw = 0U;
				return;
			}

			char const * wholepart = ascii;
			while (isspace((unsigned char)*ascii)) ascii++;

			char const * tptr = ascii;
			while (isdigit((unsigned char)*tptr)) tptr++;

			if (*tptr == '%') {
				Raw = (unsigned int)(((unsigned long long)atoi(ascii) * PRECISION) / 100ULL);
			} else {
				unsigned int whole = 0U;
				if (wholepart && *wholepart != '.') {
					whole = (unsigned int)atoi(wholepart);
				}

				unsigned int fraction = 0U;
				char const * fracpart = strchr(ascii, '.');
				if (fracpart) fracpart++;
				if (fracpart) {
					unsigned int frac = (unsigned int)atoi(fracpart);
					unsigned int base = 1U;
					char const * fptr = fracpart;
					while (isdigit((unsigned char)*fptr)) {
						fptr++;
						base *= 10U;
					}
					fraction = (unsigned int)(((unsigned long long)frac * PRECISION) / base);
				}

				Raw = ((whole & 0xFFFFU) << 16) | (fraction & 0xFFFFU);
			}
		}

		fixed & operator = (fixed const & rvalue) {Raw = rvalue.Raw;return(*this);}

		bool operator == (fixed const & rvalue) const {return(Raw == rvalue.Raw);}
		bool operator != (fixed const & rvalue) const {return(Raw != rvalue.Raw);}
		bool operator == (int rvalue) const {return(Raw == ((unsigned int)rvalue * PRECISION));}
		bool operator != (int rvalue) const {return(Raw != ((unsigned int)rvalue * PRECISION));}

		/* `FIXED.H:190-193`: the integer product `Normal_Delay`/`AA_Delay`
		** return. The shipped one multiplies the raw word and rounds. */
		const int operator * (int rvalue) const
		{
			fixed result(*this);
			result.Raw *= (unsigned int)rvalue;
			return ((int)(((unsigned long long)result.Raw + (PRECISION >> 1)) / PRECISION));
		}

		friend const int operator * (int lvalue, fixed const & rvalue)
		{
			return (rvalue * lvalue);
		}

		unsigned int Raw;
};

/* `OBJECT.H:58` over `ABSTRACT.H:42`, de-virtualised to the reached members.
** `What_Am_I` answers the stored RTTI; the base `AI` is recorded, not run. */
class ObjectClass {
	public:
		ObjectClass(RTTIType rtti, int id) : RTTI(rtti), Height(0), Strength(0), AICalls(0)
		{
			(void)id;
		}

		ObjectClass(NoInitClass const & x)
		{
			(void)x;
			RTTI = RTTI_NONE;
			Height = 0;
			Strength = 0;
			AICalls = 0;
		}

		RTTIType What_Am_I(void) const {return(RTTI);}

		void AI(void) {AICalls++;}

		RTTIType RTTI;
		int Height;
		short Strength;

		/* The differential harness's observation of the base `AI` call. */
		int AICalls;
};

/* `CCINI.H:49` over `INIClass`, flattened to the three readers
** `MissionControlClass::Read_INI` reaches. The table is the fixture; the
** readers keep the shipped semantics. */
class CCINIClass {
	public:
		bool Is_Present(char const * section, char const * entry = 0) const;
		bool Get_Bool(char const * section, char const * entry, bool defvalue=false) const;
		fixed Get_Fixed(char const * section, char const * entry, fixed defvalue) const;
};

/* `EXTERNS.H:367`, defined by `CONST.CPP:80-103`. */
extern char const * Missions[MISSION_COUNT];

#endif
