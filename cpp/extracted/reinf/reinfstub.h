// The closure `reinf.cpp` (Red Alert) needs from the object model.
//
// `REDALERT/REINF.CPP` includes only `function.h` (the umbrella). Measured
// with `tools/measure_units.py --defines shipped`: 304 own live lines;
// class set ['AircraftClass', 'AircraftTypeClass', 'BuildingClass',
// 'CellClass', 'FootClass', 'HouseClass', 'ObjectClass', 'TeamClass',
// 'TeamTypeClass', 'TechnoClass', 'TechnoTypeClass', 'Techno_Type_Class',
// 'UnitClass'].
//
// De-virtualised closure over recorder hooks (`reinfstub.cpp`):
//   * Object/Techno/Foot/Unit/Aircraft/Building/Infantry flattened to the
//     reached members: Next, Strength, RTTI (What_Am_I), IsALoaner,
//     TypePtr (Techno_Type_Class), IsInitiated, the Unit/Aircraft Class
//     pointers with their Type, Aircraft Passenger. Reached Techno methods
//     (Exit_Object, Attach, Assign_Mission/Destination/Target, Commence,
//     Unlimbo, Can_Enter_Cell) are recorders with configurable returns.
//   * TechnoTypeClass: Max_Passengers (field-backed) and Create_One_Of,
//     which pops the harness-registered object queue (NULL when exhausted
//     or forced). AircraftTypeClass::As_Reference indexes its table.
//   * TeamClass (ctor/Force_Active/Add recorders) and TeamTypeClass with
//     the reached fields; TeamMissionClass.Data is a plain struct holding
//     Value (the shipped union's only reached member).
//   * HouseClass: Class (House), Control.Edge, Get_Quantity recorder,
//     As_Pointer over the house registry; PlayerPtr.
//   * Map/CellClass: Calculated_Cell/In_Radar recorders, cell registry
//     with Building/Unit pointers and Adjacent_Cell over the shipped
//     AdjacentCell offsets; Scen.Waypoint table; Aircraft list registry.
//   * Helpers keep shipped forms: Facing_Dir (INLINE.H:648), Adjacent_Cell
//     (CONST.CPP:379 table), Cell_Coord (INLINE.H:449, half-lepton offset).
//     Random_Pick and Speak are recorders. `delete` of Foot/Techno/Team/
//     TeamType objects is recorded by the stub's operator delete / the
//     harness-side delete hooks, mirroring the shipped pool frees.
//
// Widths are the shipped Win32 ones: CELL i16, COORDINATE/TARGET u32,
// HousesType/TeamMissionType/MissionType/AircraftType/InfantryType char,
// DirType int (shipped RA enum has no underlying type).
#ifndef REINFSTUB_H
#define REINFSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include <assert.h>

#define TICKS_PER_SECOND 15
#define MAP_CELL_W 128
#define CELL_LEPTON_W 256

typedef int16_t CELL;
typedef uint32_t COORDINATE;
typedef uint32_t TARGET;
#define TARGET_NONE ((TARGET)0)

typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_AIRCRAFT=1, RTTI_BUILDING=5, RTTI_INFANTRY=13,
	RTTI_TERRAIN=24, RTTI_UNIT=28, RTTI_VESSEL=30
} RTTIType;

typedef enum MissionType : char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER,
	MISSION_CAPTURE, MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN,
	MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT, MISSION_TIMED_HUNT,
	MISSION_UNLOAD=15, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_COUNT, MISSION_FIRST=0
} MissionType;

typedef enum TeamMissionType : char {
	TMISSION_NONE=-1, TMISSION_ATTACK, TMISSION_ATT_WAYPT, TMISSION_FORMATION,
	TMISSION_MOVE, TMISSION_MOVECELL, TMISSION_GUARD, TMISSION_LOOP,
	TMISSION_ATTACKTARCOM, TMISSION_UNLOAD, TMISSION_DEPLOY, TMISSION_HOUND_DOG,
	TMISSION_DO, TMISSION_SET_GLOBAL, TMISSION_INVULNERABLE, TMISSION_LOAD,
	TMISSION_SPY, TMISSION_PATROL, TMISSION_COUNT, TMISSION_FIRST=0
} TeamMissionType;

typedef enum SourceType : char {
	SOURCE_NONE=-1, SOURCE_NORTH, SOURCE_EAST, SOURCE_SOUTH, SOURCE_WEST
} SourceType;

typedef enum FacingType : char {
	FACING_NONE=-1, FACING_N, FACING_NE, FACING_E, FACING_SE, FACING_S,
	FACING_SW, FACING_W, FACING_NW, FACING_COUNT, FACING_FIRST=0
} FacingType;

typedef enum DirType {
	DIR_MIN=0, DIR_N=0, DIR_NE=1<<5, DIR_E=2<<5, DIR_SE=3<<5, DIR_S=4<<5,
	DIR_SW=5<<5, DIR_SW_X1=(5<<5)-8, DIR_SW_X2=(5<<5)-16, DIR_W=6<<5,
	DIR_NW=7<<5, DIR_MAX=255
} DirType;

typedef enum SpeedType : char {
	SPEED_NONE=-1, SPEED_FOOT, SPEED_TRACK, SPEED_WHEEL, SPEED_WINGED,
	SPEED_FLOAT, SPEED_COUNT, SPEED_FIRST=SPEED_FOOT
} SpeedType;

typedef enum AircraftType : char {
	AIRCRAFT_NONE=-1, AIRCRAFT_TRANSPORT=0, AIRCRAFT_A10=1, AIRCRAFT_HELICOPTER=2,
	AIRCRAFT_MIG=3, AIRCRAFT_YAK=4, AIRCRAFT_ORCA=5, AIRCRAFT_COUNT
} AircraftType;

typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1=0, INFANTRY_E2=1, INFANTRY_E3=2,
	INFANTRY_E4=3, INFANTRY_E5=4, INFANTRY_TANYA=5, INFANTRY_COUNT
} InfantryType;

typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_WEAP=0, STRUCT_GTOWER=1, STRUCT_ATOWER=2,
	STRUCT_OBELISK=3, STRUCT_RADAR=4, STRUCT_TURRET=5, STRUCT_CONST=6,
	STRUCT_REFINERY=7, STRUCT_STORAGE=8, STRUCT_HELIPAD=9, STRUCT_SAM=10,
	STRUCT_AIRSTRIP=16, STRUCT_COUNT
} StructType;

typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK=0, UNIT_MTANK=1, UNIT_COUNT
} UnitType;

inline FacingType operator++(FacingType & f, int)
{
	return (FacingType)((int)f + 1);
}

typedef enum MoveType : unsigned char {
	MOVE_OK, MOVE_CLOAK, MOVE_MOVING_BLOCK, MOVE_DESTROYABLE, MOVE_TEMP,
	MOVE_NO, MOVE_COUNT
} MoveType;

#define VOX_REINFORCEMENTS 11
#define WAYPT_REINF 99

inline DirType Facing_Dir(FacingType facing)
{
	return (DirType)((int)facing << 5);
}

inline int Cell_X(CELL cell) { return ((uint16_t)cell) & 0x7F; }
inline int Cell_Y(CELL cell) { return (((uint16_t)cell) >> 7) & 0x7F; }
inline COORDINATE XY_Coord(int x, int y)
{
	return (COORDINATE)(((uint32_t)(uint16_t)(y) << 16) | (uint32_t)(uint16_t)(x));
}
inline COORDINATE Cell_Coord(CELL cell)
{
	return XY_Coord((Cell_X(cell) << 8) + (CELL_LEPTON_W / 2),
		(Cell_Y(cell) << 8) + (CELL_LEPTON_W / 2));
}

/* `CONST.CPP:379-388`, verbatim. */
static CELL const AdjacentCell[8] = {
	-(MAP_CELL_W), -(MAP_CELL_W-1), 1, MAP_CELL_W+1,
	MAP_CELL_W, MAP_CELL_W-1, -1, -(MAP_CELL_W+1)
};
inline CELL Adjacent_Cell(CELL cell, FacingType dir)
{
	return (CELL)(cell + AdjacentCell[dir & 0x07]);
}

class HouseClass;
class FootClass;
class TechnoClass;

class TechnoTypeClass {
	public:
		int MaxPassengersValue;
		SpeedType Speed;
		int Max_Passengers(void) const { return MaxPassengersValue; }
		FootClass * Create_One_Of(HouseClass * house) const;
		virtual ~TechnoTypeClass(void) {}
};

class UnitTypeClass : public TechnoTypeClass {
	public:
		UnitType Type;
};

class AircraftTypeClass : public TechnoTypeClass {
	public:
		AircraftType Type;
		static AircraftTypeClass const & As_Reference(AircraftType type);
};

class HouseTypeClass {
	public:
		HousesType House;
};

struct ControlStub {
	SourceType Edge;
};

class HouseClass {
	public:
		HouseTypeClass const * Class;
		ControlStub Control;
		int Get_Quantity(StructType type) const;
		static HouseClass * As_Pointer(HousesType house);
};

class ObjectClass {
	public:
		ObjectClass * Next;
		int Strength;
		RTTIType RTTI;
		ObjectClass(void) : Next(0), Strength(0), RTTI(RTTI_NONE) {}
		virtual ~ObjectClass(void) {}
		RTTIType What_Am_I(void) const { return RTTI; }
};

class TechnoClass : public ObjectClass {
	public:
		unsigned IsALoaner;
		HouseClass * House;
		TechnoTypeClass const * TypePtr;
		TechnoClass(void) : ObjectClass(), IsALoaner(0), House(0), TypePtr(0) {}
		virtual ~TechnoClass(void) {}
		TechnoTypeClass const * Techno_Type_Class(void) const { return TypePtr; }
		void operator delete(void * ptr);
		int Exit_Object(TechnoClass * techno);
		void Attach(FootClass * foot);
		void Assign_Mission(MissionType mission);
		void Assign_Destination(TARGET target);
		void Assign_Target(TARGET target);
		void Commence(void);
		bool Unlimbo(COORDINATE coord, DirType dir);
		MoveType Can_Enter_Cell(CELL cell, FacingType facing);
};

class FootClass : public TechnoClass {
	public:
		unsigned IsInitiated;
		void operator delete(void * ptr);
		FootClass(void) : TechnoClass(), IsInitiated(0) {}
		virtual ~FootClass(void) {}
};

class UnitClass : public FootClass {
	public:
		UnitTypeClass const * Class;
		UnitClass(void) : FootClass(), Class(0) {}
		virtual ~UnitClass(void) {}
};

class AircraftClass : public FootClass {
	public:
		AircraftTypeClass const * Class;
		InfantryType Passenger;
		unsigned IsOwnedByPlayer;
		AircraftClass(void) : FootClass(), Class(0), Passenger(INFANTRY_NONE), IsOwnedByPlayer(0) {}
		virtual ~AircraftClass(void) {}
		operator AircraftType(void) const { return Class->Type; }
};

class BuildingClass : public TechnoClass {
	public:
		BuildingClass(void) : TechnoClass() {}
		virtual ~BuildingClass(void) {}
};

class InfantryClass : public FootClass {
	public:
		InfantryClass(void) : FootClass() {}
		virtual ~InfantryClass(void) {}
};

class TeamMissionClass {
	public:
		TeamMissionType Mission;
		struct DataStruct {
			int Value;
		} Data;
		TeamMissionClass(void) : Mission(TMISSION_NONE) { Data.Value = 0; }
};

class TeamMemberClass {
	public:
		TechnoTypeClass const * Class;
		int Quantity;
		TeamMemberClass(void) : Class(0), Quantity(0) {}
};

class TeamTypeClass {
	public:
		char IniName[16];
		unsigned IsReinforcable;
		unsigned IsTransient;
		HousesType House;
		int Origin;
		int MissionCount;
		TeamMissionClass MissionList[20];
		int ClassCount;
		TeamMemberClass Members[5];
		TeamTypeClass(void) : IsReinforcable(1), IsTransient(0), House(HOUSE_NONE),
			Origin(-1), MissionCount(0), ClassCount(0) { IniName[0] = 0; }
		virtual ~TeamTypeClass(void) {}
		void operator delete(void * ptr);
};

class TeamClass {
	public:
		void operator delete(void * ptr);
		TeamClass(TeamTypeClass const * teamtype);
		virtual ~TeamClass(void) {}
		void Force_Active(void);
		bool Add(FootClass * foot);
};

class BuildingClass;
class UnitClass;

class CellClass {
	public:
		BuildingClass * BuildingPtr;
		UnitClass * UnitPtr;
		CellClass(void) : BuildingPtr(0), UnitPtr(0) {}
		BuildingClass * Cell_Building(void) const { return BuildingPtr; }
		UnitClass * Cell_Unit(void) const { return UnitPtr; }
		CellClass * Adjacent_Cell(FacingType facing) const;
};

class MapClass {
	public:
		CellClass & operator[](CELL cell);
		CELL Calculated_Cell(SourceType source, int origin, int waypoint, SpeedType speed);
		CELL Calculated_Cell(SourceType source);
		bool In_Radar(CELL cell) const;
};

extern MapClass Map;

struct ScenStub {
	int Waypoint[64];
};
extern ScenStub Scen;

extern HouseClass * PlayerPtr;
extern int ScenarioInit;
extern bool IsTanyaDead;

class AircraftList {
	public:
		int Count(void) const;
		AircraftClass * Ptr(int index) const;
};
extern AircraftList Aircraft;

DirType Random_Pick(DirType low, DirType high);
void Speak(int vox, HouseClass * house, COORDINATE coord);

#endif
