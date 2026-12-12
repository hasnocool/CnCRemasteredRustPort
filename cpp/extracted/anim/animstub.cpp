#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The definitions the `bullet` closure needs, and only those.
#include "anim.h"

int Frame = 0;
bool GameActive = false;
int ScenarioInit = 0;
int RandomPickCalls = 0;
RulesStub Rule;
SessionStub Session;
HouseClass * PlayerPtr = NULL;
MapClass Map;
LogicStub Logic;
CellClass StubMapCells[MAP_CELL_TOTAL];

unsigned char DisplayClass::FadingShade[256];
unsigned char DisplayClass::UnitShadow[256];
unsigned char DisplayClass::TranslucentTable[256];
unsigned char DisplayClass::WhiteTranslucentTable[256];
short UnitClass::BodyShape[32];

int DrawShapeCalls = 0;
int DrawShapeLastX = 0;
int DrawShapeLastY = 0;
int DrawShapeLastNum = 0;
int DrawShapeLastWindow = 0;
int DrawShapeLastFlags = 0;
void const * DrawShapeLastShape = NULL;
void const * DrawShapeLastFading = NULL;
void const * DrawShapeLastGhost = NULL;
ObjectClass const * DrawShapeLastObj = NULL;

int ExplosionCalls = 0;
COORDINATE ExplosionLastCoord = 0;
int ExplosionLastStrength = 0;
WarheadType ExplosionLastWarhead = WARHEAD_NONE;
TechnoClass * ExplosionLastSource = NULL;
int GlyphXPrintCalls = 0;
int ShortenCalls = 0;

namespace {
void * ExplosionVictim = NULL;
int CombatAnimFixture = -1;

const int ANIM_POOL_SLOTS = 32;
alignas(8) unsigned char AnimStorage[ANIM_POOL_SLOTS][sizeof(AnimClass)];
bool AnimSlotUsed[ANIM_POOL_SLOTS];

int Anim_Slot_Index(AnimClass const * ptr)
{
	if (ptr == NULL) return(-1);
	unsigned char const * raw = (unsigned char const *)ptr;
	for (int i = 0; i < ANIM_POOL_SLOTS; i++) {
		if (raw == AnimStorage[i]) return(i);
	}
	return(-1);
}

BulletTypeClass BulletTypeSlots[32];
AnimTypeClass AnimTypeSlots[130];
OverlayTypeClass OverlayTypeSlots[64];

ObjectClass * FixtureRegistry[128];
int FixtureRegistryCount = 0;

} // namespace

int AnimPoolClass::ID(AnimClass const * ptr) const
{
	int slot = Anim_Slot_Index(ptr);
	return(slot < 0 ? 0 : slot + 1);
}

void * AnimPoolClass::Allocate(void)
{
	AllocateCalls++;
	for (int i = 0; i < ANIM_POOL_SLOTS; i++) {
		if (!AnimSlotUsed[i]) {
			AnimSlotUsed[i] = true;
			return((void *)AnimStorage[i]);
		}
	}
	return(NULL);
}

int AnimPoolClass::Free_All(void)
{
	FreeAllCalls++;
	int freed = 0;
	for (int i = 0; i < ANIM_POOL_SLOTS; i++) {
		if (AnimSlotUsed[i]) {
			AnimSlotUsed[i] = false;
			freed++;
		}
	}
	return(freed);
}

void AnimPoolClass::Free(AnimClass * ptr)
{
	FreeCalls++;
	int slot = Anim_Slot_Index(ptr);
	if (slot >= 0) {
		AnimSlotUsed[slot] = false;
	}
}

int AnimPoolClass::Count(void) const
{
	int n = 0;
	for (int i = 0; i < ANIM_POOL_SLOTS; i++) {
		if (AnimSlotUsed[i]) n++;
	}
	return(n);
}

AnimClass * AnimPoolClass::Ptr(int index) const
{
	int seen = 0;
	for (int i = 0; i < ANIM_POOL_SLOTS; i++) {
		if (AnimSlotUsed[i]) {
			if (seen == index) return((AnimClass *)AnimStorage[i]);
			seen++;
		}
	}
	return(NULL);
}

AnimPoolClass Anims;

AnimTypeClass & AnimTypeClass::As_Reference(AnimType type)
{
	int idx = (int)type + 1;
	if (idx < 0) idx = 0;
	if (idx >= 130) idx = 129;
	return(AnimTypeSlots[idx]);
}

AnimTypeClass * AnimStub_TypeSlot(int type)
{
	int idx = type + 1;
	if (idx < 0 || idx >= 130) return(NULL);
	return(&AnimTypeSlots[idx]);
}

OverlayTypeClass & OverlayTypeClass::As_Reference(OverlayType type)
{
	int idx = (int)type + 1;
	if (idx < 0) idx = 0;
	if (idx >= 64) idx = 63;
	return(OverlayTypeSlots[idx]);
}

OverlayTypeClass * BulletStub_OverlaySlot(int type)
{
	int idx = type + 1;
	if (idx < 0 || idx >= 64) return(NULL);
	return(&OverlayTypeSlots[idx]);
}

void Stub_RegisterObject(ObjectClass * obj)
{
	if (obj == NULL) return;
	for (int i = 0; i < FixtureRegistryCount; i++) {
		if (FixtureRegistry[i] == obj) return;
	}
	if (FixtureRegistryCount < 128) {
		FixtureRegistry[FixtureRegistryCount++] = obj;
	}
}

void Stub_UnregisterObject(ObjectClass * obj)
{
	for (int i = 0; i < FixtureRegistryCount; i++) {
		if (FixtureRegistry[i] == obj) {
			for (int j = i + 1; j < FixtureRegistryCount; j++) {
				FixtureRegistry[j - 1] = FixtureRegistry[j];
			}
			FixtureRegistryCount--;
			return;
		}
	}
}

void Stub_ResetRegistry(void)
{
	FixtureRegistryCount = 0;
}

namespace {

ObjectClass * Registry_Find(TARGET target)
{
	RTTIType kind = Target_Kind(target);
	int val = (int)Target_Value(target);
	for (int i = 0; i < FixtureRegistryCount; i++) {
		ObjectClass * obj = FixtureRegistry[i];
		if (obj->RTTI == kind && obj->ID == val) {
			return(obj);
		}
	}
	if (kind == RTTI_ANIM) {
		if (val >= 1 && val <= ANIM_POOL_SLOTS) {
			return((ObjectClass *)AnimStorage[val - 1]);
		}
		return(NULL);
	}
	return(NULL);
}

} // namespace

ObjectClass * As_Object(TARGET target, bool check_active)
{
	ObjectClass * object = Registry_Find(target);
	if (check_active && object != NULL && !object->IsActive) {
		object = NULL;
	}
	return(object);
}

AircraftClass * As_Aircraft(TARGET target, bool check_active)
{
	AircraftClass * aircraft = Is_Target_Aircraft(target) ? (AircraftClass *)Registry_Find(target) : NULL;
	if (check_active && aircraft != NULL && !aircraft->IsActive) {
		aircraft = NULL;
	}
	return(aircraft);
}

VesselClass * As_Vessel(TARGET target, bool check_active)
{
	VesselClass * vessel = Is_Target_Vessel(target) ? (VesselClass *)Registry_Find(target) : NULL;
	if (check_active && vessel != NULL && !vessel->IsActive) {
		vessel = NULL;
	}
	return(vessel);
}

AnimClass * As_Animation(TARGET target, bool check_active)
{
	AnimClass * anim = Is_Target_Animation(target) ? (AnimClass *)Registry_Find(target) : NULL;
	if (check_active && anim != NULL && !anim->IsActive) {
		anim = NULL;
	}
	return(anim);
}

BuildingClass * As_Building(TARGET target, bool check_active)
{
	BuildingClass * building = Is_Target_Building(target) ? (BuildingClass *)Registry_Find(target) : NULL;
	if (check_active && building != NULL && !building->IsActive) {
		building = NULL;
	}
	return(building);
}

bool Target_Legal(TARGET target)
{
	if (target == TARGET_NONE) return(false);
	ObjectClass * obj = As_Object(target, false);
	if (obj) {
		return(obj->IsActive != 0);
	}
	return(true);
}

COORDINATE As_Coord(TARGET target)
{
	if (Target_Legal(target)) {
		if (Is_Target_Cell(target)) {
			int v = (int)Target_Value(target);
			int x = ((v & 0x0FFF) << 4) + 0x0008;
			int y = (((v>>12) & 0x0FFF) << 4) + 0x0008;
			return(XY_Coord((LEPTON)x, (LEPTON)y));
		}
		ObjectClass * obj = As_Object(target);
		if (obj != NULL) {
			return(obj->Target_Coord());
		}
	}
	return(0x00000000U);
}

TARGET As_Target(CELL cell)
{
	int x = Cell_X(cell);
	int y = Cell_Y(cell);
	x <<= 4;
	y <<= 4;
	x += 0x0008;
	y += 0x0008;
	return(Build_Target(RTTI_CELL, ((y << 12) | x) ));
}

TARGET As_Target(COORDINATE coord)
{
	int x = Coord_X(coord);
	int y = Coord_Y(coord);
	x >>= 4;
	y >>= 4;
	return(Build_Target(RTTI_CELL, ((y << 12) | x) ));
}

void CC_Draw_Shape(ObjectClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata, DirType rotation, cnc_long virtualscale, int width, int height)
{
	(void)rotation;
	(void)virtualscale;
	(void)width;
	(void)height;
	DrawShapeCalls++;
	DrawShapeLastObj = object;
	DrawShapeLastShape = shapefile;
	DrawShapeLastNum = shapenum;
	DrawShapeLastX = x;
	DrawShapeLastY = y;
	DrawShapeLastWindow = (int)window;
	DrawShapeLastFlags = flags;
	DrawShapeLastFading = fadingdata;
	DrawShapeLastGhost = ghostdata;
}

void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead)
{
	ExplosionCalls++;
	ExplosionLastCoord = coord;
	ExplosionLastStrength = strength;
	ExplosionLastSource = source;
	ExplosionLastWarhead = warhead;
	if (ExplosionVictim != NULL) {
		((ObjectClass *)ExplosionVictim)->IsActive = false;
	}
}

AnimType Combat_Anim(int damage, WarheadType warhead, LandType land)
{
	(void)damage;
	(void)warhead;
	(void)land;
	return((AnimType)CombatAnimFixture);
}

void GlyphX_Debug_Print(char const * message)
{
	(void)message;
	GlyphXPrintCalls++;
}

void BulletStub_SetExplosionVictim(void * victim)
{
	ExplosionVictim = victim;
}

void BulletStub_SetCombatAnim(int anim)
{
	CombatAnimFixture = anim;
}


/* --- anim closure fixtures (recorders + stub globals) --- */
/* Definition order matters: cpp2rust asserts in ConvertVarDeclSkipInit
** (duplicate decl ID) when IsTheaterShape precedes GameSpeed here. */
int GameSpeed = 0;
bool IsTheaterShape = false;
OptionsClass Options;
ColorRemapClass ColorRemaps[16];
HouseClass * HousePointerFixture = NULL;
HouseClass * HouseClass::As_Pointer(HousesType house)
{
	(void)house;
	return(HousePointerFixture);
}

int SoundEffectCalls = 0;
VocType SoundLastSound = VOC_NONE;
COORDINATE SoundLastCoord = 0;
void Sound_Effect(VocType sound, COORDINATE coord)
{
	SoundEffectCalls++;
	SoundLastSound = sound;
	SoundLastCoord = coord;
}

int PercentChanceCalls = 0;
int PercentChanceLast = 0;
bool PercentChanceFixture = false;
bool Percent_Chance(int percent)
{
	PercentChanceCalls++;
	PercentChanceLast = percent;
	return(PercentChanceFixture);
}

int ShakeScreenCalls = 0;
int ShakeScreenLast = 0;
void Shake_The_Screen(int intensity)
{
	ShakeScreenCalls++;
	ShakeScreenLast = intensity;
}

int WideAreaCalls = 0;
COORDINATE WideAreaLastCoord = 0;
int WideAreaLastRadius = 0;
int WideAreaLastDamage = 0;
TechnoClass * WideAreaLastSource = NULL;
WarheadType WideAreaLastWarhead = WARHEAD_NONE;
void Wide_Area_Damage(COORDINATE coord, int radius, int damage, TechnoClass * source, WarheadType warhead)
{
	WideAreaCalls++;
	WideAreaLastCoord = coord;
	WideAreaLastRadius = radius;
	WideAreaLastDamage = damage;
	WideAreaLastSource = source;
	WideAreaLastWarhead = warhead;
}

int BuildFrameCountCalls = 0;
int BuildFrameCountFixture = 0;
int Get_Build_Frame_Count(void const * shape)
{
	(void)shape;
	BuildFrameCountCalls++;
	return(BuildFrameCountFixture);
}

int BuildFrameHeightCalls = 0;
int BuildFrameHeightFixture = 0;
int Get_Build_Frame_Height(void const * shape)
{
	(void)shape;
	BuildFrameHeightCalls++;
	return(BuildFrameHeightFixture);
}

int FileTimeCalls = 0;
cnc_ulong FileTimeLowFixture = 0;
cnc_ulong FileTimeHighFixture = 0;
void GetSystemTimeAsFileTime(FILETIME * ft)
{
	FileTimeCalls++;
	ft->dwLowDateTime = FileTimeLowFixture;
	ft->dwHighDateTime = FileTimeHighFixture;
}

/* SmudgeClass pool recorder storage. */
namespace {
const int SMUDGE_POOL_SLOTS = 32;
alignas(8) unsigned char SmudgeStorage[SMUDGE_POOL_SLOTS][sizeof(SmudgeClass)];
bool SmudgeSlotUsed[SMUDGE_POOL_SLOTS];
} // namespace
int SmudgeClass::AllocateCalls = 0;
int SmudgeClass::FreeCalls = 0;
int SmudgeClass::CtorCalls = 0;
SmudgeType SmudgeClass::LastType = SMUDGE_NONE;
COORDINATE SmudgeClass::LastCoord = 0;
SmudgeClass::SmudgeClass(SmudgeType type, COORDINATE coord) : Type(type), Coord(coord)
{
	CtorCalls++;
	LastType = type;
	LastCoord = coord;
}
void * SmudgeClass::operator new(size_t)
{
	AllocateCalls++;
	for (int i = 0; i < SMUDGE_POOL_SLOTS; i++) {
		if (!SmudgeSlotUsed[i]) {
			SmudgeSlotUsed[i] = true;
			return((void *)SmudgeStorage[i]);
		}
	}
	return(NULL);
}
void SmudgeClass::operator delete(void * ptr)
{
	FreeCalls++;
	if (ptr == NULL) return;
	unsigned char const * raw = (unsigned char const *)ptr;
	for (int i = 0; i < SMUDGE_POOL_SLOTS; i++) {
		if (raw == SmudgeStorage[i]) SmudgeSlotUsed[i] = false;
	}
}
void SmudgeClass::Reset(void)
{
	AllocateCalls = 0;
	FreeCalls = 0;
	CtorCalls = 0;
	LastType = SMUDGE_NONE;
	LastCoord = 0;
	for (int i = 0; i < SMUDGE_POOL_SLOTS; i++) SmudgeSlotUsed[i] = false;
}
int SmudgeClass::LiveCount(void)
{
	int n = 0;
	for (int i = 0; i < SMUDGE_POOL_SLOTS; i++) {
		if (SmudgeSlotUsed[i]) n++;
	}
	return(n);
}

CCPtr<AnimTypeClass> AnimTypeHeap::Ptr(int id) const
{
	int idx = id + 1;
	if (idx < 0 || idx >= 130) return(CCPtr<AnimTypeClass>(NULL));
	return(CCPtr<AnimTypeClass>(&AnimTypeSlots[idx]));
}
AnimTypeHeap AnimTypes;
