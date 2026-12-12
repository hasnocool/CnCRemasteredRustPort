#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The behaviour `tracker.cpp` drives -- collections, trigger targets, deletes.
//
// `Detach_This_From_All` is a sweep, not arithmetic: it visits ten object
// collections, the map, the logic layer, the chronal vortex, and the two
// trigger collections, and calls `Detach` on each element with the target it was
// handed. The one branch of its own is the trigger removal at
// `TRACKER.CPP:101-112`: when `As_TriggerType(target)` is non-null, every
// trigger whose `Class->As_Target()` equals the target is recursively detached,
// deleted, and re-visited (`index--`).
//
// This file supplies that closure for the C++ half of the differential harness.
// It records every `Detach` and every destructor run by `delete`, so the Rust
// half can be compared call for call. The Rust model in `rust/cnc_tracker/src/lib.rs`
// is the same model, field for field; the harness compares the two records and
// the surviving trigger IDs.
//
// The trigger destructor is the shipped one's observable part
// (`TRIGGER.CPP:152-177`): `ID = -1`. That assignment is what stops the
// `index--` re-visit from matching the same target forever -- the target it
// builds after the delete is `Build_Target(RTTI_TRIGGER, -1)`, which cannot be
// the trigger-type target the branch was entered with.
#include "tracker.h"

#include <string.h>

/* The shipped Kind tags, in the order the unit's statements visit them. */
enum TrackerKind {
	KIND_HOUSES = 0,
	KIND_TEAMS,
	KIND_TEAMTYPES,
	KIND_UNITS,
	KIND_VESSELS,
	KIND_AIRCRAFT,
	KIND_BUILDINGS,
	KIND_BULLETS,
	KIND_INFANTRY,
	KIND_ANIMS,
	KIND_MAP,
	KIND_LOGIC,
	KIND_VORTEX,
	KIND_TRIGGERTYPES,
	KIND_TRIGGERS
};

TrackerCollection Houses;
TrackerCollection Teams;
TrackerCollection TeamTypes;
TrackerCollection Units;
TrackerCollection Vessels;
TrackerCollection Aircraft;
TrackerCollection Buildings;
TrackerCollection Bullets;
TrackerCollection Infantry;
TrackerCollection Anims;

TrackerMapClass Map;
TrackerMapClass Logic;
TrackerVortexClass ChronalVortex;

TriggerCollection Triggers;
TriggerTypeCollection TriggerTypes;

namespace {

TrackerRecord Record;

int target_kind(TARGET target)
{
	return((int)(((cnc_ulong)target >> TRACKER_TARGET_MANTISSA) & 0xFF));
}

int target_value(TARGET target)
{
	return((int)((cnc_ulong)target & ((1UL << TRACKER_TARGET_MANTISSA) - 1)));
}

void record_call(int kind, int index, TARGET target, int all)
{
	if (Record.Calls < 64) {
		Record.Kind[Record.Calls] = kind;
		Record.Index[Record.Calls] = index;
		Record.Target[Record.Calls] = (cnc_long)target;
		Record.All[Record.Calls] = all;
	}
	Record.Calls++;
}

void record_delete(int id)
{
	if (Record.Deletes < 8) {
		Record.DeleteID[Record.Deletes] = id;
	}
	Record.Deletes++;
}

void clear_world(void)
{
	memset(&Record, 0, sizeof(Record));
	memset(&Houses, 0, sizeof(Houses));
	memset(&Teams, 0, sizeof(Teams));
	memset(&TeamTypes, 0, sizeof(TeamTypes));
	memset(&Units, 0, sizeof(Units));
	memset(&Vessels, 0, sizeof(Vessels));
	memset(&Aircraft, 0, sizeof(Aircraft));
	memset(&Buildings, 0, sizeof(Buildings));
	memset(&Bullets, 0, sizeof(Bullets));
	memset(&Infantry, 0, sizeof(Infantry));
	memset(&Anims, 0, sizeof(Anims));
	memset(&Map, 0, sizeof(Map));
	memset(&Logic, 0, sizeof(Logic));
	memset(&ChronalVortex, 0, sizeof(ChronalVortex));
	for (int i = 0; i < TRACKER_MAX_TRIGGERS; i++) {
		Triggers.Objects[i].Class = 0;
		Triggers.Objects[i].ID = -1;
		Triggers.Objects[i].Alive = 0;
		Triggers.Active[i] = 0;
	}
	Triggers.Kind = 0;
	Triggers.CountValue = 0;
	memset(&TriggerTypes, 0, sizeof(TriggerTypes));
}

} // namespace

int TrackerCollection::Count(void)
{
	return CountValue;
}

TrackerObject * TrackerCollection::Ptr(int index)
{
	if (index < 0 || index >= CountValue) {
		return 0;
	}
	return &Objects[index];
}

void TrackerObject::Detach(TARGET target, bool all)
{
	record_call(Kind, Index, target, all ? 1 : 0);
}

void TrackerMapClass::Detach(TARGET target, bool all)
{
	record_call(Kind, -1, target, all ? 1 : 0);
}

void TrackerVortexClass::Detach(TARGET target)
{
	record_call(Kind, -1, target, -1);
}

int TriggerCollection::Count(void)
{
	return CountValue;
}

TriggerClass * TriggerCollection::Ptr(int index)
{
	if (index < 0 || index >= CountValue) {
		return 0;
	}
	return Active[index];
}

void TriggerCollection::Free(TriggerClass * pointer)
{
	for (int i = 0; i < CountValue; i++) {
		if (Active[i] == pointer) {
			for (int j = i; j < CountValue - 1; j++) {
				Active[j] = Active[j + 1];
			}
			CountValue--;
			return;
		}
	}
}

int TriggerTypeCollection::Count(void)
{
	return CountValue;
}

TriggerTypeClass * TriggerTypeCollection::Ptr(int index)
{
	if (index < 0 || index >= CountValue) {
		return 0;
	}
	return &Objects[index];
}

TARGET TriggerClass::As_Target(void) const
{
	/* `TRIGGER.CPP:422-425`; the destructor's `ID = -1` is what changes the
	** encoding after a delete. */
	return Build_Target(TRACKER_RTTI_TRIGGER, ID);
}

void TriggerClass::Detach(TARGET target, bool all)
{
	record_call(KIND_TRIGGERS, ID, target, all ? 1 : 0);
}

TriggerClass::TriggerClass(void) : Class(0), ID(-1), Alive(1)
{
}

TriggerClass::~TriggerClass(void)
{
	record_delete(ID);
	/* `TRIGGER.CPP:176`. */
	ID = -1;
	Alive = 0;
}

void TriggerClass::operator delete(void * pointer)
{
	/* `TRIGGER.CPP:399-405`: mark inactive, then remove the pointer from the
	** heap's active vector, which shifts the following entries down.
	**
	** The two writes are repeated here rather than left to the destructor:
	** the destructor's stores into an object that `delete` is about to
	** release are dead-store-eliminated at -O2 (verified in this harness),
	** while the operator delete's stores are observed. The shipped
	** destructor sets `ID = -1` (`TRIGGER.CPP:176`) and operator delete sets
	** `IsActive = false`; this model's `Alive` is that flag. */
	((TriggerClass *)pointer)->ID = -1;
	((TriggerClass *)pointer)->Alive = 0;
	Triggers.Free((TriggerClass *)pointer);
}

TARGET TriggerTypeClass::As_Target(void) const
{
	/* `TRIGTYPE.CPP:167-170`. */
	return Build_Target(TRACKER_RTTI_TRIGGERTYPE, ID);
}

void TriggerTypeClass::Detach(TARGET target, bool all)
{
	record_call(KIND_TRIGGERTYPES, ID, target, all ? 1 : 0);
}

TriggerTypeClass * As_TriggerType(TARGET target)
{
	/* `FUNCTION.H:968`'s declaration; `TargetClass::As_TriggerType`
	** (`TARGET.H:123`) is the shipped test: the RTTI must match and the type
	** index must name a live type. */
	if (target_kind(target) != TRACKER_RTTI_TRIGGERTYPE) {
		return 0;
	}
	int id = target_value(target);
	if (id < 0 || id >= TriggerTypes.CountValue) {
		return 0;
	}
	return &TriggerTypes.Objects[id];
}

bool Target_Legal(TARGET target)
{
	/* `TARGET.CPP:469-480`: `TARGET_NONE` is illegal, object targets are legal
	** when active. This model has no dead objects, so every other target is
	** legal. */
	return target != TRACKER_TARGET_NONE;
}

/* ---------------------------------------------------------------------------
 * The harness-facing model control. The Rust half exposes the same scenarios
 * through `cnc_tracker_setup`; both implementations must agree exactly.
 * ------------------------------------------------------------------------- */

void Tracker_Setup(int scenario)
{
	clear_world();

	TrackerCollection * const collections[10] = {
		&Houses, &Teams, &TeamTypes, &Units, &Vessels,
		&Aircraft, &Buildings, &Bullets, &Infantry, &Anims
	};
	for (int kind = 0; kind < 10; kind++) {
		TrackerCollection & c = *collections[kind];
		c.Kind = kind;
		c.CountValue = ((kind + scenario) % 4) + 1;
		for (int i = 0; i < TRACKER_MAX_OBJECTS; i++) {
			c.Objects[i].Kind = kind;
			c.Objects[i].Index = i;
		}
	}

	Map.Kind = KIND_MAP;
	Logic.Kind = KIND_LOGIC;
	ChronalVortex.Kind = KIND_VORTEX;

	TriggerTypes.Kind = KIND_TRIGGERTYPES;
	TriggerTypes.CountValue = 2;
	for (int i = 0; i < TRACKER_MAX_TRIGGERS; i++) {
		TriggerTypes.Objects[i].Kind = KIND_TRIGGERTYPES;
		TriggerTypes.Objects[i].ID = i;
	}

	Triggers.Kind = KIND_TRIGGERS;
	Triggers.CountValue = 3;
	for (int i = 0; i < TRACKER_MAX_TRIGGERS; i++) {
		Triggers.Objects[i].Class = &TriggerTypes.Objects[i % 2];
		Triggers.Objects[i].ID = 10 + scenario * 3 + i;
		Triggers.Objects[i].Alive = 1;
		Triggers.Active[i] = &Triggers.Objects[i];
	}
}

extern "C" const TrackerRecord * CNC_Tracker_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_Tracker_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

/* The surviving trigger IDs, read after a run; the module itself never touches
** this, but the delete branch does change it. */
extern "C" int CNC_Tracker_Trigger_ID(int index)
{
	if (index < 0 || index >= TRACKER_MAX_TRIGGERS) {
		return -999;
	}
	return Triggers.Objects[index].ID;
}

extern "C" int CNC_Tracker_Trigger_Alive(int index)
{
	if (index < 0 || index >= TRACKER_MAX_TRIGGERS) {
		return -999;
	}
	return Triggers.Objects[index].Alive;
}

extern "C" int CNC_Tracker_Trigger_Count(void)
{
	return Triggers.CountValue;
}

extern "C" void CNC_Tracker_Detach(cnc_long target, int all)
{
	Detach_This_From_All((TARGET)target, all != 0);
}
