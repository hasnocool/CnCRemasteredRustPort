#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
/* iomapstub.cpp -- recorder definitions for REDALERT/IOMAP.CPP closure.
** Not translated; rust/cnc_iomap/src/lib.rs mirrors every recorder. */
#include "iomap.h"
#include <string.h>

MouseClass Map;
ScenarioClass Scen;
TheaterType LastTheater = THEATER_NONE;
static ObjectClass ObjectTable[64];

static int FreeCellsCount = 0;
static int AllocCellsCount = 0;
static int InitCellsCount = 0;
static int InitTheaterCount = 0;
static int InitTheaterLast = 0;
static int ResetShapesCount = 0;
static int AsObjectCount = 0;
static cnc_long AsObjectChecksum = 0;
static int TypeInitCounts[11];
static int TypeInitLasts[11];

TARGET ObjectClass::As_Target(void) const { return TargetValue; }
ObjectClass * As_Object(TARGET target, bool check_active)
{
	(void)check_active;
	AsObjectCount++;
	AsObjectChecksum = AsObjectChecksum * 31 + (cnc_long)target;
	cnc_long idx = (cnc_long)target % 64;
	if (idx < 0) idx += 64;
	return &ObjectTable[idx];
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

CellClass::CellClass(void)
	: ID(0), OccupierPtr(0), CTFFlag(0), FlagDestroyCount(0)
{
	for (int i = 0; i < 6; i++) Overlapper[i] = 0;
}
ObjectClass * CellClass::Cell_Occupier(void) const { return OccupierPtr; }
void CellClass::Flag_Destroy(void) { FlagDestroyCount++; }

void MapClass::Free_Cells(void) { FreeCellsCount++; Array.Clear(); }
void MapClass::Alloc_Cells(void)
{
	AllocCellsCount++;
	new (&Array) VectorClass<CellClass>;
	Array.Resize(Size);
}
void MapClass::Init_Cells(void)
{
	InitCellsCount++;
	TotalValue = 0;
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
void VesselTypeClass::Init(TheaterType theater) { RecordTypeInit(9, theater); }
void SmudgeTypeClass::Init(TheaterType theater) { RecordTypeInit(10, theater); }

extern "C" {

void stub_iomap_reset(void)
{
	FreeCellsCount = 0; AllocCellsCount = 0; InitCellsCount = 0;
	InitTheaterCount = 0; InitTheaterLast = 0; ResetShapesCount = 0;
	AsObjectCount = 0; AsObjectChecksum = 0;
	for (int i = 0; i < 11; i++) { TypeInitCounts[i] = 0; TypeInitLasts[i] = 0; }
}
ObjectClass * stub_iomap_object(int index)
{
	cnc_long idx = ((cnc_long)index) % 64;
	if (idx < 0) idx += 64;
	return &ObjectTable[idx];
}
int stub_iomap_snapshot(long long * out, int len)
{
	long long values[32];
	values[0] = FreeCellsCount;
	values[1] = AllocCellsCount;
	values[2] = InitCellsCount;
	values[3] = InitTheaterCount;
	values[4] = InitTheaterLast;
	values[5] = ResetShapesCount;
	values[6] = AsObjectCount;
	values[7] = AsObjectChecksum;
	values[8] = LastTheater;
	values[9] = Scen.Theater;
	for (int i = 0; i < 11; i++) values[10 + i] = TypeInitCounts[i];
	for (int i = 0; i < 11; i++) values[21 + i] = TypeInitLasts[i];
	int n = len < 32 ? len : 32;
	for (int i = 0; i < n; i++) out[i] = values[i];
	return n;
}

} /* extern "C" */
