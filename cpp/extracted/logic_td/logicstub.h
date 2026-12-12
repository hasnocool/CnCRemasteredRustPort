#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `logic.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/LOGIC.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 84 own live lines, and its live
// bodies are `LogicClass::AI` (77 lines) and
// `LogicClass::Clear_Recently_Created_Bits` (7 lines). `Debug_Dump` sits behind
// `#ifdef CHEAT_KEYS`, which this build never defines, so it contributes no own
// live line.
//
// The module's base is `LayerClass : DynamicVectorClass<ObjectClass *>`
// (`LAYER.H:45-55`). The closure reaches only `Count` and `operator[]` from it;
// `Submit`/`Sort`/`Sorted_Add` are not reached. The vector is flattened here to
// those two members with the shipped growth bound (64 slots), because the
// unit's arithmetic never observes the EMS allocator or the growth step.
//
// The `*Class` names the unit reaches are `LogicClass` (the module),
// `ObjectClass` (the list element type), its four concrete subclasses
// (`UnitClass`, `InfantryClass`, `AircraftClass`, `BuildingClass`),
// `HouseClass`, `TeamClass`, `FactoryClass`, `MapClass` and `ObjectTypeClass`.
// None of those bases has a live body in this unit; only reached fields and
// virtual calls are flattened:
//
//   * `ObjectClass`: `AI` (`OBJECT.H:150`), `IsLocked` (`TECHNO.H:93`),
//     `IsDiscoveredByPlayer` (`TECHNO.H:125`), `IsInLimbo`
//     (`OBJECT.H:92`), `IsRecentlyCreated` (`ABSTRACT.H:68`), `House`
//     (`TECHNO.H:158`) and `Class` (`DRIVE.H:50`, `INFANTRY.H:52`,
//     `AIRCRAFT.H:49`, `BUILDING.H:58`; flattened onto the shared closure
//     because every subclass reaches the same `Class->Type`).
//   * `HouseClass`: `AI` (`HOUSE.H:505`), `As_Pointer` (`HOUSE.H:479`),
//     `IsActive` (`:88`), `IsHuman` (`:94`) and the eight scan words
//     (`:225-256`). `Recalc_Attributes` sits behind `#ifdef USE_RA_AI`, which
//     this build never defines, so it is not in the closure.
//   * `TeamClass::AI` (`TEAM.H`) and `FactoryClass::AI` (`FACTORY.H`).
//   * `MapClass::Place_Random_Crate` / `MapClass::Logic`
//     (`MAP.H:76,83`).
//   * `TCountDownTimerClass` verbatim from `FTIMER.H:41-87`, narrowed to the
//     reached `Expired` and the assignment the crate branch performs.
//     `Random_Pick(7, 15)` reaches `IRandom` through `FUNCTION.H:784-791`;
//     the string/line parameters of `Random_Picky` are unused by the shipped
//     body, so the closure keeps the same `IRandom` route without them.
//
// The shipped values are pinned:
//
//   * `GAME_NORMAL` is the first `GameEnum` enumerator (`DEFINES.H:2504`).
//   * `HOUSE_FIRST` is `HOUSE_GOOD` = 0; `HOUSE_NEUTRAL` = 2; `HOUSE_JP` = 3;
//     `HOUSE_MULTI1` = 4; `HOUSE_COUNT` = 11 (`DEFINES.H:658-669`).
//   * `TICKS_PER_SECOND` = 15 and `TICKS_PER_MINUTE` = 15 * 60
//     (`DEFINES.H:2146-2147`).
//
// The four fixture-only fields (`FixtureId`) and the fixture entry points at
// the bottom are the harness's, not the module's; they let both sides of the
// differential identify the same object without sharing addresses.
#ifndef LOGICSTUB_H
#define LOGICSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:2503-2510`'s `GameEnum`. */
typedef enum GameEnum : unsigned char {
	GAME_NORMAL = 0,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `DEFINES.H:658-669`'s `HousesType`. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_GOOD = 0,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_COUNT,
	HOUSE_FIRST = HOUSE_GOOD
} HousesType;

/* `DEFINES.H:2146-2147`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

class HouseClass;

/* `TYPE.H:232-268`'s `ObjectTypeClass`, narrowed to the reached `Type`
** (`DRIVE.H:50` and siblings point their `Class` member at it). */
class ObjectTypeClass {
	public:
		int Type;
};

/* `OBJECT.H`'s `ObjectClass`, flattened to the closure `LOGIC.CPP` reaches. */
class ObjectClass {
	public:
		ObjectClass(void);
		virtual void AI(void);

		unsigned IsLocked;
		unsigned IsDiscoveredByPlayer;
		unsigned IsInLimbo;
		unsigned IsRecentlyCreated;
		HouseClass *House;
		ObjectTypeClass const *Class;

		/* Fixture-only: the harness's stable identity for this object. */
		int FixtureId;
};

class UnitClass : public ObjectClass {};
class InfantryClass : public ObjectClass {};
class AircraftClass : public ObjectClass {};
class BuildingClass : public ObjectClass {};

/* `TEAM.H` / `FACTORY.H`; only the virtual entry is reached. */
class TeamClass {
	public:
		virtual void AI(void);
		int FixtureId;
};

class FactoryClass {
	public:
		virtual void AI(void);
		int FixtureId;
};

/* `MAP.H:76,83`. */
class MapClass {
	public:
		int Place_Random_Crate(void);
		virtual void Logic(void);
};

/* `HOUSE.H`, flattened to the reached fields and calls. */
class HouseClass {
	public:
		HouseClass(void);
		virtual void AI(void);
		static HouseClass *As_Pointer(HousesType house);
		static void Recalc_Attributes(void);

		unsigned IsActive;
		unsigned IsHuman;

		cnc_ulong NewUScan;
		cnc_ulong NewActiveUScan;
		cnc_ulong NewIScan;
		cnc_ulong NewActiveIScan;
		cnc_ulong NewAScan;
		cnc_ulong NewActiveAScan;
		cnc_ulong NewBScan;
		cnc_ulong NewActiveBScan;

		/* Fixture-only: the harness's stable identity for this house. */
		int FixtureId;
};

/* `EXTERNS.H:112`'s frame clock, read by the shipped timer. */
extern cnc_long Frame;

/* `FTIMER.H:41-87`, narrowed to the reached `Expired` and assignment. */
class TCountDownTimerClass {
	public:
		TCountDownTimerClass(cnc_long set = 0) {
			Started = Frame;
			DelayTime = set;
		}
		int Expired(void) const {
			return(Time() == 0);
		}
		cnc_long Time(void) const {
			cnc_long remain = DelayTime - (Frame - Started);
			if (remain < 0) remain = 0;
			return(remain);
		}
		TCountDownTimerClass &operator=(cnc_long set) {
			Started = Frame;
			DelayTime = set;
			return(*this);
		}

		cnc_long Started;
		cnc_long DelayTime;
};

/* `FUNCTION.H:788`'s `IRandom` route, kept by the `Random_Picky` template. */
int IRandom(int minval, int maxval);

template<class T>
inline T Random_Pick(T a, T b)
{
	return((T)IRandom((int)a, (int)b));
}

/* `VECTOR.H`'s `DynamicVectorClass<T>`, narrowed to the two members
** `LogicClass` reaches; the growth step is bounded at 64 slots. */
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) { ActiveCount = 0; }

		int Count(void) const { return(ActiveCount); }

		T & operator[](unsigned index) { return(Items[index]); }

		T Items[64];
		int ActiveCount;
};

/* `LAYER.H:45-55`'s `LayerClass`, flattened onto the reached vector surface. */
class LayerClass : public DynamicVectorClass<ObjectClass *> {
};

/* `VECTOR.H` / `TFixedIHeapClass`, narrowed to the reached `Count`/`Ptr`. */
template<class T>
class TFixedIHeapClass {
	public:
		int Count(void) const { return(ActiveCount); }

		T * Ptr(int index) { return(Items[index]); }

		T * Items[64];
		int ActiveCount;
};

/* `EXTERNS.H:91-92,112,123/125,141-154`. */
extern GameType GameToPlay;
extern bool CrateMaker;
extern MapClass Map;
extern cnc_long Frame;
extern TCountDownTimerClass CrateTimer;
extern TFixedIHeapClass<UnitClass> Units;
extern TFixedIHeapClass<InfantryClass> Infantry;
extern TFixedIHeapClass<AircraftClass> Aircraft;
extern TFixedIHeapClass<BuildingClass> Buildings;
extern TFixedIHeapClass<TeamClass> Teams;
extern TFixedIHeapClass<FactoryClass> Factories;

#endif
