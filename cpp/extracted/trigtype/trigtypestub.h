// The closure `trigtype.cpp` needs -- the Red Alert copy.
//
// `REDALERT/TRIGTYPE.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **124 own live
// lines**, and the class set its own lines spell is
// `['AbstractTypeClass', 'CCINIClass', 'TriggerTypeClass']`.
// `TriggerTypeClass` is the module; the other two are foreign collaborators,
// de-virtualised to the members the live bodies reach:
//
//   * `AbstractTypeClass` (`TYPE.H:50-110`) -- flattened to `RTTI`, `ID`,
//     `IniName`, `FullName`, the shipped constructor body, `Name()` and
//     `Set_Name()`.
//   * `CCINIClass` -- a deterministic in-memory section/entry/value store
//     narrowed to `Entry_Count`, `Get_Entry`, `Get_String`, `Clear` and
//     `Put_String`, the reached surface of `Read_INI`/`Write_INI`.
//
// The event and action descriptors are the shipped token parsers, narrowed:
// `TEventClass::Read_INI`/`Build_INI_Entry` (`TEVENT.CPP:486-551`) and
// `TActionClass::Read_INI`/`Build_INI_Entry`/`Detach`
// (`TACTION.CPP:197-276`) are foreign units; their reached surface is the
// `strtok` token consumption, the stored fields, the `Logical_ID` answers
// and the detach clearing, reproduced here against the team/trigger heaps.
// `Attaches_To(TEventType)` (`TEVENT.CPP:677-766`) is reproduced switch for
// switch. The evaluators `operator()` are not reached by this unit and are
// not modelled.
//
// The pools are the shipped shapes, narrowed to the reached surface:
// `TriggerTypes` is the fixed trigger-type heap (`ID`, `Allocate`, `Free`,
// `Free_All`, `Count`, `Ptr`, `Logical_ID`); `TeamTypes` is the team heap
// (`Ptr`, `ID`, `Logical_ID`, `Raw_Ptr`, `Count`) the event/action parsers
// resolve names through. `CCPtr` is the shipped ID-carrying pointer
// (`CCPTR.H:45-92`): construction from a pointer stores the heap ID,
// conversion resolves it back through the heap, and `Raw`/`Set_Raw` carry
// the stored value -- including the old-format trigger-name pointer the
// `Read_INI` fixup loop reads back and frees.
//
// Widths: `TARGET` the shipped four-byte `long`, the enums their shipped
// `char`/`unsigned char` widths, `TXT_NONE` 0 (`CONQUER.H:16`).
#ifndef TRIGTYPESTUB_H
#define TRIGTYPESTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

extern "C" char *strdup(const char *s);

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

/* `TEVENT.H:151-160`, verbatim. */
typedef enum AttachType : unsigned char {
	ATTACH_NONE=0x00,
	ATTACH_CELL=0x01,
	ATTACH_OBJECT=0x02,
	ATTACH_MAP=0x04,
	ATTACH_HOUSE=0x08,
	ATTACH_GENERAL=0x10,
	ATTACH_TEAM=0x20
} AttachType;

/* The shipped compilers allow the int-to-enum assignment in
** `attach = attach | ATTACH_CELL`; spell the operator out so the
** fixed-underlying-type enum keeps the shipped bodies verbatim. */
inline AttachType operator | (AttachType a, AttachType b)
{
	return((AttachType)((unsigned char)a | (unsigned char)b));
}

/* `TRIGTYPE.H:47-52`, verbatim. */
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

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `EXTERNS.H:92`. */
extern int NewINIFormat;

/* The shipped `stricmp` is the Watcom library's; `strcasecmp` is the same
** case-insensitive comparison. */
inline int stricmp(char const * a, char const * b)
{
	return(strcasecmp(a, b));
}

/* `FTIMER.H`'s no-initialise tag. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `DEFINES.H`'s text-print flags; the only reached use is the
** `CHEAT_KEYS`/`SCENARIO_EDITOR` declaration, which the shipped build does
** not compile. */
typedef int TextPrintType;

class TriggerClass;
class Straw;
class Pipe;

/* `DEFINES.H:605-617`. */
inline TARGET Build_Target(RTTIType kind, int value)
{
	return((TARGET)((((unsigned int)kind) << 24) | (((unsigned int)value) & 0xFFFFFFU)));
}

inline RTTIType Target_Kind(TARGET target)
{
	return((RTTIType)((((unsigned int)target) >> 24) & 0xFFU));
}

inline int Target_ID(TARGET target)
{
	return((int)(((unsigned int)target) & 0xFFFFFFU));
}

inline bool Is_Target_TeamType(TARGET target)
{
	return(Target_Kind(target) == RTTI_TEAM);
}

inline bool Is_Target_TriggerType(TARGET target)
{
	return(Target_Kind(target) == RTTI_TRIGGERTYPE);
}

/* `TYPE.H:50-110`, flattened: the shipped constructor body
** (`ABSTRACT.CPP:131-138`), `Name()` and `Set_Name()` (`TYPE.H:86-90`). */
class AbstractTypeClass
{
	public:
		RTTIType RTTI;
		int ID;
		char IniName[24];
		int FullName;

		AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini) :
			RTTI(rtti),
			ID(id),
			FullName(name)
		{
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		AbstractTypeClass(NoInitClass const & ) {};

		RTTIType What_Am_I(void) const {return(RTTI);};
		char const * Name(void) const {return(IniName);}
		void Set_Name(char const * buf) const {
			strncpy((char *)IniName, buf, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};
};

/* `TEAMTYPE`'s reached surface: the name the parsers resolve and the ID
** the `CCPtr` carries. */
class TeamTypeClass
{
	public:
		TeamTypeClass(void) : ID(-1) { IniName[0] = '\0'; }

		char const * Name(void) const {return(IniName);}
		static TeamTypeClass * From_Name(char const * name);

		int ID;
		char IniName[24];
};

/* `EXTERNS.H`'s `TeamTypes` heap, narrowed to the reached surface. The
** slots are the fixture's team objects. */
class TeamHeap {
	public:
		static const int CAPACITY = 64;

		TeamHeap(void) : ActiveCount(0) {
			for (int i = 0; i < CAPACITY; i++) Pointers[i] = 0;
		}

		int Count(void) const {return(ActiveCount);}

		TeamTypeClass * Ptr(int index) const {
			if (index < 0 || index >= ActiveCount) return(0);
			return(Pointers[index]);
		}

		TeamTypeClass * Raw_Ptr(int index) const {return(Ptr(index));}

		int ID(TeamTypeClass const * pointer) const {
			for (int i = 0; i < ActiveCount; i++) {
				if (Pointers[i] == (TeamTypeClass const *)pointer) return(i);
			}
			return(-1);
		}

		int Logical_ID(TeamTypeClass const * pointer) const {return(ID(pointer));}

		/* Fixture: the harness registers a named team. */
		int Fixture_Add(char const * name) {
			if (ActiveCount >= CAPACITY) return(-1);
			int slot = ActiveCount;
			TeamTypeClass * team = &Slots[slot];
			strncpy((char *)team->IniName, name, sizeof(team->IniName));
			((char &)team->IniName[sizeof(team->IniName)-1]) = '\0';
			team->ID = slot;
			Pointers[ActiveCount++] = team;
			return(slot);
		}

		void Fixture_Clear(void) {
			for (int i = 0; i < CAPACITY; i++) Pointers[i] = 0;
			ActiveCount = 0;
		}

		TeamTypeClass Slots[CAPACITY];
		TeamTypeClass * Pointers[CAPACITY];
		int ActiveCount;
};

inline TeamTypeClass * TeamTypeClass::From_Name(char const * name)
{
	extern TeamHeap TeamTypes;
	if (name != NULL) {
		for (int index = 0; index < TeamTypes.Count(); index++) {
			if (stricmp(TeamTypes.Ptr(index)->Name(), name) == 0) {
				return(TeamTypes.Ptr(index));
			}
		}
	}
	return(NULL);
}

class TriggerTypeClass;

/* `EXTERNS.H`'s `TFixedIHeapClass<TriggerTypeClass>`, narrowed to the
** reached `ID`/`Allocate`/`Free`/`Free_All`/`Count`/`Ptr`/`Logical_ID`.
** The slots are a declared fixed pool; `alignas` keeps a
** `TriggerTypeClass` placement valid. */
class TriggerHeap {
	public:
		static const int CAPACITY = 64;

		TriggerHeap(void) : ActiveCount(0) {
			for (int i = 0; i < CAPACITY; i++) Pointers[i] = 0;
		}

		int Count(void) const {return(ActiveCount);}

		int ID(TriggerTypeClass const * pointer) const {
			for (int i = 0; i < ActiveCount; i++) {
				if (Pointers[i] == (TriggerTypeClass const *)pointer) return(i);
			}
			return(-1);
		}

		int Logical_ID(TriggerTypeClass const * pointer) const {return(ID(pointer));}

		void * Allocate(void) {
			if (ActiveCount >= CAPACITY) return(0);
			int slot = ActiveCount;
			Pointers[ActiveCount++] = (TriggerTypeClass *)&Slots[slot].Storage;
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

		TriggerTypeClass * Ptr(int index) const {
			if (index < 0 || index >= ActiveCount) return(0);
			return(Pointers[index]);
		}

	private:
		struct Slot {
			unsigned long long Align;
			unsigned char Storage[512];
		};

		Slot Slots[CAPACITY];
		TriggerTypeClass * Pointers[CAPACITY];
		int ActiveCount;
};

extern TeamHeap TeamTypes;
extern TriggerHeap TriggerTypes;

/* The heap a `CCPtr<T>` resolves through, per element type. */
inline TeamHeap & Heap_For(TeamTypeClass *) {return(TeamTypes);}
inline TriggerHeap & Heap_For(TriggerTypeClass *) {return(TriggerTypes);}

/* `CCPTR.H:45-92`, narrowed to the reached surface: the ID-carrying
** pointer. Construction from a pointer stores the heap ID; conversion
** resolves it; `Raw`/`Set_Raw` carry the stored value verbatim. */
template<class T>
class CCPtr
{
	public:
		CCPtr(void) : Stored(-1) {}
		CCPtr(NoInitClass const &) : Stored(-1) {}
		CCPtr(T * ptr) : Stored(ptr != 0 ? (cnc_long)Heap_For(ptr).ID(ptr) : -1) {}

		operator T * (void) const {
			if (Stored < 0) return(0);
			return(Heap_For((T *)0).Ptr((int)Stored));
		}
		T * operator -> (void) const {return((T *)(*this));}
		bool Is_Valid(void) const {return(Stored != -1);}

		bool operator == (CCPtr<T> const & rvalue) const {return(Stored == rvalue.Stored);}
		bool operator != (CCPtr<T> const & rvalue) const {return(Stored != rvalue.Stored);}
		bool operator == (T * rvalue) const {return((T *)(*this) == rvalue);}

		cnc_long Raw(void) const {return(Stored);}
		void Set_Raw(cnc_long value) {Stored = value;}

	private:
		cnc_long Stored;
};

/* `TEVENT.H:114-150`, narrowed to the reached surface: the shipped
** `Read_INI`/`Build_INI_Entry` token parsers (`TEVENT.CPP:486-551`). */
struct TEventClass {
	TEventType Event;
	CCPtr<TeamTypeClass> Team;
	union {
		cnc_long Value;
	} Data;

	TEventClass(void) : Event(TEVENT_NONE), Team() {Data.Value = 0;};
	TEventClass(NoInitClass const & x) : Event(TEVENT_NONE), Team(x) {Data.Value = 0;};

	void Read_INI(void)
	{
		char const * token;
		switch (NewINIFormat) {
			default:
				Event = TEventType(atoi(strtok(NULL, ",")));
				Team.Set_Raw(atoi(strtok(NULL, ",")));
				Data.Value = atoi(strtok(NULL, ","));
				break;

			case 1:
				token = strtok(NULL, ",");
				Event = TEVENT_NONE;
				if (token) Event = TEventType(atoi(token));

				token = strtok(NULL, ",");
				Team = NULL;
				Data.Value = -1;
				if (token) {
					if (Event == TEVENT_LEAVES_MAP) {
						Team.Set_Raw(atoi(token));
					} else {
						Data.Value = atoi(token);
					}
				}
				break;

			case 0:
				Event = TEventType(atoi(strtok(NULL, ",")));

				strtok(NULL, ",");
				strtok(NULL, ",");

				Team = TeamTypeClass::From_Name(strtok(NULL, ","));
				Data.Value = atoi(strtok(NULL, ","));
				strtok(NULL, ",");
				break;
		}
	}

	void Build_INI_Entry(char * ptr) const
	{
		sprintf(ptr, "%d,%d,%d", Event, TeamTypes.Logical_ID((TeamTypeClass *)Team), Data.Value);
	}
};

/* `TEVENT.CPP:677-766`, switch for switch. */
inline AttachType Attaches_To(TEventType event)
{
	AttachType attach = ATTACH_NONE;

	switch (event) {
		case TEVENT_CROSS_HORIZONTAL:
		case TEVENT_CROSS_VERTICAL:
		case TEVENT_ENTERS_ZONE:
		case TEVENT_PLAYER_ENTERED:
		case TEVENT_ANY:
		case TEVENT_DISCOVERED:
		case TEVENT_NONE:
			attach = attach | ATTACH_CELL;
			break;

		default:
			break;
	}

	switch (event) {
		case TEVENT_SPIED:
		case TEVENT_PLAYER_ENTERED:
		case TEVENT_DISCOVERED:
		case TEVENT_DESTROYED:
		case TEVENT_ATTACKED:
		case TEVENT_ANY:
		case TEVENT_NONE:
			attach = attach | ATTACH_OBJECT;
			break;

		default:
			break;
	}

	switch (event) {
		case TEVENT_ENTERS_ZONE:
		case TEVENT_ANY:
			attach = attach | ATTACH_MAP;
			break;

		default:
			break;
	}

	switch (event) {
		case TEVENT_LOW_POWER:
		case TEVENT_EVAC_CIVILIAN:
		case TEVENT_BUILDING_EXISTS:
		case TEVENT_BUILD:
		case TEVENT_BUILD_UNIT:
		case TEVENT_BUILD_INFANTRY:
		case TEVENT_BUILD_AIRCRAFT:
		case TEVENT_NOFACTORIES:
		case TEVENT_BUILDINGS_DESTROYED:
		case TEVENT_NBUILDINGS_DESTROYED:
		case TEVENT_UNITS_DESTROYED:
		case TEVENT_NUNITS_DESTROYED:
		case TEVENT_ALL_DESTROYED:
		case TEVENT_HOUSE_DISCOVERED:
		case TEVENT_CREDITS:
		case TEVENT_THIEVED:
		case TEVENT_ANY:
		case TEVENT_FAKES_DESTROYED:
			attach = attach | ATTACH_HOUSE;
			break;

		default:
			break;
	}

	switch (event) {
		case TEVENT_TIME:
		case TEVENT_GLOBAL_SET:
		case TEVENT_GLOBAL_CLEAR:
		case TEVENT_MISSION_TIMER_EXPIRED:
		case TEVENT_ANY:
		case TEVENT_ALL_BRIDGES_DESTROYED:
		case TEVENT_LEAVES_MAP:
			attach = attach | ATTACH_GENERAL;
			break;

		default:
			break;
	}

	return(attach);
}

/* `TACTION.H:99-130`, narrowed to the reached surface: the shipped
** `Detach`/`Read_INI`/`Build_INI_Entry` (`TACTION.CPP:197-276`). */
struct TActionClass {
	TActionType Action;
	CCPtr<TeamTypeClass> Team;
	CCPtr<TriggerTypeClass> Trigger;
	union {
		cnc_long Value;
	} Data;

	TActionClass(void) : Action(TACTION_NONE), Team(), Trigger() {Data.Value = -1;};
	TActionClass(NoInitClass const & x) : Action(TACTION_NONE), Team(x), Trigger(x) {Data.Value = -1;};

	void Detach(TARGET target)
	{
		if (Is_Target_TeamType(target) && (TeamTypeClass *)Team == TeamTypes.Ptr(Target_ID(target))) {
			Team = NULL;
		}
		if (Is_Target_TriggerType(target) && (TriggerTypeClass *)Trigger == TriggerTypes.Ptr(Target_ID(target))) {
			Trigger = NULL;
		}
	}

	void Read_INI(void)
	{
		switch (NewINIFormat) {
			default:
				Action = TActionType(atoi(strtok(NULL, ",")));
				Team.Set_Raw(atoi(strtok(NULL, ",")));
				Trigger.Set_Raw(atoi(strtok(NULL, ",")));
				Data.Value = atoi(strtok(NULL, ","));
				break;

			case 1:
			case 0:
				Action = TActionType(atoi(strtok(NULL, ",")));

				char const * ptr = strtok(NULL, ",");
				Team = TeamTypeClass::From_Name(ptr);

				Trigger.Set_Raw((cnc_long)strdup(strtok(NULL, ",")));

				Data.Value = atoi(strtok(NULL, ","));
				break;
		}
	}

	void Build_INI_Entry(char * ptr) const
	{
		sprintf(ptr, "%d,%d,%d,%d", Action, TeamTypes.Logical_ID((TeamTypeClass *)Team), TriggerTypes.Logical_ID((TriggerTypeClass *)Trigger), Data.Value);
	}
};

/* `CCINI.H`, narrowed to the reached surface: a deterministic
** in-memory section/entry/value store. */
class CCINIClass
{
	public:
		struct Entry {
			char Section[32];
			char Name[64];
			char Value[256];
		};

		static const int CAPACITY = 64;

		CCINIClass(void) : ActiveCount(0) {}

		int Entry_Count(char const * section) const {
			int count = 0;
			for (int i = 0; i < ActiveCount; i++) {
				if (strcmp(Entries[i].Section, section) == 0) count++;
			}
			return(count);
		}

		char const * Get_Entry(char const * section, int index) const {
			for (int i = 0; i < ActiveCount; i++) {
				if (strcmp(Entries[i].Section, section) != 0) continue;
				if (index == 0) return(Entries[i].Name);
				index--;
			}
			return(NULL);
		}

		char const * Get_String(char const * section, char const * entry,
				char const * defvalue, char * buffer, int size) const {
			char const * value = defvalue;
			for (int i = 0; i < ActiveCount; i++) {
				if (strcmp(Entries[i].Section, section) == 0 &&
				    strcmp(Entries[i].Name, entry) == 0) {
					value = Entries[i].Value;
					break;
				}
			}
			if (buffer != NULL && size > 0) {
				strncpy(buffer, value != NULL ? value : "", (size_t)size - 1);
				buffer[size - 1] = '\0';
			}
			return(buffer);
		}

		bool Put_String(char const * section, char const * entry, char const * value) {
			for (int i = 0; i < ActiveCount; i++) {
				if (strcmp(Entries[i].Section, section) == 0 &&
				    strcmp(Entries[i].Name, entry) == 0) {
					strncpy((char *)Entries[i].Value, value, sizeof(Entries[i].Value) - 1);
					Entries[i].Value[sizeof(Entries[i].Value) - 1] = '\0';
					return(true);
				}
			}
			if (ActiveCount >= CAPACITY) return(false);
			Entry & slot = Entries[ActiveCount++];
			strncpy((char *)slot.Section, section, sizeof(slot.Section) - 1);
			slot.Section[sizeof(slot.Section) - 1] = '\0';
			strncpy((char *)slot.Name, entry, sizeof(slot.Name) - 1);
			slot.Name[sizeof(slot.Name) - 1] = '\0';
			strncpy((char *)slot.Value, value, sizeof(slot.Value) - 1);
			slot.Value[sizeof(slot.Value) - 1] = '\0';
			return(true);
		}

		void Clear(char const * section) {
			int out = 0;
			for (int i = 0; i < ActiveCount; i++) {
				if (strcmp(Entries[i].Section, section) != 0) {
					Entries[out++] = Entries[i];
				}
			}
			ActiveCount = out;
		}

		/* Fixture: the harness fills the store. */
		void Fixture_Clear(void) {ActiveCount = 0;}

		Entry Entries[CAPACITY];
		int ActiveCount;
};

#endif
