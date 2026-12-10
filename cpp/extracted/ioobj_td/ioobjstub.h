// Stub closure for TD IOOBJ.CPP (TIBERIANDAWN): pointer coding for
// save/load across the object hierarchy. Mirrors the shipped TD
// inheritance for the fields the unit touches (Object -> Mission ->
// Radio -> Techno -> Foot -> Drive -> Turret -> TarCom -> Unit;
// Techno also carries Cargo/Flasher/Stage/Door subobjects, collapsed
// here into one empty chain so qualified base calls resolve).
// The heap/target machinery is replaced with an id registry: every
// stub object carries an `Id`, `As_Target()` returns it, and the
// `As_*` / `Target_To_*` lookups resolve ids through the registry
// tables in ioobjstub.cpp (translated with the unit). `check_active`
// is ignored by the stub lookups. Type objects (AircraftTypeClass
// etc.) carry `Id`+`Type`; `As_Reference(id)` returns the pool entry
// for that id. `FileClass` is a byte cursor over a caller buffer
// with the shipped Read/Write byte-count contract; Read_Object /
// Write_Object are recorders over the same cursor.
#ifndef IOOBJSTUB_H
#define IOOBJSTUB_H

#include <assert.h>
#include <new>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef int32_t TARGET;
#define TARGET_NONE 0

typedef int32_t HousesType;
#define HOUSE_NONE (-1)
typedef int32_t PlayerColorType;

#define KIND_NONE 0
#define KIND_INFANTRY 1
#define KIND_UNIT 2
#define KIND_AIRCRAFT 3
#define KIND_BUILDING 4
#define KIND_ANIM 5

class TechnoClass;
class FootClass;
class ObjectClass;
class TechnoTypeClass;
class HouseClass;
class TeamTypeClass;
class TeamClass;
class TriggerClass;
class AnimClass;
class BuildingClass;
class FactoryClass;

class FileClass {
public:
	unsigned char *Data;
	int Cap;
	int Len;
	int Pos;
	FileClass(void);
	FileClass(unsigned char *data, int cap);
	int Read(void *buf, int len);
	int Write(void const *buf, int len);
};

bool Read_Object(void *ptr, int class_size, FileClass &file, bool has_vtable);
bool Write_Object(void *ptr, int class_size, FileClass &file);
void Check_Ptr(void *ptr, char const *file, int line);
int CNC_IOObj_CheckPtrCount(void);

class StageClass {
public:
	StageClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class FlasherClass : public StageClass {
public:
	FlasherClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class DoorClass : public FlasherClass {
public:
	DoorClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class FlyClass {
public:
	FlyClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class FuseClass {
public:
	FuseClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class ObjectClass {
public:
	int Id;
	ObjectClass *Next;
	TriggerClass *Trigger;
	ObjectClass(void);
	TARGET As_Target(void) const;
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class MissionClass : public ObjectClass {
public:
	MissionClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class RadioClass : public MissionClass {
public:
	RadioClass *Radio;
	RadioClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class CargoClass {
public:
	FootClass *CargoHold;
	CargoClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class HouseTypeClass {
public:
	HousesType House;
	HouseTypeClass(void);
	static HouseTypeClass &As_Reference(HousesType house);
};

class HouseClass {
public:
	HouseTypeClass *Class;
	HousesType ActLike;
	PlayerColorType RemapColor;
	int Credits;
	int InitCalls;
	HouseClass(void);
	void Init_Data(PlayerColorType color, HousesType house, int credits);
	static HouseClass *As_Pointer(HousesType house);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class TechnoClass : public RadioClass, public CargoClass, public DoorClass {
public:
	HouseClass *House;
	TechnoClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class FootClass : public TechnoClass {
public:
	TeamClass *Team;
	FootClass *Member;
	bool IsActive;
	FootClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class DriveClass : public FootClass {
public:
	class UnitTypeClass *Class;
	DriveClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class TurretClass : public DriveClass {
public:
	TurretClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class TarComClass : public TurretClass {
public:
	TarComClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class UnitClass : public TarComClass {
public:
	BuildingClass *TiberiumUnloadRefinery;
	UnitClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class InfantryClass : public FootClass {
public:
	class InfantryTypeClass *Class;
	InfantryClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class AircraftClass : public FootClass, public FlyClass {
public:
	class AircraftTypeClass *Class;
	AircraftClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class BuildingClass : public TechnoClass {
public:
	class BuildingTypeClass *Class;
	FactoryClass *Factory;
	BuildingClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class BulletClass : public ObjectClass, public FlyClass, public FuseClass {
public:
	class BulletTypeClass *Class;
	TechnoClass *Payback;
	BulletClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class AnimClass : public ObjectClass, public StageClass {
public:
	class AnimTypeClass *Class;
	ObjectClass *Object;
	AnimClass *VirtualAnim;
	AnimClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class OverlayClass : public ObjectClass {
public:
	class OverlayTypeClass *Class;
	OverlayClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class SmudgeClass : public ObjectClass {
public:
	class SmudgeTypeClass *Class;
	SmudgeClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class TemplateClass : public ObjectClass {
public:
	class TemplateTypeClass *Class;
	TemplateClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class TerrainClass : public ObjectClass, public StageClass {
public:
	class TerrainTypeClass *Class;
	TerrainClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class FactoryClass : public StageClass {
public:
	TechnoClass *Object;
	HouseClass *House;
	FactoryClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class FactoryListClass {
public:
	FactoryClass *Pool[64];
	FactoryListClass(void);
	int ID(FactoryClass *ptr);
	FactoryClass *Raw_Ptr(int id);
};

extern FactoryListClass Factories;

class TeamClass {
public:
	int Id;
	TeamTypeClass *Class;
	HouseClass *House;
	FootClass *Member;
	TeamClass(void);
	TARGET As_Target(void) const;
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class TechnoTypeClass {
public:
	int Id;
	int Type;
	TechnoTypeClass(void);
	TARGET As_Target(void) const;
};

class TeamTypeClass {
public:
	int Id;
	int ClassCount;
	TechnoTypeClass *Class[5];
	TeamTypeClass(void);
	TARGET As_Target(void) const;
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class TriggerClass {
public:
	int Id;
	TeamTypeClass *Team;
	HousesType House;
	TriggerClass(void);
	TARGET As_Target(void) const;
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class TriggerListStub {
public:
	TriggerClass *Items[64];
	int Count;
	TriggerListStub(void);
	void Add(TriggerClass *ptr);
};

extern TriggerListStub HouseTriggers[16];

typedef int AircraftType;
typedef int AnimType;
typedef int StructType;
typedef int BulletType;
typedef int InfantryType;
typedef int OverlayType;
typedef int SmudgeType;
typedef int TemplateType;
typedef int TerrainType;
typedef int UnitType;

class AircraftTypeClass {
public:
	int Id;
	int Type;
	AircraftTypeClass(void);
	static AircraftTypeClass &As_Reference(AircraftType type);
};
class AnimTypeClass {
public:
	int Id;
	int Type;
	AnimTypeClass(void);
	static AnimTypeClass &As_Reference(AnimType type);
};
class BuildingTypeClass {
public:
	int Id;
	int Type;
	BuildingTypeClass(void);
	static BuildingTypeClass &As_Reference(StructType type);
};
class BulletTypeClass {
public:
	int Id;
	int Type;
	BulletTypeClass(void);
	static BulletTypeClass &As_Reference(BulletType type);
};
class InfantryTypeClass {
public:
	int Id;
	int Type;
	InfantryTypeClass(void);
	static InfantryTypeClass &As_Reference(InfantryType type);
};
class OverlayTypeClass {
public:
	int Id;
	int Type;
	OverlayTypeClass(void);
	static OverlayTypeClass &As_Reference(OverlayType type);
};
class SmudgeTypeClass {
public:
	int Id;
	int Type;
	SmudgeTypeClass(void);
	static SmudgeTypeClass &As_Reference(SmudgeType type);
};
class TemplateTypeClass {
public:
	int Id;
	int Type;
	TemplateTypeClass(void);
	static TemplateTypeClass &As_Reference(TemplateType type);
};
class TerrainTypeClass {
public:
	int Id;
	int Type;
	TerrainTypeClass(void);
	static TerrainTypeClass &As_Reference(TerrainType type);
};
class UnitTypeClass {
public:
	int Id;
	int Type;
	UnitTypeClass(void);
	static UnitTypeClass &As_Reference(UnitType type);
};

class TimerStub {
public:
	int StopCalls;
	int StartCalls;
	TimerStub(void);
	void Stop(void);
	void Start(void);
};

class ScoreClass {
public:
	TimerStub RealTime;
	ScoreClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
};

class LayerClass {
public:
	ObjectClass *Items[64];
	int ItemCount;
	LayerClass(void);
	int Count(void) const;
	ObjectClass *&operator[](int index);
	ObjectClass *operator[](int index) const;
	void Add(ObjectClass *ptr);
	void Clear(void);
	bool Load(FileClass &file);
	bool Save(FileClass &file);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

TechnoClass *As_Techno(TARGET target, bool check_active);
ObjectClass *As_Object(TARGET target, bool check_active);
TechnoTypeClass *As_TechnoType(TARGET target);
TARGET TechnoType_To_Target(TechnoTypeClass *ptr);
TechnoTypeClass *Target_To_TechnoType(TARGET target);
TeamTypeClass *As_TeamType(TARGET target);
TeamClass *As_Team(TARGET target, bool check_active);
FootClass *As_Infantry(TARGET target, bool check_active);
FootClass *As_Unit(TARGET target, bool check_active);
FootClass *As_Aircraft(TARGET target, bool check_active);
AnimClass *As_Animation(TARGET target, bool check_active);
BuildingClass *As_Building(TARGET target, bool check_active);
TriggerClass *As_Trigger(TARGET target, bool check_active);
int Target_Kind(TARGET target);

// Registry registration (harness + ABI entry points).
void CNC_IOObj_RegisterObject(ObjectClass *ptr);
void CNC_IOObj_RegisterTechno(TechnoClass *ptr);
void CNC_IOObj_RegisterFoot(FootClass *ptr);
void CNC_IOObj_RegisterInfantry(FootClass *ptr);
void CNC_IOObj_RegisterUnit(FootClass *ptr);
void CNC_IOObj_RegisterAircraft(FootClass *ptr);
void CNC_IOObj_RegisterBuilding(BuildingClass *ptr);
void CNC_IOObj_RegisterAnim(AnimClass *ptr);
void CNC_IOObj_RegisterTeam(TeamClass *ptr);
void CNC_IOObj_RegisterTeamType(TeamTypeClass *ptr);
void CNC_IOObj_RegisterTrigger(TriggerClass *ptr);
void CNC_IOObj_RegisterTechnoType(TechnoTypeClass *ptr);
void CNC_IOObj_RegisterHouse(int index, HouseClass *ptr);
int CNC_IOObj_HouseIndex(HouseClass *ptr);
void CNC_IOObj_ResetRegistry(void);
int CNC_IOObj_TriggerCount(int house);
TriggerClass *CNC_IOObj_TriggerAt(int house, int index);

#endif
