#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
/* displaystub.cpp -- recorder definitions for REDALERT/DISPLAY.CPP
** closure. Translated with the unit (sidebar pattern): both halves
** of the differential harness run this same closure. Palette-table
** builders are deterministic recorders (the shipped builders live in
** CONQUER.CPP/PALETTE.CPP, outside this unit); Coord_Move carries the
** shipped COORD.CPP tables/formula; Confine_Rect carries the intended
** clamp semantics of the WIN32LIB asm. */
#include "display_td.h"
#include <string.h>

static void Copy_Name(char * dst, char const * src, int cap)
{
	int i = 0;
	if (src) { while (src[i] && i < cap - 1) { dst[i] = src[i]; i++; } }
	dst[i] = 0;
}

/* Recorder globals. */
int Stub_MouseX = 0;
int Stub_MouseY = 0;
int Stub_ShiftDown = 0;
int Stub_TargetLegalFlag = 0;
ObjectClass * Stub_AsObjectPtr = 0;
int Stub_TypeInitCount = 0;
static int Stub_TypeInitLast[16];
static int Stub_HideMouseCount = 0;
static int Stub_ShowMouseCount = 0;
static int Stub_SpeakCount = 0;
static int Stub_SpeakLast = 0;
static int Stub_GlyphXCount = 0;
static int Stub_GlyphXChecksum = 0;
static int Stub_ChangeWindowCount = 0;
static int Stub_ChangeWindowLast = 0;
static int Stub_ResetTheaterCount = 0;
static int Stub_PaletteBuildCount = 0;
static int Stub_RetrieveCount = 0;
static char Stub_LastRetrieveName[64];
static int Stub_LoadAllocCount = 0;
static int Stub_FindOrMakeCount = 0;
static int Stub_UnselectAllCount = 0;
static int Stub_BenchCounts[32];
static int Stub_RandomIndex = 0;
static int Stub_RandomValues[1024];
static int Stub_RandomValueCount = 0;
static int Stub_StringWidthPerChar = 8;
static int Stub_StringWidthOverride = -1;
static int Stub_DrawShapeCount = 0;
static int Stub_DrawShapeLastNum = 0;
static int Stub_DrawShapeLastX = 0;
static int Stub_DrawShapeLastY = 0;
static int Stub_DrawShapeLastWindow = 0;
static int Stub_DrawShapeLastFlags = 0;

void Stub_Set_Random_Values(int const * values, int count);
int Stub_Random_Queue_Count(void);

int Random_Pick(int low, int high)
{
	int value = low;
	if (Stub_RandomIndex < Stub_RandomValueCount) value = Stub_RandomValues[Stub_RandomIndex++];
	if (value < low) value = low;
	if (value > high) value = high;
	return value;
}
void Stub_Set_Random_Values(int const * values, int count)
{
	Stub_RandomValueCount = count > 1024 ? 1024 : count;
	for (int i = 0; i < Stub_RandomValueCount; i++) Stub_RandomValues[i] = values[i];
	Stub_RandomIndex = 0;
}
int Stub_Random_Queue_Count(void) { return Stub_RandomValueCount; }

int Confine_Rect(int * x, int * y, int w, int h, int width, int height)
{
	int shifted = 0;
	if (!x || !y) return 0;
	if (*x < 0) { *x = 0; shifted = 1; }
	if (*y < 0) { *y = 0; shifted = 1; }
	if (*x + w > width) { *x = width - w; shifted = 1; }
	if (*y + h > height) { *y = height - h; shifted = 1; }
	if (*x < 0) { *x = 0; shifted = 1; }
	if (*y < 0) { *y = 0; shifted = 1; }
	return shifted;
}
int Clip_Rect(int * x, int * y, int * w, int * h, int width, int height)
{
	if (!x || !y || !w || !h) return -1;
	if (*x >= width || *y >= height) return -1;
	if (*x < 0) { *w += *x; *x = 0; }
	if (*y < 0) { *h += *y; *y = 0; }
	if (*x + *w > width) *w = width - *x;
	if (*y + *h > height) *h = height - *y;
	if (*w < 0) *w = 0;
	if (*h < 0) *h = 0;
	return 0;
}

void Move_Point(short & x, short & y, DirType dir, unsigned short distance)
{
	static unsigned char const CosTable[256] = {
		0x00,0x03,0x06,0x09,0x0c,0x0f,0x12,0x15,
		0x18,0x1b,0x1e,0x21,0x24,0x27,0x2a,0x2d,
		0x30,0x33,0x36,0x39,0x3b,0x3e,0x41,0x43,
		0x46,0x49,0x4b,0x4e,0x50,0x52,0x55,0x57,
		0x59,0x5b,0x5e,0x60,0x62,0x64,0x65,0x67,
		0x69,0x6b,0x6c,0x6e,0x6f,0x71,0x72,0x74,
		0x75,0x76,0x77,0x78,0x79,0x7a,0x7b,0x7b,
		0x7c,0x7d,0x7d,0x7e,0x7e,0x7e,0x7e,0x7e,
		0x7f,0x7e,0x7e,0x7e,0x7e,0x7e,0x7d,0x7d,
		0x7c,0x7b,0x7b,0x7a,0x79,0x78,0x77,0x76,
		0x75,0x74,0x72,0x71,0x70,0x6e,0x6c,0x6b,
		0x69,0x67,0x66,0x64,0x62,0x60,0x5e,0x5b,
		0x59,0x57,0x55,0x52,0x50,0x4e,0x4b,0x49,
		0x46,0x43,0x41,0x3e,0x3b,0x39,0x36,0x33,
		0x30,0x2d,0x2a,0x27,0x24,0x21,0x1e,0x1b,
		0x18,0x15,0x12,0x0f,0x0c,0x09,0x06,0x03,
		0x00,0xfd,0xfa,0xf7,0xf4,0xf1,0xee,0xeb,
		0xe8,0xe5,0xe2,0xdf,0xdc,0xd9,0xd6,0xd3,
		0xd0,0xcd,0xca,0xc7,0xc5,0xc2,0xbf,0xbd,
		0xba,0xb7,0xb5,0xb2,0xb0,0xae,0xab,0xa9,
		0xa7,0xa5,0xa2,0xa0,0x9e,0x9c,0x9a,0x99,
		0x97,0x95,0x94,0x92,0x91,0x8f,0x8e,0x8c,
		0x8b,0x8a,0x89,0x88,0x87,0x86,0x85,0x85,
		0x84,0x83,0x83,0x82,0x82,0x82,0x82,0x82,
		0x82,0x82,0x82,0x82,0x82,0x82,0x83,0x83,
		0x84,0x85,0x85,0x86,0x87,0x88,0x89,0x8a,
		0x8b,0x8c,0x8e,0x8f,0x90,0x92,0x94,0x95,
		0x97,0x99,0x9a,0x9c,0x9e,0xa0,0xa2,0xa5,
		0xa7,0xa9,0xab,0xae,0xb0,0xb2,0xb5,0xb7,
		0xba,0xbd,0xbf,0xc2,0xc5,0xc7,0xca,0xcd,
		0xd0,0xd3,0xd6,0xd9,0xdc,0xdf,0xe2,0xe5,
		0xe8,0xeb,0xee,0xf1,0xf4,0xf7,0xfa,0xfd,
	};
	static unsigned char const SinTable[256] = {
		0x7f,0x7e,0x7e,0x7e,0x7e,0x7e,0x7d,0x7d,
		0x7c,0x7b,0x7b,0x7a,0x79,0x78,0x77,0x76,
		0x75,0x74,0x72,0x71,0x70,0x6e,0x6c,0x6b,
		0x69,0x67,0x66,0x64,0x62,0x60,0x5e,0x5b,
		0x59,0x57,0x55,0x52,0x50,0x4e,0x4b,0x49,
		0x46,0x43,0x41,0x3e,0x3b,0x39,0x36,0x33,
		0x30,0x2d,0x2a,0x27,0x24,0x21,0x1e,0x1b,
		0x18,0x15,0x12,0x0f,0x0c,0x09,0x06,0x03,
		0x00,0xfd,0xfa,0xf7,0xf4,0xf1,0xee,0xeb,
		0xe8,0xe5,0xe2,0xdf,0xdc,0xd9,0xd6,0xd3,
		0xd0,0xcd,0xca,0xc7,0xc5,0xc2,0xbf,0xbd,
		0xba,0xb7,0xb5,0xb2,0xb0,0xae,0xab,0xa9,
		0xa7,0xa5,0xa2,0xa0,0x9e,0x9c,0x9a,0x99,
		0x97,0x95,0x94,0x92,0x91,0x8f,0x8e,0x8c,
		0x8b,0x8a,0x89,0x88,0x87,0x86,0x85,0x85,
		0x84,0x83,0x83,0x82,0x82,0x82,0x82,0x82,
		0x82,0x82,0x82,0x82,0x82,0x82,0x83,0x83,
		0x84,0x85,0x85,0x86,0x87,0x88,0x89,0x8a,
		0x8b,0x8c,0x8e,0x8f,0x90,0x92,0x94,0x95,
		0x97,0x99,0x9a,0x9c,0x9e,0xa0,0xa2,0xa5,
		0xa7,0xa9,0xab,0xae,0xb0,0xb2,0xb5,0xb7,
		0xba,0xbd,0xbf,0xc2,0xc5,0xc7,0xca,0xcd,
		0xd0,0xd3,0xd6,0xd9,0xdc,0xdf,0xe2,0xe5,
		0xe8,0xeb,0xee,0xf1,0xf4,0xf7,0xfa,0xfd,
		0x00,0x03,0x06,0x09,0x0c,0x0f,0x12,0x15,
		0x18,0x1b,0x1e,0x21,0x24,0x27,0x2a,0x2d,
		0x30,0x33,0x36,0x39,0x3b,0x3e,0x41,0x43,
		0x46,0x49,0x4b,0x4e,0x50,0x52,0x55,0x57,
		0x59,0x5b,0x5e,0x60,0x62,0x64,0x65,0x67,
		0x69,0x6b,0x6c,0x6e,0x6f,0x71,0x72,0x74,
		0x75,0x76,0x77,0x78,0x79,0x7a,0x7b,0x7b,
		0x7c,0x7d,0x7d,0x7e,0x7e,0x7e,0x7e,0x7e,
	};
	x = (short)(x + ((int)(signed char)CosTable[(unsigned char)dir] * (int)distance * 2) / 256);
	y = (short)(y - ((int)(signed char)SinTable[(unsigned char)dir] * (int)distance * 2) / 256);
}
COORDINATE Coord_Move(COORDINATE start, DirType dir, unsigned short distance)
{
	short x = (short)Coord_X(start);
	short y = (short)Coord_Y(start);
	Move_Point(x, y, dir, distance);
	return XY_Coord((LEPTON)x, (LEPTON)y);
}
int String_Pixel_Width(char const * text)
{
	if (Stub_StringWidthOverride >= 0) return Stub_StringWidthOverride;
	if (!text) return 0;
	int len = 0;
	while (text[len]) len++;
	return len * Stub_StringWidthPerChar;
}
int Get_Mouse_X(void) { return Stub_MouseX; }
int Get_Mouse_Y(void) { return Stub_MouseY; }
void Hide_Mouse(void) { Stub_HideMouseCount++; }
void Show_Mouse(void) { Stub_ShowMouseCount++; }
void BStart(BenchType bench) { if (bench >= 0 && bench < BENCH_COUNT) Stub_BenchCounts[(int)bench]++; }
void BEnd(BenchType bench) { if (bench >= 0 && bench < BENCH_COUNT) Stub_BenchCounts[(int)bench]++; }
void Speak(VocType voc) { Stub_SpeakCount++; Stub_SpeakLast = (int)voc; }
void GlyphX_Debug_Print(char const * text)
{
	Stub_GlyphXCount++;
	if (text) { for (char const * p = text; *p; p++) Stub_GlyphXChecksum = Stub_GlyphXChecksum * 31 + (unsigned char)*p; }
}
bool DLL_Export_Get_Input_Key_State(KeyNumType key) { (void)key; return Stub_ShiftDown != 0; }
TARGET As_Target(CELL cell) { return (TARGET)(0x40000000L + (cnc_long)(unsigned short)cell); }
bool Target_Legal(TARGET target) { return Stub_TargetLegalFlag != 0 && target != 0; }
TARGET TargetClass(ObjectClass const * object) { return object ? object->As_Target() : 0; }
void CC_Draw_Shape(void const * shapes, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fading, void const * ghost)
{
	(void)shapes; (void)fading; (void)ghost;
	Stub_DrawShapeCount++;
	Stub_DrawShapeLastNum = shapenum;
	Stub_DrawShapeLastX = x;
	Stub_DrawShapeLastY = y;
	Stub_DrawShapeLastWindow = (int)window;
	Stub_DrawShapeLastFlags = flags;
}
bool Target_Legal_Object(ObjectClass const * object) { return object && Target_Legal(object->As_Target()); }
ObjectClass * As_Object(TARGET target) { if (target == 0) return 0; return Stub_AsObjectPtr; }

Pipe::Pipe(void) : Length(0) { Buffer[0] = 0; }
int Pipe::Put(void const * source, int size)
{
	if (size < 0) size = 0;
	if (Length + size > (int)sizeof(Buffer)) size = (int)sizeof(Buffer) - Length;
	if (size > 0 && source) memcpy(Buffer + Length, source, size);
	Length += size;
	return size;
}
Straw::Straw(void) : Length(0), Pos(0) { Buffer[0] = 0; }
int Straw::Get(void * dest, int size)
{
	int avail = Length - Pos;
	int n = size < avail ? size : avail;
	if (n < 0) n = 0;
	if (n > 0 && dest) memcpy(dest, Buffer + Pos, n);
	Pos += n;
	return n;
}
BufferPipe::BufferPipe(void * buffer, int size) : Data(buffer), Size(size) { Length = 0; }
BufferStraw::BufferStraw(void * buffer, int size) : Data(buffer), Size(size) { Length = size; Pos = 0; if (buffer && size > 0) memcpy(Buffer, buffer, size < (int)sizeof(Buffer) ? size : (int)sizeof(Buffer)); }

static void Note_Type_Init(int index, TheaterType theater)
{
	Stub_TypeInitCount++;
	if (index >= 0 && index < 16) Stub_TypeInitLast[index] = (int)theater;
}
void BuildingTypeClass::Init(TheaterType theater) { Note_Type_Init(0, theater); }
void UnitTypeClass::Init(TheaterType theater) { Note_Type_Init(1, theater); }
void InfantryTypeClass::Init(TheaterType theater) { Note_Type_Init(2, theater); }
void AircraftTypeClass::Init(TheaterType theater) { Note_Type_Init(3, theater); }
void VesselTypeClass::Init(TheaterType theater) { Note_Type_Init(4, theater); }
void TerrainTypeClass::Init(TheaterType theater) { Note_Type_Init(5, theater); }
void BulletTypeClass::Init(TheaterType theater) { Note_Type_Init(6, theater); }
void AnimTypeClass::Init(TheaterType theater) { Note_Type_Init(7, theater); }
void TemplateTypeClass::Init(TheaterType theater) { Note_Type_Init(8, theater); }
void OverlayTypeClass::Init(TheaterType theater) { Note_Type_Init(9, theater); }
void SmudgeTypeClass::Init(TheaterType theater) { Note_Type_Init(10, theater); }

static TemplateTypeClass TemplateStubTable[512];
static OverlayTypeClass OverlayStubTable[64];
static SmudgeTypeClass SmudgeStubTable[64];
TemplateTypeClass const & TemplateTypeClass::As_Reference(TemplateType type) { return TemplateStubTable[((unsigned int)type) & 511]; }
OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType type) { return OverlayStubTable[(((int)type) + 1) & 63]; }
SmudgeTypeClass const & SmudgeTypeClass::As_Reference(SmudgeType type) { return SmudgeStubTable[(((int)type) + 1) & 63]; }
void Stub_Set_Smudge_Bib(int type, int bib) { SmudgeStubTable[(type + 1) & 63].IsBib = bib != 0; }
void Stub_Set_Overlay_Wall(int type, int wall) { OverlayStubTable[(type + 1) & 63].IsWall = wall != 0; }

HouseTypeClass HouseTypeTable[32];
static HouseClass HouseTable[32];
static bool HouseInitFlag[32];
HouseClass::HouseClass(void)
	: Class(0), IsPlayerControl(false), IsActive(false), IsDefeated(false), IsHuman(false),
	  Id(0), RadarSpied(0), AllyMask(0), BScan(false), IsGPSActive(false), UnitToTeleport(0) {}
void HouseClass::Stub_Set_House(HousesType house)
{
	int idx = (int)house + 1;
	if (idx < 0 || idx >= 32) idx = 0;
	Class = &HouseTypeTable[idx];
	HouseTypeTable[idx].House = house;
	Id = idx;
}
HouseClass * HouseClass::Stub_Make_House(HousesType house)
{
	int idx = (int)house + 1;
	if (idx < 0 || idx >= 32) return 0;
	if (!HouseInitFlag[idx]) { HouseTable[idx].Stub_Set_House(house); HouseInitFlag[idx] = true; }
	return &HouseTable[idx];
}
HouseClass * HouseClass::As_Pointer(HousesType house)
{
	if ((int)house < 0 || (int)house >= HOUSE_COUNT) return 0;
	return Stub_Make_House(house);
}
bool HouseClass::Is_Ally(HouseClass * house) const
{
	if (!house || !house->Class) return false;
	int idx = (int)house->Class->House + 1;
	if (idx < 0 || idx >= 32) return false;
	return ((AllyMask >> idx) & 1u) != 0;
}
bool HouseClass::Is_Ally(HousesType house) const
{
	int idx = (int)house + 1;
	if (idx < 0 || idx >= 32) return false;
	return ((AllyMask >> idx) & 1u) != 0;
}
HouseClass * PlayerPtr = 0;

static ObjectTypeClass DummyType;
ObjectClass::ObjectClass(void)
	: Coord(0), IsActive(false), IsInLimbo(false), Strength(0), Height(0), Id(0),
	  RttiKind(RTTI_NONE), Layer(LAYER_GROUND), TechnoFlag(false), FootFlag(false),
	  SelectedByPlayer(false), OwnedByPlayer(false), PlayersArmy(false),
	  CanRepairFlag(false), CanDemolishFlag(false), SelectResult(true),
	  SelectCount(0), UnselectCount(0), LookCount(0), MarkCount(0), LastMark(0),
	  RenderCount(0), ClickCount(0), LastClickAction(0), CenterCoordValue(0),
	  OwnerValue(HOUSE_NONE), TargetValue(0), ActionVsObject(ACTION_NONE),
	  ActionVsCell(ACTION_NONE), TypePtr(0)
{
	for (int i = 0; i < 32; i++) { OccupyListArr[i] = REFRESH_EOL; OverlapListArr[i] = REFRESH_EOL; }
}
ObjectTypeClass const & ObjectClass::Class_Of(void) const { return TypePtr ? *TypePtr : DummyType; }
bool ObjectClass::Select(bool allowvoice)
{
	(void)allowvoice;
	SelectCount++;
	if (!SelectResult) return false;
	if (SelectedByPlayer) return false;
	SelectedByPlayer = true;
	CurrentObject.Add(this);
	return true;
}
void ObjectClass::Unselect(void)
{
	UnselectCount++;
	SelectedByPlayer = false;
	CurrentObject.Delete(this);
}
void ObjectClass::Look(void) { LookCount++; }
bool ObjectClass::Mark(MarkType mark) { MarkCount++; LastMark = (int)mark; return true; }
void ObjectClass::Render(bool forced) { (void)forced; RenderCount++; }
void ObjectClass::Active_Click_With(ActionType action, ObjectClass const * object) { (void)object; ClickCount++; LastClickAction = (int)action; }
void ObjectClass::Active_Click_With(ActionType action, CELL cell) { (void)cell; ClickCount++; LastClickAction = (int)action; }
ActionType ObjectClass::What_Action(ObjectClass const * object) const { (void)object; return ActionVsObject; }
ActionType ObjectClass::What_Action(CELL cell) const { (void)cell; return ActionVsCell; }
bool TechnoClass::Is_Cloaked(HouseClass * house) const { (void)house; return CloakedFlag || CloakedFlag2; }
bool TechnoClass::Is_Cloaked(HouseClass * house, bool always) const { (void)house; (void)always; return CloakedFlag || CloakedFlag2; }
bool TechnoClass::Is_Discovered_By_Player(HouseClass * house) const { (void)house; return DiscoveredFlag; }
void TechnoClass::Revealed(HouseClass * house) { (void)house; RevealedCount++; }
bool TechnoClass::Can_Teleport_Here(CELL cell) const { (void)cell; return CanTeleportFlag; }
bool TechnoClass::In_Range(TARGET target, int distance) const { (void)target; (void)distance; return InRangeFlag; }
AnimClass::AnimClass(int type, COORDINATE coord) { (void)type; Coord = coord; }

InfantryList Infantry;
UnitList Units;
BuildingList Buildings;
VesselList Vessels;
AircraftList Aircraft;
LogicClass Logic;
SelectedObjectsType CurrentObject;
bool AllowVoice = true;
bool FormMove = false;
SpeedType FormSpeed = SPEED_WHEEL;
MPHType FormMaxSpeed = MPH_LIGHT_SPEED;
bool Unselect_All(void)
{
	Stub_UnselectAllCount++;
	while (CurrentObject.Count() > 0) {
		ObjectClass * obj = CurrentObject[0];
		int before = CurrentObject.Count();
		obj->Unselect();
		if (CurrentObject.Count() >= before) break;
	}
	return true;
}
bool Unselect_All_Except(ObjectClass * except)
{
	Stub_UnselectAllCount++;
	for (int i = CurrentObject.Count() - 1; i >= 0; i--) {
		ObjectClass * obj = CurrentObject[i];
		if (obj != except) obj->Unselect();
	}
	return true;
}

bool LayerClass::Submit(ObjectClass const * object, bool sort)
{
	SubmitCount++;
	if (!object) return false;
	Add((ObjectClass *)object);
	if (sort) Sort();
	return true;
}
int LayerClass::Sorted_Add(ObjectClass const * object)
{
	SortedAddCount++;
	if (!object) return -1;
	Add((ObjectClass *)object);
	Sort();
	for (int i = 0; i < ActiveCount; i++) if (Items[i] == object) return i;
	return -1;
}
void LayerClass::Sort(void)
{
	for (int i = 1; i < ActiveCount; i++) {
		ObjectClass * key = Items[i];
		int j = i - 1;
		while (j >= 0) {
			COORDINATE a = Items[j]->Center_Coord();
			COORDINATE b = key->Center_Coord();
			bool after = Coord_Y(a) > Coord_Y(b) || (Coord_Y(a) == Coord_Y(b) && Coord_X(a) > Coord_X(b));
			if (!after) break;
			Items[j + 1] = Items[j];
			j--;
		}
		Items[j + 1] = key;
	}
}
static TriggerClass TriggerPool[64];
static int TriggerPoolCount = 0;
TriggerClass * Find_Or_Make(TriggerTypeClass * type)
{
	Stub_FindOrMakeCount++;
	for (int i = 0; i < TriggerPoolCount; i++) if (TriggerPool[i].Class == type) return &TriggerPool[i];
	if (TriggerPoolCount >= 64) return 0;
	TriggerClass * t = &TriggerPool[TriggerPoolCount];
	t->Id = TriggerPoolCount;
	t->Class = type;
	t->AttachCount = 0;
	t->Cell = -1;
	TriggerPoolCount++;
	return t;
}

CellClass::CellClass(void)
	: ID(0), IsPlot(false), IsCursorHere(false), IsMapped(false), IsVisible(false),
	  IsWaypoint(false), IsRadarCursor(false), IsFlagged(false), IsToShroud(false),
	  IsTrigger(false), GenerallyClear(false), CellTerrainVal(0),
	  Jammed(0), TType(TEMPLATE_CLEAR1), TIcon(0), Overlay(OVERLAY_NONE), OverlayData(0),
	  Smudge(SMUDGE_NONE), SmudgeData(0), Owner(HOUSE_NONE), InfType(HOUSE_NONE),
	  MappedMask(0), VisibleMask(0), Land(LAND_CLEAR), OverrideLand(LAND_CLEAR),
	  ClearToMoveResult(true), JammingFlag(false), ClosestFreeValue(0), HasClosestFree(false),
	  TechnoPtr(0), BuildingPtr(0), ObjectPtr(0), RedrawCount(0), LastRedrawArg(0),
	  DrawCount(0), LastDrawX(0), LastDrawY(0), LastDrawFlag(0)
{
	for (int i = 0; i < MZONE_COUNT; i++) Zones[i] = 0;
	for (int i = 0; i < 5; i++) SpotFree[i] = true;
}
static int House_Bit(HouseClass * house)
{
	int idx = house && house->Class ? (int)house->Class->House + 1 : 0;
	if (idx < 0) idx = 0;
	if (idx >= 32) idx = 31;
	return idx;
}
bool CellClass::Is_Mapped(HouseClass * house) const { return ((MappedMask >> House_Bit(house)) & 1u) != 0; }
bool CellClass::Is_Visible(HouseClass * house) const { return ((VisibleMask >> House_Bit(house)) & 1u) != 0; }
void CellClass::Set_Mapped(HouseClass * house, bool set)
{
	unsigned int bit = 1u << House_Bit(house);
	if (set) MappedMask |= bit; else MappedMask &= ~bit;
}
void CellClass::Set_Visible(HouseClass * house, bool set)
{
	unsigned int bit = 1u << House_Bit(house);
	if (set) VisibleMask |= bit; else VisibleMask &= ~bit;
}
bool CellClass::Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry, bool ignorevehicles, int zone, MZoneType check) const
{
	(void)loco; (void)ignoreinfantry; (void)ignorevehicles; (void)zone; (void)check;
	return ClearToMoveResult;
}
bool CellClass::Is_Spot_Free(int spot) const
{
	if (spot < 0 || spot > 4) return false;
	return SpotFree[spot];
}
COORDINATE CellClass::Closest_Free_Spot(COORDINATE coord, bool any) const
{
	(void)any;
	return HasClosestFree ? ClosestFreeValue : coord;
}
int CellClass::Spot_Index(COORDINATE coord)
{
	COORDINATE rel = Coord_Fraction(coord);
	if (Distance(rel, (COORDINATE)0x00800080L) < 60) return 0;
	int index = 0;
	if (Coord_X(rel) > 0x80) index |= 0x01;
	if (Coord_Y(rel) > 0x80) index |= 0x02;
	return index + 1;
}
void CellClass::Redraw_Objects(bool forced) { RedrawCount++; LastRedrawArg = forced ? 1 : 0; }
void CellClass::Draw_It(int x, int y) { DrawCount++; LastDrawX = x; LastDrawY = y; LastDrawFlag = 0; }
void CellClass::Draw_It(int x, int y, bool flag) { DrawCount++; LastDrawX = x; LastDrawY = y; LastDrawFlag = flag ? 1 : 0; }

void GraphicBufferClass::Blit(GraphicBufferClass & source, int sx, int sy, int dx, int dy, int w, int h)
{
	(void)source;
	BlitCount++;
	LastBlit[0] = sx; LastBlit[1] = sy; LastBlit[2] = dx; LastBlit[3] = dy; LastBlit[4] = w; LastBlit[5] = h;
}
void GraphicBufferClass::Blit(GraphicBufferClass & source, int sx, int sy, int dx, int dy, int w, int h, bool flag)
{
	(void)flag;
	Blit(source, sx, sy, dx, dy, w, h);
}
void GraphicBufferClass::Draw_Rect(int x1, int y1, int x2, int y2, int color)
{
	DrawRectCount++;
	LastRect[0] = x1; LastRect[1] = y1; LastRect[2] = x2; LastRect[3] = y2; LastRect[4] = color;
}
void GraphicBufferClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	FillRectCount++;
	LastRect[0] = x1; LastRect[1] = y1; LastRect[2] = x2; LastRect[3] = y2; LastRect[4] = color;
}
GraphicBufferClass SeenBuff;
GraphicBufferClass HidPage;
GraphicBufferClass SeenPage;
static GraphicBufferClass LogicPageStorage;
GraphicBufferClass * LogicPage = &LogicPageStorage;

PaletteClass GamePalette;
PaletteClass OriginalPalette;
RemapControlType ColorRemaps[PCOLOR_COUNT];
static int Palette_Fade(unsigned char value, int color, int amount)
{
	int v = ((int)value * (255 - amount) + color * amount) / 255;
	if (v < 0) v = 0;
	if (v > 255) v = 255;
	return v;
}
void Build_Fading_Table(unsigned char const * palette, unsigned char * table, int color, int amount)
{
	Stub_PaletteBuildCount++;
	if (!palette || !table) return;
	for (int i = 0; i < 256; i++) table[i] = (unsigned char)Palette_Fade(palette[i], color, amount);
}
void Conquer_Build_Fading_Table(PaletteClass const & palette, unsigned char * table, int color, int amount)
{
	Build_Fading_Table(palette.Data, table, color, amount);
}
void Make_Fading_Table(PaletteClass const & palette, unsigned char * table, int color, int amount)
{
	Build_Fading_Table(palette.Data, table, color, amount);
}
static void Build_Translucent_Impl(PaletteClass const & palette, TLucentType const * cols, int count, unsigned char * table)
{
	Stub_PaletteBuildCount++;
	if (!cols || !table) return;
	for (int e = 0; e < count; e++) {
		for (int i = 0; i < 256; i++) {
			int v = (int)palette.Data[i] + cols[e].Source * 2 + cols[e].Dest + cols[e].Translucency + cols[e].Padding;
			table[e * 256 + i] = (unsigned char)(v & 0xFF);
		}
	}
}
void Build_Translucent_Table(PaletteClass const & palette, TLucentType const * cols, int count, unsigned char * table) { Build_Translucent_Impl(palette, cols, count, table); }
void Conquer_Build_Translucent_Table(PaletteClass const & palette, TLucentType const * cols, int count, unsigned char * table) { Build_Translucent_Impl(palette, cols, count, table); }

TheaterDataType const Theaters[THEATER_COUNT] = {
	{ "TEMPERATE", "TEMPERATE", "" },
	{ "SNOW", "SNOW", "" },
	{ "INTERIOR", "INTERIOR", "" }
};
static Buffer TheaterBufferObj;
Buffer * TheaterBuffer = &TheaterBufferObj;
PKey FastKey = 0;
TheaterType LastTheater = THEATER_NONE;
MFCD * TheaterData = 0;
static unsigned char DummyIconset[256];
static bool DummyIconsetInit = false;
static unsigned char * Dummy_Iconset_Ptr(void)
{
	if (!DummyIconsetInit) {
		for (int i = 0; i < 256; i++) DummyIconset[i] = (unsigned char)i;
		DummyIconsetInit = true;
	}
	return DummyIconset;
}
MFCD::MFCD(char const * name, void * key)
	: CacheCount(0), CacheResult(1)
{
	(void)key;
	Name[0] = 0;
	Copy_Name(Name, name, (int)sizeof(Name));
}
bool MFCD::Cache(void * buffer) { (void)buffer; CacheCount++; return CacheResult != 0; }
void const * MFCD::Retrieve(char const * name)
{
	Stub_RetrieveCount++;
	Copy_Name(Stub_LastRetrieveName, name, (int)sizeof(Stub_LastRetrieveName));
	return Dummy_Iconset_Ptr();
}
RawFileClass::RawFileClass(char const * name) : Available(false)
{
	Name[0] = 0;
	Copy_Name(Name, name, (int)sizeof(Name));
}
void const * Load_Alloc_Data(RawFileClass & file) { (void)file; Stub_LoadAllocCount++; return Dummy_Iconset_Ptr(); }

static char INISection[256][32];
static char INIEntry[256][64];
static int INIValue[256];
static TriggerTypeClass * INITrig[256];
static int INICount = 0;
static int INI_Find(char const * section, char const * entry)
{
	for (int i = 0; i < INICount; i++) if (strcmp(INISection[i], section) == 0 && strcmp(INIEntry[i], entry) == 0) return i;
	return -1;
}
static int INI_Upsert(char const * section, char const * entry)
{
	int idx = INI_Find(section, entry);
	if (idx >= 0) return idx;
	if (INICount >= 256) return -1;
	idx = INICount++;
	Copy_Name(INISection[idx], section, 32);
	Copy_Name(INIEntry[idx], entry, 64);
	INIValue[idx] = 0;
	INITrig[idx] = 0;
	return idx;
}
int CCINIClass::Get_Int(char const * section, char const * entry, int defvalue) const
{
	int idx = INI_Find(section, entry);
	return idx >= 0 ? INIValue[idx] : defvalue;
}
void CCINIClass::Put_Int(char const * section, char const * entry, int value)
{
	int idx = INI_Upsert(section, entry);
	if (idx >= 0) INIValue[idx] = value;
}
TheaterType CCINIClass::Get_TheaterType(char const * section, char const * entry, TheaterType defvalue) const
{
	return (TheaterType)Get_Int(section, entry, (int)defvalue);
}
void CCINIClass::Put_TheaterType(char const * section, char const * entry, TheaterType value) { Put_Int(section, entry, (int)value); }
TriggerTypeClass * CCINIClass::Get_TriggerType(char const * section, char const * entry) const
{
	int idx = INI_Find(section, entry);
	return idx >= 0 ? INITrig[idx] : 0;
}
void CCINIClass::Put_TriggerType(char const * section, char const * entry, TriggerTypeClass * value)
{
	int idx = INI_Upsert(section, entry);
	if (idx >= 0) INITrig[idx] = value;
}
int CCINIClass::Entry_Count(char const * section) const
{
	int n = 0;
	for (int i = 0; i < INICount; i++) if (strcmp(INISection[i], section) == 0) n++;
	return n;
}
char const * CCINIClass::Get_Entry(char const * section, int index) const
{
	int n = 0;
	for (int i = 0; i < INICount; i++) {
		if (strcmp(INISection[i], section) != 0) continue;
		if (n == index) return INIEntry[i];
		n++;
	}
	return "";
}
static unsigned char UUData[32768];
static int UULen = 0;
static char UUSection[64];
int CCINIClass::Get_UUBlock(char const * section, void * buffer, int size) const
{
	if (strcmp(section, UUSection) != 0 || !buffer) return 0;
	int n = UULen < size ? UULen : size;
	if (n > 0) memcpy(buffer, UUData, n);
	return n;
}
void CCINIClass::Put_UUBlock(char const * section, void const * buffer, int len)
{
	Copy_Name(UUSection, section, (int)sizeof(UUSection));
	UULen = len > 32768 ? 32768 : len;
	if (buffer && UULen > 0) memcpy(UUData, buffer, UULen);
}
void CCINIClass::Clear(char const * section)
{
	int i = 0;
	while (i < INICount) {
		if (strcmp(INISection[i], section) == 0) {
			for (int j = i; j + 1 < INICount; j++) {
				Copy_Name(INISection[j], INISection[j + 1], 32);
				Copy_Name(INIEntry[j], INIEntry[j + 1], 64);
				INIValue[j] = INIValue[j + 1];
				INITrig[j] = INITrig[j + 1];
			}
			INICount--;
		} else i++;
	}
}
void CCINIClass::Stub_Set_Int(char const * section, char const * entry, int value) { Put_Int(section, entry, value); }
void CCINIClass::Stub_Set_Entry(char const * section, char const * entry, TriggerTypeClass * trigger)
{
	int idx = INI_Upsert(section, entry);
	if (idx >= 0) INITrig[idx] = trigger;
}
void CCINIClass::Stub_Set_UUBlock(char const * section, unsigned char const * data, int len) { Put_UUBlock(section, data, len); }
int CCINIClass::Stub_Count(void) const { return INICount; }
int CCINIClass::Stub_Int_At(int index) const { return (index >= 0 && index < INICount) ? INIValue[index] : 0; }
int CCINIClass::Stub_Get_Int(char const * section, char const * entry, int defvalue) const { return Get_Int(section, entry, defvalue); }
char _staging_buffer[32000];

ScenarioClass Scen;
bool Debug_Map = false;
bool Debug_Unshroud = false;
bool PassedProximity = false;
int ScenarioInit = 0;
bool ShareAllyVisibility = false;
int GlyphXClientSidebarWidthInLeptons = 0;
int WindowList[WINDOW_COUNT][WINDOWINDEX_COUNT];
WindowNumberType Window = WINDOW_MAIN;
void Change_Window(int window) { Stub_ChangeWindowCount++; Stub_ChangeWindowLast = window; }
void Reset_Theater_Shapes(void) { Stub_ResetTheaterCount++; }
SessionClass Session;
RulesClass Rule;
OptionsClass Options;
EventListClass OutList;
ChronalVortexClass ChronalVortex;
KeyboardClass KeyboardObj;
KeyboardClass * Keyboard = &KeyboardObj;

GadgetClass * MapClass::Buttons = 0;
MapClass::MapClass(void)
	: MapCellX(0), MapCellY(0), MapCellWidth(0), MapCellHeight(0), TotalValue(0), IsSmall(false),
	  XSize(0), YSize(0), Size(0), GIsToRedraw(false), GIsToUpdate(false),
	  OneTimeCount(0), InitClearCount(0), InitIOCount(0), InitTheaterCount(0), LastTheaterArg(0),
	  AICount(0), DrawItCount(0), FlagRedrawCount(0), FlagRedrawLast(0), AddButtonCount(0),
	  SetDefaultMouseCount(0), LastMouseShape(0), LastMouseSmall(0), RevertMouseCount(0),
	  InitCount(0), LastInitTheater(0), CloseObjectCount(0), CloseObjectValue(0),
	  ReadBinaryCount(0), WriteBinaryCount(0), WriteBinaryValue(0), SetMapDimsCount(0) {}
MapClass::MapClass(NoInitClass const & x) : MapClass() { (void)x; }
void MapClass::One_Time(void)
{
	OneTimeCount++;
	if (!Array.Is_Allocated()) Array.Resize(MAP_CELL_TOTAL);
}
void MapClass::Init_Clear(void) { InitClearCount++; GIsToRedraw = false; GIsToUpdate = false; }
void MapClass::Init_IO(void) { InitIOCount++; }
void MapClass::Init_Theater(TheaterType theater) { InitTheaterCount++; LastTheaterArg = (int)theater; }
void MapClass::Init(TheaterType theater) { InitCount++; LastInitTheater = (int)theater; }
void MapClass::AI(KeyNumType & input, int x, int y) { (void)input; (void)x; (void)y; AICount++; }
void MapClass::Draw_It(bool complete) { (void)complete; DrawItCount++; }
void MapClass::Flag_To_Redraw(bool complete)
{
	FlagRedrawCount++;
	FlagRedrawLast = complete ? 1 : 0;
	GIsToRedraw = true;
	if (complete) GIsToUpdate = true;
}
void MapClass::Add_A_Button(GadgetClass & gadget) { AddButtonCount++; Buttons = &gadget; }
void MapClass::Remove_A_Button(GadgetClass & gadget) { if (Buttons == &gadget) Buttons = 0; }
void MapClass::Set_Default_Mouse(MouseType mouse, bool wsmall)
{
	SetDefaultMouseCount++;
	LastMouseShape = (int)mouse;
	LastMouseSmall = wsmall ? 1 : 0;
}
bool MapClass::Override_Mouse_Shape(MouseType mouse, bool wsmall) { (void)mouse; (void)wsmall; return false; }
void MapClass::Revert_Mouse_Shape(void) { RevertMouseCount++; LastMouseShape = (int)MOUSE_NORMAL; }
void MapClass::Mouse_Small(bool wsmall) { IsSmall = wsmall; }
bool MapClass::In_Radar(CELL cell) const
{
	if (cell < 0 || cell >= MAP_CELL_TOTAL) return false;
	int x = Cell_X(cell);
	int y = Cell_Y(cell);
	return x >= MapCellX && x < MapCellX + MapCellWidth && y >= MapCellY && y < MapCellY + MapCellHeight;
}
ObjectClass * MapClass::Close_Object(COORDINATE coord) const { (void)coord; return CloseObjectValue; }
void MapClass::Set_Map_Dimensions(int x, int y, int w, int h)
{
	SetMapDimsCount++;
	MapCellX = x; MapCellY = y; MapCellWidth = w; MapCellHeight = h;
	XSize = w; YSize = h; Size = w * h;
}
bool MapClass::Read_Binary(BufferStraw & straw) { (void)straw; ReadBinaryCount++; return true; }
int MapClass::Write_Binary(BufferPipe & pipe) { (void)pipe; WriteBinaryCount++; return WriteBinaryValue; }

DisplayClass Map;
MouseType DisplayClass::Get_Mouse_Shape(void) const { return MOUSE_NORMAL; }

void Stub_Reset_Recorders(void)
{
	Stub_MouseX = 0; Stub_MouseY = 0; Stub_ShiftDown = 0; Stub_TargetLegalFlag = 0;
	Stub_AsObjectPtr = 0;
	Stub_TypeInitCount = 0;
	for (int i = 0; i < 16; i++) Stub_TypeInitLast[i] = 0;
	Stub_HideMouseCount = 0; Stub_ShowMouseCount = 0;
	Stub_SpeakCount = 0; Stub_SpeakLast = 0;
	Stub_GlyphXCount = 0; Stub_GlyphXChecksum = 0;
	Stub_ChangeWindowCount = 0; Stub_ChangeWindowLast = 0;
	Stub_ResetTheaterCount = 0;
	Stub_PaletteBuildCount = 0;
	Stub_RetrieveCount = 0; Stub_LastRetrieveName[0] = 0;
	Stub_LoadAllocCount = 0;
	Stub_FindOrMakeCount = 0;
	Stub_UnselectAllCount = 0;
	for (int i = 0; i < 32; i++) Stub_BenchCounts[i] = 0;
	Stub_RandomIndex = 0; Stub_RandomValueCount = 0;
	Stub_StringWidthPerChar = 8; Stub_StringWidthOverride = -1;
	Stub_DrawShapeCount = 0; Stub_DrawShapeLastNum = 0; Stub_DrawShapeLastX = 0;
	Stub_DrawShapeLastY = 0; Stub_DrawShapeLastWindow = 0; Stub_DrawShapeLastFlags = 0;
	INICount = 0; UULen = 0; UUSection[0] = 0;
	TriggerPoolCount = 0;
	OutList.Stub_Reset();
	ChronalVortex.SetRedrawCount = 0; ChronalVortex.RenderCount = 0;
	Options.FixupCount = 0;
	KeyboardObj.MouseQX = 0; KeyboardObj.MouseQY = 0;
	for (int i = 0; i < 64; i++) SmudgeStubTable[i].IsBib = false;
	for (int i = 0; i < 64; i++) OverlayStubTable[i].IsWall = false;
}
int Stub_Recorder_Snapshot(long long * out, int len)
{
	long long vals[64];
	int n = 0;
	vals[n++] = Stub_MouseX; vals[n++] = Stub_MouseY; vals[n++] = Stub_ShiftDown;
	vals[n++] = Stub_TargetLegalFlag; vals[n++] = Stub_TypeInitCount;
	for (int i = 0; i < 16; i++) vals[n++] = Stub_TypeInitLast[i];
	vals[n++] = Stub_HideMouseCount; vals[n++] = Stub_ShowMouseCount;
	vals[n++] = Stub_SpeakCount; vals[n++] = Stub_SpeakLast;
	vals[n++] = Stub_GlyphXCount; vals[n++] = Stub_GlyphXChecksum;
	vals[n++] = Stub_ChangeWindowCount; vals[n++] = Stub_ChangeWindowLast;
	vals[n++] = Stub_ResetTheaterCount; vals[n++] = Stub_PaletteBuildCount;
	vals[n++] = Stub_RetrieveCount; vals[n++] = Stub_LoadAllocCount;
	vals[n++] = Stub_FindOrMakeCount; vals[n++] = Stub_UnselectAllCount;
	vals[n++] = Stub_BenchCounts[BENCH_TACTICAL]; vals[n++] = Stub_BenchCounts[BENCH_OBJECTS];
	vals[n++] = Stub_BenchCounts[BENCH_SHROUD];
	vals[n++] = ChronalVortex.SetRedrawCount; vals[n++] = ChronalVortex.RenderCount;
	vals[n++] = Options.FixupCount;
	vals[n++] = OutList.AddCount; vals[n++] = OutList.Last.Type;
	vals[n++] = OutList.Last.Param1; vals[n++] = OutList.Last.Param2;
	vals[n++] = (long long)(Stub_AsObjectPtr != 0);
	vals[n++] = Stub_RandomIndex;
	vals[n++] = Stub_DrawShapeCount; vals[n++] = Stub_DrawShapeLastNum;
	vals[n++] = Stub_DrawShapeLastX; vals[n++] = Stub_DrawShapeLastY;
	vals[n++] = Stub_DrawShapeLastWindow; vals[n++] = Stub_DrawShapeLastFlags;
	int m = n < len ? n : len;
	for (int i = 0; i < m; i++) out[i] = vals[i];
	return n;
}
int Stub_INI_Snapshot(long long * out, int len)
{
	int n = 0;
	if (len < 1) return 1 + INICount * 4;
	out[n++] = INICount;
	for (int i = 0; i < INICount && n + 3 < len; i++) {
		long long h1 = 0, h2 = 0;
		for (char const * p = INISection[i]; *p; p++) h1 = h1 * 31 + (unsigned char)*p;
		for (char const * p = INIEntry[i]; *p; p++) h2 = h2 * 31 + (unsigned char)*p;
		out[n++] = h1; out[n++] = h2; out[n++] = INIValue[i];
		out[n++] = INITrig[i] ? INITrig[i]->Id : -1;
	}
	out[n++] = UULen;
	long long hu = 0;
	for (char const * p = UUSection; *p; p++) hu = hu * 31 + (unsigned char)*p;
	out[n++] = hu;
	for (int i = 0; i < UULen && i < 64 && n < len; i++) out[n++] = UUData[i];
	return n;
}

/* ---- TD additions ---- */
KeyboardClass * _Kbd = &KeyboardObj;
CELL Waypoint[28];
CELL Views[4];
DynamicVectorClass<TriggerClass *> CellTriggers;
MessageListClass Messages;
GameType GameToPlay = GAME_NORMAL;
int FontHeight = 0;
int ShapeBufferSize = 0;
int CachedIconsDrawn = 0;
int UnCachedIconsDrawn = 0;
int OverlappedVideoBlits = 0;

char const * TriggerClass::Get_Name(void) const
{
	static char buf[32];
	snprintf(buf, sizeof(buf), "TRIG%d", Id);
	return(buf);
}

TriggerClass * TriggerClass::As_Pointer(char const * name)
{
	static TriggerClass pool[64];
	static int next = 0;
	(void)name;
	TriggerClass *r = &pool[next & 63];
	next++;
	return(r);
}

MixFileClass::MixFileClass(char const * name) { (void)name; }
void const * MixFileClass::Retrieve(char const * name) { return(MFCD::Retrieve(name)); }

char const * Fading_Table_Name(char const * base, TheaterType theater)
{
	static char buf[256];
	char const *suffix = "TEM";
	switch (theater) {
		case THEATER_DESERT: suffix = "DES"; break;
		case THEATER_JUNGLE: suffix = "JUN"; break;
		case THEATER_TEMPERATE: suffix = "TEM"; break;
		case THEATER_WINTER: suffix = "WIN"; break;
		default: break;
	}
	snprintf(buf, sizeof(buf), "%s%s", base, suffix);
	return(buf);
}

TheaterType Theater_From_Name(char const * name)
{
	if (name && strstr(name, "DESERT")) return(THEATER_DESERT);
	if (name && strstr(name, "JUNGLE")) return(THEATER_JUNGLE);
	if (name && strstr(name, "WINTER")) return(THEATER_WINTER);
	if (name && strstr(name, "SNOW")) return(THEATER_WINTER);
	return(THEATER_TEMPERATE);
}

COORDINATE XYPixel_Coord(int x, int y)
{
	return((COORDINATE)(((y) << 16) | (x & 0xFFFF)));
}

COORDINATE Coord_Scatter(COORDINATE coord, int radius, bool use_max)
{
	(void)radius; (void)use_max;
	return(coord);
}

int WWGetPrivateProfileInt(char const * section, char const * entry, int def, char const * file)
{
	(void)section; (void)entry; (void)file;
	return(def);
}

unsigned int WWGetPrivateProfileString(char const * section, char const * entry, char const * def, char * buffer, unsigned int size, char const * file)
{
	(void)section; (void)entry; (void)file;
	if (!buffer || size == 0) {
		return(0);
	}
	char const *src = def ? def : "";
	unsigned int n = (unsigned int)strlen(src);
	if (n >= size) n = size - 1;
	memcpy(buffer, src, n);
	buffer[n] = 0;
	return(n);
}

int WWWritePrivateProfileInt(char const * section, char const * entry, int value, char const * file)
{
	(void)section; (void)entry; (void)value; (void)file;
	return(1);
}

int WWWritePrivateProfileString(char const * section, char const * entry, char const * value, char const * file)
{
	(void)section; (void)entry; (void)value; (void)file;
	return(1);
}

bool MFCD::Cache(void) { CacheCount++; return(CacheResult != 0); }
void MixFileClass::Cache(char const * name) { (void)name; }
void MixFileClass::Cache(void) { CacheCount++; }
void MixFileClass::Free_All(void) {}
