#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure REDALERT/SAVELOAD.CPP needs. Measured (shipped): 630 own live
// lines. All macro classes padded to 64 bytes so SAVEGAME_VERSION matches
// between the C++ and Rust translations.
#ifndef SAVELOADSTUB_H
#define SAVELOADSTUB_H
#include <assert.h>
#include <new>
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
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4,
	INFANTRY_RENOVATOR, INFANTRY_TANYA, INFANTRY_SPY, INFANTRY_THIEF,
	INFANTRY_MEDIC, INFANTRY_GENERAL, INFANTRY_DOG, INFANTRY_C1, INFANTRY_C2,
	INFANTRY_C3, INFANTRY_C4, INFANTRY_C5, INFANTRY_C6, INFANTRY_C7,
	INFANTRY_C8, INFANTRY_C9, INFANTRY_C10, INFANTRY_EINSTEIN,
	INFANTRY_DELPHI, INFANTRY_CHAN, INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_MTANK2, UNIT_LTANK, UNIT_APC,
	UNIT_MINELAYER, UNIT_JEEP, UNIT_HARVESTER, UNIT_ARTY, UNIT_MRJ, UNIT_MGG,
	UNIT_MCV, UNIT_V2_LAUNCHER, UNIT_TRUCK, UNIT_COUNT, UNIT_FIRST=0
} UnitType;
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT, AIRCRAFT_BADGER, AIRCRAFT_U2, AIRCRAFT_MIG,
	AIRCRAFT_YAK, AIRCRAFT_LONGBOW, AIRCRAFT_HIND, AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1, AIRCRAFT_FIRST=0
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
typedef cnc_long TARGET;
inline TARGET Build_Target(RTTIType kind, int value) { return (TARGET)(((unsigned)kind << 24) | (unsigned)value); }
inline RTTIType Target_Kind(TARGET a) { return (RTTIType)(((unsigned)a >> 24) & 0xFF); }
inline unsigned Target_Value(TARGET a) { return ((unsigned)a & 0xFFFFFF); }
typedef int16_t CELL;
typedef enum GameType : int {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_SKIRMISH, GAME_TEN, GAME_MPATH, GAME_GLYPHX_MULTIPLAYER
} GameType;
typedef enum ThemeType : char {
	THEME_QUIET=-3, THEME_PICK_ANOTHER=-2, THEME_NONE=-1, THEME_BIGF,
	THEME_CRUS, THEME_FAC1, THEME_FAC2, THEME_HELL, THEME_RUN1, THEME_SMSH,
	THEME_TREN, THEME_WORK, THEME_AWAIT, THEME_DENSE_R, THEME_FOGGER1A,
	THEME_MUD1A, THEME_RADIO2, THEME_ROLLOUT, THEME_SNAKE, THEME_TERMINAT,
	THEME_TWIN, THEME_VECTOR1A, THEME_MAP, THEME_SCORE, THEME_INTRO,
	THEME_CREDITS, THEME_2ND_HAND, THEME_ARAZOID, THEME_BACKSTAB,
	THEME_CHAOS2, THEME_SHUT_IT, THEME_TWINMIX1, THEME_UNDER3, THEME_VR2,
	THEME_COUNT, THEME_LAST=(int)THEME_COUNT-1, THEME_FIRST=0
} ThemeType;
#define NET_SAVE_FILE_NAME "SAVEGAME.NET"
class NoInitClass {};
class MemFileClass {
	public:
		char Name[64];
		cnc_long Pos;
		MemFileClass(void) : Pos(0) { Name[0] = '\0'; }
		MemFileClass(char const *name) : Pos(0) { strncpy(Name, name ? name : "", 63); Name[63] = '\0'; }
		cnc_long Seek(cnc_long pos, int dir=SEEK_CUR);
		cnc_long Size(void);
		bool Is_Available(void);
		void Close(void);
};
class BufferIOFileClass : public MemFileClass {
	public:
		BufferIOFileClass(void) {}
		BufferIOFileClass(char const *name) : MemFileClass(name) {}
};
class RawFileClass : public MemFileClass {
	public:
		RawFileClass(void) {}
		RawFileClass(char const *name) : MemFileClass(name) {}
};
class CCFileClass : public MemFileClass {
	public:
		CCFileClass(void) {}
		CCFileClass(char const *name) : MemFileClass(name) {}
		static int Get_CD_Drive(void);
};
class Pipe {
	public:
		MemFileClass *File;
		Pipe *Next;
		bool IsFile;
		Pipe(void) : File(0), Next(0), IsFile(false) {}
		int Put(const void *buf, int size);
		void Flush(void) {}
		void End(void) {}
		void Put_To(Pipe &next) { Next = &next; }
};
class FilePipe : public Pipe {
	public:
		FilePipe(BufferIOFileClass *file) { File = file; IsFile = true; }
};
class SHAPipe : public Pipe {
	public:
		void Result(char *digest);
};
struct BlowfishEngine { enum { MAX_KEY_LENGTH = 56 }; };
class BlowPipe : public Pipe {
	public:
		enum { ENCRYPT, DECRYPT };
		BlowPipe(int mode) { (void)mode; }
		void Key(void *key, int len) { (void)key; (void)len; }
};
class LZOPipe : public Pipe {
	public:
		enum { COMPRESS, DECOMPRESS };
		LZOPipe(int mode, int block) { (void)mode; (void)block; }
};
class Straw {
	public:
		MemFileClass *File;
		Straw *Next;
		bool IsFile;
		Straw(void) : File(0), Next(0), IsFile(false) {}
		int Get(void *buf, int size);
		void Get_From(Straw *next) { Next = next; }
		void Get_From(Straw &next) { Get_From(&next); }
};
class FileStraw : public Straw {
	public:
		FileStraw(BufferIOFileClass &file) { File = &file; IsFile = true; }
		FileStraw(RawFileClass &file) { File = &file; IsFile = true; }
};
class SHAStraw : public Straw {
	public:
		void Result(char *digest);
};
class BlowStraw : public Straw {
	public:
		enum { ENCRYPT, DECRYPT };
		BlowStraw(int mode) { (void)mode; }
		void Key(void *key, int len) { (void)key; (void)len; }
};
class LZOStraw : public Straw {
	public:
		enum { COMPRESS, DECOMPRESS };
		LZOStraw(int mode, int block) { (void)mode; (void)block; }
};
extern char FastKey[64];
extern char _staging_buffer[4096];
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
		bool IsHuman;
		bool IsStarted;
		int IQ;
		int RemapColor;
		int Credits;
		char IniName[9];
		char Pad[19];
		HouseClass(void) : Class(0), ActLike(HOUSE_NONE), IsActive(false), IsHuman(false), IsStarted(false), IQ(0), RemapColor(0), Credits(0), Pad{0} { IniName[0]='\0'; }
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
DEFINE_PAD64(VesselClass);
DEFINE_PAD64(TriggerTypeClass);
DEFINE_PAD64(ChronalVortexClassBase);
class TeamTypeClass { public: char IniName[9]; int Name; char Pad[48]; TeamTypeClass(void) : Name(0), Pad{0} { IniName[0]='\0'; } };
class TeamClass { public: TeamTypeClass const *Class; HouseClass *House; char Pad[48]; TeamClass(void) : Class(0), House(0), Pad{0} {} };
class TriggerClass {
	public:
		TARGET ITarget;
		char Pad[60];
		TriggerClass(void) : ITarget(0), Pad{0} {}
		TARGET As_Target(void) const { return ITarget; }
};
class ChronalVortexClass {
	public:
		char Pad[64];
		ChronalVortexClass(void) : Pad{0} {}
		bool Save(Pipe &file);
		bool Load(Straw &file);
};
class ScenarioClass {
	public:
		int Scenario;
		char ScenarioName[_MAX_FNAME+_MAX_EXT];
		char Description[DESCRIP_MAX];
		ThemeType TransitTheme;
		char Pad[8];
		ScenarioClass(void) : Scenario(0), TransitTheme(THEME_NONE), Pad{0} { ScenarioName[0]='\0'; Description[0]='\0'; }
};
class LayerClass {
	public:
		char Pad[64];
		LayerClass(void) : Pad{0} {}
		bool Save(Pipe &file);
		bool Load(Straw &file);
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
		bool Save(Pipe &file);
		bool Load(Straw &file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
		void Set_Cursor_Shape(short const *shape);
		void Init_IO(void);
		void Flag_To_Redraw(bool);
		void Reload_Sidebar(void);
};
class HeapStub {
	public:
		const char *Name;
		int Id;
		bool FailSave;
		bool FailLoad;
		HeapStub(void) : Name(""), Id(0), FailSave(false), FailLoad(false) {}
		bool Save(Pipe &file);
		bool Load(Straw &file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
};
class LogicClass { public: char Pad[64]; LogicClass(void):Pad{0} {} bool Save(Pipe &); bool Load(Straw &); void Code_Pointers(void); void Decode_Pointers(void); };
class ScoreClass { public: char Pad[64]; ScoreClass(void):Pad{0} {} ScoreClass(NoInitClass const &):Pad{0} {} bool Save(Pipe &); bool Load(Straw &); void Code_Pointers(void); void Decode_Pointers(void); };
class BaseClass { public: char Pad[64]; BaseClass(void):Pad{0} {} bool Save(Pipe &); bool Load(Straw &); void Code_Pointers(void); void Decode_Pointers(void); };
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
		void Clear(void) { N = 0; }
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
extern HeapStub Houses, TeamTypes, Teams, TriggerTypes, Triggers, Aircraft, Anims, Buildings, Bullets, Infantry, Overlays, Smudges, Templates, Terrains, Units, Factories, Vessels;
extern SelectedObjectsType CurrentObject;
extern HouseClass *PlayerPtr;
extern cnc_long Frame;
extern unsigned BuildLevel;
extern bool RunningAsDLL;
extern int RequiredCD;
extern int ScenarioInit;
extern HousesType Whom;
extern ScenarioClass Scen;
class PlayerClass {
	public:
		char Name[32];
		struct PlayerInfo { HousesType ID; };
		PlayerInfo Player;
		PlayerClass(void) : Player{HOUSE_NONE} { Name[0] = '\0'; }
};
class ScenarioDescClass {
	public:
		char Desc[44];
		char Digest[20];
		bool Official;
		ScenarioDescClass(void) : Official(false) { Desc[0] = '\0'; Digest[0] = '\0'; }
		char const * Description(void) const { return Desc; }
		char const * Get_Digest(void) const { return Digest; }
		bool Get_Official(void) const { return Official; }
};
struct GameOptionsType {
	char ScenarioDescription[64];
	int ScenarioIndex;
	char Pad[52];
	GameOptionsType(void) : ScenarioIndex(0), Pad{0} { ScenarioDescription[0] = '\0'; }
};
class CCINIClass {
	public:
		CCINIClass(void) {}
		int Load(CCFileClass file, bool flag);
};
class SessionClass {
	public:
		GameType Type;
		int MaxPlayers;
		int NumPlayers;
		bool LoadGame;
		GameOptionsType Options;
		char ScenarioFileName[_MAX_FNAME+_MAX_EXT];
		cnc_long ScenarioFileLength;
		char ScenarioDigest[20];
		bool ScenarioIsOfficial;
		DynamicVectorClass<PlayerClass *> Players;
		DynamicVectorClass<ScenarioDescClass *> Scenarios;
		SessionClass(void) : Type(GAME_NORMAL), MaxPlayers(0), NumPlayers(0), LoadGame(false), ScenarioFileLength(0), ScenarioIsOfficial(false) { ScenarioFileName[0] = '\0'; ScenarioDigest[0] = '\0'; }
		int Save(Pipe &file);
		int Load(Straw &file);
		void Read_Scenario_Descriptions(void);
};
extern SessionClass Session;
class SpecialClass {
	public:
		bool IsFromWChat;
		char Pad[63];
		SpecialClass(void) : IsFromWChat(false), Pad{0} {}
};
extern SpecialClass Special;
DEFINE_PAD64(GameOptionsClass);
extern GameOptionsClass Options;
class RuleClass {
	public:
		int MaxIQ;
		bool IsSmartDefense;
		RuleClass(void) : MaxIQ(0), IsSmartDefense(false) {}
		void General(CCINIClass &ini);
		void Recharge(CCINIClass &ini);
		void AI(CCINIClass &ini);
		void Powerups(CCINIClass &ini);
		void Land_Types(CCINIClass &ini);
		void Themes(CCINIClass &ini);
		void IQ(CCINIClass &ini);
		void Objects(CCINIClass &ini);
		void Difficulty(CCINIClass &ini);
};
extern RuleClass Rule;
extern CCINIClass RuleINI;
class ThemeClass {
	public:
		ThemeClass(void) {}
		void Queue_Song(ThemeType theme);
};
extern ThemeClass Theme;
class CarryoverClass {
	public:
		char Pad[64];
		CarryoverClass(void) : Pad{0} {}
		CarryoverClass(NoInitClass const &) : Pad{0} {}
		void const * Get_Next(void) const;
		void Remove(void);
		void Zap(void);
		void Add_Tail(CarryoverClass &other);
};
extern CarryoverClass * Carryover;
extern DynamicVectorClass<TriggerClass *> MapTriggers;
extern DynamicVectorClass<TriggerClass *> LogicTriggers;
extern DynamicVectorClass<TriggerClass *> HouseTriggers[HOUSE_COUNT];
extern ChronalVortexClass ChronalVortex;
extern bool IsTanyaDead;
extern bool SaveTanya;
extern bool Debug_Unshroud;
extern int Seed;
extern cnc_ulong GameVersion;
#define TXT_COMPUTER 0
char const * Text_String(int id);
bool Is_Mission_Counterstrike(char *file_name);
TriggerClass * As_Trigger(TARGET target);
void Call_Back(void);
void Clear_Scenario(void);
void Fixup_Scenario(void);
bool Force_CD_Available(int cd);
void Prog_End(char const *msg, bool alert);
void Check_Ptr(void *ptr, char const *file, int line);
void Post_Load_Game(int load_net);
void Emergency_Exit(int code);
bool DLLSave(Pipe &file);
bool DLLLoad(Straw &file);
int Get_CD_Index(int drive, int minimum);
void DLL_Code_Pointers(void);
void DLL_Decode_Pointers(void);
cnc_ulong CNC_SaveVersion(void);
inline HousesType operator++(HousesType &e, int) { return e = (HousesType)((int)e + 1); }
#endif
