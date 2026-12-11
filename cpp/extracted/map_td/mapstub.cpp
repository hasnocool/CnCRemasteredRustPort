#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
/* mapstub.cpp -- recorder definitions for REDALERT/MAP.CPP closure.
** Not translated; rust/cnc_map/src/lib.rs mirrors every recorder. */
#include "map_td.h"
#include <string.h>
#include <stdarg.h>

SessionClass Session;
RulesClass Rule;
ScenarioClass Scen;
SpecialClass Special;
cnc_long Frame = 0;
int NewINIFormat = 3;
bool Debug_Force_Crash = false;
bool ShareAllyVisibility = false;
int MPlayerTiberium = 0;
int ScenarioInit = 0;
GameType GameToPlay = GAME_NORMAL;
VectorClass<TriggerClass *> CellTriggers;
HouseClass * PlayerPtr = 0;
TemplateTypeClass TemplateTable[512];
OverlayTypeClass OverlayTable[64];
TemplateTypeList TemplateTypes;
TriggerList MapTriggers;
AircraftList Aircraft;
static HouseClass HouseTable[32];
static TriggerClass TriggerTable[64];
static unsigned char IconSetMap[4096];

/* Recorder state (read by the harness through the extern "C" accessors). */
static int GScreenOneTimeCount = 0;
static int GScreenInitClearCount = 0;
static int FlagRedrawCount = 0;
static int FlagRedrawLast = 0;
static int MapCellCount = 0;
static cnc_long MapCellChecksum = 0;
static int ShroudCellCount = 0;
static cnc_long ShroudCellChecksum = 0;
static int JamCellCount = 0;
static cnc_long JamCellChecksum = 0;
static int UnJamCellCount = 0;
static cnc_long UnJamCellChecksum = 0;
static int ConstrainedLookCount = 0;
static cnc_long ConstrainedLookChecksum = 0;
static int AnimCtorCount = 0;
static int AnimCtorLastType = 0;
static cnc_long AnimCtorLastCoord = 0;
static int TemplateCtorCount = 0;
static cnc_long TemplateCtorChecksum = 0;
static int DetachAllCount = 0;
static cnc_long DetachAllChecksum = 0;
static int ShakeCount = 0;
static int ShakeLast = 0;
static int OnUpdateCount = 0;
static cnc_long OnUpdateChecksum = 0;
static int RandomIndex = 0;
static int RandomValues[1024];
static int RandomValueCount = 0;
static int IsTargetTriggerFlag = 0;

static int HouseIdOf(HouseClass * house) { return house ? house->Id : -1; }
static unsigned int HouseMask(HouseClass * house) {
	int id = HouseIdOf(house);
	if (id < 0 || id >= 31) return 0;
	return (unsigned int)(1u << id);
}
static unsigned int HouseMaskType(HousesType house) {
	int id = (int)house + 1;
	if (id < 0 || id >= 31) return 0;
	return (unsigned int)(1u << id);
}

int Random_Pick(int low, int high)
{
	int value = low;
	if (RandomIndex < RandomValueCount) value = RandomValues[RandomIndex++];
	if (value < low) value = low;
	if (value > high) value = high;
	return value;
}
TARGET As_Target(CELL cell) { return (TARGET)cell; }
void Detach_This_From_All(TARGET target, bool all)
{
	(void)all;
	DetachAllCount++;
	DetachAllChecksum = DetachAllChecksum * 31 + (cnc_long)target;
}
bool Is_Target_Trigger(TARGET target) { (void)target; return IsTargetTriggerFlag != 0; }
void Shake_The_Screen(int shakes) { ShakeCount++; ShakeLast = shakes; }
void On_Update_Map_Cell(int cell_x, int cell_y, char const * template_type_name)
{
	OnUpdateCount++;
	OnUpdateChecksum = OnUpdateChecksum * 31 + cell_x;
	OnUpdateChecksum = OnUpdateChecksum * 31 + cell_y;
	if (template_type_name) {
		for (char const * p = template_type_name; *p; p++)
			OnUpdateChecksum = OnUpdateChecksum * 31 + (unsigned char)*p;
	}
}
unsigned char * Get_Icon_Set_Map(void const * image_data) { (void)image_data; return IconSetMap; }
TriggerClass * As_Trigger(TARGET target)
{
	cnc_long idx = target % 64;
	if (idx < 0) idx += 64;
	return &TriggerTable[idx];
}

Pipe::Pipe(void) : Length(0) { Buffer[0] = 0; }
int Pipe::Put(void const * source, int size)
{
	if (size < 0) size = 0;
	if (Length + size > (int)sizeof(Buffer)) size = (int)sizeof(Buffer) - Length;
	if (size > 0) memcpy(Buffer + Length, source, size);
	Length += size;
	return size;
}
Straw::Straw(void) : Length(0), Pos(0) { Buffer[0] = 0; }
int Straw::Get(void * dest, int size)
{
	int avail = Length - Pos;
	int n = size < avail ? size : avail;
	if (n < 0) n = 0;
	if (n > 0) memcpy(dest, Buffer + Pos, n);
	Pos += n;
	return n;
}
LCWPipe::LCWPipe(int mode) : Target(0), Mode(mode) {}
void LCWPipe::Put_To(Pipe * pipe) { Target = pipe; }
int LCWPipe::Put(void const * source, int size)
{
	if (!Target) return size;
	return Target->Put(source, size);
}
LCWStraw::LCWStraw(int mode) : Source(0), Mode(mode) {}
void LCWStraw::Get_From(Straw * straw) { Source = straw; }
int LCWStraw::Get(void * dest, int size)
{
	if (!Source) return 0;
	return Source->Get(dest, size);
}

ObjectClass::ObjectClass(void)
	: Next(0), IsInLimbo(false), Coord(0), Strength(0), Height(0), Id(0),
	  IsTechnoFlag(false), Rtti(RTTI_NONE), CenterCoord(0), Layer(LAYER_GROUND),
	  TargetValue(0), IsActive(false), DamageTaken(0), TakeDamageCount(0),
	  LookCount(0), CloakedFlag(false)
{
	for (int i = 0; i < 32; i++) { OccupyList[i] = REFRESH_EOL; OverlapList[i] = REFRESH_EOL; }
}
bool ObjectClass::Is_Techno(void) const { return IsTechnoFlag; }
RTTIType ObjectClass::What_Am_I(void) const { return Rtti; }
COORDINATE ObjectClass::Center_Coord(void) const { return CenterCoord; }
ObjectTypeClass const & ObjectClass::Class_Of(void) const { return TypeObj; }
short const * ObjectClass::Occupy_List(void) const { return OccupyList; }
short const * ObjectClass::Overlap_List(void) const { return OverlapList; }
LayerType ObjectClass::In_Which_Layer(void) const { return Layer; }
void ObjectClass::Take_Damage(int damage, int distance, WarheadType warhead, void * source, bool force)
{
	(void)distance; (void)warhead; (void)source; (void)force;
	DamageTaken += damage;
	TakeDamageCount++;
}
void ObjectClass::Look(void) { LookCount++; }
TARGET ObjectClass::As_Target(void) const { return TargetValue; }
bool TechnoClass::Is_Cloaked(HouseClass * house) const { (void)house; return CloakedFlag; }

TemplateTypeClass const & TemplateTypeClass::As_Reference(TemplateType type)
{
	return TemplateTable[((int)type) & 511];
}
OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType type)
{
	return OverlayTable[(((int)type) + 1) & 63];
}
TemplateTypeClass * TemplateTypeList::Ptr(int index) const
{
	return &TemplateTable[index & 511];
}
void const * TemplateTypeClass::Get_Image_Data(void) const { return (void const *)this; }

AnimClass::AnimClass(AnimType type, COORDINATE coord)
{
	AnimCtorCount++;
	AnimCtorLastType = (int)type;
	AnimCtorLastCoord = (cnc_long)coord;
}
TemplateClass::TemplateClass(TemplateType type, CELL cell)
{
	TemplateCtorCount++;
	TemplateCtorChecksum = TemplateCtorChecksum * 31 + (cnc_long)type;
	TemplateCtorChecksum = TemplateCtorChecksum * 31 + (cnc_long)cell;
}

int HouseRegion::Threat_Value(void) const { return Threat; }
HouseClass::HouseClass(void)
	: IsPlayerControl(false), IsActive(false), IsDefeated(false), Center(0),
	  Id(0), IsHuman(false), ZoneResult(ZONE_NONE)
{
	for (int i = 0; i < MAP_TOTAL_REGIONS; i++) Regions[i].Threat = 0;
}
HouseClass * HouseClass::As_Pointer(HousesType house)
{
	int idx = (int)house;
	if (idx < 0 || idx >= 32) return 0;
	return &HouseTable[idx];
}
ZoneType HouseClass::Which_Zone(CELL cell) const { (void)cell; return ZoneResult; }

void CrateClass::Init(void) { Cell = -1; InitCount++; }
bool CrateClass::Create_Crate(CELL cell)
{
	CreateCount++;
	LastCreateCell = (int)cell;
	if (CreateResult) Cell = cell;
	return CreateResult;
}
bool CrateClass::Is_Here(CELL cell) const { return Is_Valid() && cell == Cell; }
bool CrateClass::Remove_It(void)
{
	RemoveCount++;
	if (RemoveResult) Cell = -1;
	return RemoveResult;
}
bool CrateClass::Is_Expired(void) const { return Is_Valid() && ExpiredFlag; }
bool CrateClass::Is_Valid(void) const { return Cell != -1; }

CellClass::CellClass(void)
	: ID(0), Jammed(0), Trigger(0), TType(TEMPLATE_NONE), TIcon(0),
	  Overlay(OVERLAY_NONE), OverlayData(0), Smudge(SMUDGE_NONE), SmudgeData(0),
	  Owner(HOUSE_NONE), InfType(HOUSE_NONE), OccupierPtr(0),
	  IsMappedByPlayerMask(0), IsVisibleByPlayerMask(0),
	  Land(LAND_CLEAR), OverrideLand(LAND_NONE), CTFFlag(0), IsFlagged(false),
	  ClearToMove(1), CanGrowFlag(0), CanSpreadFlag(0), TiberiumValue(0),
	  RecalcCount(0), RedrawCount(0), GrowCount(0), SpreadCount(0),
	  OccupyDownCount(0), OccupyUpCount(0), OverlapDownCount(0), OverlapUpCount(0),
	  TemplateNameSet(0), TemplateImageData(0), HasTerrain(false)
{
	for (int i = 0; i < MZONE_COUNT; i++) Zones[i] = 0;
	for (int i = 0; i < 6; i++) Overlapper[i] = 0;
	TemplateName[0] = 0;
}
bool CellClass::Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry, bool ignorevehicles, int zone, MZoneType check) const
{
	(void)loco; (void)ignoreinfantry; (void)ignorevehicles; (void)zone; (void)check;
	return ClearToMove != 0;
}
LandType CellClass::Land_Type(void) const { return (OverrideLand != LAND_NONE) ? OverrideLand : Land; }
ObjectClass * CellClass::Cell_Occupier(void) const { return OccupierPtr; }
CELL CellClass::Cell_Number(void) const { return ID; }
void CellClass::Occupy_Down(ObjectClass * object) { OccupierPtr = object; OccupyDownCount++; }
void CellClass::Occupy_Up(ObjectClass * object)
{
	OccupyUpCount++;
	if (OccupierPtr == object) OccupierPtr = 0;
}
void CellClass::Overlap_Down(ObjectClass * object)
{
	OverlapDownCount++;
	for (int i = 0; i < 6; i++) if (!Overlapper[i]) { Overlapper[i] = object; break; }
}
void CellClass::Overlap_Up(ObjectClass * object)
{
	OverlapUpCount++;
	for (int i = 0; i < 6; i++) if (Overlapper[i] == object) Overlapper[i] = 0;
}
void CellClass::Recalc_Attributes(void) { RecalcCount++; }
void CellClass::Redraw_Objects(void) { RedrawCount++; }
cnc_long CellClass::Tiberium_Adjust(bool pregame) { (void)pregame; return (cnc_long)TiberiumValue; }
bool CellClass::Can_Tiberium_Grow(void) const { return CanGrowFlag != 0; }
bool CellClass::Can_Tiberium_Spread(void) const { return CanSpreadFlag != 0; }
bool CellClass::Grow_Tiberium(void) { GrowCount++; return true; }
bool CellClass::Spread_Tiberium(bool forced) { (void)forced; SpreadCount++; return true; }
bool CellClass::Is_Mapped(HouseClass * house) const { return (IsMappedByPlayerMask & HouseMask(house)) != 0; }
bool CellClass::Is_Mapped(HousesType house) const { return (IsMappedByPlayerMask & HouseMaskType(house)) != 0; }
bool CellClass::Is_Visible(HouseClass * house) const { return (IsVisibleByPlayerMask & HouseMask(house)) != 0; }
bool CellClass::Is_Visible(HousesType house) const { return (IsVisibleByPlayerMask & HouseMaskType(house)) != 0; }
void CellClass::Set_Mapped(HouseClass * house, bool set)
{
	unsigned int mask = HouseMask(house);
	if (set) IsMappedByPlayerMask |= mask; else IsMappedByPlayerMask &= ~mask;
}
void CellClass::Set_Mapped(HousesType house, bool set)
{
	unsigned int mask = HouseMaskType(house);
	if (set) IsMappedByPlayerMask |= mask; else IsMappedByPlayerMask &= ~mask;
}
void CellClass::Set_Visible(HousesType house, bool set)
{
	unsigned int mask = HouseMaskType(house);
	if (set) IsVisibleByPlayerMask |= mask; else IsVisibleByPlayerMask &= ~mask;
}
void CellClass::Set_Visible(HouseClass * house, bool set)
{
	unsigned int mask = HouseMask(house);
	if (set) IsVisibleByPlayerMask |= mask; else IsVisibleByPlayerMask &= ~mask;
}
bool CellClass::Get_Template_Info(char * template_name, int & icon, void * & image_data)
{
	if (!TemplateNameSet) return false;
	strcpy(template_name, TemplateName);
	icon = (int)TIcon;
	image_data = TemplateImageData;
	return true;
}

void GScreenClass::One_Time(void) { GScreenOneTimeCount++; }
void GScreenClass::Init_Clear(void) { GScreenInitClearCount++; }
void GScreenClass::Flag_To_Redraw(bool complete)
{
	FlagRedrawCount++;
	FlagRedrawLast = complete ? 1 : 0;
}

bool DisplayClass::Map_Cell(CELL cell, HouseClass * house, bool check_radar_spied, bool and_for_allies)
{
	(void)check_radar_spied; (void)and_for_allies;
	MapCellCount++;
	MapCellChecksum = MapCellChecksum * 31 + (cnc_long)cell;
	MapCellChecksum = MapCellChecksum * 31 + HouseIdOf(house);
	return true;
}
bool DisplayClass::Shroud_Cell(CELL cell, HouseClass * house)
{
	ShroudCellCount++;
	ShroudCellChecksum = ShroudCellChecksum * 31 + (cnc_long)cell;
	ShroudCellChecksum = ShroudCellChecksum * 31 + HouseIdOf(house);
	return true;
}
bool DisplayClass::Jam_Cell(CELL cell, HouseClass * house)
{
	JamCellCount++;
	JamCellChecksum = JamCellChecksum * 31 + (cnc_long)cell;
	JamCellChecksum = JamCellChecksum * 31 + HouseIdOf(house);
	return true;
}
bool DisplayClass::UnJam_Cell(CELL cell, HouseClass * house)
{
	UnJamCellCount++;
	UnJamCellChecksum = UnJamCellChecksum * 31 + (cnc_long)cell;
	UnJamCellChecksum = UnJamCellChecksum * 31 + HouseIdOf(house);
	return true;
}
void DisplayClass::Constrained_Look(COORDINATE coord, LEPTON distance, HouseClass * house)
{
	ConstrainedLookCount++;
	ConstrainedLookChecksum = ConstrainedLookChecksum * 31 + (cnc_long)coord;
	ConstrainedLookChecksum = ConstrainedLookChecksum * 31 + (cnc_long)distance;
	ConstrainedLookChecksum = ConstrainedLookChecksum * 31 + HouseIdOf(house);
}

LayerClass DisplayClass::Layer[LAYER_COUNT];
MouseClass Map;


/* ---- TD additions ---- */
static int OverlayCtorCount = 0;
static int OverlayCtorLastType = 0;
static cnc_long OverlayCtorLastCell = 0;
OverlayClass::OverlayClass(int type, CELL cell)
{
	OverlayCtorCount++;
	OverlayCtorLastType = (int)type;
	OverlayCtorLastCell = (cnc_long)cell;
}
static int GlyphXPrintCount = 0;
static cnc_ulong GlyphXPrintHash = 0;
void GlyphX_Debug_Print(char const * text)
{
	GlyphXPrintCount++;
	cnc_ulong h = 5381;
	if (text) {
		for (char const * p = text; *p; p++) h = h * 33 + (unsigned char)*p;
	}
	GlyphXPrintHash = h;
}
int sprintf_s(char * dest, size_t size, char const * fmt, ...)
{
	va_list ap;
	va_start(ap, fmt);
	int n = vsnprintf(dest, size, fmt, ap);
	va_end(ap);
	return n;
}
void Add_CRC(cnc_ulong * crc, cnc_ulong value)
{
	if (!crc) return;
	*crc = (*crc * 31UL) + value + 1UL;
}
bool CellClass::Is_Clear_To_Move(bool ignoreinfantry, bool ignorevehicles) const
{
	(void)ignoreinfantry; (void)ignorevehicles;
	return (ClearToMove != 0);
}
bool CellClass::Is_Generally_Clear(void) const
{
	return (ClearToMove != 0);
}
TerrainClass * CellClass::Cell_Terrain(void) const
{
	return (HasTerrain) ? (TerrainClass *)&TerrainObj : (TerrainClass *)0;
}
ObjectClass * CellClass::Cell_Object(void) const
{
	return (OccupierPtr);
}
CellClass * CellClass::Adjacent_Cell(FacingType dir) const
{
	static const signed char dx[8] = {0, 1, 1, 1, 0, -1, -1, -1};
	static const signed char dy[8] = {-1, -1, 0, 1, 1, 1, 0, -1};
	int d = (int)dir;
	if (d < 0 || d > 7) return (CellClass *)0;
	int x = Cell_X((CELL)ID) + dx[d];
	int y = Cell_Y((CELL)ID) + dy[d];
	if (x < 0 || x >= MAP_CELL_W || y < 0 || y >= MAP_CELL_H) return (CellClass *)0;
	return (&Map[XY_Cell(x, y)]);
}

struct StubMemFile { char Name[64]; unsigned char Data[32768]; cnc_long Len; bool Used; };
static StubMemFile * StubMemFiles = new StubMemFile[16];
static void stub_copy_name(char * dst, char const * src, int cap)
{
	int i = 0;
	if (src) {
		for (; src[i] && i < cap - 1; i++) dst[i] = src[i];
	}
	dst[i] = 0;
}
static StubMemFile * StubFindFile(char const * name, bool create)
{
	int i;
	for (i = 0; i < 16; i++) {
		if (StubMemFiles[i].Used && strcmp(StubMemFiles[i].Name, name ? name : "") == 0) return &StubMemFiles[i];
	}
	if (!create) return 0;
	for (i = 0; i < 16; i++) {
		if (!StubMemFiles[i].Used) {
			StubMemFiles[i].Used = true;
			StubMemFiles[i].Len = 0;
			stub_copy_name(StubMemFiles[i].Name, name, sizeof(StubMemFiles[i].Name));
			return &StubMemFiles[i];
		}
	}
	return 0;
}
void CNC_Map_FilePut(char const * name, unsigned char const * data, int len)
{
	StubMemFile * f = StubFindFile(name, true);
	if (!f) return;
	if (len > 32768) len = 32768;
	memcpy(f->Data, data, (size_t)len);
	f->Len = len;
}
int CNC_Map_FileGet(char const * name, unsigned char * buf, int cap)
{
	StubMemFile * f = StubFindFile(name, false);
	if (!f) return -1;
	cnc_long n = f->Len < cap ? f->Len : cap;
	memcpy(buf, f->Data, (size_t)n);
	return (int)f->Len;
}
void CNC_Map_FileClearAll(void)
{
	int i;
	for (i = 0; i < 16; i++) StubMemFiles[i].Used = false;
}
int CNC_Map_FileExists(char const * name) { return StubFindFile(name, false) != 0; }

CCFileClass::CCFileClass(void) : Pos(0), Mode(0) { Name[0] = 0; }
CCFileClass::CCFileClass(char const * name) : Pos(0), Mode(0) { stub_copy_name(Name, name, sizeof(Name)); }
void CCFileClass::Set_Name(char const * name) { stub_copy_name(Name, name, sizeof(Name)); Pos = 0; }
bool CCFileClass::Is_Available(void) { return StubFindFile(Name, false) != 0; }
int CCFileClass::Open(FileMode mode)
{
	Mode = (int)mode;
	Pos = 0;
	if (mode == WRITE) {
		StubMemFile * f = StubFindFile(Name, true);
		if (!f) return 0;
		f->Len = 0;
	}
	return 1;
}
int CCFileClass::Read(void * buffer, int size)
{
	StubMemFile * f = StubFindFile(Name, false);
	if (!f || !buffer || size <= 0) return 0;
	cnc_long avail = f->Len - Pos;
	if (avail < 0) avail = 0;
	cnc_long n = size < avail ? size : avail;
	memcpy(buffer, f->Data + Pos, (size_t)n);
	Pos += n;
	return (int)n;
}
int CCFileClass::Write(void const * buffer, int size)
{
	StubMemFile * f = StubFindFile(Name, true);
	if (!f || !buffer || size <= 0) return 0;
	if (Pos + size > 32768) size = (int)(32768 - Pos);
	if (size <= 0) return 0;
	memcpy(f->Data + Pos, buffer, (size_t)size);
	Pos += size;
	if (Pos > f->Len) f->Len = Pos;
	return size;
}
void CCFileClass::Close(void) { Pos = 0; }

extern "C" {

void stub_map_reset(void)
{
	GScreenOneTimeCount = 0; GScreenInitClearCount = 0;
	FlagRedrawCount = 0; FlagRedrawLast = 0;
	MapCellCount = 0; MapCellChecksum = 0;
	ShroudCellCount = 0; ShroudCellChecksum = 0;
	JamCellCount = 0; JamCellChecksum = 0;
	UnJamCellCount = 0; UnJamCellChecksum = 0;
	ConstrainedLookCount = 0; ConstrainedLookChecksum = 0;
	AnimCtorCount = 0; AnimCtorLastType = 0; AnimCtorLastCoord = 0;
	TemplateCtorCount = 0; TemplateCtorChecksum = 0;
	DetachAllCount = 0; DetachAllChecksum = 0;
	ShakeCount = 0; ShakeLast = 0;
	OnUpdateCount = 0; OnUpdateChecksum = 0;
	RandomIndex = 0; RandomValueCount = 0;
	IsTargetTriggerFlag = 0;
	OverlayCtorCount = 0; OverlayCtorLastType = 0; OverlayCtorLastCell = 0;
	GlyphXPrintCount = 0; GlyphXPrintHash = 0;
	memset(RandomValues, 0, sizeof(RandomValues));
	memset(IconSetMap, 0, sizeof(IconSetMap));
}
void stub_map_set_random(int const * values, int count)
{
	RandomIndex = 0;
	RandomValueCount = count > 1024 ? 1024 : count;
	for (int i = 0; i < RandomValueCount; i++) RandomValues[i] = values[i];
}
int stub_map_random_index(void) { return RandomIndex; }
void stub_map_set_target_trigger(int flag) { IsTargetTriggerFlag = flag; }
void stub_map_set_icon_byte(int index, int value)
{
	if (index >= 0 && index < (int)sizeof(IconSetMap)) IconSetMap[index] = (unsigned char)value;
}
HouseClass * stub_map_house(int index)
{
	if (index < 0 || index >= 32) return 0;
	return &HouseTable[index];
}
TriggerClass * stub_map_trigger(int index)
{
	cnc_long idx = ((cnc_long)index) % 64;
	if (idx < 0) idx += 64;
	return &TriggerTable[idx];
}
int stub_map_snapshot(long long * out, int len)
{
	long long values[32];
	values[0] = GScreenOneTimeCount;
	values[1] = GScreenInitClearCount;
	values[2] = FlagRedrawCount;
	values[3] = FlagRedrawLast;
	values[4] = MapCellCount;
	values[5] = MapCellChecksum;
	values[6] = ShroudCellCount;
	values[7] = ShroudCellChecksum;
	values[8] = JamCellCount;
	values[9] = JamCellChecksum;
	values[10] = UnJamCellCount;
	values[11] = UnJamCellChecksum;
	values[12] = ConstrainedLookCount;
	values[13] = ConstrainedLookChecksum;
	values[14] = AnimCtorCount;
	values[15] = AnimCtorLastType;
	values[16] = AnimCtorLastCoord;
	values[17] = TemplateCtorCount;
	values[18] = TemplateCtorChecksum;
	values[19] = DetachAllCount;
	values[20] = DetachAllChecksum;
	values[21] = ShakeCount;
	values[22] = ShakeLast;
	values[23] = OnUpdateCount;
	values[24] = OnUpdateChecksum;
	values[25] = RandomIndex;
	values[26] = IsTargetTriggerFlag;
	values[27] = OverlayCtorCount;
	values[28] = OverlayCtorLastType;
	values[29] = OverlayCtorLastCell;
	values[30] = GlyphXPrintCount;
	values[31] = (long long)GlyphXPrintHash;
	int n = len < 32 ? len : 32;
	for (int i = 0; i < n; i++) out[i] = values[i];
	return n;
}

} /* extern "C" */
