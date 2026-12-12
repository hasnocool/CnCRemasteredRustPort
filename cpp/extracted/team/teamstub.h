#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure REDALERT/TEAM.CPP needs. Measured (shipped defines):
// 1431 own live lines; classes AbstractClass, AircraftClass, BuildingClass,
// CellClass, FootClass, HouseClass, InfantryClass, MissionClass, ObjectClass,
// TeamClass, TeamMissionClass, TeamTypeClass, TechnoClass, TechnoTypeClass,
// Techno_Type_Class (sic, free helper name in measure output), TriggerClass,
// UnitClass, VesselClass.
//
// Foreign collaborators are de-virtualised to the surface TEAM.CPP reaches,
// with shipped semantics where the TU's logic depends on them:
//  * TARGET encoding (DEFINES.H:587-616): long, TARGET_NONE=0,
//    Build_Target(kind,value) = kind<<24 | value (Mantissa 24b, Exponent 8b).
//  * Coordinates (INLINE.H): COORDINATE ulong, X lepton word low, Y high;
//    CELL short, X 7b low, Y 7b. Cell_Coord centres at lepton 128.
//    As_Target(CELL) packs the CELL value directly (deviation: shipped
//    TARGET.CPP As_Coord cell branch decodes mantissa as y<<12|x with <<4
//    scaling, which does not round-trip through Coord_Cell; the stub uses
//    the self-consistent CELL packing so As_Cell(As_Target(c))==c).
//  * Target_Legal / As_Techno (TARGET.CPP:469,266): NONE illegal; cell
//    targets legal; object targets legal iff a registered object with that
//    RTTI/ID exists and is active. Registration is explicit (CNC_Register).
//  * MissionClass::Is_Recruitable_Mission (MISSION.CPP:520): MISSION_NONE
//    true, else MissionControl[mission].IsRecruitable (default true);
//    stub table CNC_MissionRecruitable defaults true, harness may clear.
//  * CDTimerClass<FrameTimerClass> (FTIMER.H): assignment stores delay and
//    start frame; value is remaining ticks (0 after expiry).
//  * Percent_Chance: deterministic false (shipped is random; the only use
//    picks DO_GESTURE1/2, recorded either way).
//  * Distance: Euclidean lepton distance >> 8 (cell units), integer.
//  * FootClass::Enter_Idle_Mode: records + Mission=MISSION_GUARD (stub
//    stand-in; shipped sets idle/guard-area handling in FOOT.CPP).
//  * MAX_TEAMS enlarged to 64 (shipped 10; TMission_Formation indexes
//    TeamFormData[house].TeamSpeed[ID+10], out of bounds at ID>=0 under 10).
//  * Heaps are fixed 64-slot dense lists; Teams pool is 64 TeamClass slots.
#ifndef TEAMSTUB_H
#define TEAMSTUB_H
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <ctype.h>
#include <math.h>
#include <assert.h>
#undef assert
#define assert(x) ((void)0)
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)
#define CELL_LEPTON_W 256
#define MAX_TEAMS 64
#define WAYPT_COUNT 101
#define CNC_TEAM_MAX 64
typedef cnc_long TARGET;
#define TARGET_NONE ((TARGET)0)
typedef cnc_ulong COORDINATE;
typedef signed short CELL;
typedef int WAYPOINT;
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_ANIM, RTTI_ANIMTYPE,
	RTTI_BUILDING, RTTI_BUILDINGTYPE, RTTI_BULLET, RTTI_BULLETTYPE, RTTI_CELL,
	RTTI_FACTORY, RTTI_HOUSE, RTTI_HOUSETYPE, RTTI_INFANTRY, RTTI_INFANTRYTYPE,
	RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE, RTTI_SPECIAL,
	RTTI_TEAM, RTTI_TEAMTYPE, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAIN,
	RTTI_TERRAINTYPE, RTTI_TRIGGER, RTTI_TRIGGERTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_VESSEL, RTTI_VESSELTYPE, RTTI_COUNT
} RTTIType;
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;
typedef enum MissionType : signed char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_QMOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE,
	MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH,
	MISSION_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_HARMLESS, MISSION_COUNT, MISSION_FIRST=0
} MissionType;
typedef enum TeamMissionType : char {
	TMISSION_NONE=-1, TMISSION_ATTACK, TMISSION_ATT_WAYPT, TMISSION_FORMATION,
	TMISSION_MOVE, TMISSION_MOVECELL, TMISSION_GUARD, TMISSION_LOOP,
	TMISSION_ATTACKTARCOM, TMISSION_UNLOAD, TMISSION_DEPLOY, TMISSION_HOUND_DOG,
	TMISSION_DO, TMISSION_SET_GLOBAL, TMISSION_INVULNERABLE, TMISSION_LOAD,
	TMISSION_SPY, TMISSION_PATROL, TMISSION_COUNT, TMISSION_FIRST=0
} TeamMissionType;
typedef enum FormationType : unsigned char {
	FORMATION_NONE, FORMATION_TIGHT, FORMATION_LOOSE, FORMATION_WEDGE_N,
	FORMATION_WEDGE_E, FORMATION_WEDGE_S, FORMATION_WEDGE_W, FORMATION_LINE_NS,
	FORMATION_LINE_EW, FORMATION_COUNT, FORMATION_FIRST=0
} FormationType;
typedef enum QuarryType : unsigned char {
	QUARRY_NONE, QUARRY_ANYTHING, QUARRY_BUILDINGS, QUARRY_HARVESTERS,
	QUARRY_INFANTRY, QUARRY_VEHICLES, QUARRY_VESSELS, QUARRY_FACTORIES,
	QUARRY_DEFENSE, QUARRY_THREAT, QUARRY_POWER, QUARRY_FAKES, QUARRY_COUNT,
	QUARRY_FIRST=0
} QuarryType;
typedef enum ThreatType : unsigned short {
	THREAT_NORMAL=0x0000, THREAT_RANGE=0x0001, THREAT_AREA=0x0002, THREAT_AIR=0x0004,
	THREAT_INFANTRY=0x0008, THREAT_VEHICLES=0x0010, THREAT_BUILDINGS=0x0020,
	THREAT_TIBERIUM=0x0040, THREAT_BOATS=0x0080, THREAT_CIVILIANS=0x0100,
	THREAT_CAPTURE=0x0200, THREAT_FAKES=0x0400, THREAT_POWER=0x0800,
	THREAT_FACTORIES=0x1000, THREAT_BASE_DEFENSE=0x2000
} ThreatType;
inline ThreatType operator|(ThreatType a, ThreatType b) { return (ThreatType)((int)a | (int)b); }
typedef enum ResultType : unsigned char {
	RESULT_NONE, RESULT_LIGHT, RESULT_HALF, RESULT_MAJOR, RESULT_DESTROYED
} ResultType;
typedef enum DoType : char {
	DO_NOTHING=-1, DO_STAND_READY=0, DO_STAND_GUARD, DO_PRONE, DO_WALK,
	DO_FIRE_WEAPON, DO_LIE_DOWN, DO_CRAWL, DO_GET_UP, DO_FIRE_PRONE, DO_IDLE1,
	DO_IDLE2, DO_GUN_DEATH, DO_EXPLOSION_DEATH, DO_EXPLOSION2_DEATH,
	DO_GRENADE_DEATH, DO_FIRE_DEATH, DO_GESTURE1, DO_SALUTE1, DO_GESTURE2,
	DO_SALUTE2, DO_DOG_MAUL, DO_COUNT, DO_FIRST=0
} DoType;
typedef enum RadioMessageType : unsigned char {
	RADIO_STATIC, RADIO_ROGER, RADIO_HELLO, RADIO_OVER_OUT, RADIO_PICK_UP,
	RADIO_ATTACH, RADIO_DELIVERY, RADIO_HOLD_STILL, RADIO_UNLOADED, RADIO_UNLOAD,
	RADIO_NEGATIVE, RADIO_BUILDING, RADIO_COMPLETE, RADIO_REDRAW, RADIO_DOCKING,
	RADIO_CAN_LOAD, RADIO_ARE_REFINERY, RADIO_TRYING_TO_LOAD, RADIO_MOVE_HERE,
	RADIO_NEED_TO_MOVE, RADIO_YEA_NOW_WHAT, RADIO_IM_IN, RADIO_BACKUP_NOW,
	RADIO_RUN_AWAY
} RadioMessageType;
typedef enum MoveType : unsigned char {
	MOVE_OK, MOVE_CLOAK, MOVE_MOVING_BLOCK, MOVE_DESTROYABLE, MOVE_TEMP, MOVE_NO, MOVE_COUNT
} MoveType;
typedef enum MarkType : unsigned char { MARK_NONE, MARK_REDRAW, MARK_CHANGE, MARK_CHANGE_REDRAW } MarkType;
typedef enum SpeedType : char { SPEED_NONE=-1, SPEED_FOOT, SPEED_TRACK, SPEED_WHEEL, SPEED_WINGED, SPEED_FLOAT, SPEED_COUNT, SPEED_FIRST=SPEED_FOOT } SpeedType;
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0, MPH_VERY_SLOW=5, MPH_KINDA_SLOW=6, MPH_SLOW=8, MPH_SLOW_ISH=10,
	MPH_MEDIUM_SLOW=12, MPH_MEDIUM=18, MPH_MEDIUM_FAST=30, MPH_MEDIUM_FASTER=35,
	MPH_FAST=40, MPH_ROCKET=60, MPH_VERY_FAST=100, MPH_LIGHT_SPEED=255
} MPHType;
typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_ADVANCED_TECH, STRUCT_IRON_CURTAIN, STRUCT_WEAP,
	STRUCT_CHRONOSPHERE, STRUCT_PILLBOX, STRUCT_CAMOPILLBOX, STRUCT_RADAR,
	STRUCT_SILO, STRUCT_TREETOP, STRUCT_REFINERY, STRUCT_BARRACKS, STRUCT_TENT,
	STRUCT_HELIPAD, STRUCT_APAD, STRUCT_AIRSTRIP, STRUCT_V2FACT, STRUCT_SPYCEN,
	STRUCT_DEAD_TREES, STRUCT_MISSILE_SILO, STRUCT_CONSTRUCTION_YARD, STRUCT_GUN_TURRET,
	STRUCT_THENF, STRUCT_SAM_SITE, STRUCT_REPAIR, STRUCT_FAKE, STRUCT_KENNEL,
	STRUCT_COUNT
} StructType;
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_DOG,
	INFANTRY_SPY, INFANTRY_THIEF, INFANTRY_C1, INFANTRY_C2, INFANTRY_C3, INFANTRY_C4,
	INFANTRY_C5, INFANTRY_C6, INFANTRY_C7, INFANTRY_C8, INFANTRY_C9, INFANTRY_C10,
	INFANTRY_MOEBIUS, INFANTRY_DELPHI, INFANTRY_CHAN, INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_MTANK2, UNIT_LTANK, UNIT_APC,
	UNIT_MINELAYER, UNIT_JEEP, UNIT_HARVESTER, UNIT_ARTY, UNIT_MRJ, UNIT_MGG,
	UNIT_MCV, UNIT_V2_LAUNCHER, UNIT_TRUCK, UNIT_COUNT, UNIT_FIRST=0
} UnitType;
typedef enum VesselType : char {
	VESSEL_NONE=-1, VESSEL_GUNBOAT, VESSEL_DESTROYER, VESSEL_SUBMARINE,
	VESSEL_TRANSPORT, VESSEL_CRUISER, VESSEL_CARRIER, VESSEL_COUNT, VESSEL_FIRST=0
} VesselType;
typedef enum TemplateType : unsigned short {
	TEMPLATE_BRIDGE1=131, TEMPLATE_BRIDGE2=133, TEMPLATE_BRIDGE_1A=235,
	TEMPLATE_BRIDGE_1B=236, TEMPLATE_BRIDGE_2A=238, TEMPLATE_BRIDGE_2B=239,
	TEMPLATE_BRIDGE_3A=241, TEMPLATE_BRIDGE_3B=242, TEMPLATE_BRIDGE1H=378,
	TEMPLATE_BRIDGE2H=379
} TemplateType;
typedef enum GameEnum : unsigned char {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_SKIRMISH, GAME_TEN, GAME_MPATH, GAME_GLYPHX_MULTIPLAYER
} GameType;
typedef enum TEventType : unsigned char {
	TEVENT_NONE, TEVENT_PLAYER_ENTERED, TEVENT_SPIED, TEVENT_THIEVED,
	TEVENT_DISCOVERED, TEVENT_HOUSE_DISCOVERED, TEVENT_ATTACKED, TEVENT_DESTROYED,
	TEVENT_ANY, TEVENT_UNITS_DESTROYED, TEVENT_BUILDINGS_DESTROYED, TEVENT_ALL_DESTROYED,
	TEVENT_CREDITS, TEVENT_TIME, TEVENT_MISSION_TIMER_EXPIRED, TEVENT_NBUILDINGS_DESTROYED,
	TEVENT_NUNITS_DESTROYED, TEVENT_NOFACTORIES, TEVENT_EVAC_CIVILIAN, TEVENT_BUILD,
	TEVENT_BUILD_UNIT, TEVENT_BUILD_INFANTRY, TEVENT_BUILD_AIRCRAFT, TEVENT_LEAVES_MAP,
	TEVENT_ENTERS_ZONE, TEVENT_CROSS_HORIZONTAL, TEVENT_CROSS_VERTICAL, TEVENT_GLOBAL_SET,
	TEVENT_GLOBAL_CLEAR, TEVENT_FAKES_DESTROYED, TEVENT_LOW_POWER, TEVENT_ALL_BRIDGES_DESTROYED,
	TEVENT_BUILDING_EXISTS, TEVENT_COUNT, TEVENT_FIRST=0
} TEventType;
inline TARGET Build_Target(RTTIType kind, int value) { return (TARGET)(((TARGET)(unsigned char)kind << 24) | ((TARGET)value & 0xFFFFFF)); }
inline int Target_Value(TARGET t) { return (int)(t & 0xFFFFFF); }
inline RTTIType Target_Kind(TARGET t) { return (RTTIType)((unsigned char)(t >> 24)); }
inline bool Is_Target_Cell(TARGET t) { return Target_Kind(t) == RTTI_CELL; }
inline bool Is_Target_Object(TARGET t) { return t != TARGET_NONE && Target_Kind(t) != RTTI_CELL; }
inline int Coord_X(COORDINATE c) { return (int)(c & 0xFFFF); }
inline int Coord_Y(COORDINATE c) { return (int)((c >> 16) & 0xFFFF); }
inline COORDINATE XY_Coord(int x, int y) { return (COORDINATE)(((cnc_ulong)(x & 0xFFFF)) | (((cnc_ulong)(y & 0xFFFF)) << 16)); }
inline int Cell_X(CELL cell) { return ((int)cell & 0x7F); }
inline int Cell_Y(CELL cell) { return (((int)cell >> 7) & 0x7F); }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0x7F) | ((y & 0x7F) << 7)); }
inline COORDINATE Cell_Coord(CELL cell) { return XY_Coord(Cell_X(cell) * CELL_LEPTON_W + CELL_LEPTON_W / 2, Cell_Y(cell) * CELL_LEPTON_W + CELL_LEPTON_W / 2); }
inline CELL Coord_Cell(COORDINATE coord) { return XY_Cell((Coord_X(coord) >> 8) & 0xFF, (Coord_Y(coord) >> 8) & 0xFF); }
inline int Distance(COORDINATE a, COORDINATE b) { int dx = Coord_X(a) - Coord_X(b); int dy = Coord_Y(a) - Coord_Y(b); return (int)(sqrt((double)(dx * dx + dy * dy)) / 256.0); }
extern cnc_long Frame;
extern bool GameActive;
extern int ScenarioInit;
struct NoInitClass { public: void operator()(void) const {} };
struct CNCRec { int Kind; void *Obj; cnc_long A; cnc_long B; };
extern CNCRec CNC_Rec[512];
extern int CNC_RecN;
inline void CNC_Record(int kind, void *obj, cnc_long a, cnc_long b) { if (CNC_RecN < 512) { CNC_Rec[CNC_RecN].Kind = kind; CNC_Rec[CNC_RecN].Obj = obj; CNC_Rec[CNC_RecN].A = a; CNC_Rec[CNC_RecN].B = b; CNC_RecN++; } }
extern bool CNC_MissionRecruitable[64];
class FrameTimerClass {
	public:
		FrameTimerClass(void) {}
		cnc_ulong operator()(void) const { return (cnc_ulong)Frame; }
		operator cnc_ulong(void) const { return (cnc_ulong)Frame; }
};
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set = 0) : DelayTime(set), Started((cnc_ulong)Frame), WasStarted(false) {}
		CDTimerClass(NoInitClass const &) : DelayTime(0), Started(0), WasStarted(false) {}
		cnc_ulong Value(void) const { cnc_ulong remain = DelayTime; if (Started != 0xFFFFFFFFU) { cnc_ulong value = (cnc_ulong)Frame - Started; if (value < remain) return (remain - value); return 0; } return remain; }
		operator cnc_ulong(void) const { return Value(); }
		cnc_ulong operator()(void) const { return Value(); }
		CDTimerClass & operator=(cnc_ulong set) { DelayTime = set; Started = (cnc_ulong)Frame; WasStarted = true; return (*this); }
		cnc_ulong DelayTime;
		cnc_ulong Started;
		bool WasStarted;
};
template<class T>
class CCPtr {
	public:
		CCPtr(void) : Ptr(0) {}
		CCPtr(NoInitClass const &) : Ptr(0) {}
		CCPtr(T * ptr) : Ptr(ptr) {}
		operator T * (void) const { return Ptr; }
		T & operator * (void) const { return (*Ptr); }
		T * operator -> (void) const { return Ptr; }
		bool Is_Valid(void) const { return Ptr != 0; }
		bool operator == (CCPtr<T> const & r) const { return Ptr == r.Ptr; }
		bool operator != (CCPtr<T> const & r) const { return Ptr != r.Ptr; }
		bool operator == (T * r) const { return Ptr == r; }
		bool operator != (T * r) const { return Ptr != r; }
		CCPtr<T> & operator = (T * p) { Ptr = p; return (*this); }
		CCPtr<T> & operator = (CCPtr<T> const & r) { Ptr = r.Ptr; return (*this); }
		T * Ptr;
};
template<class T> bool operator == (T * l, CCPtr<T> const & r) { return l == (T *)r; }
template<class T> bool operator != (T * l, CCPtr<T> const & r) { return l != (T *)r; }
template<class T> bool operator == (CCPtr<T> const & l, T * r) { return (T *)l == r; }
template<class T> bool operator != (CCPtr<T> const & l, T * r) { return (T *)l != r; }
template<class T>
class SmartPtr {
	public:
		SmartPtr(void) : Ptr(0) {}
		SmartPtr(NoInitClass const &) : Ptr(0) {}
		SmartPtr(T * ptr) : Ptr(ptr) {}
		operator T * (void) const { return Ptr; }
		T & operator * (void) const { return (*Ptr); }
		T * operator -> (void) const { return Ptr; }
		bool operator == (T * r) const { return Ptr == r; }
		bool operator != (T * r) const { return Ptr != r; }
		SmartPtr<T> & operator = (T * p) { Ptr = p; return (*this); }
		SmartPtr<T> & operator = (SmartPtr<T> const & r) { Ptr = r.Ptr; return (*this); }
		T * Ptr;
};
class Straw;
class Pipe;
class MonoClass;
class WeaponTypeClass { public: WeaponTypeClass(void) {} };
class TechnoTypeClass {
	public:
		RTTIType IRTTI;
		int IType;
		WeaponTypeClass * PrimaryWeapon;
		SpeedType Speed;
		MPHType MaxSpeed;
		int ThreatRange;
		int MaxPassengersVal;
		TechnoTypeClass(void) : IRTTI(RTTI_NONE), IType(0), PrimaryWeapon(0), Speed(SPEED_NONE), MaxSpeed(MPH_IMMOBILE), ThreatRange(0), MaxPassengersVal(0) {}
		RTTIType What_Am_I(void) const { return IRTTI; }
		int Max_Passengers(void) const { return MaxPassengersVal; }
};
class InfantryTypeClass : public TechnoTypeClass { public: bool IsDog; InfantryTypeClass(void) : IsDog(false) {} };
class UnitTypeClass : public TechnoTypeClass { public: UnitTypeClass(void) {} };
class AircraftTypeClass : public TechnoTypeClass { public: bool IsFixedWing; AircraftTypeClass(void) : IsFixedWing(false) {} };
class VesselTypeClass : public TechnoTypeClass { public: VesselTypeClass(void) {} };
class BuildingTypeClass : public TechnoTypeClass { public: BuildingTypeClass(void) {} };
class TriggerTypeClass { public: TriggerTypeClass(void) {} };
class TeamMissionClass {
	public:
		TeamMissionType Mission;
		union {
			FormationType Formation;
			QuarryType Quarry;
			MissionType Mission;
			int Value;
		} Data;
		TeamMissionClass(void) : Mission(TMISSION_NONE), Data() { Data.Value = 0; }
};
class TeamMemberClass {
	public:
		int Quantity;
		TechnoTypeClass const * Class;
		TeamMemberClass(void) : Quantity(0), Class(0) {}
};
class HouseTypeClass {
	public:
		HousesType House;
		HouseTypeClass(void) : House(HOUSE_NONE) {}
};
class TeamTypeClass {
	public:
		char IniName[9];
		unsigned IsActive:1;
		unsigned IsRoundAbout:1;
		unsigned IsSuicide:1;
		unsigned IsAutocreate:1;
		unsigned IsPrebuilt:1;
		unsigned IsReinforcable:1;
		unsigned IsTransient:1;
		int RecruitPriority;
		unsigned char InitNum;
		unsigned char MaxAllowed;
		unsigned char Fear;
		HousesType House;
		CCPtr<TriggerTypeClass> Trigger;
		WAYPOINT Origin;
		int Number;
		int MissionCount;
		TeamMissionClass MissionList[20];
		int ClassCount;
		TeamMemberClass Members[5];
		unsigned char SaveLoadPadding[32];
		enum TeamTypeClassEnums { MAX_TEAM_CLASSCOUNT=5, MAX_TEAM_MISSIONS=20 };
		TeamTypeClass(void) : IsActive(1), IsRoundAbout(0), IsSuicide(0), IsAutocreate(0), IsPrebuilt(1), IsReinforcable(1), IsTransient(0), RecruitPriority(7), InitNum(0), MaxAllowed(0), Fear(0), House(HOUSE_NONE), Origin(-1), Number(0), MissionCount(0), ClassCount(0) { IniName[0] = 0; for (int i = 0; i < 32; i++) SaveLoadPadding[i] = 0; }
};
class HouseClass {
	public:
		HouseTypeClass const * Class;
		unsigned IsHuman:1;
		unsigned IsPlayerControl:1;
		bool AllyFlag;
		HouseClass(void) : Class(0), IsHuman(0), IsPlayerControl(0), AllyFlag(false) {}
		static HouseClass * As_Pointer(HousesType h);
		bool Is_Ally(HouseClass const * other) const { (void)other; return AllyFlag; }
};
extern HouseClass CNC_Houses[HOUSE_COUNT];
class TriggerClass {
	public:
		int AttachCount;
		TARGET TargetVal;
		bool SpringResult;
		TriggerClass(void) : AttachCount(0), TargetVal(TARGET_NONE), SpringResult(false) {}
		TriggerClass(CCPtr<TriggerTypeClass> const & t) : AttachCount(0), TargetVal(TARGET_NONE), SpringResult(false) { (void)t; CNC_Record(20, this, 0, 0); }
		bool Spring(TEventType ev) { (void)ev; return SpringResult; }
		TARGET As_Target(void) const { return TargetVal; }
};
class TeamClass;
class AbstractClass {
	public:
		RTTIType RTTI;
		int ID;
		unsigned IsActive:1;
		unsigned RTTIPad:7;
		AbstractClass(RTTIType rtti, int id) : RTTI(rtti), ID(id), RTTIPad(0) {}
		AbstractClass(NoInitClass const &) : RTTI(RTTI_NONE), ID(0), RTTIPad(0) {}
		RTTIType What_Am_I(void) const { return RTTI; }
		void Set_Active(void) { IsActive = 1; }
		TARGET As_Target(void) const { return Build_Target(RTTI, ID); }
		COORDINATE Center_Coord(void) const { return 0; }
		COORDINATE Target_Coord(void) const { return Center_Coord(); }
		int Distance(TARGET target) const;
};
class ObjectClass : public AbstractClass {
	public:
		COORDINATE Coord;
		int Strength;
		unsigned IsInLimbo:1;
		unsigned IsLocked:1;
		unsigned ObjPad:6;
		ObjectClass * Next;
		HousesType OwnerHouse;
		ObjectClass(RTTIType rtti, int id) : AbstractClass(rtti, id), Coord(0), Strength(0), IsInLimbo(0), IsLocked(0), ObjPad(0), Next(0), OwnerHouse(HOUSE_NONE) {}
		ObjectClass(NoInitClass const & x) : AbstractClass(x), Coord(0), Strength(0), IsInLimbo(0), IsLocked(0), ObjPad(0), Next(0), OwnerHouse(HOUSE_NONE) {}
		COORDINATE Center_Coord(void) const { return Coord; }
		COORDINATE Target_Coord(void) const { return Coord; }
		int Distance(TARGET target) const;
		int Distance(COORDINATE coord) const;
		int Distance(AbstractClass const * obj) const;
		HousesType Owner(void) const { return OwnerHouse; }
		bool Mark(MarkType mark) { CNC_Record(9, this, (cnc_long)mark, 0); return true; }
};
class MissionClass : public ObjectClass {
	public:
		MissionType Mission;
		MissionType SuspendedMission;
		MissionType MissionQueue;
		int Status;
		MissionClass(RTTIType rtti, int id) : ObjectClass(rtti, id), Mission(MISSION_NONE), SuspendedMission(MISSION_NONE), MissionQueue(MISSION_NONE), Status(0) {}
		MissionClass(NoInitClass const & x) : ObjectClass(x), Mission(MISSION_NONE), SuspendedMission(MISSION_NONE), MissionQueue(MISSION_NONE), Status(0) {}
		void Assign_Mission(MissionType m) { Mission = m; CNC_Record(1, this, (cnc_long)m, 0); }
		void Commence(void) { CNC_Record(6, this, 0, 0); }
		static bool Is_Recruitable_Mission(MissionType m) { if (m == MISSION_NONE) return true; if ((int)m < 0 || (int)m >= 64) return true; return CNC_MissionRecruitable[(int)m]; }
};
class TechnoClass : public MissionClass {
	public:
		CCPtr<HouseClass> House;
		TARGET TarCom;
		TARGET SuspendedTarCom;
		int Ammo;
		TechnoTypeClass const * TypePtr;
		TechnoClass(RTTIType rtti, int id) : MissionClass(rtti, id), House(0), TarCom(TARGET_NONE), SuspendedTarCom(TARGET_NONE), Ammo(0), TypePtr(0) {}
		TechnoClass(NoInitClass const & x) : MissionClass(x), House(0), TarCom(TARGET_NONE), SuspendedTarCom(TARGET_NONE), Ammo(0), TypePtr(0) {}
		TechnoTypeClass const & Class_Of(void) const { return (*TypePtr); }
		TechnoTypeClass const * Techno_Type_Class(void) const { return TypePtr; }
		void Assign_Target(TARGET t) { TarCom = t; CNC_Record(2, this, (cnc_long)t, 0); }
		bool In_Range(COORDINATE coord, int which) const { (void)coord; (void)which; return false; }
		bool In_Radio_Contact(void) const { return false; }
		int Risk(void) const { return 0; }
};
class FootClass : public TechnoClass {
	public:
		TARGET NavCom;
		TARGET SuspendedNavCom;
		TARGET ArchiveTarget;
		CCPtr<TeamClass> Team;
		FootClass * Member;
		CCPtr<TriggerClass> Trigger;
		unsigned IsInitiated:1;
		unsigned IsFormationMove:1;
		unsigned IsScanLimited:1;
		unsigned IsALoaner:1;
		unsigned FootPad:4;
		int IronCurtainCountDown;
		int MoebiusCountDown;
		int Group;
		int XFormOffset;
		int YFormOffset;
		SpeedType FormationSpeed;
		MPHType FormationMaxSpeed;
		int RiskVal;
		bool InRadio;
		bool WeaponEquipped;
		TARGET GreatestThreatVal;
		MoveType CanEnterResult;
		CELL SafetyCell;
		CELL AdjustDestCell;
		bool HasAdjustDest;
		FootClass * Attached;
		FootClass(RTTIType rtti, int id) : TechnoClass(rtti, id), NavCom(TARGET_NONE), SuspendedNavCom(TARGET_NONE), ArchiveTarget(TARGET_NONE), Team(0), Member(0), Trigger(0), IsInitiated(0), IsFormationMove(0), IsScanLimited(0), IsALoaner(0), FootPad(0), IronCurtainCountDown(0), MoebiusCountDown(0), Group(0), XFormOffset(0), YFormOffset(0), FormationSpeed(SPEED_NONE), FormationMaxSpeed(MPH_IMMOBILE), RiskVal(0), InRadio(false), WeaponEquipped(false), GreatestThreatVal(TARGET_NONE), CanEnterResult(MOVE_OK), SafetyCell(-1), AdjustDestCell(-1), HasAdjustDest(false), Attached(0) {}
		FootClass(NoInitClass const & x) : TechnoClass(x), NavCom(TARGET_NONE), SuspendedNavCom(TARGET_NONE), ArchiveTarget(TARGET_NONE), Team(0), Member(0), Trigger(0), IsInitiated(0), IsFormationMove(0), IsScanLimited(0), IsALoaner(0), FootPad(0), IronCurtainCountDown(0), MoebiusCountDown(0), Group(0), XFormOffset(0), YFormOffset(0), FormationSpeed(SPEED_NONE), FormationMaxSpeed(MPH_IMMOBILE), RiskVal(0), InRadio(false), WeaponEquipped(false), GreatestThreatVal(TARGET_NONE), CanEnterResult(MOVE_OK), SafetyCell(-1), AdjustDestCell(-1), HasAdjustDest(false), Attached(0) {}
		void Assign_Destination(TARGET t) { NavCom = t; CNC_Record(3, this, (cnc_long)t, 0); }
		void Enter_Idle_Mode(void) { Mission = MISSION_GUARD; CNC_Record(4, this, 0, 0); }
		void Attach_Trigger(CCPtr<TriggerClass> t) { Trigger = t; CNC_Record(5, this, (cnc_long)(void*)t.Ptr, 0); }
		bool Is_Something_Attached(void) const { return Attached != 0; }
		FootClass * Attached_Object(void) const { return Attached; }
		bool In_Radio_Contact(void) const { return InRadio; }
		int Risk(void) const { return RiskVal; }
		TARGET Greatest_Threat(ThreatType threat) const { (void)threat; return GreatestThreatVal; }
		bool Is_Weapon_Equipped(void) const { return WeaponEquipped; }
		MoveType Can_Enter_Cell(CELL cell) const { (void)cell; return CanEnterResult; }
		CELL Safety_Point(CELL from, CELL near_cell, int a, int b) const { (void)from; (void)near_cell; (void)a; (void)b; return SafetyCell; }
		CELL Adjust_Dest(CELL cell) const { return HasAdjustDest ? AdjustDestCell : cell; }
		void Transmit_Message(RadioMessageType msg) { CNC_Record(8, this, (cnc_long)msg, 0); }
};
class InfantryClass : public FootClass {
	public:
		InfantryType Type;
		InfantryTypeClass const * Class;
		InfantryClass(int id) : FootClass(RTTI_INFANTRY, id), Type(INFANTRY_NONE), Class(0) {}
		bool operator == (InfantryType t) const { return Type == t; }
		bool operator != (InfantryType t) const { return Type != t; }
		void Do_Action(DoType action) { CNC_Record(7, this, (cnc_long)action, 0); }
};
class UnitClass : public FootClass {
	public:
		UnitType Type;
		UnitTypeClass const * Class;
		UnitClass(int id) : FootClass(RTTI_UNIT, id), Type(UNIT_NONE), Class(0) {}
		bool operator == (UnitType t) const { return Type == t; }
		bool operator != (UnitType t) const { return Type != t; }
		void Teleport_To(CELL cell) { Coord = Cell_Coord(cell); CNC_Record(11, this, (cnc_long)cell, 0); }
};
class AircraftClass : public FootClass {
	public:
		AircraftTypeClass const * Class;
		int Height;
		AircraftClass(int id) : FootClass(RTTI_AIRCRAFT, id), Class(0), Height(0) {}
};
class VesselClass : public FootClass {
	public:
		VesselType Type;
		VesselTypeClass const * Class;
		VesselClass(int id) : FootClass(RTTI_VESSEL, id), Type(VESSEL_NONE), Class(0) {}
		bool operator == (VesselType t) const { return Type == t; }
		bool operator != (VesselType t) const { return Type != t; }
};
class BuildingClass : public TechnoClass {
	public:
		StructType Type;
		BuildingTypeClass const * Class;
		BuildingClass(int id) : TechnoClass(RTTI_BUILDING, id), Type(STRUCT_NONE), Class(0) {}
		bool operator == (StructType t) const { return Type == t; }
		bool operator != (StructType t) const { return Type != t; }
};
class CellClass {
	public:
		TemplateType TType;
		ObjectClass * Obj;
		BuildingClass * Bldg;
		int ThreatVal;
		bool InRadarVal;
		CellClass(void) : TType((TemplateType)0), Obj(0), Bldg(0), ThreatVal(0), InRadarVal(false) {}
		ObjectClass * Cell_Object(void) const { return Obj; }
		BuildingClass * Cell_Building(void) const { return Bldg; }
};
class MapClass {
	public:
		CellClass Cells[16384];
		MapClass(void) {}
		CellClass & operator[](CELL cell) { return Cells[((unsigned short)cell) & 0x3FFF]; }
		CellClass const & operator[](CELL cell) const { return Cells[((unsigned short)cell) & 0x3FFF]; }
		CellClass & operator[](COORDINATE coord) { return Cells[((unsigned short)Coord_Cell(coord)) & 0x3FFF]; }
		CellClass const & operator[](COORDINATE coord) const { return Cells[((unsigned short)Coord_Cell(coord)) & 0x3FFF]; }
		int Cell_Threat(CELL cell, HousesType house) const { (void)house; return Cells[((unsigned short)cell) & 0x3FFF].ThreatVal; }
		CELL Nearby_Location(CELL cell, SpeedType speed) const { (void)speed; return cell; }
		bool In_Radar(CELL cell) const { return Cells[((unsigned short)cell) & 0x3FFF].InRadarVal; }
};
extern MapClass Map;
struct TeamFormDataStruct;
extern TeamFormDataStruct TeamFormData[HOUSE_COUNT];
class ScenarioClass {
	public:
		CELL Waypoint[256];
		ScenarioClass(void) { for (int i = 0; i < 256; i++) Waypoint[i] = 0; }
		void Set_Global_To(int v, bool on) { CNC_Record(10, this, (cnc_long)v, on ? 1 : 0); }
		bool Do_BW_Fade(void) { CNC_Record(12, this, 0, 0); return true; }
};
extern ScenarioClass Scen;
class RulesClass {
	public:
		int StrayDistance;
		int SuspendDelay;
		int PatrolTime;
		int IronCurtainDuration;
		RulesClass(void) : StrayDistance(2), SuspendDelay(0), PatrolTime(1), IronCurtainDuration(0) {}
};
extern RulesClass Rule;
class SessionClass { public: GameType Type; SessionClass(void) : Type(GAME_NORMAL) {} };
extern SessionClass Session;
class TeamHeap {
	public:
		bool Active[CNC_TEAM_MAX];
		TeamHeap(void) { for (int i = 0; i < CNC_TEAM_MAX; i++) Active[i] = false; }
		void * Allocate(void);
		int Free(TeamClass * p);
		void Free_All(void);
		int Count(void) const;
		TeamClass * Ptr(int index) const;
		int ID(TeamClass const * p) const;
};
extern TeamHeap Teams;
template<class T>
class CNCList {
	public:
		T * P[CNC_TEAM_MAX];
		int N;
		CNCList(void) : N(0) { for (int i = 0; i < CNC_TEAM_MAX; i++) P[i] = 0; }
		int Count(void) const { return N; }
		T * Ptr(int index) const { return P[index]; }
		T * operator[](int index) const { return P[index]; }
		void Register(T * p) { if (N < CNC_TEAM_MAX) P[N++] = p; }
		void Clear(void) { N = 0; for (int i = 0; i < CNC_TEAM_MAX; i++) P[i] = 0; }
};
extern CNCList<BuildingClass> Buildings;
extern CNCList<InfantryClass> Infantry;
extern CNCList<UnitClass> Units;
extern CNCList<AircraftClass> Aircraft;
extern CNCList<VesselClass> Vessels;
extern CNCList<TriggerClass> LogicTriggers;
void CNC_Register(ObjectClass * obj);
TechnoClass * As_Techno(TARGET target, bool check_active = true);
bool Target_Legal(TARGET target);
COORDINATE As_Coord(TARGET target);
CELL As_Cell(TARGET target);
TARGET As_Target(CELL cell);
TARGET As_Target(COORDINATE coord);
bool Percent_Chance(int percent);
void Sound_Effect(int sound, COORDINATE coord);
#endif
