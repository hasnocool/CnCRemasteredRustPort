#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Recorder/config TU for the terrain closure. Mirrors
// `rust/cnc_terrain/src/lib.rs` record for record.
#include "terrain.h"
#include <string.h>
#include <strings.h>

extern "C" TerrainClass *CNC_Terrain_Pool_Slot(int index);

bool GameActive = true;
bool Debug_Map = false;
bool IsTheaterShape = false;
cnc_long Frame = 1000;
RuleStub Rule = { 2 };
ScenStub Scen = { 0 };
MapClass Map = {};
OptionsStub Options = {};
cnc_long ShapeBufferSize = 8192;
static TriggerClass TriggerTable[8] = {};
static int TriggerCount = 0;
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
	int CellGenerallyClear_Calls;
	int CellGenerallyClear_Return;
	int Explosion_Calls;
	unsigned Explosion_LastCoord;
	int Explosion_LastStrength;
	int Explosion_LastWarhead;
	int Explosion_SourceNull;
	int Random_Calls;
	int Random_Return;
	int IRandom_Calls;
	int IRandom_LastMin;
	int IRandom_LastMax;
	int IRandom_Return;
	int NormalizeDelay_Calls;
	int NormalizeDelay_LastDelay;
	int NormalizeDelay_Return;
	int ProfileGet_Calls;
	int ProfileWrite_Calls;
	char ProfileWrite_LastSection[32];
	char ProfileWrite_LastEntry[32];
	char ProfileWrite_LastValue[64];
	int TriggerRegister_Calls;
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

ResultType ObjectClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)
{
	Record.TakeDamage_Calls++;
	Record.TakeDamage_LastDamageIn = damage;
	Record.TakeDamage_LastDistance = distance;
	Record.TakeDamage_LastWarhead = (int)warhead;
	Record.TakeDamage_LastForced = 0;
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
	/* TD Write_INI dereferences Ptr() without a null guard (the RA
	** unit guards), so unused slots read as zeroed storage. */
	return CNC_Terrain_Pool_Slot(index);
}



bool CellClass::Is_Generally_Clear(void)
{
	Record.CellGenerallyClear_Calls++;
	return Record.CellGenerallyClear_Return != 0;
}

TerrainTypeClass const & TerrainTypeClass::As_Reference(TerrainType type)
{
	int index = (int)type;
	if (index < 0 || index >= 64) index = 0;
	return TypeTable[index];
}

TerrainType TerrainTypeClass::From_Name(char const * name)
{
	if (!name) return TERRAIN_NONE;
	for (int i = 0; i < 64; i++) {
		if (TypeTable[i].IniName[0] && strcmp(TypeTable[i].IniName, name) == 0) {
			return TypeTable[i].Type;
		}
	}
	return TERRAIN_NONE;
}

short const * TerrainTypeClass::Overlap_List(void) const { return OverlapBuf; }
short const * TerrainTypeClass::Occupy_List(void) const { return OccupyBuf; }

TriggerClass * TriggerClass::As_Pointer(char const * name)
{
	if (!name || !name[0]) return NULL;
	if (strcasecmp(name, "None") == 0) return NULL;
	for (int i = 0; i < TriggerCount; i++) {
		if (strcmp(TriggerTable[i].Name, name) == 0) return &TriggerTable[i];
	}
	return NULL;
}

int OptionsStub::Normalize_Delay(int delay)
{
	Record.NormalizeDelay_Calls++;
	Record.NormalizeDelay_LastDelay = delay;
	return Record.NormalizeDelay_Return;
}

int Random(void)
{
	Record.Random_Calls++;
	return Record.Random_Return;
}

int IRandom(int minval, int maxval)
{
	Record.IRandom_Calls++;
	Record.IRandom_LastMin = minval;
	Record.IRandom_LastMax = maxval;
	return Record.IRandom_Return;
}

void Explosion_Damage(COORDINATE coord, unsigned strength, TechnoClass * source, WarheadType warhead)
{
	Record.Explosion_Calls++;
	Record.Explosion_LastCoord = coord;
	Record.Explosion_LastStrength = (int)strength;
	Record.Explosion_LastWarhead = (int)warhead;
	Record.Explosion_SourceNull = source ? 0 : 1;
}

/* Miniature INI profile scan over a flat text buffer (the shipped
** WWGetPrivateProfileString/WWWritePrivateProfileString surface the
** TD Read_INI/Write_INI drive). Section/entry matching is
** case-insensitive; entry==NULL on get lists entry names
** NUL-separated; string==NULL on write deletes the entry. */
static bool Profile_FindSection(char const *profile, char const *section,
	char const **body_start, char const **body_end)
{
	char const *p = profile;
	bool in_section = false;
	*body_start = NULL;
	*body_end = NULL;
	while (*p) {
		char const *line = p;
		char const *nl = strchr(p, '\n');
		char const *line_end = nl ? nl : p + strlen(p);
		char const *next = nl ? nl + 1 : line_end;
		/* trim trailing CR/spaces for matching */
		char const *e = line_end;
		while (e > line && (e[-1] == '\r' || e[-1] == ' ' || e[-1] == '\t')) e--;
		char const *s = line;
		while (s < e && (*s == ' ' || *s == '\t')) s++;
		if (s < e && *s == '[') {
			char const *close = s + 1;
			while (close < e && *close != ']') close++;
			if (in_section) {
				*body_end = line;
				return true;
			}
			if (close < e && (size_t)(close - (s + 1)) == strlen(section) &&
				strncasecmp(s + 1, section, strlen(section)) == 0) {
				in_section = true;
				*body_start = next;
			}
		}
		p = next;
		if (!nl) break;
	}
	if (in_section) {
		*body_end = profile + strlen(profile);
		return true;
	}
	return false;
}

static void Profile_Copy(char *ret, int retlen, char const *src, size_t len)
{
	if (!ret || retlen <= 0) return;
	size_t n = len < (size_t)(retlen - 1) ? len : (size_t)(retlen - 1);
	memcpy(ret, src, n);
	ret[n] = '\0';
}

char * WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char *profile)
{
	char const *body = NULL;
	char const *body_end = NULL;
	Record.ProfileGet_Calls++;
	if (!profile || !section) { Profile_Copy(retbuffer, retlen, def ? def : "", def ? strlen(def) : 0); return retbuffer; }
	if (!Profile_FindSection(profile, section, &body, &body_end)) {
		Profile_Copy(retbuffer, retlen, def ? def : "", def ? strlen(def) : 0);
		return retbuffer;
	}
	if (!entry) {
		int out = 0;
		char const *p = body;
		while (p < body_end) {
			char const *nl = strchr(p, '\n');
			char const *line_end = nl && nl < body_end ? nl : body_end;
			char const *eq = NULL;
			for (char const *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
			if (eq && eq > p) {
				char const *ke = eq;
				while (ke > p && (ke[-1] == ' ' || ke[-1] == '\t' || ke[-1] == '\r')) ke--;
				if (ke > p && out < retlen - 1) {
					size_t klen = (size_t)(ke - p);
					size_t room = (size_t)(retlen - 1 - out);
					if (klen > room) klen = room;
					memcpy(retbuffer + out, p, klen);
					out += (int)klen;
					if (out < retlen) retbuffer[out++] = '\0';
				}
			}
			if (!nl || nl >= body_end) break;
			p = nl + 1;
		}
		if (retbuffer && retlen > 0) retbuffer[out < retlen ? out : retlen - 1] = '\0';
		return retbuffer;
	}
	{
		char const *p = body;
		size_t elen = strlen(entry);
		while (p < body_end) {
			char const *nl = strchr(p, '\n');
			char const *line_end = nl && nl < body_end ? nl : body_end;
			char const *eq = NULL;
			for (char const *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
			if (eq) {
				char const *ke = eq;
				while (ke > p && (ke[-1] == ' ' || ke[-1] == '\t')) ke--;
				if ((size_t)(ke - p) == elen && strncasecmp(p, entry, elen) == 0) {
					char const *vs = eq + 1;
					while (vs < line_end && (*vs == ' ' || *vs == '\t')) vs++;
					char const *ve = line_end;
					while (ve > vs && (ve[-1] == '\r' || ve[-1] == ' ' || ve[-1] == '\t')) ve--;
					Profile_Copy(retbuffer, retlen, vs, (size_t)(ve - vs));
					return retbuffer;
				}
			}
			if (!nl || nl >= body_end) break;
			p = nl + 1;
		}
	}
	Profile_Copy(retbuffer, retlen, def ? def : "", def ? strlen(def) : 0);
	return retbuffer;
}

bool WWWritePrivateProfileString(char const *section, char const *entry, char const *string, char *profile)
{
	char const *body = NULL;
	char const *body_end = NULL;
	Record.ProfileWrite_Calls++;
	strncpy(Record.ProfileWrite_LastSection, section ? section : "", 31);
	Record.ProfileWrite_LastSection[31] = '\0';
	strncpy(Record.ProfileWrite_LastEntry, entry ? entry : "", 31);
	Record.ProfileWrite_LastEntry[31] = '\0';
	strncpy(Record.ProfileWrite_LastValue, string ? string : "", 63);
	Record.ProfileWrite_LastValue[63] = '\0';
	if (!profile || !section) return false;
	if (!Profile_FindSection(profile, section, &body, &body_end)) {
		size_t len = strlen(profile);
		if (entry && string) {
			sprintf(profile + len, "[%s]\n%s=%s\n", section, entry, string);
		} else if (entry) {
			sprintf(profile + len, "[%s]\n", section);
		}
		return true;
	}
	if (!entry) return true;
	{
		char const *p = body;
		size_t elen = strlen(entry);
		while (p < body_end) {
			char const *nl = strchr(p, '\n');
			char const *line_end = nl && nl < body_end ? nl : body_end;
			char const *after = nl && nl < body_end ? nl + 1 : body_end;
			char const *eq = NULL;
			for (char const *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
			if (eq) {
				char const *ke = eq;
				while (ke > p && (ke[-1] == ' ' || ke[-1] == '\t')) ke--;
				if ((size_t)(ke - p) == elen && strncasecmp(p, entry, elen) == 0) {
					if (!string) {
						memmove((char *)p, after, strlen(after) + 1);
					} else {
						char tmp[512];
						snprintf(tmp, sizeof(tmp), "%s=%s\n", entry, string);
						memmove((char *)p + strlen(tmp), after, strlen(after) + 1);
						memcpy((char *)p, tmp, strlen(tmp));
					}
					return true;
				}
			}
			if (!nl || nl >= body_end) break;
			p = nl + 1;
		}
	}
	if (string) {
		char tmp[512];
		snprintf(tmp, sizeof(tmp), "%s=%s\n", entry, string);
		memmove((char *)body_end + strlen(tmp), body_end, strlen(body_end) + 1);
		memcpy((char *)body_end, tmp, strlen(tmp));
	}
	return true;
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
	empty.CellGenerallyClear_Return = 1;
	empty.GetImageData_Value = 0;
	Record = empty;
	for (int i = 0; i < 16; i++) PoolUsed[i] = false;
	TriggerCount = 0;
	GameActive = true;
	Debug_Map = false;
	IsTheaterShape = false;
	Frame = 1000;
	Rule.GrowthRate = 2;
	Map.Theater = 0;
}

const CNC_Terrain_Record *CNC_Terrain_Record_Get(void)
{
	return &Record;
}

void CNC_Terrain_Set_GameActive(int value) { GameActive = value != 0; }
void CNC_Terrain_Set_DebugMap(int value) { Debug_Map = value != 0; }
void CNC_Terrain_Set_Frame(cnc_long value) { Frame = value; }
void CNC_Terrain_Set_GrowthRate(cnc_long value) { Rule.GrowthRate = value; }
void CNC_Terrain_Set_Theater(int value) { Map.Theater = value; }

void CNC_Terrain_Set_Type(int index, int type, unsigned center_base, int theater,
	int water, int immune, int armor, int max_strength, int flammable, int transformable, const char *ini_name)
{
	TerrainTypeClass &t = TypeTable[index];
	t.Type = (TerrainType)type;
	t.CenterBase = (COORDINATE)center_base;
	t.Theater = theater;
	t.IsWaterBased = (unsigned)water;
	t.IsImmune = (unsigned)immune;
	t.Armor = (ArmorType)armor;
	t.MaxStrength = (unsigned short)max_strength;
	t.IsFlammable = (unsigned)flammable;
	t.IsTransformable = (unsigned)transformable;
	strncpy(t.IniName, ini_name ? ini_name : "", 31);
	t.IniName[31] = '\0';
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

void CNC_Terrain_Set_GenerallyClearReturn(int value) { Record.CellGenerallyClear_Return = value; }
void CNC_Terrain_Set_RandomReturn(int value) { Record.Random_Return = value; }
void CNC_Terrain_Set_IRandomReturn(int value) { Record.IRandom_Return = value; }
void CNC_Terrain_Set_NormalizeDelayReturn(int value) { Record.NormalizeDelay_Return = value; }
int CNC_Terrain_RegisterTrigger(const char *name)
{
	Record.TriggerRegister_Calls++;
	if (TriggerCount >= 8) return -1;
	TriggerClass &tr = TriggerTable[TriggerCount];
	strncpy(tr.Name, name ? name : "", 31);
	tr.Name[31] = ' ';
	tr.AttachCount = 0;
	return TriggerCount++;
}
int CNC_Terrain_TriggerAttachCount(int index) { return TriggerTable[index].AttachCount; }

int CNC_Terrain_Pool_Used(int index) { return PoolUsed[index] ? 1 : 0; }
TerrainClass *CNC_Terrain_Pool_Ptr(int index) { return PoolPtr[index]; }

} /* extern "C" */
