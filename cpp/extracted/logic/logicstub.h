// The closure `logic.cpp` needs -- the Red Alert copy.
//
// `REDALERT/LOGIC.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with
// `tools/measure_units.py --defines shipped REDALERT/LOGIC.CPP`: the unit is
// **113 own live lines**, and the class set its own lines spell is
// `['HouseClass', 'LogicClass', 'ObjectClass', 'TriggerClass']`.
//
// The live bodies are `LogicClass::AI` (the mission-timer voice reminders, the
// trigger scan, shadow growth, team/object AI, the time-quake damage pass, map
// logic, factory AI and the house scan), `LogicClass::Detach` (the trigger
// list purge) and `LogicClass::Clear_Recently_Created_Bits`. `Debug_Dump` sits
// behind `#ifdef CHEAT_KEYS`, which this build never defines, so it contributes
// no own live line. The umbrella-stripped measurement also leaves out the
// `FIXIT_VERSION_3` auto-sonar tail and the `FIXIT_CSII` time-quake-centre
// branch, because neither define reaches the unit without `DEFINES.H`; the
// extraction keeps that measured 113-line state.
//
// The module's base is `LayerClass : DynamicVectorClass<ObjectClass *>`
// (`LAYER.H:45-55`). The closure reaches only `Count` and `operator[]` from it.
// The `*Class` names the unit reaches are `LogicClass` (the module),
// `ObjectClass` (the list element), `HouseClass` (the house scan and the
// multiplayer encroach pass) and `TriggerClass` (the `LogicTriggers` element).
// None of those bases has a live body in this unit; only the reached fields and
// calls are flattened:
//
//   * `ObjectClass` (`OBJECT.H:58`, over `ABSTRACT.H:42`): `AI`, `IsActive`,
//     `IsInLimbo`, `IsRecentlyCreated`, `Strength`, `Class_Of().MaxStrength`
//     and `Take_Damage`. The four `AbstractClass` bitfields are flattened to
//     `unsigned` because the unit only tests them.
//   * `HouseClass` (`HOUSE.H`): `AI`, `As_Pointer`, `Recalc_Attributes`,
//     `IsActive` and `IsHuman`.
//   * `TriggerClass` (`TRIGGER.H:38,66`): `Spring`, narrowed to the event the
//     unit passes.
//   * `ScenarioClass` (`SCENARIO.H:46`): `Do_Fade_AI`, the `MissionTimer` and
//     `ShroudTimer` countdowns, and the `IsBridgeChanged`/`IsGlobalChanged`
//     flags.
//   * `SessionClass` (`SESSION.H:459`): `Type` and the `Players` node vector;
//     only `Player.ID` is read.
//   * `MapClass` (`MOUSE.H:41` over `DISPLAY.H:60`): `FlasherTimer`,
//     `Flag_To_Redraw`, `Encroach_Shadow` and `Logic`.
//   * `SpecialClass`/`RulesClass` (`SPECIAL.H:38`, `RULES.H:610,626`):
//     `IsShadowGrow`, `ShroudRate` and `QuakeDamagePercent`.
//   * `TeamClass::AI`, `FactoryClass::AI` and `ChronalVortexClass::AI`.
//   * `TEventType` (`TEVENT.H:44`), `RTTIType` (`DEFINES.H:421`),
//     `GameType` (`SESSION.H:115`), `HousesType` (`DEFINES.H:1171`),
//     `VoxType` (`DEFINES.H:3348`), `VocType` (`DEFINES.H:3310`) and
//     `WarheadType` (`DEFINES.H:2667`) verbatim for the reached values.
//
// The shipped values are pinned by the prepare probe:
//
//   * `HOUSE_GOOD` 8, `HOUSE_BAD` 9, `HOUSE_NEUTRAL` 10, `HOUSE_JP` 11,
//     `HOUSE_MULTI1` 12, `HOUSE_MULTI6` 17, `HOUSE_COUNT` 20, `HOUSE_FIRST` 0
//     (`DEFINES.H:1171-1195`).
//   * `GAME_NORMAL` 0, `GAME_GLYPHX_MULTIPLAYER` 8 (`SESSION.H:115-127`).
//   * `TEVENT_GLOBAL_SET` 27, `TEVENT_GLOBAL_CLEAR` 28,
//     `TEVENT_ALL_BRIDGES_DESTROYED` 31, `TEVENT_TIME` 13,
//     `TEVENT_MISSION_TIMER_EXPIRED` 14 (`TEVENT.H:44-78`).
//   * `VOX_TIME_1` 85 down to `VOX_TIME_40` 77, `VOX_NONE` -1
//     (`DEFINES.H:3348-3473`, with `ENGLISH`).
//   * `VOC_KABOOM15` 51 (`DEFINES.H:3310` region).
//   * `WARHEAD_AP` 2, `BENCH_AI` 3, `TICKS_PER_SECOND` 15,
//     `TICKS_PER_MINUTE` 15 * 60.
//   * `RTTI_TRIGGER` 26, `TARGET_MANTISSA` 24 (`DEFINES.H:589`).
//
// The fixture-only fields (`FixtureId`) and the entry points at the bottom are
// the harness's, not the module's; they let both sides of the differential
// identify the same object without sharing addresses.
#ifndef LOGICSTUB_H
#define LOGICSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:587`: `typedef long TARGET`, pinned to the Win32 four bytes. */
typedef int32_t cnc_long;
typedef uint32_t cnc_ulong;
typedef cnc_long TARGET;
typedef int16_t CELL;

#define TARGET_MANTISSA 24
#define TARGET_EXPONENT 8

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

/* `SESSION.H:115-127`, verbatim. */
typedef enum GameEnum {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_SKIRMISH,
	GAME_TEN,
	GAME_MPATH,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `DEFINES.H:1171-1195`, verbatim. */
typedef enum HousesType : char {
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

/* `TEVENT.H:44-78`, verbatim. */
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

/* `DEFINES.H:3348-3473`, the reached `VoxType` enumerators. */
typedef enum VoxType : char {
	VOX_NONE=-1,
	VOX_TIME_40=77,
	VOX_TIME_30=78,
	VOX_TIME_20=79,
	VOX_TIME_10=80,
	VOX_TIME_5=81,
	VOX_TIME_4=82,
	VOX_TIME_3=83,
	VOX_TIME_2=84,
	VOX_TIME_1=85
} VoxType;

/* `DEFINES.H:3310` region, the reached `VocType` enumerator. */
typedef enum VocType : char {
	VOC_NONE=-1,
	VOC_KABOOM15=51
} VocType;

/* `DEFINES.H:2667-2683`, the reached `WarheadType` enumerator. */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,
	WARHEAD_AP=2
} WarheadType;

/* `DEFINES.H:2146-2147`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* `DEFINES.H:2786-2815`; the shipped build leaves the bench macros empty. */
#define BStart(a)
#define BEnd(a)
#define BENCH_AI 3

/* `FIXED.H:81-206`, narrowed to the reached 16.16 product. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		fixed(void) {Raw = 0U;}

		fixed(int value) {Raw = (unsigned int)value << 16;}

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

		bool operator == (int rvalue) const {return(Raw == ((unsigned int)rvalue << 16));}
		bool operator != (int rvalue) const {return(Raw != ((unsigned int)rvalue << 16));}

		unsigned int Raw;
};

class HouseClass;
class TechnoClass;
class ObjectClass;
class TriggerClass;

/* `JSHELL.H:342`'s frame clock, pinned to the Win32 four bytes. */
extern cnc_long Frame;

/* `FTIMER.H:345-350`. */
class FrameTimerClass
{
	public:
		cnc_long operator () (void) const {return(Frame);}
		operator cnc_long (void) const {return(Frame);}
};

/* `FTIMER.H`, the countdown's reached surface. */
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0)
			: DelayTime(set)
			, WasStarted(false)
		{
			Started = (cnc_ulong)((cnc_long)Timer() - (cnc_long)0);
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

/* `TYPE.H:232-268`, narrowed to the reached `MaxStrength`. */
class ObjectTypeClass {
	public:
		unsigned short MaxStrength;
};

/* `OBJECT.H:58` over `ABSTRACT.H:42`, flattened to the closure the unit
** reaches. The four `AbstractClass` bitfields are the plain flags the unit
** tests. */
class ObjectClass {
	public:
		ObjectClass(void);
		void AI(void);
		ObjectTypeClass const & Class_Of(void) const {return(Type);}
		int Take_Damage(int & damage, int distance, WarheadType warhead,
		                TechnoClass * source, bool forced);

		unsigned IsActive;
		unsigned IsInLimbo;
		unsigned IsRecentlyCreated;
		short Strength;
		ObjectTypeClass Type;

		/* Fixture-only: the harness's stable identity for this object. */
		int FixtureId;
};

/* `VECTOR.H`'s `DynamicVectorClass<T>`, narrowed to the reached members. */
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) {ActiveCount = 0;}

		int Count(void) const {return(ActiveCount);}

		T & operator[](unsigned index) {return(Items[index]);}

		void Delete(int index) {
			if (index < 0 || index >= ActiveCount) return;
			for (int i = index; i < ActiveCount - 1; i++) {
				Items[i] = Items[i + 1];
			}
			ActiveCount--;
		}

		T Items[64];
		int ActiveCount;
};

/* `TRIGGER.H:38,66`, the reached virtual entry. */
class TriggerClass {
	public:
		bool Spring(TEventType event);

		/* Fixture-only: the harness's stable identity for this trigger. */
		int FixtureId;
};

/* `TEAM.H` / `FACTORY.H`; only the virtual entry is reached. */
class TeamClass {
	public:
		void AI(void);
		int FixtureId;
};

class FactoryClass {
	public:
		void AI(void);
		int FixtureId;
};

/* `HOUSE.H`, flattened to the reached fields and calls. */
class HouseClass {
	public:
		void AI(void);
		static HouseClass * As_Pointer(HousesType house);
		static void Recalc_Attributes(void);

		unsigned IsActive;
		unsigned IsHuman;

		/* Fixture-only: the harness's stable identity for this house. */
		int FixtureId;
};

/* `MOUSE.H:41` over `DISPLAY.H:60`, flattened to the reached surface. */
class MapClass {
	public:
		void Flag_To_Redraw(bool complete);
		void Encroach_Shadow(HouseClass * house);
		void Logic(void);

		int FlasherTimer;
};

/* `VORTEX.H:46,71`. */
class ChronalVortexClass {
	public:
		void AI(void);
};

/* `SCENARIO.H:46`, flattened to the reached fields and calls. */
class ScenarioClass {
	public:
		void Do_Fade_AI(void);

		CDTimerClass<FrameTimerClass> MissionTimer;
		CDTimerClass<FrameTimerClass> ShroudTimer;

		unsigned IsBridgeChanged;
		unsigned IsGlobalChanged;
};

/* `SPECIAL.H:38,51`. */
class SpecialClass {
	public:
		unsigned IsShadowGrow;
};

/* `RULES.H:610,626`, the two reached fixed values. */
class RulesClass {
	public:
		fixed QuakeDamagePercent;
		fixed ShroudRate;
};

/* `SESSION.H:252-271`, narrowed to `Player.ID`. */
class NodeNameType {
	public:
		struct PlayerStruct {
			HousesType ID;
		} Player;
};

/* `SESSION.H:459`, flattened to the reached fields. */
class SessionClass {
	public:
		GameType Type;
		DynamicVectorClass<NodeNameType *> Players;
};

/* `VECTOR.H` / `TFixedIHeapClass`, narrowed to the reached `Count`/`Ptr`. */
template<class T>
class TFixedIHeapClass {
	public:
		int Count(void) const {return(ActiveCount);}

		T * Ptr(int index) {return(Items[index]);}

		T * Items[64];
		int ActiveCount;
};

/* `LAYER.H:45-55`'s `LayerClass`, flattened onto the reached vector surface. */
class LayerClass : public DynamicVectorClass<ObjectClass *> {
};

/* `DEFINES.H:604-612`'s `Build_Target`, over the shipped 24/8 split. */
inline TARGET Build_Target(RTTIType kind, int value)
{
	return((TARGET)(((cnc_ulong)kind << TARGET_MANTISSA) |
	                ((cnc_ulong)value & 0x00FFFFFFU)));
}

inline RTTIType Target_Kind(TARGET a)
{
	return((RTTIType)(((cnc_ulong)a >> TARGET_MANTISSA) & 0xFFU));
}

inline bool Is_Target_Trigger(TARGET a)
{
	return(Target_Kind(a) == RTTI_TRIGGER);
}

/* `FUNCTION.H:967`. */
TriggerClass * As_Trigger(TARGET target);

/* `FUNCTION.H:476-479,565`. */
int Sound_Effect(VocType voc);
void Speak(VoxType voice);
void Shake_The_Screen(int shakes);

/* `EXTERNS.H:156,164,201,251,266,302,316,343` and the team/factory heaps. */
extern int LogicTriggerID;
extern ScenarioClass Scen;
extern SpecialClass Special;
extern RulesClass Rule;
extern DynamicVectorClass<TriggerClass *> LogicTriggers;
extern bool TimeQuake;
extern ChronalVortexClass ChronalVortex;
extern HouseClass * PlayerPtr;
extern SessionClass Session;
extern MapClass Map;
extern TFixedIHeapClass<TeamClass> Teams;
extern TFixedIHeapClass<FactoryClass> Factories;

#endif
