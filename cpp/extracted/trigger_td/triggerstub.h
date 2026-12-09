// The closure `trigger.cpp` needs -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/TRIGGER.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. The unit itself is the `TriggerClass` file: the
// constructor and destructor, `Init`, the three `Spring` overloads, `Remove`,
// the INI readers/writers, the name tables, `As_Target`, the pool operators and
// `Do_All_To_Hunt`. Everything it reaches from the rest of the game is
// de-virtualised here to the exact members the live bodies use:
//
//   * the house side: `HouseClass`'s `Blockage`, `BorrowedTime`, `IsAlerted`,
//     `IsToWin`, `IsToLose`, `IsAirstrikePending`, `Flag_To_Win`,
//     `Flag_To_Lose`, `Begin_Production`, `AirStrike`, `IonCannon`,
//     `NukeStrike`, `Class->House`/`IniName`; `HouseClass::As_Pointer`;
//     `Houses`' `Count`/`Ptr`/`ID`;
//   * the team side: `TeamTypeClass`'s `IniName`, `Create_One_Of`,
//     `Destroy_All_Of`, `As_Pointer`; `TeamClass`'s `Remove`;
//   * the object side: `ObjectClass::Trigger`, `Is_Techno`; `TechnoClass`'s
//     `House`; the four object collections (`Infantry`, `Buildings`, `Units`,
//     `Terrains`) with `Count`/`Ptr`, and their reached fields;
//   * the map side: `Map[cell].IsTrigger`, `CellTriggers`, `Map.Add`,
//     `Map.Column[1].Flag_To_Redraw`, `Waypoint`, `Cell_Coord`;
//   * the action recorders: `AnimClass`, `Do_Reinforcements`, `ScenarioInit`,
//     `WWGetPrivateProfileString`/`WWWritePrivateProfileString`;
//   * the target encoding: `TARGET` is the shipped 16-bit unsigned short,
//     `KindType`/`KIND_TRIGGER`, `Build_Target` with `TARGET_MANTISSA` 12.
//
// Widths: `CELL` is the shipped signed short, `TARGET` the shipped unsigned
// short, `HousesType` the shipped signed char.
#ifndef TRIGGERSTUB_H
#define TRIGGERSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

class TriggerClass;
class FileClass;

/* `DEFINES.H:1651`: `typedef unsigned short TARGET`. */
typedef unsigned short TARGET;
typedef int32_t cnc_long;
typedef uint32_t cnc_ulong;

/* `DEFINES.H:656-670`, verbatim. */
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

inline HousesType & operator ++ (HousesType & value, int)
{
	value = (HousesType)((int)value + 1);
	return(value);
}

/* `TARGET.H:43-55`, verbatim. */
typedef enum KindType : unsigned char {
	KIND_NONE,
	KIND_CELL,
	KIND_UNIT,
	KIND_INFANTRY,
	KIND_BUILDING,
	KIND_TERRAIN,
	KIND_AIRCRAFT,
	KIND_TEMPLATE,
	KIND_BULLET,
	KIND_ANIMATION,
	KIND_TRIGGER,
	KIND_TEAM,
	KIND_TEAMTYPE
} KindType;

/* `TARGET.H:60-82`, verbatim. */
#define TARGET_MANTISSA 12
#define TARGET_MANTISSA_MASK (~((~0) << TARGET_MANTISSA))

inline KindType Target_Kind(TARGET a)
{
	return((KindType)(((unsigned)a) >> TARGET_MANTISSA));
}

inline TARGET Build_Target(KindType kind, int value)
{
	return((TARGET)((((unsigned)kind) << TARGET_MANTISSA) | (unsigned)value));
}

inline bool Is_Target_Trigger(TARGET a)
{
	return(Target_Kind(a) == KIND_TRIGGER);
}

/* `DEFINES.H`: the shipped clock and cell/target widths. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)
#define MAP_CELL_TOTAL 4096

typedef int16_t CELL;

/* `DEFINES.H:485-501`'s mission tags, the one reached value. */
typedef enum MissionType : char {
	MISSION_NONE = -1,
	MISSION_HUNT = 0
} MissionType;

/* `DEFINES.H:1492`'s animation tags, the one reached value. */
typedef enum AnimType : int {
	ANIM_NONE = 0,
	ANIM_LZ_SMOKE = 1
} AnimType;

/* `DEFINES.H:193-220`'s RTTI tags, the one reached value. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE = 0,
	RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H:313`'s special weapon tag. */
typedef enum SpecialWeaponType : int {
	SPC_AIR_STRIKE = 0
} SpecialWeaponType;

/* `COORD.H`'s coordinate word. */
typedef uint32_t COORDINATE;

/* `JSHELL.H`'s frame clock. */
extern cnc_long Frame;

/* `EXTERNS.H`'s scenario-init guard. */
extern int ScenarioInit;

/* `EXTERNS.H`'s play-as house pointer. */
class HouseClass;
extern HouseClass *PlayerPtr;

/* `EXTERNS.H`'s game-active flag. */
extern bool GameActive;

/* `SUPER.H:45-46`'s super weapon surface. */
class SuperClass {
	public:
		SuperClass(void) : Enabled(0), Charged(0) {}
		bool Enable(bool onetime = false, bool player = false, bool quiet = false) {
			(void)onetime; (void)player; (void)quiet;
			Enabled = 1;
			return(true);
		}
		void Forced_Charge(bool player = false) {
			(void)player;
			Charged = 1;
		}
		int Enabled;
		int Charged;
};

/* `TYPE.H:137-...`'s house type, the reached fields. */
class HouseTypeClass {
	public:
		HouseTypeClass(void) : House(HOUSE_NONE), IniName("") {}
		HousesType House;
		char const *IniName;
		static HousesType From_Name(char const *name) { (void)name; return(HOUSE_NONE); }
};

/* `TEAM.H`'s team, narrowed to `Remove`. */
class TeamClass;

/* `TYPE.H`'s team type, narrowed to the reached members. */
class TeamTypeClass {
	public:
		TeamTypeClass(void) : IniName("") {}
		char const *IniName;
		TeamClass * Create_One_Of(void) const;
		void Destroy_All_Of(void) const;
		static TeamTypeClass * As_Pointer(char const *name);
};

/* `TEAM.H`'s team, narrowed to `Remove`. */
class UnitClass;
class InfantryClass;
class TeamClass {
	public:
		TeamClass(void) : Removed(0) {}
		int Removed;
		void Remove(UnitClass *unit);
		void Remove(InfantryClass *infantry);
};

/* `HOUSE.H`, the reached members. */
class HouseClass {
	public:
		HouseClass(void)
			: IsAlerted(0), IsHuman(0), IsToWin(0), IsToLose(0), IsAirstrikePending(0)
			, Blockage(0), BorrowedTime(0), Class(0)
		{}
		unsigned IsAlerted:1;
		unsigned IsHuman:1;
		unsigned IsToWin:1;
		unsigned IsToLose:1;
		unsigned IsAirstrikePending:1;
		int Blockage;
		unsigned BorrowedTime;
		HouseTypeClass *Class;
		SuperClass IonCannon;
		SuperClass AirStrike;
		SuperClass NukeStrike;

		bool Flag_To_Win(void);
		bool Flag_To_Lose(void);
		void Begin_Production(void);
		static HouseClass * As_Pointer(HousesType house);
};

/* `OBJECT.H:58`, de-virtualised to the reached members. */
class ObjectClass {
	public:
		ObjectClass(void) : Trigger(0) {}
		bool Is_Techno(void) const {return(false);}
		TriggerClass *Trigger;
};

class TechnoClass {
	public:
		TechnoClass(void) : House(0) {}
		bool Is_Techno(void) const {return(true);}
		HouseClass *House;
};

/* `UNIT.H`/`INFANTRY.H`/`BUILDING.H`/`TERRAIN.H`, narrowed to the fields the
** four sweeps and `Do_All_To_Hunt` reach. */
class UnitClass {
	public:
		UnitClass(void) : IsDown(0), IsInLimbo(0), Team(0), House(0), Trigger(0) {}
		unsigned IsDown:1;
		unsigned IsInLimbo:1;
		TeamClass *Team;
		HouseClass *House;
		TriggerClass *Trigger;
		void Assign_Mission(MissionType mission) { (void)mission; }
};

class InfantryClass {
	public:
		InfantryClass(void) : IsDown(0), IsInLimbo(0), Team(0), House(0), Trigger(0) {}
		unsigned IsDown:1;
		unsigned IsInLimbo:1;
		TeamClass *Team;
		HouseClass *House;
		TriggerClass *Trigger;
		void Assign_Mission(MissionType mission) { (void)mission; }
};

class BuildingClass {
	public:
		BuildingClass(void) : Trigger(0) {}
		TriggerClass *Trigger;
};

class TerrainClass {
	public:
		TerrainClass(void) : Trigger(0) {}
		TriggerClass *Trigger;
};

/* `EXTERNS.H`'s object collections, narrowed to `Count`/`Ptr`. */
template<class T, int N>
class ObjectCollection {
	public:
		ObjectCollection(void) : ActiveCount(0) {}
		int Count(void) const {return(ActiveCount);}
		T * Ptr(int index) {
			if (index < 0 || index >= N) return(0);
			return(&Items[index]);
		}
		T Items[N];
		int ActiveCount;
};

/* `EXTERNS.H:211`'s house heap, narrowed to `Count`/`Ptr`/`ID`. */
class HouseHeap {
	public:
		HouseHeap(void) : ActiveCount(0) {}
		int Count(void) const {return(ActiveCount);}
		int ID(HouseClass const *pointer) const {
			for (int i = 0; i < ActiveCount; i++) {
				if (&Slots[i] == pointer) return(i);
			}
			return(-1);
		}
		HouseClass * Ptr(int index) {
			if (index < 0 || index >= HOUSE_COUNT) index = 0;
			return(&Slots[index]);
		}
		HouseClass Slots[HOUSE_COUNT];
		int ActiveCount;
};

/* `EXTERNS.H:219`'s `TFixedIHeapClass<TriggerClass>`, narrowed to the reached
** surface. The slots are a declared fixed pool. */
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

/* `CELL.H:46`, narrowed to the reached `IsTrigger` flag. */
class CellClass {
	public:
		CellClass(void) : IsTrigger(0) {}
		unsigned IsTrigger:1;
};

class MapColumnClass {
	public:
		MapColumnClass(void) : Redraw(0) {}
		void Flag_To_Redraw(void) { Redraw = 1; }
		int Redraw;
};

/* `MAP.H`, narrowed to the reached surface. */
class MapClass {
	public:
		MapClass(void) : Added(0) {}
		CellClass & operator [] (CELL cell) {
			return(Cells[((uint16_t)cell) & (MAP_CELL_TOTAL - 1)]);
		}
		void Add(RTTIType type, SpecialWeaponType weapon) {
			(void)type; (void)weapon;
			Added++;
		}
		CellClass Cells[MAP_CELL_TOTAL];
		MapColumnClass Column[8];
		int Added;
};

/* `FUNCTION.H`'s cell coordinate helper. */
COORDINATE Cell_Coord(CELL cell);

/* `EXTERNS.H`'s waypoint table. */
extern CELL Waypoint[26];

/* `FUNCTION.H`'s reinforcement action, the recorder. */
bool Do_Reinforcements(TeamTypeClass *team);

/* `ANIM.H`'s animation, the action recorder. */
class AnimClass {
	public:
		AnimClass(AnimType type, COORDINATE coord) {
			(void)type; (void)coord;
			Created++;
		}
		static int Created;
};

/* `TRIGGER.CPP`'s `WWGetPrivateProfileString`/`WWWritePrivateProfileString`,
** narrowed to the reached signature. */
int WWGetPrivateProfileString(char const *section, char const *entry,
                              char const *def, char *buffer, int size,
                              char *file);
bool WWWritePrivateProfileString(char const *section, char const *entry,
                                 char const *value, char *file);

extern int ShapeBufferSize;

/* The shipped trigger pool and the per-house trigger lists. */
extern TriggerHeap Triggers;
extern TriggerClass *CellTriggers[MAP_CELL_TOTAL];

class TriggerList {
	public:
		static const int CAPACITY = 64;
		TriggerList(void) : ActiveCount(0) {}
		void Add(TriggerClass *trigger) {
			if (ActiveCount < CAPACITY) Items[ActiveCount++] = trigger;
		}
		void Delete(TriggerClass *trigger) {
			for (int i = 0; i < ActiveCount; i++) {
				if (Items[i] == trigger) {
					for (int j = i; j < ActiveCount - 1; j++) Items[j] = Items[j + 1];
					ActiveCount--;
					Items[ActiveCount] = 0;
					return;
				}
			}
		}
		int Count(void) const {return(ActiveCount);}
		TriggerClass * Ptr(int index) const {
			if (index < 0 || index >= ActiveCount) return(0);
			return(Items[index]);
		}
	private:
		TriggerClass *Items[CAPACITY];
		int ActiveCount;
};

extern TriggerList HouseTriggers[HOUSE_COUNT];
extern HouseHeap Houses;
extern MapClass Map;
extern ObjectCollection<UnitClass, 64> Units;
extern ObjectCollection<InfantryClass, 64> Infantry;
extern ObjectCollection<BuildingClass, 64> Buildings;
extern ObjectCollection<TerrainClass, 64> Terrains;

/* The shipped `stricmp` spelling on this build. */
inline int stricmp(char const *a, char const *b) {
	while (*a && *b) {
		char ca = (*a >= 'A' && *a <= 'Z') ? (char)(*a + 32) : *a;
		char cb = (*b >= 'A' && *b <= 'Z') ? (char)(*b + 32) : *b;
		if (ca != cb) return((int)ca - (int)cb);
		a++; b++;
	}
	return((int)(unsigned char)*a - (int)(unsigned char)*b);
}

#endif
