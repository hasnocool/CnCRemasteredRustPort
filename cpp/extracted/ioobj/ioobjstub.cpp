// Registry + stub leaf implementations for IOOBJ.CPP. Translated with
// the unit (the rulesstub.cpp precedent): both halves run this exact
// closure, so the differential harness compares the module's own
// pointer-coding logic.
#include "ioobjstub.h"

static ObjectClass *RegObjects[128];
static TechnoClass *RegTechnos[128];
static TechnoTypeClass *RegTypes[128];
static HouseClass *RegHouses[16];

Straw::Straw(void) : Data(NULL), Len(0), Pos(0) {}
Straw::Straw(unsigned char const *data, int len) : Data(data), Len(len), Pos(0) {}
int Straw::Get(void *buf, int len) {
	if (Pos + len > Len) return 0;
	memcpy(buf, Data + Pos, (size_t)len);
	Pos += len;
	return len;
}

Pipe::Pipe(void) : Data(NULL), Cap(0), Len(0) {}
Pipe::Pipe(unsigned char *data, int cap) : Data(data), Cap(cap), Len(0) {}
int Pipe::Put(void const *buf, int len) {
	if (Len + len > Cap) return 0;
	memcpy(Data + Len, buf, (size_t)len);
	Len += len;
	return len;
}

ObjectClass::ObjectClass(void) : Id(0), Next(NULL) {}
TARGET ObjectClass::As_Target(void) const { return (TARGET)Id; }

MissionClass::MissionClass(void) : ObjectClass() {}
RadioClass::RadioClass(void) : MissionClass(), Radio(NULL) {}
CargoClass::CargoClass(void) : CargoHold(NULL) {}
TechnoClass::TechnoClass(void) : RadioClass(), CargoClass() {}
FootClass::FootClass(void) : TechnoClass(), Member(NULL), IsActive(false) {}
BulletClass::BulletClass(void) : ObjectClass(), Payback(NULL) {}
TeamClass::TeamClass(void) : Member(NULL) {}
TechnoTypeClass::TechnoTypeClass(void) : Id(0) {}
TARGET TechnoTypeClass::As_Target(void) const { return (TARGET)Id; }
TeamTypeClass::TeamTypeClass(void) : ClassCount(0) {
	for (int i = 0; i < 5; i++) { Members[i].Class = NULL; Members[i].Quantity = 0; }
}
TActionClass::TActionClass(void) : CodeCalls(0), DecodeCalls(0) {}
void TActionClass::Code_Pointers(void) { CodeCalls++; }
void TActionClass::Decode_Pointers(void) { DecodeCalls++; }
TriggerTypeClass::TriggerTypeClass(void) : Action1(), Action2() {}
HouseTypeClass::HouseTypeClass(void) : House(0) {}
HouseClass::HouseClass(void) : Class(NULL), ActLike(0), RemapColor(0), Credits(0), InitCalls(0) {}
void HouseClass::Init_Data(PlayerColorType color, HousesType house, int credits) {
	RemapColor = color;
	ActLike = house;
	Credits = credits;
	InitCalls++;
}
HouseClass *HouseClass::As_Pointer(HousesType house) {
	return RegHouses[house & 15];
}
FactoryClass::FactoryClass(void) : Object(NULL), House(NULL) {}
TimerStub::TimerStub(void) : StopCalls(0), StartCalls(0) {}
void TimerStub::Stop(void) { StopCalls++; }
void TimerStub::Start(void) { StartCalls++; }
ScoreClass::ScoreClass(void) : RealTime() {}

LayerClass::LayerClass(void) : ItemCount(0) { Clear(); }
int LayerClass::Count(void) const { return ItemCount; }
ObjectClass *&LayerClass::operator[](int index) { return Items[index]; }
ObjectClass *LayerClass::operator[](int index) const { return Items[index]; }
void LayerClass::Add(ObjectClass *ptr) {
	if (ItemCount < 64) Items[ItemCount++] = ptr;
}
void LayerClass::Clear(void) {
	ItemCount = 0;
	for (int i = 0; i < 64; i++) Items[i] = NULL;
}

TechnoClass *As_Techno(TARGET target, bool) {
	return RegTechnos[target & 127];
}
ObjectClass *As_Object(TARGET target, bool) {
	return RegObjects[target & 127];
}
TechnoTypeClass *As_TechnoType(TARGET target) {
	return RegTypes[target & 127];
}

void CNC_IOObj_RegisterObject(ObjectClass *ptr) {
	if (ptr) RegObjects[ptr->Id & 127] = ptr;
}
void CNC_IOObj_RegisterTechno(TechnoClass *ptr) {
	if (ptr) {
		RegObjects[ptr->Id & 127] = ptr;
		RegTechnos[ptr->Id & 127] = ptr;
	}
}
void CNC_IOObj_RegisterFoot(FootClass *ptr) {
	if (ptr) CNC_IOObj_RegisterTechno((TechnoClass *)ptr);
}
void CNC_IOObj_RegisterTechnoType(TechnoTypeClass *ptr) {
	if (ptr) RegTypes[ptr->Id & 127] = ptr;
}
void CNC_IOObj_RegisterHouse(int index, HouseClass *ptr) {
	RegHouses[index & 15] = ptr;
}
int CNC_IOObj_HouseIndex(HouseClass *ptr) {
	if (!ptr) return -1;
	uintptr_t v = (uintptr_t)ptr;
	if (v < 16) return (int)v;
	for (int i = 0; i < 16; i++) {
		if (RegHouses[i] == ptr) return i;
	}
	return -2;
}
