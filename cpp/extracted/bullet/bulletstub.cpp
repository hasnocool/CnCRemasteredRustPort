#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The definitions the `bullet` closure needs, and only those.
#include "bullet.h"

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
int AnimClass::DoAtomDamageCalls = 0;
HousesType AnimClass::LastAtomHouse = HOUSE_NONE;
CELL AnimClass::LastAtomCell = 0;

namespace {
void * ExplosionVictim = NULL;
int CombatAnimFixture = -1;

const int BULLET_POOL_SLOTS = 32;
alignas(8) unsigned char BulletStorage[BULLET_POOL_SLOTS][sizeof(BulletClass)];
bool BulletSlotUsed[BULLET_POOL_SLOTS];

int Bullet_Slot_Index(BulletClass const * ptr)
{
	if (ptr == NULL) return(-1);
	unsigned char const * raw = (unsigned char const *)ptr;
	for (int i = 0; i < BULLET_POOL_SLOTS; i++) {
		if (raw == BulletStorage[i]) return(i);
	}
	return(-1);
}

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

int BulletPoolClass::ID(BulletClass const * ptr) const
{
	int slot = Bullet_Slot_Index(ptr);
	return(slot < 0 ? 0 : slot + 1);
}

void * BulletPoolClass::Allocate(void)
{
	AllocateCalls++;
	for (int i = 0; i < BULLET_POOL_SLOTS; i++) {
		if (!BulletSlotUsed[i]) {
			BulletSlotUsed[i] = true;
			return((void *)BulletStorage[i]);
		}
	}
	return(NULL);
}

int BulletPoolClass::Free_All(void)
{
	FreeAllCalls++;
	int freed = 0;
	for (int i = 0; i < BULLET_POOL_SLOTS; i++) {
		if (BulletSlotUsed[i]) {
			BulletSlotUsed[i] = false;
			freed++;
		}
	}
	return(freed);
}

void BulletPoolClass::Free(BulletClass * ptr)
{
	FreeCalls++;
	int slot = Bullet_Slot_Index(ptr);
	if (slot >= 0) {
		BulletSlotUsed[slot] = false;
	}
}

int BulletPoolClass::Count(void) const
{
	int n = 0;
	for (int i = 0; i < BULLET_POOL_SLOTS; i++) {
		if (BulletSlotUsed[i]) n++;
	}
	return(n);
}

BulletClass * BulletPoolClass::Ptr(int index) const
{
	int seen = 0;
	for (int i = 0; i < BULLET_POOL_SLOTS; i++) {
		if (BulletSlotUsed[i]) {
			if (seen == index) return((BulletClass *)BulletStorage[i]);
			seen++;
		}
	}
	return(NULL);
}

BulletClass * BulletPoolClass::Raw_Ptr(int index) const
{
	if (index < 1 || index > BULLET_POOL_SLOTS) return(NULL);
	return((BulletClass *)BulletStorage[index - 1]);
}

BulletPoolClass Bullets;

CCPtr<BulletTypeClass> BulletTypeHeap::Ptr(int id) const
{
	if (id < 0 || id >= 32) return(CCPtr<BulletTypeClass>(NULL));
	return(CCPtr<BulletTypeClass>(&BulletTypeSlots[id]));
}

BulletTypeHeap BulletTypes;

BulletTypeClass * BulletStub_TypeSlot(int id)
{
	if (id < 0 || id >= 32) return(NULL);
	return(&BulletTypeSlots[id]);
}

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

namespace {
alignas(8) unsigned char AnimDummyStorage[sizeof(AnimClass)];
} // namespace

void * AnimClass::operator new(size_t)
{
	void * ptr = Anims.Allocate();
	if (ptr != NULL) {
		((AnimClass *)ptr)->Set_Active();
	} else {
		GlyphX_Debug_Print("AnimClass::operator new FAILED");
		/* Recorder seam: shipped returns NULL here and callers null-check,
		** but clang's new-expression assumes a non-null allocation and
		** would construct on null. Return a static dummy slot instead;
		** pool counts are unaffected (Allocate already counted). */
		return((void *)AnimDummyStorage);
	}
	return(ptr);
}

AnimClass::AnimClass(AnimType animnum, COORDINATE coord, unsigned char timedelay, char loop)
	: ObjectClass(RTTI_ANIM, Anims.ID(this)),
	  Type(animnum), OwnerHouse(HOUSE_NONE), SortTarget(TARGET_NONE), AttachedObject(0),
	  DeletedCount(0), SortAboveCalls(0), LastSortTarget(TARGET_NONE), AttachCalls(0),
	  SetOwnerCalls(0), LastSetOwner(HOUSE_NONE), Loops(1)
{
	(void)timedelay;
	(void)loop;
	Coord = coord;
}

AnimTypeClass & AnimTypeClass::As_Reference(AnimType type)
{
	int idx = (int)type + 1;
	if (idx < 0) idx = 0;
	if (idx >= 130) idx = 129;
	return(AnimTypeSlots[idx]);
}

AnimTypeClass * BulletStub_AnimTypeSlot(int type)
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
	if (kind == RTTI_BULLET) {
		return((ObjectClass *)Bullets.Raw_Ptr(val));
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

void Shorten_Attached_Anims(ObjectClass * obj)
{
	ShortenCalls++;
	if (obj == NULL) return;
	for (int i = 0; i < Anims.Count(); i++) {
		AnimClass * anim = Anims.Ptr(i);
		if (anim && anim->AttachedObject == obj) {
			anim->Loops = 0;
		}
	}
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

/* `BULLET.H` declares these virtuals; the shipped BULLET.CPP does not
** define them (save/load lives elsewhere in the game). Empty recorder
** definitions so the vtable links in this extraction. */
void BulletClass::Code_Pointers(void) {}
void BulletClass::Decode_Pointers(void) {}
