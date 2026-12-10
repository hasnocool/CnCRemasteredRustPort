// The closure `factory.cpp` needs from the object model.
//
// `TIBERIANDAWN/FACTORY.CPP` is `FactoryClass`: the production head that breaks a
// unit's cost into per-tick installments, charges the owning house, and
// suspends at `STEP_COUNT` (108 in TD, vs 54 in RA). It includes
// `function.h`, the umbrella; measured
// (`tools/measure_units.py --defines shipped TIBERIANDAWN/FACTORY.CPP`) the unit
// is 255 own live lines and its own lines spell FactoryClass, HouseClass,
// TechnoClass and TechnoTypeClass. TD differs from RA in AI (human-house
// factory-count acceleration, Debug_Instant_Build, MIN/MAX) and Start
// (TICKS_PER_MINUTE*5 for special items); there is no RTTI/ID field and no
// NoInit constructor, and Validate() is compiled out without CHEAT_KEYS. FactoryClass is the module's own
// class; the rest are foreign collaborators, de-virtualised here to the
// reached members:
//
//   * `StageClass` (`STAGE.H`, the private base) with shipped inline bodies:
//     Stage/Timer/Rate, Fetch/Set_Stage, Fetch/Set_Rate, About_To_Change and
//     Graphic_Logic over the flattened CDTimerClass<FrameTimerClass>.
//   * `HouseClass`: IsHuman, CostBias (fixed), Class->House, and the money
//     surface Available_Money/Spend_Money/Refund_Money with the shipped
//     HOUSE.CPP arithmetic (Spend draws Tiberium first, then Credits, and
//     records CreditsSpent; the silo-redraw side effect is dropped -- it is
//     UI, not production arithmetic).
//   * `TechnoTypeClass`: Cost_Of, Time_To_Build and Create_One_Of as
//     recorders over fixture fields (Cost, BuildTime, CreatedObject). The
//     shipped Create_One_Of constructs the object for the given house; the
//     recorder presets CreatedObject's House/Type/PurchasePrice the same way.
//   * `TechnoClass`: House, PurchasePrice, Class_Of, What_Am_I. `delete
//     Object` in Abandon is recorded (DeletedCount) by a class operator
//     delete that does not free: the object is a harness fixture, and what
//     this unit is responsible for is that the delete happens between the
//     ScenarioInit increments, not the heap.
//   * `BuildingClass`: the one reached member (IsToRebuild) is flattened into
//     TechnoClass and BuildingClass is a typedef of it, so the shipped cast
//     lands on the same storage on both sides.
//   * `Factories` (`EXTERNS.H:210`, TFixedIHeapClass<FactoryClass>): the
//     fixed pool recorder in factorystub.cpp -- 16 slots of raw storage,
//     ID = slot+1, Allocate/Free/Free_All with call counters.
//   * `GameActive` (`EXTERNS.H:313`) and `ScenarioInit` (`EXTERNS.H:315`):
//     plain globals, defined in factorystub.cpp.
//   * `Frame` clock, `fixed` (int*fixed product), `min`, `Bound(int,int,int)`.
//   * `assert` -- the shipped release build defines NDEBUG, which discards
//     the expression; replaced with the same no-op as missionstub.h.
//   * `Straw`/`Pipe` -- forward declarations for the header's Load/Save,
//     which FACTORY.CPP does not define.
//
// Win32 widths are pinned: the shipped target is 32-bit Windows, so the
// timer's long/unsigned long and Frame are spelled int/unsigned int here.
#ifndef FACTORYSTUB_H
#define FACTORYSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <assert.h>
#ifdef assert
#undef assert
#endif
#define assert(expr) ((void)0)

/* `TIBERIANDAWN/DEFINES.H:193-220`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_TERRAIN,
	RTTI_ABSTRACTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

/* `TIBERIANDAWN/DEFINES.H:655-670`, verbatim. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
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
	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `TIBERIANDAWN/DEFINES.H:309-314`, verbatim (SPC_NONE is 0 in TD). */
typedef enum SpecialWeaponType : unsigned char {
	SPC_NONE,
	SPC_ION_CANNON,
	SPC_NUCLEAR_BOMB,
	SPC_AIR_STRIKE
} SpecialWeaponType;

/* `JSHELL.H`'s frame counter, pinned to the Win32 four bytes. */
extern int Frame;

/* `EXTERNS.H:313,315`: the game-active flag and the scenario-init guard. */
extern bool GameActive;
extern int ScenarioInit;

/* `EXTERNS.H:74`: debug instant-build flag AI checks. */
extern bool Debug_Instant_Build;

/* `DEFINES.H:2146-2147`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* Win32 MIN/MAX macros (JSHELL.H/defines), spelled for int. */
#ifndef MIN
#define MIN(a,b) (((a) < (b)) ? (a) : (b))
#endif
#ifndef MAX
#define MAX(a,b) (((a) > (b)) ? (a) : (b))
#endif

/* `FTIMER.H`'s no-initialisation tag. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};
#define NOINITCLASS

/* `JSHELL.H:342`'s clock tag. */
class FrameTimerClass
{
	public:
		int operator () (void) const {return(Frame);};
		operator int (void) const {return(Frame);};
};

/* `FTIMER.H`'s CDTimerClass<FrameTimerClass>, BasicTimerClass flattened in,
** shipped bodies (same narrowing as superstub.h). */
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(unsigned int set=0)
			: Started((unsigned int)Timer()), DelayTime(set), WasStarted(false) {}
		CDTimerClass(NoInitClass const &)
			: Started(0), DelayTime(0), WasStarted(false) {}

		unsigned int Value(void) const {
			unsigned int remain = DelayTime;
			if (Started != 0xFFFFFFFFU) {
				unsigned int value = (unsigned int)Timer() - Started;
				if (value < remain) {
					return(remain - value);
				}
				return(0);
			}
			return(remain);
		}

		operator unsigned int (void) const {return(Value());};
		unsigned int operator () (void) const {return(Value());};

		void Stop(void) {
			if (Started != 0xFFFFFFFFU) {
				DelayTime = Value();
				Started = 0xFFFFFFFFU;
			}
		}

		void Start(void) {
			WasStarted = true;
			if (Started == 0xFFFFFFFFU) {
				Started = (unsigned int)Timer();
			}
		}

		bool Is_Active(void) const {return(Started != 0xFFFFFFFFU);};
		bool Was_Started(void) const {return(WasStarted);};

	private:
		T Timer;
		unsigned int Started;
		unsigned int DelayTime;
		bool WasStarted;
};

/* `FIXED.H`'s fixed-point number, narrowed to the reached spellings: the int
** constructor and the int*fixed product `Cost_Of() * CostBias` uses. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		fixed(int value) : Raw(((unsigned int)(unsigned short)value) << 16) {}
		fixed(void) : Raw(0) {}

		operator unsigned int (void) const {
			return(unsigned int)(((unsigned long long)Raw + (PRECISION>>1)) / PRECISION);
		}

		fixed & operator *= (fixed const & rvalue) {
			Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw) / PRECISION);
			return(*this);
		}

		const fixed operator * (fixed const & rvalue) const {return(fixed(*this) *= rvalue);}
		friend const int operator * (int lvalue, fixed const & rvalue) {return(fixed(lvalue) * rvalue);}

	private:
		unsigned int Raw;
};

/* `JSHELL.H:142`'s minimum, spelled for int. */
inline int min(int value1, int value2)
{
	if (value1 < value2) {
		return(value1);
	}
	return(value2);
}

/* `JSHELL.H:173`'s Bound template, spelled for int. */
inline int Bound(int original, int minval, int maxval)
{
	if (original < minval) return(minval);
	if (original > maxval) return(maxval);
	return(original);
}

/* Forward declaration for the header's (undefined) Load/Save. */
class FileClass;

/* `STAGE.H`, shipped bodies verbatim. The three fields are public here
** (private in the shipped header): the translator carries a public base's
** fields into the derived struct and drops private ones, the mission
** ObjectClass pattern. Access only; no body changes. */
class StageClass {

	public:
		unsigned Stage;
		CDTimerClass<FrameTimerClass> Timer;
		int Rate;

		StageClass(void) : Stage(0), Timer(0), Rate(0) {};
		StageClass(NoInitClass const & x) : Timer(x) {};

		int Fetch_Stage(void) const {return(Stage);};
		int Fetch_Rate(void) const {return(Rate);};
		void Set_Stage(int stage) {Stage = stage;};
		void Set_Rate(int rate) {Timer = rate; Rate = rate;};
		void AI(void) {};
		bool About_To_Change(void) const {return(Timer == 0 && Rate != 0);}
		bool Graphic_Logic(void) {
			if (About_To_Change()) {
				Stage++;
				Timer = Rate;
				return(true);
			}
			return(false);
		};
};

/* `HOUSE.H`'s house type, narrowed to the reached member. */
class HouseTypeClass {
	public:
		HousesType House;
		HouseTypeClass(void) : House(HOUSE_NONE) {}
		HouseTypeClass(HousesType house) : House(house) {}
};

/* `HOUSE.H`/`HOUSE.CPP`, narrowed to the money surface FactoryClass reaches.
** Spend_Money keeps the shipped Tiberium-first draw and CreditsSpent tally;
** Silo_Redraw_Check is dropped (silo UI redraw, not production arithmetic). */
class HouseClass {
	public:
		HouseTypeClass * Class;
		fixed CostBias;
		unsigned IsHuman:1;
		int Tiberium;
		int Credits;
		int CreditsSpent;
		int AircraftFactories;
		int InfantryFactories;
		int UnitFactories;
		int BuildingFactories;
		int SpecialFactories;

		HouseClass(void) : Class(0), CostBias(0), IsHuman(0), Tiberium(0), Credits(0), CreditsSpent(0), AircraftFactories(0), InfantryFactories(0), UnitFactories(0), BuildingFactories(0), SpecialFactories(0) {}

		int Available_Money(void) const {return(Tiberium + Credits);};
		void Spend_Money(unsigned money) {
			if (money > (unsigned)Tiberium) {
				money -= (unsigned)Tiberium;
				Tiberium = 0;
				Credits -= (int)money;
			} else {
				Tiberium -= (int)money;
			}
			CreditsSpent += (int)money;
		}
		void Refund_Money(unsigned money) {Credits += (int)money;};
};

class TechnoClass;
class TechnoTypeClass;

/* `TYPE.H`'s TechnoTypeClass, narrowed to the three reached virtuals as
** fixture recorders. Create_One_Of is defined after TechnoClass. */
class TechnoTypeClass {
	public:
		int Cost;
		int BuildTime;
		TechnoClass * CreatedObject;
		mutable int CreateCalls;
		mutable HouseClass * LastCreateHouse;
		mutable int TimeCalls;
		mutable HousesType LastBuildHouse;

		TechnoTypeClass(void) : Cost(0), BuildTime(0), CreatedObject(0), CreateCalls(0), LastCreateHouse(0), TimeCalls(0), LastBuildHouse(HOUSE_NONE) {}

		int Cost_Of(void) const {return(Cost);};
		int Time_To_Build(HousesType house) const {TimeCalls++; LastBuildHouse = house; return(BuildTime);};
		TechnoClass * Create_One_Of(HouseClass * house) const;
};

/* `TECHNO.H`'s TechnoClass, narrowed to the reached members. The
** IsToRebuild member is BuildingClass's, flattened in (see the typedef
** below); the class operator delete records instead of freeing. */
class TechnoClass {
	public:
		HouseClass * House;
		int PurchasePrice;
		TechnoTypeClass const * Type;
		RTTIType RTTI;
		bool IsToRebuild;
		int DeletedCount;

		TechnoClass(void) : House(0), PurchasePrice(0), Type(0), RTTI(RTTI_NONE), IsToRebuild(false), DeletedCount(0) {}
		~TechnoClass(void) {}

		static void operator delete(void * ptr) {
			if (ptr) {
				((TechnoClass *)ptr)->DeletedCount++;
			}
		}

		RTTIType What_Am_I(void) const {return(RTTI);};
		TechnoTypeClass const & Class_Of(void) const {return(*Type);};
};

/* The shipped cast `((BuildingClass *)Object)->IsToRebuild` lands here. */
typedef TechnoClass BuildingClass;

inline TechnoClass * TechnoTypeClass::Create_One_Of(HouseClass * house) const
{
	CreateCalls++;
	LastCreateHouse = house;
	if (CreatedObject) {
		CreatedObject->House = house;
		CreatedObject->Type = this;
		CreatedObject->PurchasePrice = 0;
	}
	return(CreatedObject);
}

class FactoryClass;

/* `EXTERNS.H:210`'s Factories pool, as a fixed-slot recorder. The storage
** and slot logic live in factorystub.cpp, where FactoryClass is complete. */
class FactoryPoolClass {
	public:
		FactoryPoolClass(void) : AllocateCalls(0), FreeCalls(0), FreeAllCalls(0) {}
		int ID(FactoryClass const * ptr) const;
		void * Allocate(void);
		int Free_All(void);
		void Free(FactoryClass * ptr);

		int AllocateCalls;
		int FreeCalls;
		int FreeAllCalls;
};

extern FactoryPoolClass Factories;

#endif
