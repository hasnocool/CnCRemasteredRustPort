#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/TEAM.CPP needs (TeamClass, the 1995 TD team AI).
// Foreign collaborators are de-virtualised to the surface TEAM.CPP reaches,
// with shipped semantics where the TU's logic depends on them:
//  * TARGET encoding (TARGET.H/DEFINES.H:1651): unsigned short, mantissa
//    12 bits, kind<<12 | value; KindType CELL=1, UNIT=2, INFANTRY=3,
//    BUILDING=4, AIRCRAFT=6, TEAM=11. CNC_KindOf maps RTTI to KindType so
//    the registry and As_Target agree (self-consistent packing).
//  * Coordinates (INLINE.H): COORDINATE ulong, X lepton word low, Y high;
//    CELL short, X 7b low, Y 7b. Cell_Coord centres at lepton 128.
//  * TCountDownTimerClass (FTIMER.H): Set stores delay+start frame,
//    Clear sets Started=-1/Delay=0, Time is remaining ticks, Expired is
//    Time()==0.
//  * Random_Pick: deterministic low (shipped is random; the only use
//    picks DO_GESTURE1/2, recorded either way).
//  * Distance: Euclidean lepton distance >> 8 (cell units), integer.
//  * FootClass::Enter_Idle_Mode: records + Mission=MISSION_GUARD (stub
//    stand-in; shipped sets idle handling in FOOT.CPP).
//  * Heaps are fixed 64-slot dense lists; Teams pool is 64 TeamClass
//    slots; TeamTypes is a 64-entry pointer registry (ID by identity).
//  * Waypoint[WAYPT_COUNT=28] global (EXTERNS.H:165, DEFINES.H enum).
#ifndef TEAMTDSTUB_H
#define TEAMTDSTUB_H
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
#define ICON_LEPTON_W 256
#define TEAMTYPE_MAX 60
#define WAYPT_COUNT 28
#define CNC_TEAM_MAX 64
typedef unsigned short TARGET;
#define TARGET_NONE ((TARGET)0)
typedef enum KindType : unsigned char {
	KIND_NONE=0, KIND_CELL, KIND_UNIT, KIND_INFANTRY, KIND_BUILDING,
	KIND_TERRAIN, KIND_AIRCRAFT, KIND_TEMPLATE, KIND_BULLET, KIND_ANIMATION,
	KIND_TRIGGER, KIND_TEAM, KIND_TEAMTYPE
} KindType;
typedef cnc_ulong COORDINATE;
typedef signed short CELL;
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE,
	RTTI_SMUDGETYPE, RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE, RTTI_OBJECT, RTTI_SPECIAL
} RTTIType;
inline int CNC_KindOf(RTTIType rtti) {
	switch (rtti) {
		case RTTI_INFANTRY: return KIND_INFANTRY;
		case RTTI_UNIT: return KIND_UNIT;
		case RTTI_AIRCRAFT: return KIND_AIRCRAFT;
		case RTTI_BUILDING: return KIND_BUILDING;
		case RTTI_TEAM: return KIND_TEAM;
		default: return (int)rtti;
	}
}
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;
typedef enum MissionType : char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER,
	MISSION_CAPTURE, MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN,
	MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT, MISSION_TIMED_HUNT,
	MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_COUNT, MISSION_FIRST=0
} MissionType;
typedef enum TeamMissionType : char {
	TMISSION_NONE=-1, TMISSION_ATTACKBASE, TMISSION_ATTACKUNITS,
	TMISSION_ATTACKCIVILIANS, TMISSION_RAMPAGE, TMISSION_DEFENDBASE,
	TMISSION_MOVE, TMISSION_MOVECELL, TMISSION_RETREAT, TMISSION_GUARD,
	TMISSION_LOOP, TMISSION_ATTACKTARCOM, TMISSION_UNLOAD, TMISSION_COUNT,
	TMISSION_FIRST=0
} TeamMissionType;
typedef enum ThreatType : unsigned short {
	THREAT_NORMAL=0x0000, THREAT_RANGE=0x0001, THREAT_AREA=0x0002,
	THREAT_AIR=0x0004, THREAT_INFANTRY=0x0008, THREAT_VEHICLES=0x0010,
	THREAT_BUILDINGS=0x0020, THREAT_TIBERIUM=0x0040, THREAT_BOATS=0x0080,
	THREAT_CIVILIANS=0x0100, THREAT_CAPTURE=0x0200
} ThreatType;
inline ThreatType operator|(ThreatType a, ThreatType b) { return (ThreatType)((int)a | (int)b); }
typedef enum ResultType : unsigned char {
	RESULT_NONE, RESULT_LIGHT, RESULT_HALF, RESULT_MAJOR, RESULT_DESTROYED
} ResultType;
typedef enum DoType : char {
	DO_NOTHING=-1, DO_STAND_READY=0, DO_STAND_GUARD, DO_PRONE, DO_WALK,
	DO_FIRE_WEAPON, DO_LIE_DOWN, DO_CRAWL, DO_GET_UP, DO_FIRE_PRONE,
	DO_IDLE1, DO_IDLE2, DO_ON_GUARD, DO_FIGHT_READY, DO_PUNCH, DO_KICK,
	DO_PUNCH_HIT1, DO_PUNCH_HIT2, DO_KICK_HIT1, DO_KICK_HIT2, DO_KICK_DEATH,
	DO_READY_WEAPON, DO_GUN_DEATH, DO_EXPLOSION_DEATH, DO_EXPLOSION2_DEATH,
	DO_GRENADE_DEATH, DO_FIRE_DEATH, DO_GESTURE1, DO_SALUTE1, DO_GESTURE2,
	DO_SALUTE2, DO_PULL_GUN, DO_PLEAD, DO_PLEAD_DEATH, DO_COUNT, DO_FIRST=0
} DoType;
typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_WEAP, STRUCT_GTOWER, STRUCT_ATOWER, STRUCT_OBELISK,
	STRUCT_RADAR, STRUCT_TURRET, STRUCT_CONST, STRUCT_REFINERY, STRUCT_STORAGE,
	STRUCT_HELIPAD, STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER,
	STRUCT_ADVANCED_POWER, STRUCT_HOSPITAL, STRUCT_BARRACKS, STRUCT_TANKER,
	STRUCT_REPAIR, STRUCT_BIO_LAB, STRUCT_HAND, STRUCT_TEMPLE, STRUCT_EYE,
	STRUCT_MISSION, STRUCT_COUNT
} StructType;
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4,
	INFANTRY_E5, INFANTRY_E7, INFANTRY_RAMBO, INFANTRY_C1, INFANTRY_C2,
	INFANTRY_C3, INFANTRY_C4, INFANTRY_C5, INFANTRY_C6, INFANTRY_C7,
	INFANTRY_C8, INFANTRY_C9, INFANTRY_C10, INFANTRY_MOEBIUS, INFANTRY_DELPHI,
	INFANTRY_CHAN, INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_LTANK, UNIT_STANK, UNIT_FTANK,
	UNIT_VICE, UNIT_APC, UNIT_MLRS, UNIT_JEEP, UNIT_BUGGY, UNIT_HARVESTER,
	UNIT_ARTY, UNIT_MSAM, UNIT_HOVER, UNIT_MHQ, UNIT_GUNBOAT, UNIT_MCV,
	UNIT_BIKE, UNIT_TRIC, UNIT_TREX, UNIT_RAPT, UNIT_STEG, UNIT_COUNT,
	UNIT_FIRST=0
} UnitType;
typedef enum WeaponType : char { WEAPON_NONE=-1, WEAPON_COUNT, WEAPON_FIRST=WEAPON_NONE } WeaponType;
inline TARGET Build_Target(int kind, int value) { return (TARGET)(((unsigned)kind << 12) | ((unsigned)value & 0xFFF)); }
inline int Target_Value(TARGET t) { return (int)(t & 0xFFF); }
inline int Target_Kind(TARGET t) { return (int)((t >> 12) & 0xF); }
inline bool Is_Target_Cell(TARGET t) { return Target_Kind(t) == KIND_CELL; }
inline bool Is_Target_Object(TARGET t) { return t != TARGET_NONE && Target_Kind(t) != KIND_CELL; }
inline int Coord_X(COORDINATE c) { return (int)(c & 0xFFFF); }
inline int Coord_Y(COORDINATE c) { return (int)((c >> 16) & 0xFFFF); }
inline COORDINATE XY_Coord(int x, int y) { return (COORDINATE)(((cnc_ulong)(x & 0xFFFF)) | (((cnc_ulong)(y & 0xFFFF)) << 16)); }
inline int Cell_X(CELL cell) { return ((int)cell & 0x7F); }
inline int Cell_Y(CELL cell) { return (((int)cell >> 7) & 0x7F); }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0x7F) | ((y & 0x7F) << 7)); }
inline COORDINATE Cell_Coord(CELL cell) { return XY_Coord(Cell_X(cell) * CELL_LEPTON_W + CELL_LEPTON_W / 2, Cell_Y(cell) * CELL_LEPTON_W + CELL_LEPTON_W / 2); }
inline CELL Coord_Cell(COORDINATE coord) { return XY_Cell((Coord_X(coord) >> 8) & 0xFF, (Coord_Y(coord) >> 8) & 0xFF); }
inline int Distance(COORDINATE a, COORDINATE b) { int dx = Coord_X(a) - Coord_X(b); int dy = Coord_Y(a) - Coord_Y(b); return (int)(sqrt((double)(dx * dx + dy * dy)) / 256.0); }
inline int Distance(CELL a, CELL b) { return Distance(Cell_Coord(a), Cell_Coord(b)); }
extern cnc_long Frame;
extern bool GameActive;
extern int ScenarioInit;
extern CELL Waypoint[WAYPT_COUNT];
struct NoInitClass { public: void operator()(void) const {} };
struct CNCRec { int Kind; void *Obj; cnc_long A; cnc_long B; };
extern CNCRec CNC_Rec[512];
extern int CNC_RecN;
inline void CNC_Record(int kind, void *obj, cnc_long a, cnc_long b) { if (CNC_RecN < 512) { CNC_Rec[CNC_RecN].Kind = kind; CNC_Rec[CNC_RecN].Obj = obj; CNC_Rec[CNC_RecN].A = a; CNC_Rec[CNC_RecN].B = b; CNC_RecN++; } }
class FileClass;
class TCountDownTimerClass {
	public:
		TCountDownTimerClass(cnc_long set = 0) { Set(set); }
		TCountDownTimerClass(NoInitClass const &) : Started(0), DelayTime(0) {}
		operator cnc_long(void) const { return Time(); }
		void Set(cnc_long set) { Started = Frame; DelayTime = set; }
		void Clear(void) { Started = -1; DelayTime = 0; }
		cnc_long Get_Start(void) const { return Started; }
		cnc_long Get_Delay(void) const { return DelayTime; }
		bool Active(void) const { return Started != -1; }
		int Expired(void) const { return Time() == 0; }
		cnc_long Time(void) const { cnc_long remain = DelayTime - (Frame - Started); if (remain < 0) remain = 0; return remain; }
		TCountDownTimerClass & operator=(cnc_long set) { Set(set); return (*this); }
		cnc_long Started;
		cnc_long DelayTime;
};
class TechnoTypeClass {
	public:
		RTTIType IRTTI;
		int IType;
		WeaponType Primary;
		int ThreatRange;
		int MaxPassengersVal;
		TechnoTypeClass(void) : IRTTI(RTTI_NONE), IType(0), Primary(WEAPON_NONE), ThreatRange(0), MaxPassengersVal(0) {}
		RTTIType What_Am_I(void) const { return IRTTI; }
		int Max_Passengers(void) const { return MaxPassengersVal; }
};
class InfantryTypeClass : public TechnoTypeClass { public: bool IsDog; InfantryTypeClass(void) : TechnoTypeClass(), IsDog(false) {} };
class UnitTypeClass : public TechnoTypeClass { public: UnitTypeClass(void) : TechnoTypeClass() {} };
class AircraftTypeClass : public TechnoTypeClass { public: bool IsFixedWing; AircraftTypeClass(void) : TechnoTypeClass(), IsFixedWing(false) {} };
class BuildingTypeClass : public TechnoTypeClass { public: BuildingTypeClass(void) : TechnoTypeClass() {} };
typedef struct TeamMissionTag {
	TeamMissionType Mission;
	int Argument;
	TeamMissionTag(void) : Mission(TMISSION_NONE), Argument(0) {}
} TeamMissionStruct;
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
		unsigned IsLearning:1;
		unsigned IsSuicide:1;
		unsigned IsAutocreate:1;
		unsigned IsMercenary:1;
		unsigned IsPrebuilt:1;
		unsigned IsReinforcable:1;
		unsigned IsTransient:1;
		int RecruitPriority;
		unsigned char InitNum;
		unsigned char MaxAllowed;
		unsigned char Fear;
		HousesType House;
		int MissionCount;
		TeamMissionStruct MissionList[20];
		unsigned char ClassCount;
		TechnoTypeClass const * Class[5];
		unsigned char DesiredNum[5];
		unsigned char SaveLoadPadding[32];
		enum TeamTypeClassEnums { MAX_TEAM_CLASSCOUNT=5, MAX_TEAM_MISSIONS=20 };
		TeamTypeClass(void) : IsActive(0), IsRoundAbout(0), IsLearning(0), IsSuicide(0), IsAutocreate(0), IsMercenary(0), IsPrebuilt(1), IsReinforcable(1), IsTransient(0), RecruitPriority(7), InitNum(0), MaxAllowed(0), Fear(0), House(HOUSE_NONE), MissionCount(0), ClassCount(0) { IniName[0] = 0; for (int i = 0; i < 5; i++) { Class[i] = 0; DesiredNum[i] = 0; } for (int i = 0; i < 32; i++) SaveLoadPadding[i] = 0; }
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
class TeamClass;
class AbstractClass {
	public:
		RTTIType RTTI;
		int ID;
		unsigned IsActive:1;
		unsigned RTTIPad:7;
		AbstractClass(void) : RTTI(RTTI_NONE), ID(0), RTTIPad(0) {}
		AbstractClass(RTTIType rtti, int id) : RTTI(rtti), ID(id), RTTIPad(0) {}
		AbstractClass(NoInitClass const &) : RTTI(RTTI_NONE), ID(0), RTTIPad(0) {}
		RTTIType What_Am_I(void) const { return RTTI; }
		void Set_Active(void) { IsActive = 1; }
		void Delete_This(void);
		TARGET As_Target(void) const { return Build_Target(CNC_KindOf(RTTI), ID); }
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
		int Distance(CELL cell) const;
		int Distance(AbstractClass const * obj) const;
		HousesType Owner(void) const { return OwnerHouse; }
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
};
class TechnoClass : public MissionClass {
	public:
		HouseClass * House;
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
		TeamClass * Team;
		FootClass * Member;
		unsigned IsInitiated:1;
		unsigned IsALoaner:1;
		unsigned FootPad:6;
		int RiskVal;
		bool InRadio;
		TARGET GreatestThreatVal;
		CELL SafetyCell;
		FootClass * Attached;
		FootClass(RTTIType rtti, int id) : TechnoClass(rtti, id), NavCom(TARGET_NONE), SuspendedNavCom(TARGET_NONE), ArchiveTarget(TARGET_NONE), Team(0), Member(0), IsInitiated(0), IsALoaner(0), FootPad(0), RiskVal(0), InRadio(false), GreatestThreatVal(TARGET_NONE), SafetyCell(-1), Attached(0) {}
		FootClass(NoInitClass const & x) : TechnoClass(x), NavCom(TARGET_NONE), SuspendedNavCom(TARGET_NONE), ArchiveTarget(TARGET_NONE), Team(0), Member(0), IsInitiated(0), IsALoaner(0), FootPad(0), RiskVal(0), InRadio(false), GreatestThreatVal(TARGET_NONE), SafetyCell(-1), Attached(0) {}
		void Assign_Destination(TARGET t) { NavCom = t; CNC_Record(3, this, (cnc_long)t, 0); }
		void Enter_Idle_Mode(void) { Mission = MISSION_GUARD; CNC_Record(4, this, 0, 0); }
		bool Is_Something_Attached(void) const { return Attached != 0; }
		FootClass * Attached_Object(void) const { return Attached; }
		bool In_Radio_Contact(void) const { return InRadio; }
		int Risk(void) const { return RiskVal; }
		TARGET Greatest_Threat(ThreatType threat) const { (void)threat; return GreatestThreatVal; }
		CELL Safety_Point(CELL from, CELL near_cell, int a, int b) const { (void)from; (void)near_cell; (void)a; (void)b; return SafetyCell; }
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
};
class AircraftClass : public FootClass {
	public:
		AircraftTypeClass const * Class;
		int Altitude;
		bool LZClearVal;
		TARGET NewLZVal;
		AircraftClass(int id) : FootClass(RTTI_AIRCRAFT, id), Class(0), Altitude(0), LZClearVal(false), NewLZVal(TARGET_NONE) {}
		bool Is_LZ_Clear(TARGET target) const { (void)target; return LZClearVal; }
		TARGET New_LZ(TARGET target, bool force) const { (void)target; (void)force; return NewLZVal; }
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
		int ThreatVal;
		CellClass(void) : ThreatVal(0) {}
};
class MapClass {
	public:
		CellClass Cells[16384];
		MapClass(void) {}
		int Cell_Threat(CELL cell, HousesType house) const { (void)house; return Cells[((unsigned short)cell) & 0x3FFF].ThreatVal; }
		int Cell_Distance(CELL a, CELL b) const { return Distance(a, b); }
};
extern MapClass Map;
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
class TeamTypeHeap {
	public:
		TeamTypeClass * Regs[CNC_TEAM_MAX];
		int N;
		TeamTypeHeap(void) : N(0) { for (int i = 0; i < CNC_TEAM_MAX; i++) Regs[i] = 0; }
		void Register(TeamTypeClass * p) { if (N < CNC_TEAM_MAX) Regs[N++] = p; }
		int ID(TeamTypeClass const * p) const { for (int i = 0; i < N; i++) if (Regs[i] == p) return i; return -1; }
};
extern TeamTypeHeap TeamTypes;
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
void CNC_Register(ObjectClass * obj);
TechnoClass * As_Techno(TARGET target, bool check_active = true);
bool Target_Legal(TARGET target);
COORDINATE As_Coord(TARGET target);
CELL As_Cell(TARGET target);
TARGET As_Target(CELL cell);
TARGET As_Target(COORDINATE coord);
int Random_Pick(int low, int high);
#endif
