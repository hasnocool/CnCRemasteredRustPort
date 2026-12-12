#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `tracker.cpp` needs from the object model.
//
// `REDALERT/TRACKER.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 131 lines and **one** own live
// function, `Detach_This_From_All`. Its body reaches no virtual call of its own
// and no arithmetic beyond the target comparison; what it walks is the world's
// ten object collections, the map, the logic layer, the chronal vortex and the
// two trigger collections.
//
// The de-virtualised stub keeps the shape the shipped statements use:
//
//   * the ten object collections are one `TrackerCollection` shape, because the
//     unit never distinguishes them -- it only asks `Count` and `Ptr`, and calls
//     `Detach(target, all)` on the result. `Kind` carries which shipped global a
//     collection is, so the recorder can tell `Houses` from `Teams`.
//   * `Map` and `Logic` are `TrackerMapClass`, whose only reached member is the
//     two-argument `Detach`.
//   * `ChronalVortex` is `TrackerVortexClass`, whose only reached member is the
//     **one-argument** `Detach` (`TRACKER.CPP:94`). That arity difference is
//     preserved; it is the reason the stub is not one universal class.
//   * `Triggers` returns `TriggerClass *`; the unit reads `Class->As_Target()`,
//     compares it with the target, recursively detaches, and deletes the trigger
//     on a match. `ID` and `Class` are the two shipped members that path uses
//     (`TRIGGER.H:40-44`).
//   * `TriggerTypes` returns `TriggerTypeClass *`, whose only reached member is
//     `Detach(target, all)`.
//   * `As_TriggerType` (`FUNCTION.H:968`) decides whether the trigger-removal
//     branch is entered; `Target_Legal` (`FUNCTION.H:971`) gates the whole body.
//
// `TARGET` is `DEFINES.H:587`'s `long`; `Build_Target` is `DEFINES.H:605-613`
// verbatim, so `TriggerClass::As_Target` and `TriggerTypeClass::As_Target`
// produce the shipped `RTTI_TRIGGER`/`RTTI_TRIGGERTYPE` encoding. The two
// `As_Target` bodies are `TRIGGER.CPP:422-425` and `TRIGTYPE.CPP:167-170`.
//
// The object collections here are fixed-size arrays rather than the shipped
// heap/vector classes: the reached interface is only `Count()`/`Ptr()`, and the
// unit never inserts or removes, so a fixed array reproduces every observable
// access. `TriggerClass::operator delete` is the shipped class's own special
// pool (`TRIGGER.H:92`); here it is a no-op because the harness keeps triggers
// in the model's array -- the destructor, which the shipped `delete` runs, is
// what the recorder observes.
#ifndef TRACKERSTUB_H
#define TRACKERSTUB_H

#include <stddef.h>

/* `DEFINES.H:587`. */
typedef cnc_long TARGET;

/* The two `RTTIType` values the reached `As_Target` bodies encode
** (`DEFINES.H:421-451`: enumerators zero through `RTTI_VESSELTYPE`). */
enum TrackerRTTIType {
	TRACKER_RTTI_NONE = 0,
	TRACKER_RTTI_TRIGGER = 26,
	TRACKER_RTTI_TRIGGERTYPE = 27
};

#define TRACKER_TARGET_MANTISSA 24

/* `DEFINES.H:605-613`, verbatim. */
inline TARGET Build_Target(int kind, int value)
{
	TARGET target = 0;
	target |= (TARGET)((unsigned)value & ((1u << TRACKER_TARGET_MANTISSA) - 1));
	target |= ((TARGET)(unsigned char)kind) << TRACKER_TARGET_MANTISSA;
	return(target);
}

/* `TARGET_NONE` (`DEFINES.H:616`). */
#define TRACKER_TARGET_NONE ((TARGET)0)

#define TRACKER_MAX_OBJECTS  8
#define TRACKER_MAX_TRIGGERS 4

/* What the closure's calls asked for. The layout is repeated verbatim in
** `cpp/harness/tracker_diff.cpp` and in the Rust crate; both halves record the
** same sequence, so the harness compares the module's control flow and the
** arguments it passed, not the world's own storage. */
struct TrackerRecord {
	int Calls;
	int Kind[64];
	int Index[64];
	cnc_long Target[64];
	int All[64];

	int Deletes;
	int DeleteID[8];
};

class TriggerTypeClass;

class TrackerObject {
	public:
		int Kind;
		int Index;

		void Detach(TARGET target, bool all);
};

class TrackerCollection {
	public:
		int Kind;
		int CountValue;
		TrackerObject Objects[TRACKER_MAX_OBJECTS];

		int Count(void);
		TrackerObject * Ptr(int index);
};

class TrackerMapClass {
	public:
		int Kind;

		void Detach(TARGET target, bool all);
};

class TrackerVortexClass {
	public:
		int Kind;

		/* The shipped one-argument call: `ChronalVortex.Detach(target)` at
		** `TRACKER.CPP:94`. */
		void Detach(TARGET target);
};

class TriggerClass {
	public:
		TriggerTypeClass * Class;
		int ID;
		int Alive;

		TARGET As_Target(void) const;
		void Detach(TARGET target, bool all);

		TriggerClass(void);
		~TriggerClass(void);

		static void operator delete(void * ptr);
};

class TriggerTypeClass {
	public:
		int Kind;
		int ID;

		TARGET As_Target(void) const;
		void Detach(TARGET target, bool all);
};

class TriggerCollection {
	public:
		int Kind;
		int CountValue;
		TriggerClass Objects[TRACKER_MAX_TRIGGERS];

		/* The shipped `TFixedIHeapClass<TriggerClass>` iterates its
		** `ActivePointers` vector, not the raw slots, and `delete` removes the
		** pointer from that vector (`HEAP.CPP:459-467`, `DYNAVEC.CPP:280-295`).
		** `index--` in the unit is correct only because of that removal: the
		** next active trigger shifts down into the slot just visited. */
		TriggerClass * Active[TRACKER_MAX_TRIGGERS];

		int Count(void);
		TriggerClass * Ptr(int index);
		void Free(TriggerClass * pointer);
};

class TriggerTypeCollection {
	public:
		int Kind;
		int CountValue;
		TriggerTypeClass Objects[TRACKER_MAX_TRIGGERS];

		int Count(void);
		TriggerTypeClass * Ptr(int index);
};

/* `GLOBALS.CPP`'s ten object collections. */
extern TrackerCollection Houses;
extern TrackerCollection Teams;
extern TrackerCollection TeamTypes;
extern TrackerCollection Units;
extern TrackerCollection Vessels;
extern TrackerCollection Aircraft;
extern TrackerCollection Buildings;
extern TrackerCollection Bullets;
extern TrackerCollection Infantry;
extern TrackerCollection Anims;

/* `GLOBALS.CPP`'s `Map`, `Logic` and `ChronalVortex`. */
extern TrackerMapClass Map;
extern TrackerMapClass Logic;
extern TrackerVortexClass ChronalVortex;

/* `GLOBALS.CPP:75`'s trigger heap and the trigger-type collection. */
extern TriggerCollection Triggers;
extern TriggerTypeCollection TriggerTypes;

/* `FUNCTION.H:968,971`. */
TriggerTypeClass * As_TriggerType(TARGET target);
bool Target_Legal(TARGET target);

#endif
