#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
/* iomapstub.h -- closure for TIBERIANDAWN/IOMAP.CPP (cnc_iomap_td).
**
** `function.h` pulls in the whole object model; this stub carries the
** reached surface: CellClass (occupier/overlapper/trigger/flag), the
** Map/Display/Radar/Power/Sidebar/Tab/Help/Scroll/Mouse save-load
** chain flattened over the shipped field layout, ObjectClass and
** TriggerClass As_Target/As_Object/As_Trigger recorders, the theater
** type Init recorders, and the FileClass byte store behind
** Read_Object/Write_Object. Recorder bodies live in iomapstub.cpp;
** lib.rs mirrors them. The MapClass cell-array methods
** (Alloc/Free/Init_Cells) are defined by MAP.CPP in the shipped tree,
** so here they are recorders with the shipped bodies over the stub
** VectorClass.
*/
#ifndef IOMAPSTUB_H
#define IOMAPSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <new>

#ifndef ARRAY_SIZE
#define ARRAY_SIZE(x) (sizeof(x) / sizeof(x)[0])
#endif
#ifndef assert
#define assert(x) ((void)(x))
#endif

#define MAP_CELL_W 64
#define MAP_CELL_H 64
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767
#define COLUMNS 2

#ifndef Check_Ptr
#define Check_Ptr(ptr, file, line) ((void)(ptr))
#endif

typedef cnc_long TARGET;
typedef signed short CELL;

typedef enum TheaterType : char {
	THEATER_NONE = -1, THEATER_DESERT = 0, THEATER_JUNGLE, THEATER_TEMPERATE,
	THEATER_WINTER, THEATER_COUNT, THEATER_FIRST = 0
} TheaterType;

typedef enum SmudgeType {
	SMUDGE_NONE = -1, SMUDGE_FIRST = 0, SMUDGE_COUNT
} SmudgeType;

typedef enum TemplateType {
	TEMPLATE_FIRST = 0, TEMPLATE_COUNT = 128
} TemplateType;
#define TEMPLATE_NONE ((TemplateType)255)

typedef enum OverlayType {
	OVERLAY_NONE = -1, OVERLAY_FIRST = 0, OVERLAY_COUNT
} OverlayType;

class NoInitClass {};

class AnimClass {
	public:
		int Id;
		AnimClass(void) : Id(0) {}
};

class TriggerClass {
	public:
		TARGET TargetValue;
		TriggerClass(void) : TargetValue(0) {}
		TARGET As_Target(void) const;
};
TriggerClass * As_Trigger(TARGET target, bool check_active);

class ObjectClass {
	public:
		bool IsActive;
		TARGET TargetValue;
		int Id;
		ObjectClass(void) : IsActive(false), TargetValue(0), Id(0) {}
		TARGET As_Target(void) const;
};
ObjectClass * As_Object(TARGET target, bool check_active);

class FileClass {
	public:
		FileClass(void);
		cnc_long Read(void * buffer, cnc_long size);
		cnc_long Write(void const * buffer, cnc_long size);
		cnc_long Seek(cnc_long offset, int origin);
		unsigned char Buffer[65536];
		cnc_long Length;
		cnc_long Pos;
};
bool Read_Object(void * obj, int size, FileClass & file, bool unused);
bool Write_Object(void * obj, int size, FileClass & file);
void GlyphX_Debug_Print(char const * text);

class CellClass {
	public:
		SmudgeType Smudge;
		TemplateType TType;
		OverlayType Overlay;
		unsigned IsMapped;
		unsigned IsVisible;
		unsigned IsTrigger;
		unsigned int IsMappedByPlayerMask;
		unsigned int IsVisibleByPlayerMask;
		struct {
			unsigned char Composite;
		} Flag;
		ObjectClass * OccupierPtr;
		ObjectClass * Overlapper[3];
		AnimClass * CTFFlag;
		int FlagDestroyCount;
		CellClass(void);
		bool Should_Save(void) const;
		bool Load(FileClass & file);
		bool Save(FileClass & file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
		ObjectClass * Cell_Occupier(void) const;
		void Flag_Destroy(void);
		int Cell_Number(void) const;
};
extern TriggerClass ** CellTriggers;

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

class GScreenClass {
	public:
		GScreenClass(void) {}
		GScreenClass(NoInitClass const & x) { (void)x; }
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class MapClass : public GScreenClass {
	public:
		VectorClass<CellClass> Array;
		MapClass(void) {}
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
		TheaterType Theater;
		ObjectClass * PendingObjectPtr;
		short const * CursorSize;
		short CursorShapeSave[256];
		DisplayClass(void) : Theater(THEATER_NONE), PendingObjectPtr(0), CursorSize(0) { for (int i = 0; i < 256; i++) CursorShapeSave[i] = 0; }
		DisplayClass(NoInitClass const & x) : MapClass(x) { (void)x; }
		void Init_Theater(TheaterType theater);
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class RadarClass : public DisplayClass {
	public:
		RadarClass(void) {}
		RadarClass(NoInitClass const & x) : DisplayClass(x) { (void)x; }
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class PowerClass : public RadarClass {
	public:
		PowerClass(void) {}
		PowerClass(NoInitClass const & x) : RadarClass(x) { (void)x; }
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class SidebarClass : public PowerClass {
	public:
		class StripClass {
			public:
				int StubPad;
				StripClass(void) : StubPad(0) {}
				void Code_Pointers(void);
				void Decode_Pointers(void);
		};
		StripClass Column[COLUMNS];
		SidebarClass(void) {}
		SidebarClass(NoInitClass const & x) : PowerClass(x) { (void)x; }
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class TabClass : public SidebarClass {
	public:
		TabClass(void) {}
		TabClass(NoInitClass const & x) : SidebarClass(x) { (void)x; }
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class HelpClass : public TabClass {
	public:
		HelpClass(void) {}
		HelpClass(NoInitClass const & x) : TabClass(x) { (void)x; }
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class ScrollClass : public HelpClass {
	public:
		ScrollClass(void) {}
		ScrollClass(NoInitClass const & x) : HelpClass(x) { (void)x; }
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

class MouseClass : public ScrollClass {
	public:
		MouseClass(void) {}
		MouseClass(NoInitClass const & x) : ScrollClass(x) { (void)x; }
		bool Load(FileClass & file);
		bool Save(FileClass & file);
		void Code_Pointers(void);
		void Decode_Pointers(void);
};

extern MouseClass Map;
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
class SmudgeTypeClass { public: static void Init(TheaterType theater); };

#endif
