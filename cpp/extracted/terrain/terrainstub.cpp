#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Recorder/config TU for the terrain closure. Mirrors
// `rust/cnc_terrain/src/lib.rs` record for record.
#include "terrain.h"
#include <string.h>

extern "C" TerrainClass *CNC_Terrain_Pool_Slot(int index);

bool GameActive = true;
bool Debug_Map = false;
bool IsTheaterShape = false;
cnc_long Frame = 1000;
RuleStub Rule = { 2 };
ScenStub Scen = { 0 };
MapClass Map = {};
TerrainPool Terrains = {};
TerrainTypeTable TerrainTypes = {};

static TerrainTypeClass TypeTable[64] = {};
static CellClass CellTable[MAP_CELL_TOTAL] = {};
static bool PoolUsed[16] = {};
static TerrainClass *PoolPtr[16] = {};
static short OverlapBuf[32] = {};
static short OccupyBuf[32] = {};
static unsigned char ImageBuf[64] = {};
static unsigned char RadarBuf[128] = {};

struct CNC_Terrain_IniEntry {
	int Terrain;
	char Name[16];
};
static CNC_Terrain_IniEntry IniEntries[16] = {};
static int IniEntryCount = 0;

struct CNC_Terrain_Record {
	int ObjectMark_Calls;
	int ObjectMark_Return;
	int ObjectLimbo_Calls;
	int ObjectLimbo_Return;
	int ObjectUnlimbo_Calls;
	unsigned ObjectUnlimbo_LastCoord;
	int ObjectUnlimbo_LastDir;
	int ObjectUnlimbo_Return;
	int ObjectAI_Calls;
	int DetachAll_Calls;
	int TakeDamage_Calls;
	int TakeDamage_LastDamageIn;
	int TakeDamage_DamageOut;
	int TakeDamage_LastDistance;
	int TakeDamage_LastWarhead;
	int TakeDamage_LastForced;
	int TakeDamage_SourceNull;
	int TakeDamage_Return;
	int MapPickUp_Calls;
	int MapPickUp_LastCell;
	int MapPickUp_LastId;
	int MapPlaceDown_Calls;
	int MapPlaceDown_LastCell;
	int MapPlaceDown_LastId;
	int MapRefresh_Calls;
	int MapRefresh_LastCell;
	int MapRefresh_FirstValue;
	int MapZoneReset_Calls;
	int MapZoneReset_LastFlags;
	int CellClear_Calls;
	int CellClear_LastSpeed;
	int CellClear_Return;
	int CellClearFloat_Return;
	int CellSpread_Calls;
	int CellSpread_LastCell;
	int CellSpread_LastFlag;
	int AnimCtor_Calls;
	int AnimCtor_LastType;
	unsigned AnimCtor_LastCoord;
	int AnimCtor_LastDuration;
	int AnimAttach_Calls;
	int AnimAttach_LastType;
	int ShortenAnims_Calls;
	int DrawShape_Calls;
	int DrawShape_LastShapenum;
	int DrawShape_LastX;
	int DrawShape_LastY;
	int DrawShape_LastWindow;
	int DrawShape_LastFlags;
	int DrawShape_TheaterAtCall;
	int DrawShape_FadingIsMap;
	int DrawShape_GhostIsMap;
	int DrawShape_ShapeNull;
	int BuildFrameCount_Calls;
	int BuildFrameCount_Return;
	int PoolAllocate_Calls;
	int PoolFree_Calls;
	int PoolFreeAll_Calls;
	int IsSelected_Return;
	int GetImageData_Null;
	unsigned GetImageData_Value;
	int AsCoord_Calls;
	unsigned AsCoord_Value;
	int IniClear_Calls;
	char IniClear_LastSection[16];
	int IniPut_Calls;
	char IniPut_LastSection[16];
	char IniPut_LastEntry[16];
	int IniPut_LastTerrain;
	int IniPut_TerrainLog[32];
	char IniPut_EntryLog[32][16];
	int TypePtr_Calls;
};

static CNC_Terrain_Record Record = {};

static int PoolIndexOf(TerrainClass const *ptr)
{
	for (int i = 0; i < 16; i++) {
		if (PoolPtr[i] == ptr) return i;
	}
	return -1;
}

TerrainTypeClass const * TerrainTypeTable::Ptr(int index)
{
	Record.TypePtr_Calls++;
	if (index < 0 || index >= 64) return NULL;
	return &TypeTable[index];
}

CellClass & CNC_Terrain_Map_Cell(CELL cell)
{
	if (cell < 0 || cell >= MAP_CELL_TOTAL) cell = 0;
	return CellTable[(int)cell];
}

bool CellClass::Is_Clear_To_Build(void)
{
	Record.CellClear_Calls++;
	Record.CellClear_LastSpeed = -2;
	return Record.CellClear_Return != 0;
}

bool CellClass::Is_Clear_To_Build(SpeedType speed)
{
	Record.CellClear_Calls++;
	Record.CellClear_LastSpeed = (int)speed;
	return Record.CellClearFloat_Return != 0;
}

void CellClass::Spread_Tiberium(bool flag)
{
	Record.CellSpread_Calls++;
	Record.CellSpread_LastCell = (int)(this - CellTable);
	Record.CellSpread_LastFlag = flag ? 1 : 0;
}

void MapClass::Pick_Up(CELL cell, ObjectClass * object)
{
	Record.MapPickUp_Calls++;
	Record.MapPickUp_LastCell = (int)cell;
	Record.MapPickUp_LastId = object ? object->ID : -1;
}

void MapClass::Place_Down(CELL cell, ObjectClass * object)
{
	Record.MapPlaceDown_Calls++;
	Record.MapPlaceDown_LastCell = (int)cell;
	Record.MapPlaceDown_LastId = object ? object->ID : -1;
}

void MapClass::Refresh_Cells(CELL cell, short const * list)
{
	Record.MapRefresh_Calls++;
	Record.MapRefresh_LastCell = (int)cell;
	Record.MapRefresh_FirstValue = list ? (int)list[0] : -999;
}

void MapClass::Zone_Reset(int flags)
{
	Record.MapZoneReset_Calls++;
	Record.MapZoneReset_LastFlags = flags;
}

bool ObjectClass::Mark(MarkType mark)
{
	(void)mark;
	Record.ObjectMark_Calls++;
	return Record.ObjectMark_Return != 0;
}

bool ObjectClass::Limbo(void)
{
	Record.ObjectLimbo_Calls++;
	return Record.ObjectLimbo_Return != 0;
}

bool ObjectClass::Unlimbo(COORDINATE coord, DirType dir)
{
	Record.ObjectUnlimbo_Calls++;
	Record.ObjectUnlimbo_LastCoord = (unsigned)coord;
	Record.ObjectUnlimbo_LastDir = (int)dir;
	return Record.ObjectUnlimbo_Return != 0;
}

void ObjectClass::AI(void)
{
	Record.ObjectAI_Calls++;
}

void ObjectClass::Detach_All(void)
{
	Record.DetachAll_Calls++;
}

ResultType ObjectClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)
{
	Record.TakeDamage_Calls++;
	Record.TakeDamage_LastDamageIn = damage;
	Record.TakeDamage_LastDistance = distance;
	Record.TakeDamage_LastWarhead = (int)warhead;
	Record.TakeDamage_LastForced = forced ? 1 : 0;
	Record.TakeDamage_SourceNull = source ? 0 : 1;
	damage = Record.TakeDamage_DamageOut;
	return (ResultType)Record.TakeDamage_Return;
}

void const * ObjectClass::Get_Image_Data(void) const
{
	if (Record.GetImageData_Null) return NULL;
	return (void const *)ImageBuf;
}

bool ObjectClass::Is_Selected_By_Player(void) const
{
	return Record.IsSelected_Return != 0;
}

short const * ObjectClass::Overlap_List(bool refresh) const
{
	(void)refresh;
	return OverlapBuf;
}

short const * ObjectClass::Occupy_List(void) const
{
	return OccupyBuf;
}

COORDINATE As_Coord(TARGET target)
{
	(void)target;
	Record.AsCoord_Calls++;
	return (COORDINATE)Record.AsCoord_Value;
}

AnimClass::AnimClass(AnimType type, COORDINATE coord)
{
	Type = (int)type;
	Coord = coord;
	Duration = -1;
	Record.AnimCtor_Calls++;
	Record.AnimCtor_LastType = (int)type;
	Record.AnimCtor_LastCoord = (unsigned)coord;
	Record.AnimCtor_LastDuration = -1;
}

AnimClass::AnimClass(AnimType type, COORDINATE coord, int duration)
{
	Type = (int)type;
	Coord = coord;
	Duration = duration;
	Record.AnimCtor_Calls++;
	Record.AnimCtor_LastType = (int)type;
	Record.AnimCtor_LastCoord = (unsigned)coord;
	Record.AnimCtor_LastDuration = duration;
}

void AnimClass::Attach_To(TerrainClass * terrain)
{
	(void)terrain;
	Record.AnimAttach_Calls++;
	Record.AnimAttach_LastType = Type;
}

void Shorten_Attached_Anims(TerrainClass * terrain)
{
	(void)terrain;
	Record.ShortenAnims_Calls++;
}

void CC_Draw_Shape(ObjectClass const * object, void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata)
{
	(void)object;
	Record.DrawShape_Calls++;
	Record.DrawShape_LastShapenum = shapenum;
	Record.DrawShape_LastX = x;
	Record.DrawShape_LastY = y;
	Record.DrawShape_LastWindow = (int)window;
	Record.DrawShape_LastFlags = (int)flags;
	Record.DrawShape_TheaterAtCall = IsTheaterShape ? 1 : 0;
	Record.DrawShape_FadingIsMap = (fadingdata == (void const *)Map.FadingLight) ? 1 : 0;
	Record.DrawShape_GhostIsMap = (ghostdata == (void const *)Map.UnitShadow) ? 1 : 0;
	Record.DrawShape_ShapeNull = shapefile ? 0 : 1;
}

unsigned short Get_Build_Frame_Count(void const * dataptr)
{
	(void)dataptr;
	Record.BuildFrameCount_Calls++;
	return (unsigned short)Record.BuildFrameCount_Return;
}

int TerrainPool::ID(TerrainClass const * ptr)
{
	int idx = PoolIndexOf(ptr);
	return idx < 0 ? -1 : idx;
}

void * TerrainPool::Allocate(void)
{
	Record.PoolAllocate_Calls++;
	for (int i = 0; i < 16; i++) {
		if (!PoolUsed[i]) {
			PoolUsed[i] = true;
			if (!PoolPtr[i]) {
				// placement into the static slot storage is done by the
				// caller-side pool registration below; the slot memory is
				// the registered TerrainClass storage.
				PoolPtr[i] = CNC_Terrain_Pool_Slot(i);
			}
			return PoolPtr[i];
		}
	}
	return NULL;
}

void TerrainPool::Free(TerrainClass * ptr)
{
	Record.PoolFree_Calls++;
	int idx = PoolIndexOf(ptr);
	if (idx >= 0) PoolUsed[idx] = false;
}

void TerrainPool::Free_All(void)
{
	Record.PoolFreeAll_Calls++;
	for (int i = 0; i < 16; i++) PoolUsed[i] = false;
}

int TerrainPool::Count(void)
{
	return 16;
}

TerrainClass * TerrainPool::Ptr(int index)
{
	if (index < 0 || index >= 16) return NULL;
	return PoolUsed[index] ? PoolPtr[index] : NULL;
}

int CCINIClass::Entry_Count(char const * section)
{
	(void)section;
	return IniEntryCount;
}

char const * CCINIClass::Get_Entry(char const * section, int index)
{
	(void)section;
	if (index < 0 || index >= IniEntryCount) return "";
	return IniEntries[index].Name;
}

TerrainType CCINIClass::Get_TerrainType(char const * section, char const * entry, TerrainType def)
{
	(void)section;
	for (int i = 0; i < IniEntryCount; i++) {
		if (strcmp(IniEntries[i].Name, entry) == 0) return (TerrainType)IniEntries[i].Terrain;
	}
	return def;
}

void CCINIClass::Clear(char const * section)
{
	Record.IniClear_Calls++;
	strncpy(Record.IniClear_LastSection, section ? section : "", 15);
	Record.IniClear_LastSection[15] = 0;
}

void CCINIClass::Put_TerrainType(char const * section, char const * entry, TerrainType type)
{
	int slot = Record.IniPut_Calls;
	if (slot < 32) {
		Record.IniPut_TerrainLog[slot] = (int)type;
		strncpy(Record.IniPut_EntryLog[slot], entry ? entry : "", 15);
		Record.IniPut_EntryLog[slot][15] = 0;
	}
	Record.IniPut_Calls++;
	strncpy(Record.IniPut_LastSection, section ? section : "", 15);
	Record.IniPut_LastSection[15] = 0;
	strncpy(Record.IniPut_LastEntry, entry ? entry : "", 15);
	Record.IniPut_LastEntry[15] = 0;
	Record.IniPut_LastTerrain = (int)type;
}

extern "C" {

TerrainClass *CNC_Terrain_Pool_Slot(int index)
{
	static TerrainClass *slots[16] = {};
	if (!slots[index]) {
		slots[index] = (TerrainClass *)::operator new(sizeof(TerrainClass));
		memset(slots[index], 0, sizeof(TerrainClass));
	}
	return slots[index];
}

void CNC_Terrain_Record_Reset(void)
{
	CNC_Terrain_Record empty = {};
	empty.ObjectMark_Return = 1;
	empty.ObjectLimbo_Return = 1;
	empty.ObjectUnlimbo_Return = 1;
	empty.TakeDamage_Return = 0;
	empty.CellClear_Return = 1;
	empty.CellClearFloat_Return = 1;
	empty.BuildFrameCount_Return = 3;
	empty.GetImageData_Value = 0;
	Record = empty;
	for (int i = 0; i < 16; i++) PoolUsed[i] = false;
	IniEntryCount = 0;
	GameActive = true;
	Debug_Map = false;
	IsTheaterShape = false;
	Frame = 1000;
	Rule.GrowthRate = 2;
	Scen.Theater = 0;
}

const CNC_Terrain_Record *CNC_Terrain_Record_Get(void)
{
	return &Record;
}

void CNC_Terrain_Set_GameActive(int value) { GameActive = value != 0; }
void CNC_Terrain_Set_DebugMap(int value) { Debug_Map = value != 0; }
void CNC_Terrain_Set_Frame(cnc_long value) { Frame = value; }
void CNC_Terrain_Set_GrowthRate(cnc_long value) { Rule.GrowthRate = value; }
void CNC_Terrain_Set_Theater(int value) { Scen.Theater = value; }

void CNC_Terrain_Set_Type(int index, int type, unsigned center_base, int theater,
	int water, int immune, int armor, int max_strength)
{
	TerrainTypeClass &t = TypeTable[index];
	t.Type = (TerrainType)type;
	t.CenterBase = (COORDINATE)center_base;
	t.Theater = theater;
	t.IsWaterBased = (unsigned)water;
	t.IsImmune = (unsigned)immune;
	t.Armor = (ArmorType)armor;
	t.MaxStrength = (unsigned short)max_strength;
	t.ImageData = ImageBuf;
	t.RadarData = RadarBuf;
}

void CNC_Terrain_Set_ImageNull(int value) { Record.GetImageData_Null = value; }
void CNC_Terrain_Set_RadarIcon(int width, int height)
{
	memset(RadarBuf, 0, sizeof RadarBuf);
	RadarBuf[0] = (unsigned char)width;
	RadarBuf[1] = (unsigned char)height;
	for (int i = 0; i < 126; i++) RadarBuf[2 + i] = (unsigned char)(i + 1);
}

void CNC_Terrain_Set_CellClear(int cell, int value)
{
	CNC_Terrain_Map_Cell((CELL)cell);
	// per-cell value is recorded through the global config below
	(void)value;
}

void CNC_Terrain_Set_CellClearReturn(int value) { Record.CellClear_Return = value; }
void CNC_Terrain_Set_CellClearFloatReturn(int value) { Record.CellClearFloat_Return = value; }
void CNC_Terrain_Set_CellMonolith(int cell, int value)
{
	CNC_Terrain_Map_Cell((CELL)cell).Flag.Occupy.Monolith = value != 0;
}

int CNC_Terrain_Get_CellMonolith(int cell)
{
	return CNC_Terrain_Map_Cell((CELL)cell).Flag.Occupy.Monolith ? 1 : 0;
}

void CNC_Terrain_Set_Overlap(int index, int value) { OverlapBuf[index] = (short)value; }
void CNC_Terrain_Set_Occupy(int index, int value) { OccupyBuf[index] = (short)value; }

void CNC_Terrain_Set_ObjectMarkReturn(int value) { Record.ObjectMark_Return = value; }
void CNC_Terrain_Set_ObjectLimboReturn(int value) { Record.ObjectLimbo_Return = value; }
void CNC_Terrain_Set_ObjectUnlimboReturn(int value) { Record.ObjectUnlimbo_Return = value; }
void CNC_Terrain_Set_TakeDamageReturn(int value) { Record.TakeDamage_Return = value; }
void CNC_Terrain_Set_TakeDamageDamageOut(int value) { Record.TakeDamage_DamageOut = value; }
void CNC_Terrain_Set_BuildFrameCountReturn(int value) { Record.BuildFrameCount_Return = value; }
void CNC_Terrain_Set_IsSelectedReturn(int value) { Record.IsSelected_Return = value; }
void CNC_Terrain_Set_AsCoordValue(unsigned value) { Record.AsCoord_Value = value; }

void CNC_Terrain_Set_IniEntry(int index, int terrain, const char *name)
{
	IniEntries[index].Terrain = terrain;
	strncpy(IniEntries[index].Name, name ? name : "", 15);
	IniEntries[index].Name[15] = 0;
	if (index + 1 > IniEntryCount) IniEntryCount = index + 1;
}

int CNC_Terrain_Pool_Used(int index) { return PoolUsed[index] ? 1 : 0; }
TerrainClass *CNC_Terrain_Pool_Ptr(int index) { return PoolPtr[index]; }

} /* extern "C" */
