#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
/* iomapstub.cpp -- recorder definitions for TIBERIANDAWN/IOMAP.CPP closure.
** Not translated; rust/cnc_iomap_td/src/lib.rs mirrors every recorder. */
#include "iomap.h"
#include <string.h>

MouseClass Map;
TheaterType LastTheater = THEATER_NONE;
static ObjectClass ObjectTable[64];
static TriggerClass TriggerTable[64];
static TriggerClass * CellTriggerTable[MAP_CELL_TOTAL];
TriggerClass ** CellTriggers = CellTriggerTable;

static int FreeCellsCount = 0;
static int AllocCellsCount = 0;
static int InitCellsCount = 0;
static int InitTheaterCount = 0;
static int InitTheaterLast = 0;
static int ResetShapesCount = 0;
static int AsObjectCount = 0;
static cnc_long AsObjectChecksum = 0;
static int AsTriggerCount = 0;
static cnc_long AsTriggerChecksum = 0;
static int ReadObjectCount = 0;
static int WriteObjectCount = 0;
static int TypeInitCounts[10];
static int TypeInitLasts[10];

TARGET ObjectClass::As_Target(void) const { return TargetValue; }
TARGET TriggerClass::As_Target(void) const { return TargetValue; }
ObjectClass * As_Object(TARGET target, bool check_active)
{
	(void)check_active;
	AsObjectCount++;
	AsObjectChecksum = AsObjectChecksum * 31 + (cnc_long)target;
	cnc_long idx = (cnc_long)target % 64;
	if (idx < 0) idx += 64;
	return &ObjectTable[idx];
}
TriggerClass * As_Trigger(TARGET target, bool check_active)
{
	(void)check_active;
	AsTriggerCount++;
	AsTriggerChecksum = AsTriggerChecksum * 31 + (cnc_long)target;
	cnc_long idx = (cnc_long)target % 64;
	if (idx < 0) idx += 64;
	return &TriggerTable[idx];
}
void GlyphX_Debug_Print(char const * text) { (void)text; }

FileClass::FileClass(void) : Length(0), Pos(0) { Buffer[0] = 0; }
cnc_long FileClass::Read(void * buffer, cnc_long size)
{
	if (size < 0) size = 0;
	cnc_long avail = Length - Pos;
	cnc_long n = size < avail ? size : avail;
	if (n < 0) n = 0;
	if (n > 0 && buffer) memcpy(buffer, Buffer + Pos, (size_t)n);
	Pos += n;
	return n;
}
cnc_long FileClass::Write(void const * buffer, cnc_long size)
{
	if (size < 0) size = 0;
	if (Pos + size > (cnc_long)sizeof(Buffer)) size = (cnc_long)sizeof(Buffer) - Pos;
	if (size > 0 && buffer) memcpy(Buffer + Pos, buffer, (size_t)size);
	Pos += size;
	if (Pos > Length) Length = Pos;
	return size;
}
cnc_long FileClass::Seek(cnc_long offset, int origin)
{
	cnc_long base = origin == SEEK_SET ? 0 : origin == SEEK_END ? Length : Pos;
	Pos = base + offset;
	if (Pos < 0) Pos = 0;
	if (Pos > (cnc_long)sizeof(Buffer)) Pos = (cnc_long)sizeof(Buffer);
	return Pos;
}
bool Read_Object(void * obj, int size, FileClass & file, bool unused)
{
	(void)unused;
	ReadObjectCount++;
	return file.Read(obj, size) == size;
}
bool Write_Object(void * obj, int size, FileClass & file)
{
	WriteObjectCount++;
	return file.Write(obj, size) == size;
}

CellClass::CellClass(void)
	: Smudge(SMUDGE_NONE), TType(TEMPLATE_NONE), Overlay(OVERLAY_NONE),
	  IsMapped(0), IsVisible(0), IsTrigger(0),
	  IsMappedByPlayerMask(0), IsVisibleByPlayerMask(0),
	  OccupierPtr(0), CTFFlag(0), FlagDestroyCount(0)
{
	Flag.Composite = 0;
	for (int i = 0; i < 3; i++) Overlapper[i] = 0;
}
ObjectClass * CellClass::Cell_Occupier(void) const { return OccupierPtr; }
void CellClass::Flag_Destroy(void) { FlagDestroyCount++; }
int CellClass::Cell_Number(void) const { return Map.Array.ID(this); }

void MapClass::Free_Cells(void) { FreeCellsCount++; Array.Clear(); }
void MapClass::Alloc_Cells(void)
{
	AllocCellsCount++;
	new (&Array) VectorClass<CellClass>;
	Array.Resize(MAP_CELL_TOTAL);
}
void MapClass::Init_Cells(void)
{
	InitCellsCount++;
	for (int index = 0; index < MAP_CELL_TOTAL; index++) {
		new (&Array[index]) CellClass;
	}
}
void DisplayClass::Init_Theater(TheaterType theater)
{
	InitTheaterCount++;
	InitTheaterLast = (int)theater;
}
void Reset_Theater_Shapes(void) { ResetShapesCount++; }

static void RecordTypeInit(int slot, TheaterType theater)
{
	TypeInitCounts[slot]++;
	TypeInitLasts[slot] = (int)theater;
}
void TerrainTypeClass::Init(TheaterType theater) { RecordTypeInit(0, theater); }
void TemplateTypeClass::Init(TheaterType theater) { RecordTypeInit(1, theater); }
void OverlayTypeClass::Init(TheaterType theater) { RecordTypeInit(2, theater); }
void UnitTypeClass::Init(TheaterType theater) { RecordTypeInit(3, theater); }
void InfantryTypeClass::Init(TheaterType theater) { RecordTypeInit(4, theater); }
void BuildingTypeClass::Init(TheaterType theater) { RecordTypeInit(5, theater); }
void BulletTypeClass::Init(TheaterType theater) { RecordTypeInit(6, theater); }
void AnimTypeClass::Init(TheaterType theater) { RecordTypeInit(7, theater); }
void AircraftTypeClass::Init(TheaterType theater) { RecordTypeInit(8, theater); }
void SmudgeTypeClass::Init(TheaterType theater) { RecordTypeInit(9, theater); }

extern "C" {

void stub_iomap_td_reset(void)
{
	FreeCellsCount = 0; AllocCellsCount = 0; InitCellsCount = 0;
	InitTheaterCount = 0; InitTheaterLast = 0; ResetShapesCount = 0;
	AsObjectCount = 0; AsObjectChecksum = 0;
	AsTriggerCount = 0; AsTriggerChecksum = 0;
	ReadObjectCount = 0; WriteObjectCount = 0;
	for (int i = 0; i < 10; i++) { TypeInitCounts[i] = 0; TypeInitLasts[i] = 0; }
}
ObjectClass * stub_iomap_td_object(int index)
{
	cnc_long idx = ((cnc_long)index) % 64;
	if (idx < 0) idx += 64;
	return &ObjectTable[idx];
}
TriggerClass * stub_iomap_td_trigger(int index)
{
	cnc_long idx = ((cnc_long)index) % 64;
	if (idx < 0) idx += 64;
	return &TriggerTable[idx];
}
int stub_iomap_td_snapshot(long long * out, int len)
{
	long long values[33];
	values[0] = FreeCellsCount;
	values[1] = AllocCellsCount;
	values[2] = InitCellsCount;
	values[3] = InitTheaterCount;
	values[4] = InitTheaterLast;
	values[5] = ResetShapesCount;
	values[6] = AsObjectCount;
	values[7] = AsObjectChecksum;
	values[8] = AsTriggerCount;
	values[9] = AsTriggerChecksum;
	values[10] = ReadObjectCount;
	values[11] = WriteObjectCount;
	values[12] = LastTheater;
	for (int i = 0; i < 10; i++) values[13 + i] = TypeInitCounts[i];
	for (int i = 0; i < 10; i++) values[23 + i] = TypeInitLasts[i];
	int n = len < 33 ? len : 33;
	for (int i = 0; i < n; i++) out[i] = values[i];
	return n;
}

} /* extern "C" */
