#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
/* iomapstub.h -- closure for REDALERT/IOMAP.CPP (cnc_iomap).
**
** `function.h` pulls in the whole object model; this stub carries the
** reached surface: CellClass (occupier/overlapper/CTF flag), the
** Map/Display/Mouse save-load chain flattened over the shipped field
** layout, ObjectClass As_Target/IsActive recorders, the theater type
** Init recorders, and the Pipe/Straw byte buffers. Recorder bodies
** live in iomapstub.cpp; lib.rs mirrors them. The MapClass cell-array
** methods (Alloc/Free/Init_Cells) are defined by MAP.CPP in the
** shipped tree, so here they are recorders with the shipped bodies
** over the stub VectorClass.
*/
#ifndef IOMAPSTUB_H
#define IOMAPSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <new>

#ifndef ARRAY_SIZE
#define ARRAY_SIZE(x) (sizeof(x) / sizeof(x)[0])
#endif
#ifndef assert
#define assert(x) ((void)(x))
#endif

#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767

typedef cnc_long TARGET;

typedef enum TheaterType : char {
	THEATER_NONE = -1, THEATER_TEMPERATE = 0, THEATER_SNOW, THEATER_INTERIOR,
	THEATER_COUNT, THEATER_FIRST = 0
} TheaterType;

class NoInitClass {};

class Pipe {
	public:
		Pipe(void);
		int Put(void const * source, int size);
		unsigned char Buffer[65536];
		int Length;
};
class Straw {
	public:
		Straw(void);
		int Get(void * dest, int size);
		unsigned char Buffer[65536];
		int Length;
		int Pos;
};

class AnimClass {
	public:
		int Id;
		AnimClass(void) : Id(0) {}
};
class ObjectClass {
	public:
		bool IsActive;
		TARGET TargetValue;
		int Id;
		ObjectClass(void) : IsActive(false), TargetValue(0), Id(0) {}
		TARGET As_Target(void) const;
};
ObjectClass * As_Object(TARGET target, bool check_active);

class CellClass {
	public:
		short ID;
		ObjectClass * OccupierPtr;
		ObjectClass * Overlapper[6];
		AnimClass * CTFFlag;
		int FlagDestroyCount;
		CellClass(void);
		bool Should_Save(void) const;
		bool Load(Straw & file);
		bool Save(Pipe & file) const;
		void Code_Pointers(void);
		void Decode_Pointers(void);
		ObjectClass * Cell_Occupier(void) const;
		void Flag_Destroy(void);
};

/* VECTOR.H VectorClass<T>, narrowed to the reached surface. */
template<class T> class VectorClass {
	public:
		VectorClass(void) : Data(0), Count_(0), Capacity_(0) {}
		VectorClass(NoInitClass const & x) : Data(0), Count_(0), Capacity_(0) { (void)x; }
		void Resize(int count) {
			if (Data) free(Data);
			Data = (T *)malloc(sizeof(T) * (count > 0 ? count : 1));
			Count_ = count;
			Capacity_ = count;
			for (int i = 0; i < count; i++) new (&Data[i]) T();
		}
		void Clear(void) { free(Data); Data = 0; Count_ = 0; Capacity_ = 0; }
		int Count(void) const { return Count_; }
		T & operator[](int index) { return Data[index]; }
		T const & operator[](int index) const { return Data[index]; }
		int ID(T const * ptr) const { if (!Data) return -1; return (int)(ptr - Data); }
		int ID(T const & ref) const { return ID(&ref); }
		T * Raw(void) const { return Data; }
	private:
		T * Data;
		int Count_;
		int Capacity_;
};

typedef signed short CELL;

class GScreenClass {
	public:
		GScreenClass(void) {}
		GScreenClass(NoInitClass const & x) { (void)x; }
};

class MapClass : public GScreenClass {
	public:
		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		cnc_long TotalValue;
		VectorClass<CellClass> Array;
		int XSize;
		int YSize;
		int Size;
		unsigned char SaveLoadPadding[1024];
		MapClass(void) : MapCellX(0), MapCellY(0), MapCellWidth(0), MapCellHeight(0), TotalValue(0), XSize(0), YSize(0), Size(0) {}
		MapClass(NoInitClass const & x) : GScreenClass(x), Array(x) { (void)x; }
		CellClass & operator[](int cell) { return Array[cell]; }
		CellClass const & operator[](int cell) const { return Array[cell]; }
		void Alloc_Cells(void);
		void Free_Cells(void);
		void Init_Cells(void);
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class DisplayClass : public MapClass {
	public:
		ObjectClass * PendingObjectPtr;
		short const * CursorSize;
		short CursorShapeSave[256];
		DisplayClass(void) : PendingObjectPtr(0), CursorSize(0) { for (int i = 0; i < 256; i++) CursorShapeSave[i] = 0; }
		DisplayClass(NoInitClass const & x) : MapClass(x) { (void)x; }
		void Init_Theater(TheaterType theater);
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class MouseClass : public DisplayClass {
	public:
		MouseClass(void) {}
		MouseClass(NoInitClass const & x) : DisplayClass(x) { (void)x; }
		bool Load(Straw & file);
		bool Save(Pipe & file) const;
};

extern MouseClass Map;

class ScenarioClass {
	public:
		TheaterType Theater;
		ScenarioClass(void) : Theater(THEATER_NONE) {}
};
extern ScenarioClass Scen;
extern TheaterType LastTheater;
void Reset_Theater_Shapes(void);

class TerrainTypeClass { public: static void Init(TheaterType theater); };
class TemplateTypeClass { public: static void Init(TheaterType theater); };
class OverlayTypeClass { public: static void Init(TheaterType theater); };
class UnitTypeClass { public: static void Init(TheaterType theater); };
class InfantryTypeClass { public: static void Init(TheaterType theater); };
class BuildingTypeClass { public: static void Init(TheaterType theater); };
class BulletTypeClass { public: static void Init(TheaterType theater); };
class AnimTypeClass { public: static void Init(TheaterType theater); };
class AircraftTypeClass { public: static void Init(TheaterType theater); };
class VesselTypeClass { public: static void Init(TheaterType theater); };
class SmudgeTypeClass { public: static void Init(TheaterType theater); };

#endif
