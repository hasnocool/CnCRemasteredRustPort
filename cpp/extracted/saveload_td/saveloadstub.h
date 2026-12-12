#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/SAVELOAD.CPP needs. Measured (shipped): 542 own live
// lines. All macro classes padded to 64 bytes so SAVEGAME_VERSION matches
// between the C++ and Rust translations.
#ifndef SAVELOADSTUB_H
#define SAVELOADSTUB_H
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define DESCRIP_MAX 44
#define LAYER_COUNT 3
#define READ 0
#define WRITE 1
#ifndef SEEK_CUR
#define SEEK_CUR 1
#endif
inline int stricmp(char const * a, char const * b) {
	if (!a || !b) return (a == b) ? 0 : (a ? 1 : -1);
	while (*a && *b) { int ca = tolower((unsigned char)*a); int cb = tolower((unsigned char)*b); if (ca != cb) return ca-cb; a++; b++; }
	return tolower((unsigned char)*a) - tolower((unsigned char)*b);
}
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6,
	HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4, INFANTRY_E5,
	INFANTRY_E7, INFANTRY_RAMBO, INFANTRY_C1, INFANTRY_C2, INFANTRY_C3, INFANTRY_C4,
	INFANTRY_C5, INFANTRY_C6, INFANTRY_C7, INFANTRY_C8, INFANTRY_C9, INFANTRY_C10,
	INFANTRY_MOEBIUS, INFANTRY_DELPHI, INFANTRY_CHAN,
	INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_LTANK, UNIT_STANK, UNIT_FTANK,
	UNIT_VICE, UNIT_APC, UNIT_MLRS, UNIT_JEEP, UNIT_BUGGY, UNIT_HARVESTER,
	UNIT_ARTY, UNIT_MSAM, UNIT_HOVER, UNIT_MHQ, UNIT_GUNBOAT, UNIT_MCV,
	UNIT_BIKE, UNIT_TRIC, UNIT_TREX, UNIT_RAPT, UNIT_STEG,
	UNIT_COUNT, UNIT_FIRST=0
} UnitType;
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT, AIRCRAFT_A10, AIRCRAFT_HELICOPTER, AIRCRAFT_CARGO, AIRCRAFT_ORCA,
	AIRCRAFT_COUNT, AIRCRAFT_NONE=-1, AIRCRAFT_FIRST=0
} AircraftType;
typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_WEAP, STRUCT_GTOWER, STRUCT_ATOWER, STRUCT_OBELISK,
	STRUCT_RADAR, STRUCT_TURRET, STRUCT_CONST, STRUCT_REFINERY, STRUCT_STORAGE,
	STRUCT_HELIPAD, STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER, STRUCT_ADVANCED_POWER,
	STRUCT_HOSPITAL, STRUCT_BARRACKS, STRUCT_TANKER, STRUCT_REPAIR, STRUCT_BIO_LAB,
	STRUCT_HAND, STRUCT_TEMPLE, STRUCT_EYE, STRUCT_MISSION,
	STRUCT_V01, STRUCT_V02, STRUCT_V03, STRUCT_V04, STRUCT_V05, STRUCT_V06, STRUCT_V07,
	STRUCT_V08, STRUCT_V09, STRUCT_V10, STRUCT_V11, STRUCT_V12, STRUCT_V13, STRUCT_V14,
	STRUCT_V15, STRUCT_V16, STRUCT_V17, STRUCT_V18, STRUCT_PUMP, STRUCT_V20, STRUCT_V21,
	STRUCT_V22, STRUCT_V23, STRUCT_V24, STRUCT_V25, STRUCT_V26, STRUCT_V27, STRUCT_V28,
	STRUCT_V29, STRUCT_V30, STRUCT_V31, STRUCT_V32, STRUCT_V33, STRUCT_V34, STRUCT_V35,
	STRUCT_V36, STRUCT_V37, STRUCT_SANDBAG_WALL, STRUCT_CYCLONE_WALL, STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL, STRUCT_WOOD_WALL,
	STRUCT_COUNT, STRUCT_FIRST=0
} StructType;
typedef uint16_t TARGET;
typedef enum KindType : unsigned char {
	KIND_NONE, KIND_CELL, KIND_UNIT, KIND_INFANTRY, KIND_BUILDING, KIND_TERRAIN,
	KIND_AIRCRAFT, KIND_TEMPLATE, KIND_BULLET, KIND_ANIMATION, KIND_TRIGGER,
	KIND_TEAM, KIND_TEAMTYPE
} KindType;
inline TARGET Build_Target(KindType kind, int value) { return (TARGET)((((unsigned)kind) << 12) | (unsigned)value); }
inline KindType Target_Kind(TARGET a) { return (KindType)(((unsigned)a) >> 12); }
inline unsigned Target_Value(TARGET a) { return (((unsigned)a) & 0xFFF); }
typedef int16_t CELL;
typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE=-1, SCEN_PLAYER_GDI, SCEN_PLAYER_NOD, SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER, SCEN_PLAYER_COUNT, SCEN_PLAYER_FIRST=0
} ScenarioPlayerType;
typedef enum ScenarioDirType : char { SCEN_DIR_NONE=-1, SCEN_DIR_EAST, SCEN_DIR_WEST, SCEN_DIR_COUNT, SCEN_DIR_FIRST=0 } ScenarioDirType;
typedef enum ScenarioVarType : char {
	SCEN_VAR_NONE=-1, SCEN_VAR_A, SCEN_VAR_B, SCEN_VAR_C, SCEN_VAR_D, SCEN_VAR_COUNT, SCEN_VAR_LOSE, SCEN_VAR_FIRST=0
} ScenarioVarType;
typedef enum GameType : char { GAME_NORMAL, GAME_MPLAYER, GAME_COUNT } GameType;
class FileClass {
	public:
		char Name[64];
		cnc_long Pos;
		int Mode;
		bool IsOpen;
		FileClass(void) : Pos(0), Mode(0), IsOpen(false) { Name[0] = '\0'; }
		int Open(char const *filename, int rights=READ);
		int Open(int rights=READ);
		cnc_long Seek(cnc_long pos, int dir=SEEK_CUR);
		cnc_long Size(void);
		int Read(void *buf, int size);
		int Write(const void *buf, int size);
		void Close(void);
};
class RawFileClass : public FileClass {};
void CNC_File_Put(const char *name, const unsigned char *data, cnc_long len);
cnc_long CNC_File_Get(const char *name, unsigned char *buf, cnc_long cap);
void CNC_File_ClearAll(void);
int CNC_File_Exists(const char *name);
void CNC_File_FailOpen_Set(int v);
void CNC_File_FailWrite_Set(int v);
void CNC_Record_Call(const char *what);
int CNC_Record_Count(void);
const char *CNC_Record_At(int i);
void CNC_Record_Clear(void);
class ObjectTypeClass {
	public:
		char Pad[64];
		ObjectTypeClass(void) { memset(Pad, 0, sizeof Pad); }
		short const * Occupy_List(bool) const;
};
class ObjectClass {
	public:
		TARGET ITarget;
		ObjectTypeClass *IOType;
		char Pad[48];
		ObjectClass(void) : ITarget(0), IOType(0) { memset(Pad, 0, sizeof Pad); }
		TARGET As_Target(void) const { return ITarget; }
		ObjectTypeClass & Class_Of(void) const { return *IOType; }
};
ObjectClass * As_Object(TARGET target);
class TechnoTypeClass {
	public:
		char IniName[9];
		RTTIType IRTTI;
		int IType;
		char Pad[44];
		TechnoTypeClass(void) : IRTTI(RTTI_NONE), IType(0), Pad{0} { IniName[0]='\0'; }
		RTTIType What_Am_I(void) const { return IRTTI; }
};
class InfantryTypeClass : public TechnoTypeClass {
	public:
		InfantryType Type;
		char Pad2[47];
		InfantryTypeClass(void) : Type(INFANTRY_NONE), Pad2{0} {}
		static InfantryTypeClass const & As_Reference(InfantryType t);
};
class UnitTypeClass : public TechnoTypeClass {
	public:
		UnitType Type;
		char Pad2[47];
		UnitTypeClass(void) : Type(UNIT_NONE), Pad2{0} {}
		static UnitTypeClass const & As_Reference(UnitType t);
};
class AircraftTypeClass : public TechnoTypeClass {
	public:
		AircraftType Type;
		char Pad2[47];
		AircraftTypeClass(void) : Type(AIRCRAFT_NONE), Pad2{0} {}
		static AircraftTypeClass const & As_Reference(AircraftType t);
};
class BuildingTypeClass : public TechnoTypeClass {
	public:
		StructType Type;
		char Pad2[47];
		BuildingTypeClass(void) : Type(STRUCT_NONE), Pad2{0} {}
		static BuildingTypeClass const & As_Reference(StructType t);
};
class HouseTypeClass {
	public:
		HousesType House;
		char const *IniName;
		char Pad[48];
		HouseTypeClass(void) : House(HOUSE_NONE), IniName(""), Pad{0} {}
};
class HouseClass {
	public:
		HouseTypeClass *Class;
		HousesType ActLike;
		bool IsActive;
		int RemapColor;
		int Credits;
		char Pad[40];
		HouseClass(void) : Class(0), ActLike(HOUSE_NONE), IsActive(false), RemapColor(0), Credits(0), Pad{0} {}
		void Init_Data(int, HousesType, int);
		void Init_Unit_Trackers(void);
		static HouseClass * As_Pointer(HousesType h);
};
#define DEFINE_PAD64(NAME) class NAME { public: char Pad[64]; NAME(void) { memset(Pad, 0, sizeof Pad); } }
DEFINE_PAD64(AircraftClass);
DEFINE_PAD64(AnimClass);
DEFINE_PAD64(AnimTypeClass);
DEFINE_PAD64(BuildingClass);
DEFINE_PAD64(BulletClass);
DEFINE_PAD64(BulletTypeClass);
DEFINE_PAD64(InfantryClass);
DEFINE_PAD64(OverlayClass);
DEFINE_PAD64(OverlayTypeClass);
DEFINE_PAD64(SmudgeClass);
DEFINE_PAD64(SmudgeTypeClass);
DEFINE_PAD64(TemplateClass);
DEFINE_PAD64(TemplateTypeClass);
DEFINE_PAD64(TerrainClass);
DEFINE_PAD64(TerrainTypeClass);
DEFINE_PAD64(UnitClass);
DEFINE_PAD64(MouseClass);
DEFINE_PAD64(CellClass);
DEFINE_PAD64(FactoryClass);
class TeamTypeClass { public: char IniName[9]; int Name; char Pad[48]; TeamTypeClass(void) : Name(0), Pad{0} { IniName[0]='\0'; } };
class TeamClass { public: TeamTypeClass const *Class; HouseClass *House; char Pad[48]; TeamClass(void) : Class(0), House(0), Pad{0} {} };
class LayerClass {
	public:
		char Pad[64];
		LayerClass(void) : Pad{0} {}
		bool Save(FileClass &file);
		bool Load(FileClass &file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
};
class MapClass {
	public:
		LayerClass Layer[LAYER_COUNT];
		ObjectClass *PendingObjectPtr;
		ObjectTypeClass *PendingObject;
		char Pad[24];
		MapClass(void) : PendingObjectPtr(0), PendingObject(0), Pad{0} {}
		bool Save(FileClass &file);
		bool Load(FileClass &file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
		void Set_Cursor_Shape(short const *shape);
		void Init_IO(void);
		void Flag_To_Redraw(bool);
};
class HeapStub {
	public:
		const char *Name;
		int Id;
		bool FailSave;
		bool FailLoad;
		HeapStub(void) : Name(""), Id(0), FailSave(false), FailLoad(false) {}
		bool Save(FileClass &file);
		bool Load(FileClass &file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
};
class LogicClass { public: char Pad[64]; LogicClass(void):Pad{0} {} bool Save(FileClass &); bool Load(FileClass &); void Code_Pointers(void); void Decode_Pointers(void); };
class ScoreClass { public: char Pad[64]; ScoreClass(void):Pad{0} {} bool Save(FileClass &); bool Load(FileClass &); void Code_Pointers(void); void Decode_Pointers(void); };
class BaseClass { public: char Pad[64]; BaseClass(void):Pad{0} {} bool Save(FileClass &); bool Load(FileClass &); void Code_Pointers(void); void Decode_Pointers(void); };
template <typename T>
class DynamicVectorClass {
	public:
		T Items[16];
		int N;
		DynamicVectorClass(void) : N(0) { for (int i=0;i<16;i++) Items[i] = T(); }
		int Count(void) const { return N; }
		T & operator[](int i) { return Items[i]; }
		T const & operator[](int i) const { return Items[i]; }
		int Add(T const &v) { if (N < 16) Items[N++] = v; return N; }
};
class SelectedObjectsType {
	public:
		enum { COUNT = 10 };
		DynamicVectorClass<ObjectClass *> Vecs[10];
		DynamicVectorClass<ObjectClass *> & Raw(int i) { return Vecs[i]; }
};
extern MapClass Map;
extern LogicClass Logic;
extern ScoreClass Score;
extern BaseClass Base;
extern HeapStub Houses, TeamTypes, Teams, Triggers, Aircraft, Anims, Buildings, Bullets, Infantry, Overlays, Smudges, Templates, Terrains, Units, Factories;
extern SelectedObjectsType CurrentObject;
extern HouseClass *PlayerPtr;
extern unsigned Scenario;
extern cnc_long Frame;
extern char WinMovie[_MAX_FNAME+_MAX_EXT];
extern char LoseMovie[_MAX_FNAME+_MAX_EXT];
extern char BriefMovie[_MAX_FNAME+_MAX_EXT];
extern char ActionMovie[_MAX_FNAME+_MAX_EXT];
extern char BriefingText[512];
extern CELL Waypoint[28];
extern ScenarioDirType ScenDir;
extern ScenarioVarType ScenVar;
extern int CarryOverMoney;
extern int CarryOverPercent;
extern unsigned BuildLevel;
extern CELL Views[4];
extern int EndCountDown;
extern bool RunningAsDLL;
extern int RequiredCD;
extern GameType GameToPlay;
extern int ScenarioInit;
extern HousesType Whom;
extern ScenarioPlayerType ScenPlayer;
extern char ScenarioName[_MAX_FNAME+_MAX_EXT];
void Call_Back(void);
void Clear_Scenario(void);
void Fixup_Scenario(void);
bool Force_CD_Available(int cd);
void Prog_End(char const *msg, bool alert);
void Check_Ptr(void *ptr, char const *file, int line);
void Set_Scenario_Name(char *name, unsigned scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);
cnc_ulong CNC_SaveVersion(void);
inline HousesType operator++(HousesType &e, int) { return e = (HousesType)((int)e + 1); }
#endif
