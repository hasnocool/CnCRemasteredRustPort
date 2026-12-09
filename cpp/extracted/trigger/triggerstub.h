// The closure `trigger.cpp` needs -- the Red Alert copy.
//
// `REDALERT/TRIGGER.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **143 own live
// lines**, and the class set its own lines spell is
// `['ObjectClass', 'TriggerClass', 'TriggerTypeClass']`. `TriggerClass` is the
// module; the other two are foreign collaborators, de-virtualised to the
// members the live bodies reach:
//
//   * `TriggerTypeClass` (`TRIGTYPE.H:56-...)` -- `IsPersistant`, `House`,
//     `Event1`/`Event2`, `EventControl`, `Action1`/`Action2`,
//     `ActionControl` and `Attaches_To`. `Description`/`IniName` are reached
//     only by the `CHEAT_KEYS`/`SCENARIO_EDITOR` block, which the shipped
//     build does not compile.
//   * `ObjectClass` (`OBJECT.H:58`) -- only `Trigger`, the back pointer the
//     semi-persistant branch clears.
//
// The event and action evaluators are recorders, not re-implementations:
// `TEventClass::operator()` (`TEVENT.CPP:217-...)` and
// `TActionClass::operator()` (`TACTION.CPP`) are 766 and 902 lines of the
// trigger-event/action runtime, far outside this unit's 143 lines. Their
// reached surface is the call itself, so each carries a fixture `Result` and
// a call record; the harness drives both sides with the same values and
// compares the module's control flow. `Reset` keeps the shipped effect on the
// per-trigger `TDEventClass` (clear `IsTripped`, stop the timer).
//
// The pools are the shipped shapes, narrowed to the reached surface:
// `Triggers` is the fixed trigger heap (`ID`, `Allocate`, `Free`, `Free_All`,
// `Count`, `Ptr`); `LogicTriggers`/`MapTriggers` are the dynamic trigger
// vectors (`ID`, `Count`); `Houses` is the house heap (`Ptr`). The heaps keep
// the shipped compacted-pointer iteration so `Ptr(index)` and `ID(pointer)`
// agree. `Houses.Ptr(...)->BorrowedTime` is the shipped
// `CDTimerClass<FrameTimerClass>` armed to `TICKS_PER_SECOND * 4`; the reached
// field is the stored delay, so it is carried as the four-byte `BorrowedTime`.
//
// Widths: `CELL` is the shipped signed short (`DEFINES.H:557`), `TARGET` the
// shipped four-byte `long`, the enums their shipped `char`/`unsigned char`
// widths.
#ifndef TRIGGERSTUB_H
#define TRIGGERSTUB_H

#include <stdint.h>
#include <stddef.h>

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

/* `DEFINES.H`, verbatim. */
typedef enum HousesType : signed char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

/* `TEVENT.H:33-81`, verbatim. */
typedef enum TEventType : unsigned char {
	TEVENT_NONE,
	TEVENT_PLAYER_ENTERED,
	TEVENT_SPIED,
	TEVENT_THIEVED,
	TEVENT_DISCOVERED,
	TEVENT_HOUSE_DISCOVERED,
	TEVENT_ATTACKED,
	TEVENT_DESTROYED,
	TEVENT_ANY,
	TEVENT_UNITS_DESTROYED,
	TEVENT_BUILDINGS_DESTROYED,
	TEVENT_ALL_DESTROYED,
	TEVENT_CREDITS,
	TEVENT_TIME,
	TEVENT_MISSION_TIMER_EXPIRED,
	TEVENT_NBUILDINGS_DESTROYED,
	TEVENT_NUNITS_DESTROYED,
	TEVENT_NOFACTORIES,
	TEVENT_EVAC_CIVILIAN,
	TEVENT_BUILD,
	TEVENT_BUILD_UNIT,
	TEVENT_BUILD_INFANTRY,
	TEVENT_BUILD_AIRCRAFT,
	TEVENT_LEAVES_MAP,
	TEVENT_ENTERS_ZONE,
	TEVENT_CROSS_HORIZONTAL,
	TEVENT_CROSS_VERTICAL,
	TEVENT_GLOBAL_SET,
	TEVENT_GLOBAL_CLEAR,
	TEVENT_FAKES_DESTROYED,
	TEVENT_LOW_POWER,
	TEVENT_ALL_BRIDGES_DESTROYED,
	TEVENT_BUILDING_EXISTS,

	TEVENT_COUNT,
	TEVENT_FIRST=0
} TEventType;

/* `TACTION.H:33-81`, verbatim. */
typedef enum TActionType : unsigned char {
	TACTION_NONE,
	TACTION_WIN,
	TACTION_LOSE,
	TACTION_BEGIN_PRODUCTION,
	TACTION_CREATE_TEAM,
	TACTION_DESTROY_TEAM,
	TACTION_ALL_HUNT,
	TACTION_REINFORCEMENTS,
	TACTION_DZ,
	TACTION_FIRE_SALE,
	TACTION_PLAY_MOVIE,
	TACTION_TEXT_TRIGGER,
	TACTION_DESTROY_TRIGGER,
	TACTION_AUTOCREATE,
	TACTION_WINLOSE,
	TACTION_ALLOWWIN,
	TACTION_REVEAL_ALL,
	TACTION_REVEAL_SOME,
	TACTION_REVEAL_ZONE,
	TACTION_PLAY_SOUND,
	TACTION_PLAY_MUSIC,
	TACTION_PLAY_SPEECH,
	TACTION_FORCE_TRIGGER,
	TACTION_START_TIMER,
	TACTION_STOP_TIMER,
	TACTION_ADD_TIMER,
	TACTION_SUB_TIMER,
	TACTION_SET_TIMER,
	TACTION_SET_GLOBAL,
	TACTION_CLEAR_GLOBAL,
	TACTION_BASE_BUILDING,
	TACTION_CREEP_SHADOW,
	TACTION_DESTROY_OBJECT,
	TACTION_1_SPECIAL,
	TACTION_FULL_SPECIAL,
	TACTION_PREFERRED_TARGET,
	TACTION_LAUNCH_NUKES,

	TACTION_COUNT,
	TACTION_FIRST=0
} TActionType;

/* `TEVENT.H:151-160`. */
typedef enum AttachType : unsigned char {
	ATTACH_NONE=0x00,
	ATTACH_CELL=0x01,
	ATTACH_OBJECT=0x02,
	ATTACH_MAP=0x04,
	ATTACH_HOUSE=0x08,
	ATTACH_GENERAL=0x10,
	ATTACH_TEAM=0x20
} AttachType;

/* `TRIGTYPE.H:47-52`. */
typedef enum MultiStyleType : unsigned char {
	MULTI_ONLY,
	MULTI_AND,
	MULTI_OR,
	MULTI_LINKED
} MultiStyleType;

/* `DEFINES.H:557`: `typedef signed short CELL`. */
typedef int16_t CELL;

/* `DEFINES.H:587`'s `typedef long TARGET`, pinned to the Win32 four bytes. */
typedef int32_t cnc_long;
typedef uint32_t cnc_ulong;
typedef cnc_long TARGET;

/* `DEFINES.H:2146-2147`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* `JSHELL.H:342`'s frame clock. */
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

/* `FTIMER.H:101-575`, flattened to the reached fields and the two
** constructors. */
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

class TriggerClass;
class TriggerTypeClass;
class ObjectClass;
class Straw;
class Pipe;

/* `DEFINES.H`'s text-print flags; the only reached use is the
** `CHEAT_KEYS`/`SCENARIO_EDITOR` declaration, which the shipped build does
** not compile. */
typedef int TextPrintType;

/* `TEVENT.H:118-133`: the per-trigger event state. */
struct TDEventClass {
	unsigned IsTripped;
	CDTimerClass<FrameTimerClass> Timer;

	TDEventClass(void) : IsTripped(0), Timer(0) {}
	TDEventClass(NoInitClass const & x) : IsTripped(0), Timer(x) {}
};

/* `TEVENT.H:141-160`: the event descriptor. The evaluator is the recorder:
** the fixture `Result` is the answer, and the call record makes the module's
** dispatch observable. */
struct TEventClass {
	TEventType Event;

	/* Fixture: the recorder's answer and the last call. */
	unsigned Result;
	int Calls;
	TEventType LastEvent;
	HousesType LastHouse;
	int LastObject;
	int LastForced;
	int LastTripped;

	TEventClass(void)
		: Event(TEVENT_NONE), Result(0), Calls(0), LastEvent(TEVENT_NONE)
		, LastHouse(HOUSE_NONE), LastObject(0), LastForced(0), LastTripped(0)
	{}

	TEventClass(NoInitClass const &)
		: Event(TEVENT_NONE), Result(0), Calls(0), LastEvent(TEVENT_NONE)
		, LastHouse(HOUSE_NONE), LastObject(0), LastForced(0), LastTripped(0)
	{}

	/* `TEVENT.CPP:180-188`: clear the per-trigger tripped flag and timer. */
	void Reset(TDEventClass & td) const {
		td.IsTripped = 0;
		td.Timer = 0;
	}

	bool operator () (TDEventClass & td, TEventType event, HousesType house,
	                  ObjectClass const * object, bool forced) {
		Calls++;
		LastEvent = event;
		LastHouse = house;
		LastObject = object != 0;
		LastForced = forced ? 1 : 0;
		LastTripped = td.IsTripped ? 1 : 0;
		return(Result != 0);
	}
};

/* `TACTION.H:92-123`: the action descriptor. The evaluator is the recorder,
** with the same fixture shape as `TEventClass`. */
struct TActionClass {
	TActionType Action;

	unsigned Result;
	int Calls;
	HousesType LastHouse;
	int LastObject;
	int LastId;
	int LastCell;

	TActionClass(void)
		: Action(TACTION_NONE), Result(0), Calls(0), LastHouse(HOUSE_NONE)
		, LastObject(0), LastId(0), LastCell(0)
	{}

	TActionClass(NoInitClass const &)
		: Action(TACTION_NONE), Result(0), Calls(0), LastHouse(HOUSE_NONE)
		, LastObject(0), LastId(0), LastCell(0)
	{}

	bool operator () (HousesType house, ObjectClass * object, int id, CELL cell) {
		Calls++;
		LastHouse = house;
		LastObject = object != 0;
		LastId = id;
		LastCell = cell;
		return(Result != 0);
	}
};

/* `TRIGTYPE.H:56-...`, flattened to the reached members. */
class TriggerTypeClass {
	public:
		typedef enum PersistantType : unsigned char {
			VOLATILE = 0,
			SEMIPERSISTANT = 1,
			PERSISTANT = 2
		} PersistantType;

		TriggerTypeClass(void)
			: IsActive(0), IsPersistant(VOLATILE), House(HOUSE_NONE)
			, EventControl(MULTI_ONLY), ActionControl(MULTI_ONLY)
			, Attach(ATTACH_NONE), Desc("")
		{}

		unsigned IsActive;
		PersistantType IsPersistant;
		HousesType House;

		TEventClass Event1;
		TEventClass Event2;
		MultiStyleType EventControl;

		TActionClass Action1;
		TActionClass Action2;
		MultiStyleType ActionControl;

		/* Fixture: `Attaches_To`'s answer, the reached value the destructor
		** branches on. */
		AttachType Attach;

		AttachType Attaches_To(void) const {return(Attach);}

		/* `ABSTRACT.H`'s `Name`, the type's INI name. */
		char const * Name(void) const {return(Desc);}

		/* Fixture: the type's name and `Attaches_To` answer. */
		char const * Desc;
};

/* `CCPTR.H`'s `CCPtr<T>`, flattened to the reached pointer surface. The
** shipped class resolves an ID through a heap; the unit only ever stores the
** pointer it was given. */
template<class T>
class CCPtr
{
	public:
		CCPtr(void) : Ptr(0) {}
		CCPtr(NoInitClass const &) : Ptr(0) {}
		CCPtr(T * ptr) : Ptr(ptr) {}

		operator T * (void) const {return(Ptr);}
		T * operator -> (void) const {return(Ptr);}
		T & operator * (void) const {return(*Ptr);}
		bool Is_Valid(void) const {return(Ptr != 0);}

	private:
		T * Ptr;
};

/* `OBJECT.H:58`, de-virtualised to the one reached member. */
class ObjectClass {
	public:
		ObjectClass(void) : Trigger(0) {}
		TriggerClass * Trigger;
};

/* `HOUSE.H`, the reached fields. `BorrowedTime` is the stored four-byte
** delay; the unit only arms it. */
class HouseClass {
	public:
		HouseClass(void) : Blockage(0), BorrowedTime(0) {}
		int Blockage;
		unsigned BorrowedTime;
};

/* `EXTERNS.H:211`'s `Houses` heap, narrowed to the reached `Ptr`. */
class HouseHeap {
	public:
		HouseClass * Ptr(int index) {
			if (index < 0 || index >= HOUSE_COUNT) index = 0;
			return(&Slots[index]);
		}

		HouseClass Slots[HOUSE_COUNT];
};

/* `EXTERNS.H:219`'s `TFixedIHeapClass<TriggerClass>`, narrowed to the reached
** `ID`/`Allocate`/`Free`/`Free_All`/`Count`/`Ptr`. The slots are a declared
** fixed pool; `alignas` keeps a `TriggerClass` placement valid. */
class TriggerHeap {
	public:
		static const int CAPACITY = 64;

		TriggerHeap(void) : ActiveCount(0) {
			for (int i = 0; i < CAPACITY; i++) Pointers[i] = 0;
		}

		int Count(void) const {return(ActiveCount);}

		int ID(TriggerClass const * pointer) const {
			for (int i = 0; i < ActiveCount; i++) {
				if (Pointers[i] == (TriggerClass const *)pointer) return(i);
			}
			return(-1);
		}

		void * Allocate(void) {
			if (ActiveCount >= CAPACITY) return(0);
			int slot = ActiveCount;
			Pointers[ActiveCount++] = (TriggerClass *)&Slots[slot].Storage;
			return((void *)&Slots[slot].Storage);
		}

		int Free(void * pointer) {
			for (int i = 0; i < ActiveCount; i++) {
				if ((void *)Pointers[i] == pointer) {
					for (int j = i; j < ActiveCount - 1; j++) {
						Pointers[j] = Pointers[j + 1];
					}
					ActiveCount--;
					Pointers[ActiveCount] = 0;
					return(0);
				}
			}
			return(-1);
		}

		int Free_All(void) {
			int count = ActiveCount;
			for (int i = 0; i < ActiveCount; i++) Pointers[i] = 0;
			ActiveCount = 0;
			return(count);
		}

		TriggerClass * Ptr(int index) const {
			if (index < 0 || index >= ActiveCount) return(0);
			return(Pointers[index]);
		}

	private:
		struct Slot {
			unsigned long long Align;
			unsigned char Storage[256];
		};

		Slot Slots[CAPACITY];
		TriggerClass * Pointers[CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H:251-252`'s `DynamicVectorClass<TriggerClass *>`, narrowed to the
** reached `ID`/`Count`. */
class TriggerVector {
	public:
		static const int CAPACITY = 64;

		TriggerVector(void) : ActiveCount(0) {
			for (int i = 0; i < CAPACITY; i++) Items[i] = 0;
		}

		int Count(void) const {return(ActiveCount);}

		int ID(TriggerClass * pointer) const {
			for (int i = 0; i < ActiveCount; i++) {
				if (Items[i] == pointer) return(i);
			}
			return(-1);
		}

		TriggerClass * Ptr(int index) const {
			if (index < 0 || index >= ActiveCount) return(0);
			return(Items[index]);
		}

		/* Fixture: the harness fills the vector. */
		void Fixture_Set(int index, TriggerClass * pointer) {
			if (index < 0 || index >= CAPACITY) return;
			Items[index] = pointer;
			if (index >= ActiveCount) ActiveCount = index + 1;
		}

		void Fixture_Clear(void) {
			for (int i = 0; i < CAPACITY; i++) Items[i] = 0;
			ActiveCount = 0;
		}

	private:
		TriggerClass * Items[CAPACITY];
		int ActiveCount;
};

/* `CELL.H:46`, narrowed to the reached `Trigger` field. */
class CellClass {
	public:
		CellClass(void) : Trigger(0) {}
		TriggerClass * Trigger;
};

/* `MAP.H:41`, narrowed to the reached `operator[]`. The shipped map is 128 by
** 128; the cell index is masked into it. */
#define MAP_CELL_TOTAL 16384

class MapClass {
	public:
		MapClass(void) {}
		CellClass & operator [] (CELL cell) {
			return(Cells[((uint16_t)cell) & (MAP_CELL_TOTAL - 1)]);
		}

		CellClass Cells[MAP_CELL_TOTAL];
};

/* `DEFINES.H:605-617`. */
inline TARGET Build_Target(RTTIType kind, int value)
{
	return((TARGET)((((unsigned int)kind) << 24) | (((unsigned int)value) & 0xFFFFFFU)));
}

inline RTTIType Target_Kind(TARGET target)
{
	return((RTTIType)((((unsigned int)target) >> 24) & 0xFFU));
}

/* `TARGET.H:52`. */
inline bool Is_Target_TriggerType(TARGET target)
{
	return(Target_Kind(target) == RTTI_TRIGGERTYPE);
}

/* `FUNCTION.H:968`'s `As_TriggerType` resolves a target through the trigger
** type heap; the only reached use is inside `assert`, which the release build
** discards. It is not modelled. */

/* `FUNCTION.H`'s detach helper: records the target and the `all` flag. */
void Detach_This_From_All(TARGET target, bool all);

/* `EXTERNS.H:155-156,219,251-252,313` and `FUNCTION.H:275`. */
extern int MapTriggerID;
extern int LogicTriggerID;
extern TriggerHeap Triggers;
extern TriggerVector LogicTriggers;
extern TriggerVector MapTriggers;
extern HouseHeap Houses;
extern MapClass Map;
extern bool GameActive;

#endif
