// The closure `REDALERT/ODATA.CPP` needs from the object model.
//
// Measured with `tools/measure_units.py --defines shipped REDALERT/ODATA.CPP`:
// 571 own live lines and the `*Class` set `['HouseClass', 'ObjectClass',
// 'ObjectTypeClass', 'OverlayClass', 'OverlayTypeClass']`.
//
// `OverlayTypeClass` is the module. `AbstractTypeClass` and
// `ObjectTypeClass` are its foreign bases, carried with the shipped
// constructor bodies (`ABSTRACT.CPP:131-138`, `OBJECT.CPP:2173-2208`).
// `OverlayTypeClass` is allocated from the fixed heap `OverlayTypes`
// (`HEAP.H:171-190`); `MFCD::Retrieve` is the archive seam, recorded rather
// than read. `ObjectClass`/`OverlayClass` are the concrete object the two
// factory methods allocate; the constructor is a recorder, because the
// shipped `OverlayClass` body lives in `OVERLAY.CPP`, not this unit.
// `Theaters`, `Map`, `Get_Radar_Icon`, `CC_Draw_Shape`, `IsTheaterShape`,
// `Coord_Whole`, `_makepath` and `stricmp` are the remaining reached
// collaborators.
#ifndef ODataSTUB_H
#define ODataSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#define _MAX_FNAME 256
#define _MAX_EXT 256

/* `DEFINES.H:279`, `:1648-1649`. */
#define REFRESH_EOL 32767
typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* `DISPLAY.H:42-47`. */
#define CELL_PIXEL_W 24
#define CELL_PIXEL_H 24

/* `WIN32LIB/SHAPE.H:67-86`. */
typedef enum ShapeFlags_Type {
	SHAPE_NORMAL = 0x0000,
	SHAPE_WIN_REL = 0x0010,
	SHAPE_CENTER = 0x0020,
	SHAPE_GHOST = 0x1000
} ShapeFlags_Type;

inline ShapeFlags_Type operator|(ShapeFlags_Type a, ShapeFlags_Type b)
{
	return (ShapeFlags_Type)((int)a | (int)b);
}

/* `DEFINES.H:3013-...`. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_TACTICAL,
	WINDOW_LAST
} WindowNumberType;

/* `DEFINES.H:1171-1195`, narrowed to the sentinel the signatures name. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_FIRST=0
} HousesType;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_CELL,
	RTTI_FACTORY,
	RTTI_HOUSE,
	RTTI_HOUSETYPE,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_SPECIAL,
	RTTI_TEAM,
	RTTI_TEAMTYPE,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAIN,
	RTTI_TERRAINTYPE,
	RTTI_TRIGGER,
	RTTI_TRIGGERTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_VESSEL,
	RTTI_VESSELTYPE,

	RTTI_COUNT
} RTTIType;

typedef enum OverlayType : char {
	OVERLAY_NONE=-1,
	OVERLAY_SANDBAG_WALL,	// Piled sandbags.
	OVERLAY_CYCLONE_WALL,	// Chain-link fence.
	OVERLAY_BRICK_WALL,		// Solid concrete wall.
	OVERLAY_BARBWIRE_WALL,	// Barbed-wire wall.
	OVERLAY_WOOD_WALL,		// Wooden fence.
	OVERLAY_GOLD1,
	OVERLAY_GOLD2,
	OVERLAY_GOLD3,
	OVERLAY_GOLD4,
	OVERLAY_GEMS1,
	OVERLAY_GEMS2,
	OVERLAY_GEMS3,
	OVERLAY_GEMS4,
	OVERLAY_V12,				// Haystacks
	OVERLAY_V13,				// Haystack
	OVERLAY_V14,				// Wheat field
	OVERLAY_V15,				// Fallow field
	OVERLAY_V16,				//	Corn field
	OVERLAY_V17,				// Celery field
	OVERLAY_V18,				// Potato field
	OVERLAY_FLAG_SPOT,		// Flag start location.
	OVERLAY_WOOD_CRATE,		// Wooden goodie crate.
	OVERLAY_STEEL_CRATE,		//	Steel goodie crate.
	OVERLAY_FENCE,				// New fangled fence.
	OVERLAY_WATER_CRATE,		//	Water goodie crate.

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

typedef enum ArmorType : unsigned char {
	ARMOR_NONE,			// Vulnerable to SA and HE.
	ARMOR_WOOD,			// Vulnerable to HE and Fire.
	ARMOR_ALUMINUM,	// Vulnerable to AP and SA.
	ARMOR_STEEL,		// Vulnerable to AP.
	ARMOR_CONCRETE,	// Vulnerable to HE and AP.

	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

typedef enum LandType : char {
	LAND_CLEAR,		// "Clear" terrain.
	LAND_ROAD,		// Road terrain.
	LAND_WATER,		// Water.
	LAND_ROCK,		// Impassable rock.
	LAND_WALL,		// Wall (blocks movement).
	LAND_TIBERIUM,	// Tiberium field.
	LAND_BEACH,		//	Beach terrain.
	LAND_ROUGH,		// Rocky terrain.
	LAND_RIVER,		// Rocky riverbed.

	LAND_COUNT,
	LAND_NONE=-1,
	LAND_FIRST=0
} LandType;

typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;


/* `CONQUER.H` text ids. */
#define TXT_SANDBAG_WALL 132
#define TXT_CYCLONE_WALL 133
#define TXT_BRICK_WALL 134
#define TXT_BARBWIRE_WALL 135
#define TXT_WOOD_WALL 136
#define TXT_FENCE 403
#define TXT_GOLD 460
#define TXT_GEMS 461
#define TXT_CIV12 97
#define TXT_CIV13 98
#define TXT_CIV14 99
#define TXT_CIV15 100
#define TXT_CIV16 101
#define TXT_CIV17 102
#define TXT_CIV18 103
#define TXT_STEEL_CRATE 175
#define TXT_WOOD_CRATE 176
#define TXT_WATER_CRATE 177
#define TXT_FLAG_SPOT 178

/* `CONST.CPP:649-653`'s `Theaters`; `TheaterDataType` is `DEFINES.H:2966-2970`. */
typedef struct {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

extern TheaterDataType const Theaters[THEATER_COUNT];

struct Rect;

/* `TYPE.H:50-107`'s `AbstractTypeClass`, with the shipped constructor body
** from `ABSTRACT.CPP:131-138`. */
class AbstractTypeClass
{
	public:
		RTTIType RTTI;
		int ID;
		char IniName[24];
		int FullName;

		AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini)
		{
			RTTI = rtti;
			ID = id;
			FullName = name;
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		char const * Name_Of(void) const {return(IniName);}
};

/* `TYPE.H:180-310`'s `ObjectTypeClass`, with the shipped constructor body
** from `OBJECT.CPP:2173-2208` and the virtuals the unit never dispatches
** dropped. */
class ObjectTypeClass : public AbstractTypeClass
{
	public:
		char GraphicName[_MAX_FNAME];
		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsSentient:1;
		unsigned IsFootprint:1;

		ArmorType Armor;
		unsigned short MaxStrength;
		void const * ImageData;
		Rect * DimensionData;
		void const * RadarIcon;

		ObjectTypeClass(RTTIType rtti,
							int id,
							bool is_sentient,
							bool is_stealthy,
							bool is_selectable,
							bool is_legal_target,
							bool is_insignificant,
							bool is_immune,
							bool is_footprint,
							int name,
							char const * ini) :
			AbstractTypeClass(rtti, id, name, ini)
		{
			IsCrushable = false;
			IsStealthy = is_stealthy;
			IsSelectable = is_selectable;
			IsLegalTarget = is_legal_target;
			IsInsignificant = is_insignificant;
			IsImmune = is_immune;
			IsSentient = is_sentient;
			IsFootprint = is_footprint;
			Armor = ARMOR_NONE;
			MaxStrength = 0;
			ImageData = NULL;
			RadarIcon = NULL;
			DimensionData = NULL;
		};

		void const * Get_Image_Data(void) const {return(ImageData);};
		void const * Get_Radar_Data(void) const {return(RadarIcon);};
};

class OverlayTypeClass;
class ObjectClass;
class HouseClass;

void CNC_Overlay_Heap_Alloc(void);
void CNC_Overlay_Heap_Free(void);

/* `HEAP.H:171-190`'s `TFixedIHeapClass<OverlayTypeClass>`, narrowed to
** `Alloc`, `Free` and `Ptr`. The shipped block is sized by
** `Set_Heap(OVERLAY_COUNT)`; the bounded slots below keep the shipped
** allocation order. */
enum {
	OVERLAY_HEAP_CAPACITY = 32,
	OVERLAY_HEAP_SLOT = 1024
};

union OverlayHeapStorage {
	unsigned char Bytes[OVERLAY_HEAP_CAPACITY * OVERLAY_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < OVERLAY_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		OverlayTypeClass * Alloc(void);
		int Free(OverlayTypeClass * pointer);
		OverlayTypeClass * Ptr(int index) const {
			return((OverlayTypeClass *)ActivePointers[index]);
		}
		int Count(void) const {return(ActiveCount);}

	private:
		OverlayHeapStorage Storage;
		bool FreeFlag[OVERLAY_HEAP_CAPACITY];
		OverlayTypeClass * ActivePointers[OVERLAY_HEAP_CAPACITY];
		int ActiveCount;
};

extern TFixedIHeapClass OverlayTypes;

/* `TYPE.H:1878-1985`'s `OverlayTypeClass`, byte for byte apart from the
** dropped virtuals. The unit defines every out-of-line member. */
class OverlayTypeClass : public ObjectTypeClass
{
	public:
		OverlayType Type;
		LandType Land;
		int DamageLevels;
		int DamagePoints;

		unsigned IsTheater:1;
		unsigned IsWall:1;
		unsigned IsHigh:1;
		unsigned IsTiberium:1;
		unsigned IsWooden:1;
		unsigned IsCrate:1;
		unsigned IsRadarVisible:1;

		OverlayTypeClass(
			OverlayType iconset,
			char const * ininame,
			int fullname,
			LandType ground,
			int damagelevels,
			int damagepoints,
			bool isradarinvisible,
			bool iswooden,
			bool istarget,
			bool iscrushable,
			bool istiberium,
			bool high,
			bool theater,
			bool iswall,
			bool iscrate);

		static void * operator new(size_t);
		static void operator delete(void * pointer);

		static OverlayType From_Name(char const * name);
		static OverlayTypeClass & As_Reference(OverlayType type);
		static void Init(TheaterType);
		static void One_Time(void);
		static void Prep_For_Add(void);
		static void Init_Heap(void);

		COORDINATE Coord_Fixup(COORDINATE coord) const;
		bool Create_And_Place(CELL cell, HousesType house=HOUSE_NONE) const;
		ObjectClass * Create_One_Of(HouseClass *) const;
		short const * Occupy_List(bool placement=false) const;
		void Draw_It(int x, int y, int data) const;
		unsigned char * Radar_Icon(int data) const;
};

inline OverlayTypeClass * TFixedIHeapClass::Alloc(void)
{
	if (ActiveCount < OVERLAY_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < OVERLAY_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			OverlayTypeClass * pointer =
				(OverlayTypeClass *)(Storage.Bytes + index * OVERLAY_HEAP_SLOT);
			ActivePointers[ActiveCount-1] = pointer;
			CNC_Overlay_Heap_Alloc();
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(OverlayTypeClass * pointer)
{
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ OVERLAY_HEAP_SLOT);
		if (index >= 0 && index < OVERLAY_HEAP_CAPACITY) {
			if (FreeFlag[index]) {
				int oldcount = ActiveCount;
				ActiveCount--;
				FreeFlag[index] = false;
				CNC_Overlay_Heap_Free();
				for (int slot = 0; slot < oldcount; slot++) {
					if (ActivePointers[slot] == pointer) {
						for (int shift = slot; shift < ActiveCount; shift++) {
							ActivePointers[shift] = ActivePointers[shift+1];
						}
						break;
					}
				}
			}
		}
	}
	return(false);
}

class ObjectClass;
class HouseClass;

/* `OBJECT.H:55-...` and `OVERLAY.H:46-...`: the concrete object the two
** factory methods allocate. The shipped constructor lives in
** `OVERLAY.CPP`, not this unit, so this stand-in records the arguments. */
class ObjectClass {
	public:
		ObjectClass(void) {};
};

class OverlayClass : public ObjectClass {
	public:
		OverlayType Type;
		CELL Cell;

		OverlayClass(OverlayType type, CELL pos=-1, HousesType house=HOUSE_NONE);
};

/* `EXTERNS.H:387` and `GLOBALS.CPP`. */
extern TheaterType LastTheater;
extern bool IsTheaterShape;

/* `MAP.H:41-...`, narrowed to the fields `Draw_It` reads. */
class MapClass {
	public:
		MapClass(void) : TacPixelX(0), TacPixelY(0) {};
		int TacPixelX;
		int TacPixelY;
		unsigned char UnitShadow[256];
};

extern MapClass Map;

/* `COORD.CPP:69-77`. */
inline COORDINATE Coord_Whole(COORDINATE coord)
{
	return ((COORDINATE)(coord & 0xFF00FF00U));
}

/* `FUNCTION.H:545`, `:360`. */
void const * Get_Radar_Icon(void const * shapefile, int shapenum, int frames,
	int zoomfactor);
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata=0,
	void const * ghostdata=0);

/* `MIXFILE.H`'s `MFCD`, narrowed to `Retrieve`. */
class MFCD {
	public:
		static void const * Retrieve(char const * filename);
};

/* MSVC's `<stdlib.h>` path helper. */
void _makepath(char * buffer, char const * drive, char const * dir,
	char const * fname, char const * ext);

/* The MSVC CRT `char` case-insensitive compare. */
int stricmp(char const * a, char const * b);

/* The observable record, shared with the differential harness. */
struct CNC_Overlay_Record {
	int RetrieveCalls;
	char RetrieveName[128];
	char RetrieveNames[32][128];
	int RadarIconCalls;
	int RadarShape;
	int RadarFrame;
	int RadarFrames;
	int RadarZoom;
	int DrawCalls;
	int DrawShape;
	int DrawFrame;
	int DrawX;
	int DrawY;
	int DrawFlags;
	int OverlayConstructed;
	int OverlayType;
	int OverlayCell;
	int HeapAllocCalls;
	int HeapFreeCalls;
};

extern "C" CNC_Overlay_Record const * CNC_Overlay_Record_Get(void);
extern "C" void CNC_Overlay_Record_Reset(void);

#endif
