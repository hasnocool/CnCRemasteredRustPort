// Stub closure for IOOBJ.CPP (REDALERT): the pointer-coding classes.
//
// The shipped unit codes/decodes pointers for save/load across the
// object hierarchy. The stub mirrors the shipped inheritance for the
// fields the unit touches (Object -> Mission -> Radio, Techno ->
// Radio+Cargo, Foot -> Techno, Bullet -> Object) and replaces the
// heap/target machinery with an id registry: every stub object carries
// an `Id`, `As_Target()` returns it, and the free `As_Techno` /
// `As_Object` / `As_TechnoType` / `HouseClass::As_Pointer` look the id
// up in the registry tables in ioobjstub.cpp (translated with the
// unit). `check_active` is ignored by the stub lookups. The shipped
// `TARGET` is `long` (DEFINES.H:587); pinned to `int32_t` here, as
// with `Frame` in cnc_event. `Straw`/`Pipe` are byte cursors over
// caller buffers with the shipped Get/Put byte-count contract.
#ifndef IOOBJSTUB_H
#define IOOBJSTUB_H

#include <assert.h>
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
typedef int32_t PlayerColorType;

class TechnoClass;
class FootClass;
class ObjectClass;
class TechnoTypeClass;
class HouseClass;

class Straw {
public:
	unsigned char const *Data;
	int Len;
	int Pos;
	Straw(void);
	Straw(unsigned char const *data, int len);
	int Get(void *buf, int len);
};

class Pipe {
public:
	unsigned char *Data;
	int Cap;
	int Len;
	Pipe(void);
	Pipe(unsigned char *data, int cap);
	int Put(void const *buf, int len);
};

class ObjectClass {
public:
	int Id;
	ObjectClass *Next;
	ObjectClass(void);
	TARGET As_Target(void) const;
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class MissionClass : public ObjectClass {
public:
	MissionClass(void);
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

class TechnoClass : public RadioClass, public CargoClass {
public:
	TechnoClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class FootClass : public TechnoClass {
public:
	FootClass *Member;
	bool IsActive;
	FootClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class BulletClass : public ObjectClass {
public:
	TechnoClass *Payback;
	BulletClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class TeamClass {
public:
	FootClass *Member;
	TeamClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class TechnoTypeClass {
public:
	int Id;
	TechnoTypeClass(void);
	TARGET As_Target(void) const;
};

class TeamMemberClass {
public:
	TechnoTypeClass *Class;
	int Quantity;
};

class TeamTypeClass {
public:
	int ClassCount;
	TeamMemberClass Members[5];
	TeamTypeClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class TActionClass {
public:
	int CodeCalls;
	int DecodeCalls;
	TActionClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class TriggerTypeClass {
public:
	TActionClass Action1;
	TActionClass Action2;
	TriggerTypeClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

class HouseTypeClass {
public:
	HousesType House;
	HouseTypeClass(void);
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
};

class FactoryClass {
public:
	TechnoClass *Object;
	HouseClass *House;
	FactoryClass(void);
	void Code_Pointers(void);
	void Decode_Pointers(void);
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
	bool Load(Straw &file);
	bool Save(Pipe &file) const;
	void Code_Pointers(void);
	void Decode_Pointers(void);
};

TechnoClass *As_Techno(TARGET target, bool check_active);
ObjectClass *As_Object(TARGET target, bool check_active);
TechnoTypeClass *As_TechnoType(TARGET target);

// Registry registration (harness + ABI entry points).
void CNC_IOObj_RegisterObject(ObjectClass *ptr);
void CNC_IOObj_RegisterTechno(TechnoClass *ptr);
void CNC_IOObj_RegisterFoot(FootClass *ptr);
void CNC_IOObj_RegisterTechnoType(TechnoTypeClass *ptr);
void CNC_IOObj_RegisterHouse(int index, HouseClass *ptr);
int CNC_IOObj_HouseIndex(HouseClass *ptr);

#endif
